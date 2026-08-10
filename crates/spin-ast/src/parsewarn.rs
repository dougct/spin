//! Parse-time diagnostics C prints as it builds the AST (`nn`, main.c:1409;
//! `vardcl ASGN ch_init`, spin.y:490) — shared by BOTH `spin -a` (into gen.txt) and
//! `spin -n` (to stdout), since C emits them in the common parse path. Two warnings,
//! interleaved in source order:
//!
//!  1. **`enabled()`/`pc_value()` outside a never claim** — C's `nn()` (main.c:1409)
//!     warns once, guarded by `warn_nn |= t`. The token constants (Src/y.tab.h:
//!     `ENABLED = 268`, `PC_VAL = 272`) share bit `0x100`, so once either fires the
//!     other's `warn_nn & t` test is already set: at most ONE such warning ever
//!     prints, naming whichever feature the parser *reduces* first outside a claim.
//!     The expression scan is post-order (operands before operator, C's bottom-up
//!     reduction), so `enabled(pc_value(p))` reports `pc_value()`.
//!  2. **initialized `chan` decl not at proctype start** — C's `vardcl ASGN ch_init`
//!     rule (spin.y:490) calls `non_fatal(...)` per offending decl when
//!     `initialization_ok` is false. `initialization_ok` (flow.c) is true only for a
//!     declaration at the very start of a proctype body — it is cleared by the first
//!     statement in the body (spin.y:572) and is false throughout any nested
//!     sequence (an `atomic`/`d_step`/block/option/`for`/`unless`/label body).
//!
//! An `enabled()`/`pc_value()` passed as an inline ACTUAL is a parse-time occurrence
//! in C too (the actual is parsed at the call site), even when the inline body ignores
//! the parameter — so the referenced actuals in `Program.3` are scanned as well (W20).

use crate::{Decl, Expr, Init, Program, RecvArg, Sequence, Step, StepKind, Stmt, Unit, VarRef};

/// Render the two parse-time diagnostics in source order. `fname` is the model path
/// (for the chan-decl warning's `file:line`). Empty on every corpus/valid model.
pub fn parse_time_warnings(prog: &Program, fname: &str) -> String {
    parse_time_warnings_counted(prog, fname).0
}

/// [`parse_time_warnings`] plus how many of them C raises through `non_fatal`, i.e. how
/// much they add to `nr_errs` (main.c:1256) and therefore to the simulation's exit status.
/// Only the initialized-chan-placement error qualifies (`non_fatal`, spin.y:487); the
/// `enabled()`/`pc_value()`-outside-a-claim notices are plain `printf`s (main.c:1409-1411)
/// and the `np_` one is a `fatal`, so neither contributes here.
pub fn parse_time_warnings_counted(prog: &Program, fname: &str) -> (String, u32) {
    let mut scan = ParseWarnScan {
        warn_nn: 0,
        out: String::new(),
        fname,
        claim: false,
        nr_errs: 0,
    };
    for unit in &prog.0 {
        let (body, claim, ctx): (&Sequence, bool, &str) = match unit {
            Unit::Proc(p) => (&p.body, false, &p.name),
            Unit::Init(i) => (&i.body, false, ":init:"),
            Unit::Trace(t) => (
                &t.body,
                false,
                if t.notrace { ":notrace:" } else { ":trace:" },
            ),
            // A never claim is the intended context for `enabled()`/`pc_value()`
            // (no warning there), but an initialized chan decl still warns.
            Unit::Never(n) => (&n.body, true, &n.name),
            _ => continue,
        };
        scan.claim = claim;
        scan.body(body);
        // W20: `enabled()`/`pc_value()` in an inline actual passed from this context is a
        // parse-time occurrence even when the body ignores the parameter (`Program.3`,
        // un-decomposed). A USED actual is already in the (expanded) body above; the
        // one-shot `warn_nn` dedups the two. Scanned per-unit so the claim context (no
        // warning) applies. Chan-decl warnings do not arise from an actual.
        if !claim {
            for (c, actuals) in &prog.3 {
                if c == ctx {
                    for a in actuals {
                        scan.expr(a);
                    }
                }
            }
        }
    }
    (scan.out, scan.nr_errs)
}

/// The `-m` message-loss `xs` incompatibility warning (`setaccess`, sym.c:354): an `xs`
/// (exclusive-send) tag under `-m` prints
/// `spin: <file>:<line>, warning, xs tag not compatible with -m (message loss)`. C emits
/// it during parsing, so it precedes the `ltl` echoes / gensrc output; the caller
/// prepends this to gen.txt / sim stdout ONLY when `m_loss` is set (the flag is unknown
/// at parse time in the port). An `xr` (exclusive-receive) tag does NOT warn. Empty
/// unless the model has an `xs` tag. Steps are visited in source order, recursing into
/// nested compound statements (an `xs` can sit inside an atomic/if/…). Placement relative
/// to the [`parse_time_warnings`] group is a documented residual (no gate combines them).
pub fn xs_tag_m_loss_warnings(prog: &Program, fname: &str) -> String {
    let mut out = String::new();
    for u in &prog.0 {
        let body = match u {
            Unit::Proc(p) => Some(&p.body),
            Unit::Init(i) => Some(&i.body),
            Unit::Never(n) => Some(&n.body),
            Unit::Trace(t) => Some(&t.body),
            _ => None,
        };
        if let Some(b) = body {
            xs_scan_seq(b, fname, &mut out);
        }
    }
    out
}

/// Visit a sequence's steps for `xs` tags, recursing into nested compound statements.
fn xs_scan_seq(seq: &Sequence, fname: &str, out: &mut String) {
    for step in &seq.0 {
        match &step.kind {
            StepKind::Xu { is_send: true, .. } => {
                let file = step.file.as_deref().unwrap_or(fname);
                out.push_str(&format!(
                    "spin: {}:{}, warning, xs tag not compatible with -m (message loss)\n",
                    file, step.line
                ));
            }
            StepKind::Stmt(s) => xs_scan_stmt(s, fname, out),
            StepKind::Xu { .. } | StepKind::Decl(_) => {}
        }
    }
}

/// A single statement that may nest sequences carrying an `xs` tag.
fn xs_scan_stmt(s: &Stmt, fname: &str, out: &mut String) {
    match s {
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
            opts.iter().for_each(|o| xs_scan_seq(o, fname, out))
        }
        Stmt::Atomic(b, ..) | Stmt::DStep(b, ..) | Stmt::Block(b, ..) => xs_scan_seq(b, fname, out),
        Stmt::Unless { body, escape } => {
            xs_scan_stmt(body, fname, out);
            xs_scan_stmt(escape, fname, out);
        }
        Stmt::For { body, .. } => xs_scan_seq(body, fname, out),
        Stmt::Label { body: Some(b), .. } => xs_scan_stmt(b, fname, out),
        _ => {}
    }
}

/// Recover a block-local variable's source name from the port's parse-time-mangled
/// form. The parser prepends the scope prefix `_<seq>_<seq>_..._` to a name declared
/// in a nested block (`declare_scoped`, mirroring C's `disambiguate`); C only does
/// so *after* the chan-decl warning is emitted, so it prints the un-prefixed name.
/// Identifiers never start with a digit, so a leading run of `_<digits>_` groups is
/// unambiguously the scope prefix; a name with no such prefix is returned unchanged.
fn strip_scope_prefix(name: &str) -> &str {
    let Some(mut rest) = name.strip_prefix('_') else {
        return name;
    };
    let mut stripped_any = false;
    while let Some(i) = rest.find('_') {
        if i > 0 && rest[..i].bytes().all(|b| b.is_ascii_digit()) {
            rest = &rest[i + 1..];
            stripped_any = true;
        } else {
            break;
        }
    }
    if stripped_any {
        rest
    } else {
        name
    }
}

/// Source-order scanner for the two parse-time diagnostics — see
/// [`parse_time_warnings`]. The expression scan is deliberately post-order (C's
/// bottom-up reduction) so the single enabled/pc_value warning names the feature C
/// reduces first.
struct ParseWarnScan<'a> {
    warn_nn: i32,
    out: String,
    fname: &'a str,
    /// Scanning a never-claim body: `enabled()`/`pc_value()` are the intended use
    /// there and draw no warning (chan-decl warnings still fire).
    claim: bool,
    /// How many of the emitted lines are C `non_fatal`s (and so bump `nr_errs`).
    nr_errs: u32,
}

impl ParseWarnScan<'_> {
    fn note_enpc(&mut self, e: &Expr) {
        if self.claim {
            return;
        }
        // Src/y.tab.h token constants (see doc above for the shared-bit quirk).
        const ENABLED: i32 = 268;
        const PC_VAL: i32 = 272;
        let (t, name) = match e {
            Expr::Enabled(_) => (ENABLED, "enabled()"),
            Expr::PcValue(_) => (PC_VAL, "pc_value()"),
            _ => return,
        };
        if self.warn_nn & t == 0 {
            self.out.push_str(&format!(
                "spin: Warning, using {name} outside never claim\n"
            ));
            self.warn_nn |= t;
        }
    }

    /// A declaration step, in reduction order over its vars (`ivar : vardcl ASGN
    /// {expr|ch_init}`, spin.y:460/487).
    fn scan_decl(&mut self, d: &Decl, step: &Step, init_ok: bool) {
        let file = step.file.as_deref().unwrap_or(self.fname);
        for v in &d.vars {
            match &v.init {
                Some(Init::Chan(_)) if !init_ok => {
                    // spin.y:487 `non_fatal(PART1 "'%s'" PART2, …)` -> `nr_errs++`.
                    self.nr_errs += 1;
                    let name = strip_scope_prefix(&v.name);
                    self.out.push_str(&format!(
                        "spin: {}:{}, Error: place initialized chan decl of '{name}' at start of proctype \n",
                        file, step.line
                    ));
                }
                Some(Init::Scalar(e)) => self.expr(e),
                _ => {}
            }
        }
    }

    /// A proctype/init/never/trace top-level body: `initialization_ok` starts true
    /// and is cleared by the first statement (spin.y:572).
    fn body(&mut self, seq: &Sequence) {
        let mut init_ok = true;
        for step in &seq.0 {
            match &step.kind {
                StepKind::Decl(d) => self.scan_decl(d, step, init_ok),
                StepKind::Stmt(s) => {
                    self.stmt(s);
                    init_ok = false;
                }
                StepKind::Xu { .. } => {}
            }
        }
    }

    /// A nested sequence (block/atomic/d_step/option/for/unless/label body):
    /// `initialization_ok` is false throughout (`open_seq(top=0)`, flow.c:48).
    fn nested(&mut self, seq: &Sequence) {
        for step in &seq.0 {
            match &step.kind {
                StepKind::Decl(d) => self.scan_decl(d, step, false),
                StepKind::Stmt(s) => self.stmt(s),
                StepKind::Xu { .. } => {}
            }
        }
    }

    fn stmt(&mut self, s: &Stmt) {
        use crate::ForRange;
        match s {
            Stmt::Assign(v, e) => {
                self.vref(v);
                self.expr(e);
            }
            Stmt::Incr(v) | Stmt::Decr(v) => self.vref(v),
            Stmt::Send { chan, args, .. } => {
                self.vref(chan);
                args.iter().for_each(|a| self.expr(a));
            }
            Stmt::Recv { chan, args, .. } => {
                self.vref(chan);
                args.iter().for_each(|a| self.rarg(a));
            }
            Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) => self.expr(e),
            Stmt::Print { args, .. } => args.iter().for_each(|a| self.expr(a)),
            Stmt::SetPriority(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Stmt::Label { body, .. } => {
                if let Some(b) = body {
                    self.stmt(b);
                }
            }
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts.iter().for_each(|o| self.nested(o)),
            Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => self.nested(seq),
            Stmt::Unless { body, escape } => {
                self.stmt(body);
                self.stmt(escape);
            }
            Stmt::For {
                var, range, body, ..
            } => {
                self.vref(var);
                match range {
                    ForRange::Range(a, b) => {
                        self.expr(a);
                        self.expr(b);
                    }
                    ForRange::In(v, _) => self.vref(v),
                }
                self.nested(body);
            }
            Stmt::Select { var, from, to } => {
                self.vref(var);
                self.expr(from);
                self.expr(to);
            }
            Stmt::Else | Stmt::Break | Stmt::Goto(_) | Stmt::CCode { .. } => {}
        }
    }

    /// Post-order: operands before the operator (C's bottom-up reduction).
    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Bin(_, l, r) => {
                self.expr(l);
                self.expr(r);
            }
            Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
                self.expr(x)
            }
            Expr::Cond(a, b, c) => {
                self.expr(a);
                self.expr(b);
                self.expr(c);
            }
            Expr::Len(v) | Expr::Probe(_, v) => self.vref(v),
            Expr::Run { args, .. } => args.iter().for_each(|a| self.expr(a)),
            Expr::Recv { chan, args, .. } => {
                self.vref(chan);
                args.iter().for_each(|a| self.rarg(a));
            }
            Expr::RemoteLabel { index, .. } | Expr::RemotePc { index, .. } => {
                if let Some(i) = index {
                    self.expr(i);
                }
            }
            Expr::RemoteVar {
                index, var_index, ..
            } => {
                if let Some(i) = index {
                    self.expr(i);
                }
                if let Some(vi) = var_index {
                    self.expr(vi);
                }
            }
            Expr::Var(v) => self.vref(v),
            _ => {}
        }
        // The operator node itself, visited after its operands.
        self.note_enpc(e);
    }

    fn vref(&mut self, v: &VarRef) {
        if let Some(i) = &v.index {
            self.expr(i);
        }
        if let Some(f) = &v.field {
            self.vref(f);
        }
    }

    fn rarg(&mut self, a: &RecvArg) {
        match a {
            RecvArg::Eval(e) => self.expr(e),
            RecvArg::EvalList(es) => es.iter().for_each(|e| self.expr(e)),
            RecvArg::Var(v) => self.vref(v),
            RecvArg::Const(_) => {}
        }
    }
}
