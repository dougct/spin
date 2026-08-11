//! Expression parsing — a Pratt parser whose binding powers reproduce `spin.y`'s
//! `%left/%right` precedence table (lines 79-97). The LTL temporal operators
//! (`IMPLIES/EQUIV/ALWAYS/EVENTUALLY/UNTIL/...`) have their own Pratt routines
//! (`parse_ltl`/`ltl_*`, below), invoked lazily on `ltl {}` formula text.
//!
//! Binding powers (looser → tighter), matching the table order:
//! `||` < `&&` < `|` < `^` < `&` < `== !=` < `> < >= <=` < `<< >>` < `+ -` <
//! `* / %` < prefix `~ - !`. All binary operators are left-associative, so a
//! left binding power `bp` parses its right operand at `bp + 1`.

use spin_ast::{BinOp, Expr, Ltl, LtlBin, LtlUn, ProbeKind, RecvArg, UnOp, VarRef};
use spin_lexer::Tok;

use crate::Parser;

/// Binding power of prefix `~`, unary `-`, and `!` — tighter than `* / %`.
const UNARY_BP: u8 = 110;

/// A channel-state predicate (`full`/`nfull`/`empty`/`nempty`) reached where the grammar
/// wants an `expr`. See [`Parser::expr_in`] for the mechanism; the message is the port's
/// own — C's is `yyerror`'s `syntax error`, rebuilt from the lookahead by
/// [`crate::ltl_body_reject`] on the one path that reproduces C's text.
fn probe_is_not_an_expr(tok: &Tok) -> String {
    format!("a channel-state predicate is not an expr here, found {tok:?}")
}

/// An operator other than `&&`/`||` applied to a subtree that IS an `Expr`
/// (`spin.y:898-906` gives `Expr` no other continuation).
fn expr_takes_only_and_or(tok: &Tok) -> String {
    format!("a channel-state predicate combines only with && and ||, found {tok:?}")
}

/// Is this subtree derived from C's `Expr` nonterminal rather than its `expr`?
///
/// `Expr : Probe | l_par Expr r_par | Expr AND Expr | Expr AND expr | expr AND Expr |
/// Expr OR Expr | Expr OR expr | expr OR Expr` (`spin.y:898-906`) — so an `Expr` is
/// exactly a tree of `&&`/`||` with at least one channel-`Probe` leaf on some path from
/// the root. Parentheses leave no node in this AST, which is what makes the structural
/// test exact rather than approximate. A `Probe` can only ever be built where
/// [`Parser::nud`] allowed one, so no other operator can be on that path.
fn is_probe_expr(e: &Expr) -> bool {
    match e {
        Expr::Probe(..) => true,
        Expr::Bin(BinOp::And | BinOp::Or, a, b) => is_probe_expr(a) || is_probe_expr(b),
        _ => false,
    }
}

/// [`is_probe_expr`] for the LTL Pratt's node type. `&&`/`||` between two ltl operands
/// are `Ltl::Bin`, not `Expr::Bin`, so the same `Expr`-vs-`expr` question has to be asked
/// of both trees. The other `Ltl::Bin` operators cannot carry a probe (their operands are
/// parsed with `probe_ok` cleared), and neither can the `Or`/`Always` nodes `->`/`W`
/// expand into (`spin.y:885-889`), because that rewrite happens after the check.
fn is_probe_ltl(l: &Ltl) -> bool {
    match l {
        Ltl::Leaf(e) => is_probe_expr(e),
        Ltl::Bin(LtlBin::And | LtlBin::Or, a, b) => is_probe_ltl(a) || is_probe_ltl(b),
        _ => false,
    }
}

impl Parser {
    /// Parse an expression whose operators bind at least as tightly as `min_bp`, in a
    /// grammar `expr` slot — a channel-state predicate is a syntax error here.
    pub(crate) fn expr(&mut self, min_bp: u8) -> Result<Expr, String> {
        self.expr_in(min_bp, false)
    }

    /// Parse a grammar `full_expr` (`spin.y:879-880`): `expr | Expr`, the ONLY position
    /// from which C's `Expr` — and therefore a channel-state predicate — is reachable.
    /// Its six occurrences are `varref ASGN full_expr` (`:659`), `ASSERT full_expr`
    /// (`:685`), a bare expression statement (`:712`), `RETURN full_expr` (`:751`),
    /// `PROVIDED l_par full_expr r_par` (`:915`) and `ltl_body` (`:207`).
    pub(crate) fn full_expr(&mut self) -> Result<Expr, String> {
        self.expr_in(0, true)
    }

    /// The shared body of [`Self::expr`]/[`Self::full_expr`]. `probe_ok` is "C's `Expr`
    /// nonterminal is reachable in this position".
    ///
    /// **The mechanism.** `Probe : FULL|NFULL|EMPTY|NEMPTY l_par varref r_par`
    /// (`spin.y:908-911`) is reachable ONLY through `Expr` (`:898`), and `Expr` only
    /// through `full_expr` (`:880`) or another `Expr` via `&&`/`||`/parens (`:899-906`).
    /// C's comment on `Expr` says why: *"an Expr cannot be negated - to protect Probe
    /// expressions"* (`:897`). So a probe under `!`, `<>`, `[]`, `U`, `->`, a comparison,
    /// an argument list or an array index is a bison SYNTAX ERROR, not a semantic one —
    /// and the port used to accept every one of them.
    ///
    /// The flag propagates exactly along C's productions: into a parenthesised
    /// sub-expression (`Expr : l_par Expr r_par`) and into both operands of `&&`/`||`
    /// (`Expr AND expr`, `expr AND Expr`, `Expr AND Expr` — and the `OR` triple), and
    /// nowhere else.
    fn expr_in(&mut self, min_bp: u8, probe_ok: bool) -> Result<Expr, String> {
        let lhs = self.nud(probe_ok)?;
        self.led_loop_in(lhs, min_bp, probe_ok)
    }

    /// Parse a sub-expression filling a grammar `expr` slot (a builtin argument,
    /// `eval(...)`, or an array index). Inside an `ltl {}` body (`lx.ltl_mode`),
    /// C's `expr` includes `ltl_expr` (`spin.y:872`), so a temporal operator may
    /// appear in these positions too; parse via the unified LTL Pratt and lower
    /// with [`ltl_to_expr`], so a temporal root becomes an `Expr::Ltl` leak — e.g.
    /// `enabled(X P)` echoes `enabled(337)`, matching C's `comwork` (which renders
    /// `enabled(...)` and leaks the NEXT token, pangen3.c:396/530). Outside ltl_mode
    /// this is exactly `self.expr(0)`, so ordinary statement/decl parsing is
    /// unchanged.
    fn sub_expr(&mut self) -> Result<Expr, String> {
        if self.lx.ltl_mode {
            Ok(ltl_to_expr(self.ltl_bp(0)?))
        } else {
            self.expr(0)
        }
    }

    /// `ltl_body`'s `full_expr` (`spin.y:207`) — the LTL Pratt's entry point, and the one
    /// place in a formula from which C's `Expr` (a channel-state predicate) is reachable.
    pub(crate) fn ltl_full_expr(&mut self) -> Result<Ltl, String> {
        self.ltl_bp_in(0, true)
    }

    /// Parse an LTL formula body as a single Pratt over `spin.y`'s *unified*
    /// precedence ladder (lines 79-97) — the one grammar C uses, where `ltl_expr`
    /// is reachable as an `expr` (`spin.y:872`), so temporal and ProMeLa-expression
    /// operators interleave in one tree. Ladder (loosest → tightest):
    /// `->`/`<->` < `||` < `&&` < `U`/`W`/`V` < `|` < `^` < `&` < `== !=` <
    /// relational < shift < `+ -` < `* / %`; the prefix operators
    /// (`! ~ - [] <> X`) all bind tightest (`%prec NEG`, [`PREFIX_BP`]).
    ///
    /// The returned [`Ltl`] mirrors C's *render* split (`spin.y::recursive` vs
    /// `pangen3.c::comwork`): a temporal/logical operator is an `Ltl::Un`/`Ltl::Bin`
    /// (rendered by `recursive`), while a ProMeLa-expression operator becomes an
    /// `Ltl::Leaf` whose operands are lowered through [`ltl_to_expr`] — the exact
    /// point where a temporal sub-node stops being rendered by `recursive` and is
    /// handed to `comwork` (which leaks its token number; see [`Expr::Ltl`]).
    pub(crate) fn ltl_bp(&mut self, min_bp: u8) -> Result<Ltl, String> {
        self.ltl_bp_in(min_bp, false)
    }

    /// [`Self::ltl_bp`] carrying the `Expr`-reachable flag — see [`Self::expr_in`].
    fn ltl_bp_in(&mut self, min_bp: u8, probe_ok: bool) -> Result<Ltl, String> {
        let mut lhs = self.ltl_nud(probe_ok)?;
        while let Some((op, lbp, rbp)) = ltl_infix(self.peek()) {
            if lbp < min_bp {
                break;
            }
            // `Expr` has no continuation but `&&`/`||` (`spin.y:899-906`), so every
            // other operator after a channel-state predicate is C's syntax error — at
            // the OPERATOR, which is where bison stops (`ltl c { empty(q) U p }` ->
            // `saw 'U'`, `{ empty(q) -> p }` -> `saw '->'`).
            let and_or = matches!(op, LtlInfix::Logical(LtlBin::And | LtlBin::Or));
            if is_probe_ltl(&lhs) && !and_or {
                return Err(expr_takes_only_and_or(self.peek()));
            }
            self.bump();
            // Only `&&`/`||` keep an `Expr` operand reachable; `U`/`V`/`->`/`<->` and
            // every ProMeLa operator take plain `expr`s on both sides.
            let rhs = self.ltl_bp_in(rbp, probe_ok && and_or)?;
            // `p W q` is the ONE production in the whole grammar that puts the same
            // subtree in two places: `spin.y:885-887` builds `OR(ALWAYS($1), UNTIL($1,
            // $3))`, ALIASING the `Lextok *` rather than copying it. C's parse-time
            // counters have already fired by then (the lexer per token, the grammar per
            // reduction, `nn()` per node CREATION), so the alias costs nothing. The port's
            // `Ltl` is owned, so `combine` must `clone`, and any later walk over the
            // finished tree sees the left operand twice. Hand the copy back so a counting
            // pass can discount exactly what the rewrite added (`LtlParse::weak_aliases`).
            if matches!(op, LtlInfix::Logical(LtlBin::WeakUntil)) {
                self.weak_aliases.push(lhs.clone());
            }
            lhs = combine(op, lhs, rhs);
        }
        Ok(lhs)
    }

    /// One LTL operand: a prefix operator applied to an operand, a parenthesized
    /// sub-formula, or a ProMeLa-expression atom. The prefix operators bind
    /// tightest (`%prec NEG`), so their operand is parsed at [`PREFIX_BP`] — above
    /// every infix operator — making e.g. `[] p U q` parse as `([] p) U q` and
    /// `!R & X(q)` as `(!R) & (X q)` (matching the C oracle).
    fn ltl_nud(&mut self, probe_ok: bool) -> Result<Ltl, String> {
        // `!`/`[]`/`<>`/`X` are temporal/logical (rendered by `recursive`); `~`/`-`
        // are ProMeLa prefix ops (so their result is a leaf, rendered by `comwork`).
        // Every one of them takes an `expr` operand, so none passes `probe_ok` on —
        // that is `spin.y:897`'s "an Expr cannot be negated" in one line.
        let un = |s: &mut Self, op: LtlUn| -> Result<Ltl, String> {
            s.bump();
            Ok(Ltl::Un(op, Box::new(s.ltl_bp_in(PREFIX_BP, false)?)))
        };
        let pre = |s: &mut Self, op: UnOp| -> Result<Ltl, String> {
            s.bump();
            let o = s.ltl_bp_in(PREFIX_BP, false)?;
            Ok(Ltl::Leaf(Box::new(Expr::Un(op, Box::new(ltl_to_expr(o))))))
        };
        match self.peek() {
            Tok::Snd => un(self, LtlUn::Not), // '!' boolean negation
            Tok::Always => un(self, LtlUn::Always),
            Tok::Eventually => un(self, LtlUn::Eventually),
            Tok::Next => un(self, LtlUn::Next),
            Tok::Char('~') => pre(self, UnOp::BitNot),
            Tok::Char('-') => pre(self, UnOp::Neg), // UMIN
            // `Expr : l_par Expr r_par` (spin.y:899) — parentheses carry `Expr`-ness
            // through, so `ltl c { (empty(q)) && p }` parses and `[] (empty(q))` does not.
            Tok::Char('(') => {
                self.bump();
                let f = self.ltl_bp_in(0, probe_ok)?;
                self.expect_char(')')?;
                Ok(f)
            }
            // A ProMeLa-expression atom (var/const/run/poll/len/probe/remote/…). Only
            // the *leftmost* term — `nud` does not loop infix; `ltl_bp`'s led loop
            // above handles every infix operator uniformly.
            _ => Ok(Ltl::Leaf(Box::new(self.nud(probe_ok)?))),
        }
    }

    /// The Pratt left-denotation loop: extend an already-parsed `lhs` with infix
    /// operators binding at least as tightly as `min_bp`. Exposed so statement
    /// parsing can resume an expression after committing its leading `varref` —
    /// always from a `full_expr` slot (`spin.y:712`), hence `probe_ok`.
    pub(crate) fn led_loop(&mut self, lhs: Expr, min_bp: u8) -> Result<Expr, String> {
        self.led_loop_in(lhs, min_bp, true)
    }

    /// [`Self::led_loop`] carrying the `Expr`-reachable flag — see [`Self::expr_in`].
    fn led_loop_in(&mut self, mut lhs: Expr, min_bp: u8, probe_ok: bool) -> Result<Expr, String> {
        while let Some((op, lbp)) = bin_op(self.peek()) {
            if lbp < min_bp {
                break;
            }
            // `Expr` has no continuation but `&&`/`||` (`spin.y:899-906`): `empty(q) == 1`
            // is a syntax error AT THE `==`, and `empty(q) + 1` at the `+`.
            let and_or = matches!(op, BinOp::And | BinOp::Or);
            if is_probe_expr(&lhs) && !and_or {
                return Err(expr_takes_only_and_or(self.peek()));
            }
            self.bump(); // consume the operator
                         // `Expr AND expr | expr AND Expr | Expr AND Expr` (and the `OR` triple) are
                         // the only productions that keep `Expr` reachable in an operand.
            let rhs = self.expr_in(lbp + 1, probe_ok && and_or)?; // left-associative
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    /// Null-denotation: leaves and prefix operators. `probe_ok` is "C's `Expr` is
    /// reachable in this position" — see [`Self::expr_in`].
    fn nud(&mut self, probe_ok: bool) -> Result<Expr, String> {
        // Default C `nn` origin = this leaf/operator's own first token. Binary inherits
        // its right operand (rl) via `led_loop`; prefix/paren/ternary/`enabled`-family
        // inherit their operand (ll) via the recursive parse below; the `s`-headed forms
        // (run/poll-recv/varref/remote, and the `ll`-operand `len`/probe) override it.
        self.nn_line = self.peek_line();
        match self.peek().clone() {
            // parenthesised expression, or the conditional `( c -> a : b )`
            Tok::Char('(') => {
                self.bump();
                // `Expr : l_par Expr r_par` (spin.y:899) shares this `(` with `expr :
                // l_par expr r_par` and the ternary (`:802`/`:825`), so `probe_ok` carries
                // through — but a `Probe` inside commits the group to `Expr`, and `Expr`
                // has no ternary production, so the `->` that follows is a syntax error
                // (measured: `( empty(q) -> 1 : 2 )` -> the oracle's `saw '->'`).
                let cond = self.expr_in(0, probe_ok)?;
                if *self.peek() == Tok::Arrow {
                    if is_probe_expr(&cond) {
                        return Err(expr_takes_only_and_or(self.peek()));
                    }
                    self.bump();
                    let then = self.expr(0)?;
                    self.expect_char(':')?;
                    let els = self.expr(0)?;
                    self.expect_char(')')?;
                    Ok(Expr::Cond(Box::new(cond), Box::new(then), Box::new(els)))
                } else {
                    self.expect_char(')')?;
                    Ok(cond)
                }
            }
            Tok::Char('~') => self.prefix(UnOp::BitNot),
            Tok::Char('-') => self.prefix(UnOp::Neg), // UMIN
            Tok::Snd => self.prefix(UnOp::Not),       // '!' as boolean negation (NEG)
            Tok::Const(v) => {
                self.bump();
                Ok(Expr::Const(v))
            }

            // nullary system expressions
            Tok::Timeout => {
                self.bump();
                Ok(Expr::Timeout)
            }
            Tok::Nonprogress => {
                self.bump();
                Ok(Expr::Nonprogress)
            }

            // Channel-status probes `kind ( varref )` — `Probe`, and so reachable ONLY
            // where `Expr` is (`spin.y:898`/`:908-911`). Outside such a position C's
            // parser has no production to shift the token into and `yyerror`s on it:
            // `<> empty(q)` reports `saw 'function-name: empty'`, naming this very token.
            // `len`/`q?[…]` below are plain `expr`s and stay legal everywhere.
            Tok::Full | Tok::Nfull | Tok::Empty | Tok::Nempty if !probe_ok => {
                Err(probe_is_not_an_expr(self.peek()))
            }
            Tok::Full => self.probe(ProbeKind::Full),
            Tok::Nfull => self.probe(ProbeKind::Nfull),
            Tok::Empty => self.probe(ProbeKind::Empty),
            Tok::Nempty => self.probe(ProbeKind::Nempty),

            // builtins taking a parenthesised operand
            Tok::Len => {
                self.bump();
                self.expect_char('(')?;
                let vline = self.peek_line();
                let vr = self.cmpnd()?;
                self.expect_char(')')?;
                self.nn_line = vline; // nn(.., LEN, varref, ..) -> the varref's line
                Ok(Expr::Len(vr))
            }
            Tok::Enabled => Ok(Expr::Enabled(Box::new(self.paren_expr_after_kw()?))),
            Tok::PcVal => Ok(Expr::PcValue(Box::new(self.paren_expr_after_kw()?))),
            Tok::GetP => Ok(Expr::GetPriority(Box::new(self.paren_expr_after_kw()?))),

            // run name(args) [priority]
            Tok::Run => self.run_expr(),

            // `c_expr { ... }` embedded-C expression (body captured by the lexer).
            Tok::CExpr(_) => {
                let line = self.peek_line();
                let cb = match self.bump() {
                    Tok::CExpr(cb) => cb,
                    _ => unreachable!(),
                };
                let name = self.next_c_code_name();
                // c_expr side-effect check (`no_side_effects`, spin.y:347, M7.5d): a
                // side-effecting body is a `non_fatal` "c_expr <name> has side-effects".
                // C's yychar<=0 / yytext="c_expr" here, so the suffix is the fixed
                // ` near 'c_expr'` (not a lookahead). Line = the c_expr's own line.
                if crate::diag::c_expr_has_side_effects(&cb.body) {
                    let file = self.peek_file();
                    self.diags.push(spin_ast::Diagnostic::NonFatal {
                        line,
                        file,
                        msg: format!("c_expr {name} has side-effects near 'c_expr'"),
                        counts: true,
                    });
                }
                Ok(Expr::CExpr {
                    name,
                    body: cb.body,
                    prec: cb.prec,
                    // C's `IType.dln` — `prep_inline` records it AFTER the body's opening
                    // `{` (spinlex.c:1230), so for a `c_expr [prec]` split over lines it is
                    // the `{`'s line, not `line` (the keyword's). `preruse`'s uerror
                    // (spinlex.c:951) prints exactly this.
                    line: cb.dln,
                })
            }

            // an mtype value used as a constant (classified via the symbol table)
            Tok::Name(name) if self.is_kind(&name, crate::NameKind::Mtype) => {
                self.bump();
                Ok(Expr::Mtype(name))
            }
            Tok::Name(_) => self.name_or_recv_poll(),
            other => Err(format!("expected an expression, found {other:?}")),
        }
    }

    /// `kind l_par varref r_par` — a channel-status probe.
    fn probe(&mut self, kind: ProbeKind) -> Result<Expr, String> {
        self.bump();
        self.expect_char('(')?;
        let vline = self.peek_line();
        let vr = self.cmpnd()?;
        self.expect_char(')')?;
        self.nn_line = vline; // nn(.., FULL/.., varref, ..) -> the varref's line
        Ok(Expr::Probe(kind, vr))
    }

    /// Consume a keyword then `( expr )`, returning the inner expression. The arg
    /// is a grammar `expr` slot (`ENABLED`/`GET_P`/`PC_VAL`, spin.y:841-863), so it
    /// is LTL-aware (see [`Self::sub_expr`]): `enabled(X P)` -> the `enabled(337)`
    /// leak echo, matching C.
    fn paren_expr_after_kw(&mut self) -> Result<Expr, String> {
        self.bump(); // the keyword
        self.expect_char('(')?;
        let e = self.sub_expr()?;
        self.expect_char(')')?;
        Ok(e)
    }

    /// `RUN aname l_par args r_par Opt_priority`.
    fn run_expr(&mut self) -> Result<Expr, String> {
        self.bump(); // run
        let name_line = self.peek_line();
        let name = match self.bump() {
            Tok::Name(s) => s,
            other => {
                return Err(format!(
                    "expected a proctype name after 'run', found {other:?}"
                ))
            }
        };
        self.expect_char('(')?;
        let args = self.arg_list()?;
        self.expect_char(')')?;
        // Opt_priority : /* none */ { $$ = ZN; } | PRIORITY CONST (spin.y:875-876).
        // `None` for the empty production, so the clause's PRESENCE stays observable:
        // C bumps `has_priority` there, and only afterwards collapses the value with
        // `$$->val = ($7) ? $7->val : 0;` (spin.y:837). (B4)
        let priority = if *self.peek() == Tok::Priority {
            self.bump();
            match self.bump() {
                Tok::Const(v) => Some(v),
                other => return Err(format!("expected a constant priority, found {other:?}")),
            }
        } else {
            None
        };
        // nn($2, RUN, $5, ZN) -> s = the proctype name -> its line (the HEAD), not the
        // args parsed above. The node keeps that line as its own `Lextok->ln`, which
        // `putstmnt` republishes as the global `lineno` (pangen2.c:2394) for the RUN
        // arm's fatals.
        self.nn_line = name_line;
        Ok(Expr::Run {
            name,
            args,
            priority,
            line: name_line,
        })
    }

    /// `vref_lst : varref (',' varref)*` — used by `xr`/`xs` assertions.
    pub(crate) fn vref_lst(&mut self) -> Result<Vec<VarRef>, String> {
        let mut v = vec![self.cmpnd()?];
        while *self.peek() == Tok::Char(',') {
            self.bump();
            v.push(self.cmpnd()?);
        }
        Ok(v)
    }

    /// A `varref`, possibly followed by a remote label ref `@label` or a
    /// receive-poll `?[args]` / `??[args]`.
    fn name_or_recv_poll(&mut self) -> Result<Expr, String> {
        // All three forms (varref, `P@label`, poll-recv) are `nn($1, .., $1, ..)` in
        // C — `s` = the head (varref / proc / channel), so the line is the head's, not
        // any index/args parsed by `cmpnd`/`recv_args` below.
        let head_line = self.peek_line();
        let chan = self.cmpnd()?;
        // Remote label reference `PNAME[index]@label` — `spin.y:866-871` allows
        // `@` only after a `PNAME`/`PNAME[expr]`, never a compound `a.b@L`, so
        // reject a `.field` LHS (B10p2). We do NOT also gate on the name being a
        // declared proctype: `parse_ltl` (used for LTL bodies) is context-free and
        // has no symbol table, so `P@label` inside an `ltl {}` must still parse.
        if *self.peek() == Tok::Char('@') && chan.field.is_none() {
            self.bump();
            let label_line = self.peek_line();
            let label = self.name()?;
            // `rem_lab` returns `nn(ZN, EQ, tmp1, tmp3)` (main.c:1431): `s` is null so
            // `nn` arm 2 takes `rl` = the `'q'` node, whose line is the label token's
            // (see the `Expr::RemoteLabel` docs). NOT the head's — an `@`-ref split
            // across lines stamps the enclosing element, and therefore `src_ln0`,
            // `pan.t`'s `tr_2_src` and the pan.m `// STATE` comment, at the LABEL.
            self.nn_line = label_line;
            // `rem_lab`'s EQ node takes its `ln` from the `'q'`/`NAME` pair, both built
            // by an all-null `nn` and so stamped with the lexer's `lineno` at the
            // reduction (main.c:1429-1431). `PNAME '[' expr ']' '@' NAME` is a DEFAULT
            // reduction (no shift follows), so bison pulls no lookahead and that
            // `lineno` is still the label token's own line.
            return Ok(Expr::RemoteLabel {
                proc: chan.name,
                index: chan.index,
                label,
                line: label_line,
            });
        }
        // Remote variable reference `PNAME[index]:var` (spin.y `rem_var`, main.c:1444).
        // Unlike `@`, the `:` is overloaded with the conditional-expr else-branch, so it
        // is consumed as a remote-var ONLY after a bare *proctype* name — never a plain
        // varref (which would be a ternary else) or a `.field` LHS. Inside an `ltl {}`
        // body the parse is seeded with the model's proctype names (`parse_ltl_seeded`,
        // §3.3), so `P:v` is recognized there too; a non-proctype `a:b` stays a ternary.
        if *self.peek() == Tok::Char(':')
            && chan.field.is_none()
            && self.is_kind(&chan.name, crate::NameKind::Proctype)
        {
            self.bump();
            // `remote_var_suffix` publishes `rem_var`'s own `nn` line (main.c:1451-1452);
            // unlike the varref/poll forms it is NOT the head's.
            let idx_line = self.vr_index_nn_line;
            let rv = self.remote_var_suffix(chan.name, chan.index, idx_line)?;
            return Ok(rv);
        }
        let random = match self.peek() {
            Tok::Rcv => false,
            Tok::RRcv => true,
            _ => {
                self.nn_line = head_line;
                return Ok(Expr::Var(chan));
            }
        };
        self.bump(); // ? or ??
        self.expect_char('[')?;
        let args = self.recv_args()?;
        self.expect_char(']')?;
        self.nn_line = head_line; // nn($1, 'R', $1, args) -> s = channel's line
        Ok(Expr::Recv { chan, args, random })
    }

    /// Parse the remote-variable target after a `PNAME[index] ':'` prefix (the `:`
    /// already consumed): `pfld` = `var` with an optional array index (`P[i]:a[j]`,
    /// spin.y:868). Shared by the expression (`name_or_recv_poll`) and statement
    /// (`varref_led_stmt`) parse paths.
    ///
    /// `index_nn_line` is the `nn` line of the PID index the caller already parsed
    /// (`Parser::vr_index_nn_line`), needed for this node's own line — see below.
    pub(crate) fn remote_var_suffix(
        &mut self,
        proc: String,
        index: Option<Box<Expr>>,
        index_nn_line: Option<u32>,
    ) -> Result<Expr, String> {
        let var = self.name()?;
        // `pfld : NAME` (spin.y:868) is a shift/reduce decision — the alternative is
        // `NAME '[' expr ']'` — so bison DOES pull a lookahead to reduce it, and C's
        // `lineno` at `rem_var` is that following token's line. This is the last of
        // `nn`'s four arms for the `'?'` node when there is no pid index.
        let after_var_line = self.peek_line();
        // An array index is a grammar `expr` but is rendered by the *executable*
        // path (putstmnt), not comwork — so a temporal index makes C abort codegen
        // ("bad node type", pangen2.c). Keep it non-LTL-aware so Rust rejects such
        // input at parse rather than accepting what C rejects (same for `cmpnd`).
        let mut var_index_nn_line = None;
        let var_index = if *self.peek() == Tok::Char('[') {
            self.bump();
            let ix = self.expr(0)?;
            var_index_nn_line = Some(self.nn_line);
            self.expect_char(']')?;
            Some(Box::new(ix))
        } else {
            None
        };
        // `rem_var` builds `tmp1 = nn(ZN, '?', b, ZN)` then `nn(ZN, 'p', tmp1, ndx)`
        // (main.c:1451-1452). `nn` prefers `rl` over `ll` (main.c:1347-1352), so the
        // `'p'` node's line is the TARGET ARRAY INDEX's when there is one, else the
        // `'?'` node's — which is the PID expression's when there is one, else the
        // `lineno` at the reduction. Measured against the oracle on `P[0]:v[j]`,
        // `P[i]:v` and `P:v` each split across lines: 3 of 3 took the head's line before
        // this and now take C's.
        self.nn_line = var_index_nn_line
            .or(index_nn_line)
            .unwrap_or(after_var_line);
        Ok(Expr::RemoteVar {
            proc,
            index,
            var,
            var_index,
        })
    }

    /// `args` (951): a possibly-empty comma-separated list of expressions
    /// (terminated by the closing `)`).
    pub(crate) fn arg_list(&mut self) -> Result<Vec<Expr>, String> {
        let mut out = Vec::new();
        if *self.peek() == Tok::Char(')') {
            return Ok(out); // empty
        }
        loop {
            out.push(self.expr(0)?);
            if *self.peek() == Tok::Char(',') {
                self.bump();
            } else {
                break;
            }
        }
        Ok(out)
    }

    /// `rargs` (1002): receive arguments. A comma list, the typed-message form
    /// `tag(field, ...)` (`rarg '(' rargs ')'`), or a parenthesised group
    /// (`'(' rargs ')'`); the parenthesised fields are flattened into the list.
    pub(crate) fn recv_args(&mut self) -> Result<Vec<RecvArg>, String> {
        let mut out = Vec::new();
        // leading `( rargs )` group
        if *self.peek() == Tok::Char('(') {
            self.bump();
            out.extend(self.recv_args()?);
            self.expect_char(')')?;
            return Ok(out);
        }
        out.push(self.recv_arg()?);
        loop {
            match self.peek() {
                // typed message: tag(f1, f2, ...). `rarg '(' rargs ')'` is a
                // COMPLETE rargs (spin.y:998) — it cannot be followed by `, more`,
                // so `ch?tag(x),y` is a syntax error. Return rather than loop.
                Tok::Char('(') => {
                    self.bump();
                    out.extend(self.recv_args()?);
                    self.expect_char(')')?;
                    return Ok(out);
                }
                Tok::Char(',') => {
                    self.bump();
                    out.push(self.recv_arg()?);
                }
                _ => break,
            }
        }
        Ok(out)
    }

    /// `rarg` (982): a variable to bind, `eval(expr)`, a constant, or `-CONST`.
    fn recv_arg(&mut self) -> Result<RecvArg, String> {
        match self.peek().clone() {
            Tok::Eval => {
                self.bump();
                self.expect_char('(')?;
                // `eval(...)` is a grammar `expr` slot rendered by comwork
                // (pangen3.c:415), so it is LTL-aware: `q??[eval(P & X Q)]` echoes
                // `q??[eval((P&337))]`, matching C.
                let e = self.sub_expr()?;
                self.expect_char(')')?;
                Ok(RecvArg::Eval(Box::new(e)))
            }
            Tok::Const(v) => {
                self.bump();
                Ok(RecvArg::Const(Box::new(Expr::Const(v))))
            }
            Tok::Char('-') => {
                self.bump();
                match self.bump() {
                    Tok::Const(v) => Ok(RecvArg::Const(Box::new(Expr::Const(-v)))),
                    other => Err(format!("expected a constant after '-', found {other:?}")),
                }
            }
            // An mtype name used as a receive argument is a CONST *match*, not a
            // variable to bind: the lexer classifies it as `CONST` with `ismtyp` set
            // (spinlex.c:1837), so it is a `Const(Mtype)` — the human-readable comment
            // renders it as the bare mtype name (`symbolic`, pangen3.c:381), NOT
            // `eval(...)`.
            Tok::Name(name) if self.is_kind(&name, crate::NameKind::Mtype) => {
                self.bump();
                Ok(RecvArg::Const(Box::new(Expr::Mtype(name))))
            }
            Tok::Name(_) => Ok(RecvArg::Var(self.cmpnd()?)),
            other => Err(format!("expected a receive argument, found {other:?}")),
        }
    }

    fn prefix(&mut self, op: UnOp) -> Result<Expr, String> {
        self.bump();
        let operand = self.expr(UNARY_BP)?;
        Ok(Expr::Un(op, Box::new(operand)))
    }

    /// `cmpnd : pfld sfld` — a name, an optional `[index]`, and an optional
    /// `.field` subreference. The BASE name is resolved against the open block-scope
    /// frames (`resolve_scoped`, sym.c:84) so a reference to a nested-block variable
    /// picks up its mangled name; `.field` names are struct members, never scope-mangled.
    pub(crate) fn cmpnd(&mut self) -> Result<VarRef, String> {
        let mut vr = self.cmpnd_raw()?;
        vr.name = self.resolve_scoped(&vr.name);
        Ok(vr)
    }

    /// The raw varref parse without block-scope resolution — used for the `.field`
    /// recursion (a field name is a struct member, not a scoped variable).
    fn cmpnd_raw(&mut self) -> Result<VarRef, String> {
        let name = match self.bump() {
            Tok::Name(s) => s,
            other => return Err(format!("expected a name, found {other:?}")),
        };
        self.vr_index_nn_line = None;
        let index = if *self.peek() == Tok::Char('[') {
            self.bump();
            let idx = self.expr(0)?;
            // The index expression's own `nn` line, for `rem_var`'s `'?'` node.
            let idx_line = self.nn_line;
            self.expect_char(']')?;
            self.vr_index_nn_line = Some(idx_line);
            Some(Box::new(idx))
        } else {
            None
        };
        let field = if *self.peek() == Tok::Char('.') {
            self.bump();
            Some(Box::new(self.cmpnd_raw()?))
        } else {
            None
        };
        Ok(VarRef { name, index, field })
    }
}

/// Binding power of the LTL prefix operators (`! ~ - [] <> X`), all `%prec NEG`
/// (`spin.y:892-894`, tightest). Set above every infix binding power in
/// [`ltl_infix`] so a prefix operator binds only its immediate operand.
const PREFIX_BP: u8 = 26;

/// An LTL-body infix operator: either a temporal/logical operator (an
/// `Ltl::Un`/`Ltl::Bin`, rendered by C's `recursive`) or a ProMeLa-expression
/// operator (an `Ltl::Leaf`, rendered by `comwork`).
enum LtlInfix {
    Logical(LtlBin),
    Promela(BinOp),
}

/// Map a token to its LTL-body infix operator and (left, right) binding powers,
/// reproducing `spin.y`'s unified precedence ladder (79-97). All are
/// left-associative (`rbp = lbp + 1`). `None` if the token is not an infix
/// operator. Ordering (loose → tight): `-> <->` < `||` < `&&` < `U W V` <
/// `|` < `^` < `&` < `== !=` < `> < >= <=` < `<< >>` < `+ -` < `* / %`.
fn ltl_infix(t: &Tok) -> Option<(LtlInfix, u8, u8)> {
    use LtlInfix::{Logical, Promela};
    let r = match t {
        Tok::Implies | Tok::Arrow => (Logical(LtlBin::Implies), 2, 3),
        Tok::Equiv => (Logical(LtlBin::Equiv), 2, 3),
        Tok::Or => (Logical(LtlBin::Or), 4, 5),
        Tok::And => (Logical(LtlBin::And), 6, 7),
        Tok::Until => (Logical(LtlBin::Until), 8, 9),
        Tok::WeakUntil => (Logical(LtlBin::WeakUntil), 8, 9),
        Tok::Release => (Logical(LtlBin::Release), 8, 9),
        Tok::Char('|') => (Promela(BinOp::BitOr), 10, 11),
        Tok::Char('^') => (Promela(BinOp::BitXor), 12, 13),
        Tok::Char('&') => (Promela(BinOp::BitAnd), 14, 15),
        Tok::Eq => (Promela(BinOp::Eq), 16, 17),
        Tok::Ne => (Promela(BinOp::Ne), 16, 17),
        Tok::Gt => (Promela(BinOp::Gt), 18, 19),
        Tok::Lt => (Promela(BinOp::Lt), 18, 19),
        Tok::Ge => (Promela(BinOp::Ge), 18, 19),
        Tok::Le => (Promela(BinOp::Le), 18, 19),
        Tok::Lshift => (Promela(BinOp::Shl), 20, 21),
        Tok::Rshift => (Promela(BinOp::Shr), 20, 21),
        Tok::Char('+') => (Promela(BinOp::Add), 22, 23),
        Tok::Char('-') => (Promela(BinOp::Sub), 22, 23),
        Tok::Char('*') => (Promela(BinOp::Mul), 24, 25),
        Tok::Char('/') => (Promela(BinOp::Div), 24, 25),
        Tok::Char('%') => (Promela(BinOp::Mod), 24, 25),
        _ => return None,
    };
    Some(r)
}

/// Combine two operands under an LTL-body infix operator. A logical/temporal
/// operator builds an `Ltl::Un`/`Ltl::Bin` (with `->`/`W` expanded at parse time
/// exactly as `spin.y:885-890` does). A ProMeLa-expression operator lowers both
/// operands through [`ltl_to_expr`] and builds an `Ltl::Leaf` — the recursive→
/// comwork boundary.
fn combine(op: LtlInfix, lhs: Ltl, rhs: Ltl) -> Ltl {
    match op {
        // `a -> b`  ==>  `!a || b`   (spin.y:888)
        LtlInfix::Logical(LtlBin::Implies) => Ltl::Bin(
            LtlBin::Or,
            Box::new(Ltl::Un(LtlUn::Not, Box::new(lhs))),
            Box::new(rhs),
        ),
        // `a W b`  ==>  `([]a) || (a U b)`   (spin.y:885-886). The `clone` is C's
        // ALIAS of `$1`, not a second source occurrence — `Parser::ltl_bp` records it
        // in `weak_aliases` so feature counting can discount it.
        LtlInfix::Logical(LtlBin::WeakUntil) => Ltl::Bin(
            LtlBin::Or,
            Box::new(Ltl::Un(LtlUn::Always, Box::new(lhs.clone()))),
            Box::new(Ltl::Bin(LtlBin::Until, Box::new(lhs), Box::new(rhs))),
        ),
        LtlInfix::Logical(b) => Ltl::Bin(b, Box::new(lhs), Box::new(rhs)),
        LtlInfix::Promela(bop) => Ltl::Leaf(Box::new(Expr::Bin(
            bop,
            Box::new(ltl_to_expr(lhs)),
            Box::new(ltl_to_expr(rhs)),
        ))),
    }
}

/// Lower an [`Ltl`] node into the [`Expr`] world when it becomes an operand of a
/// ProMeLa-expression operator — C's implicit `ltl_expr → expr` (`spin.y:872`)
/// followed by `comwork`'s node dispatch (`pangen3.c`). Operators `comwork` knows
/// (`!`, `||`, `&&`) become real [`Expr`] nodes and keep recursing; every other
/// (temporal) operator has no `comwork` case, so it is wrapped [`Expr::Ltl`] — the
/// token-number leak — with its whole subtree preserved for faithful ref-counting.
fn ltl_to_expr(l: Ltl) -> Expr {
    match l {
        Ltl::Leaf(e) => *e,
        Ltl::Un(LtlUn::Not, x) => Expr::Un(UnOp::Not, Box::new(ltl_to_expr(*x))),
        Ltl::Bin(LtlBin::Or, a, b) => Expr::Bin(
            BinOp::Or,
            Box::new(ltl_to_expr(*a)),
            Box::new(ltl_to_expr(*b)),
        ),
        Ltl::Bin(LtlBin::And, a, b) => Expr::Bin(
            BinOp::And,
            Box::new(ltl_to_expr(*a)),
            Box::new(ltl_to_expr(*b)),
        ),
        other => Expr::Ltl(Box::new(other)),
    }
}

/// Map the current token to its binary operator and left binding power, or `None`
/// if it does not start an infix operator.
fn bin_op(t: &Tok) -> Option<(BinOp, u8)> {
    let r = match t {
        Tok::Or => (BinOp::Or, 10),
        Tok::And => (BinOp::And, 20),
        Tok::Char('|') => (BinOp::BitOr, 30),
        Tok::Char('^') => (BinOp::BitXor, 40),
        Tok::Char('&') => (BinOp::BitAnd, 50),
        Tok::Eq => (BinOp::Eq, 60),
        Tok::Ne => (BinOp::Ne, 60),
        Tok::Gt => (BinOp::Gt, 70),
        Tok::Lt => (BinOp::Lt, 70),
        Tok::Ge => (BinOp::Ge, 70),
        Tok::Le => (BinOp::Le, 70),
        Tok::Lshift => (BinOp::Shl, 80),
        Tok::Rshift => (BinOp::Shr, 80),
        Tok::Char('+') => (BinOp::Add, 90),
        Tok::Char('-') => (BinOp::Sub, 90),
        Tok::Char('*') => (BinOp::Mul, 100),
        Tok::Char('/') => (BinOp::Div, 100),
        Tok::Char('%') => (BinOp::Mod, 100),
        _ => return None,
    };
    Some(r)
}
