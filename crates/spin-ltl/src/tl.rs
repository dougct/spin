//! Faithful, line-by-line port of Spin's LTL→never-claim translator using an
//! index arena so nodes are *shared* exactly like C pointers (the behavior of
//! `tl_cache.c`'s memoization and `tl_rewrt.c`'s `Canonical` depends on that
//! sharing, which a clone-based AST cannot reproduce).
//!
//! Mirrors `Src/tl_cache.c`, `tl_rewrt.c`, `tl_trans.c`, `tl_buchi.c`,
//! `tl_main.c`. State that is global in C lives in the [`Tl`] struct; raw `Node*`
//! become `NodeId` indices into `Tl::nodes`; `Symbol*` become interned `SymId`s
//! so pointer-equality comparisons (`oldstring`, `nxtstring`) port directly.
//!
//! Correctness is judged ONLY by byte-identical output vs `tools/oracle/spin-oracle`.

#![allow(clippy::too_many_arguments)]

use std::collections::HashMap;

use crate::lexer::{Lexer, Tok};

/// C `ntyp` values (`tl.h` enum). Kept as raw `i16` so the in-place `-1` mark
/// used by `Canonical`/`marknode` ports verbatim.
pub const ALWAYS: i16 = 257;
pub const AND: i16 = 258;
pub const EQUIV: i16 = 259;
pub const EVENTUALLY: i16 = 260;
pub const FALSE: i16 = 261;
pub const IMPLIES: i16 = 262;
pub const NOT: i16 = 263;
pub const OR: i16 = 264;
pub const PREDICATE: i16 = 265;
pub const TRUE: i16 = 266;
pub const U_OPER: i16 = 267;
pub const V_OPER: i16 = 268;
pub const NEXT: i16 = 269;
pub const CEXPR: i16 = 270;
pub const MARKED: i16 = -1; // Canonical's transient "redundant" tag

/// `Node*` → index into [`Tl::nodes`]. `ZN` (0) is the null sentinel.
pub type NodeId = u32;
/// `Symbol*` → index into [`Tl::syms`]. `ZS` (0) is the null sentinel.
pub type SymId = u32;
/// A tableau node's obligation list (`New`/`Old`/`Other`/`Next` in `tl_trans.c`).
pub type Obligations = Vec<NodeId>;
pub const ZN: NodeId = 0;
pub const ZS: SymId = 0;

/// One arena node. C's `Node` also has a `->nxt` field that threads the
/// New/Old/Next obligation *chains*; here those chains are `Vec<NodeId>` on
/// [`Graph`] instead, so no per-node `nxt` is needed.
#[derive(Clone, Copy)]
struct NodeData {
    ntyp: i16,
    sym: SymId,
    lft: NodeId,
    rgt: NodeId,
}

const NIL: NodeData = NodeData {
    ntyp: 0,
    sym: ZS,
    lft: ZN,
    rgt: ZN,
};

struct Cache {
    before: NodeId,
    after: NodeId,
    same: bool,
}

/// The translator: owns the node arena, the symbol interner, and the
/// canonicalization cache. Tableau/Büchi state is added in later impl blocks.
pub struct Tl {
    nodes: Vec<NodeData>,
    syms: Vec<String>,
    sym_map: HashMap<String, SymId>,
    stored: Vec<Cache>, // tl_cache.c `stored`, newest first (we push_front via insert(0))
    dumpbuf: String,
    can: NodeId, // tl_rewrt.c static `can`: addcan/Canonical accumulator
    // parser/lexer state (tl_parse.c / tl_lex.c globals). The scanner is driven
    // ON DEMAND (not pre-tokenized) so lexer and parser errors surface in the
    // same char-stream order as C's interleaved `tl_yylex`/`tl_parse`, giving the
    // exact `cnt`/`tl_yychar` the error banner needs.
    lex: Lexer,
    /// The most recent token — parsing dispatch reads this (C's local `tl_yychar`
    /// value seen by `tl_factor`/`tl_level`).
    cur: Tok,
    /// C's global `tl_yychar` as an integer token code: `cur`'s code after a
    /// successful `yylex`, but *retained* across a failed one (so `unexpected '}'`
    /// reports the previous token), or overridden by `tl_follow`.
    yychar: i32,
    /// C's `cnt` (`tl_main.c:27`) at the moment `cur` was lexed — the caret column.
    cnt: usize,
    /// `hasuform` (`tl_main.c:27`): `uform.chars().count()`.
    hasuform: usize,
    /// A pending lexer error `(msg, cnt, yychar)` from a failed `yylex`; it took
    /// precedence over any later parser error (it occurred first in the stream).
    lex_error: Option<(String, usize, i32)>,
    // tableau state (tl_trans.c)
    nodes_set: Vec<Graph>,
    nodes_stack: Vec<Graph>,
    mapped: Vec<(String, String)>, // from-name -> to graph name
    state_cnt: usize,
    max_red: i32,
    lab_cnt: i32,
    red_cnt: i32,
    /// Sticky flag for C's `Fatal("too many Untils")` (`tl_trans.c:197`): set when
    /// a single tableau state accumulates 63 red (Until-acceptance) labels.
    too_many_untils: bool,
    // Büchi state (tl_buchi.c)
    never: Vec<State>,
    hitsall: bool,
    tcnt: i32,
    // driver (tl_main.c)
    uform: String,
    out: String,
    /// `claim_name` (tl_main.c:24/653): the `-c <name>` claim name. Empty in the
    /// default `spin -f` mode (`never  {`); set in claim mode so the output is
    /// `never <name> {` — what `spin -a`'s inline `ltl name {…}` emits (main.c:1217).
    claim_name: String,
}

/// Tableau node (tl_trans.c `Graph`). Obligation lists use `Vec<NodeId>` (the
/// arena nodes are shared, so the cache/Canonical sharing is preserved).
/// `oldstring`/`nxtstring` are [`Self::do_dump`] results (interned [`SymId`]),
/// compared by id — equivalent to C's `strcmp` on the dump strings.
#[derive(Default, Clone)]
struct Graph {
    name: String,
    incoming: Vec<String>,
    outgoing: Vec<String>,
    oldstring: SymId,
    nxtstring: SymId,
    new: Obligations,
    old: Obligations,
    /// The non-normalized copy of `old`, snapshotted before `old` is folded by
    /// `flatten`; read by acceptance labeling (`has_clause`/`mk_red`/`mk_grn`).
    /// Mirrors C `g->Other = g->Old` before `g->Old = flatten(...)` (`tl_trans.c:627`).
    other: Obligations,
    next: Obligations,
    isred: Vec<u8>,
    isgrn: Vec<u8>,
}

#[derive(Clone)]
struct Transition {
    name: String,
    cond: NodeId, // ZN means "true" (no constraint)
    redundant: bool,
}

#[derive(Clone)]
struct State {
    name: String,
    trans: Vec<Transition>,
    accepting: bool,
    redundant: bool,
    reachable: bool,
}

impl Default for Tl {
    fn default() -> Self {
        Self::new()
    }
}

impl Tl {
    pub fn new() -> Self {
        Tl {
            nodes: vec![NIL],          // index 0 = ZN
            syms: vec![String::new()], // index 0 = ZS
            sym_map: HashMap::new(),
            stored: Vec::new(),
            dumpbuf: String::new(),
            can: ZN,
            lex: Lexer::new(""),
            cur: Tok::Eof,
            yychar: 0,
            cnt: 0,
            hasuform: 0,
            lex_error: None,
            nodes_set: Vec::new(),
            nodes_stack: Vec::new(),
            mapped: Vec::new(),
            state_cnt: 0,
            max_red: 0,
            lab_cnt: 0,
            red_cnt: 0,
            too_many_untils: false,
            never: Vec::new(),
            hitsall: false,
            tcnt: 0,
            uform: String::new(),
            out: String::new(),
            claim_name: String::new(),
        }
    }

    // ---- arena accessors ----
    fn ntyp(&self, n: NodeId) -> i16 {
        self.nodes[n as usize].ntyp
    }
    fn set_ntyp(&mut self, n: NodeId, t: i16) {
        self.nodes[n as usize].ntyp = t;
    }
    fn sym(&self, n: NodeId) -> SymId {
        self.nodes[n as usize].sym
    }
    fn lft(&self, n: NodeId) -> NodeId {
        self.nodes[n as usize].lft
    }
    fn rgt(&self, n: NodeId) -> NodeId {
        self.nodes[n as usize].rgt
    }
    fn set_lft(&mut self, n: NodeId, v: NodeId) {
        self.nodes[n as usize].lft = v;
    }
    fn set_rgt(&mut self, n: NodeId, v: NodeId) {
        self.nodes[n as usize].rgt = v;
    }

    fn alloc(&mut self, d: NodeData) -> NodeId {
        let id = self.nodes.len() as NodeId;
        self.nodes.push(d);
        id
    }

    // ---- symbol interner (tl_lookup) ----
    /// `tl_lookup`: intern a string, returning a stable [`SymId`] (so equal
    /// strings share an id — the pointer-equality the C relies on).
    pub fn lookup(&mut self, s: &str) -> SymId {
        if let Some(&id) = self.sym_map.get(s) {
            return id;
        }
        let id = self.syms.len() as SymId;
        let owned = s.to_string();
        self.syms.push(owned.clone());
        self.sym_map.insert(owned, id);
        id
    }
    fn sym_name(&self, s: SymId) -> &str {
        &self.syms[s as usize]
    }

    // ---- node constructors (tl_cache.c) ----
    /// `tl_nn(t, ll, rl)`: new node with type `t` and children `ll`/`rl`.
    fn nn(&mut self, t: i16, ll: NodeId, rl: NodeId) -> NodeId {
        self.alloc(NodeData {
            ntyp: t,
            sym: ZS,
            lft: ll,
            rgt: rl,
        })
    }
    /// `getnode(p)`: shallow copy SHARING children (same ids), like C.
    fn getnode(&mut self, p: NodeId) -> NodeId {
        if p == ZN {
            return ZN;
        }
        let d = self.nodes[p as usize];
        self.alloc(d)
    }
    /// `dupnode(n)`: deep copy (fresh ids for the whole subtree).
    fn dupnode(&mut self, n: NodeId) -> NodeId {
        if n == ZN {
            return ZN;
        }
        let d = self.nodes[n as usize];
        let lft = self.dupnode(d.lft);
        let rgt = self.dupnode(d.rgt);
        self.alloc(NodeData {
            ntyp: d.ntyp,
            sym: d.sym,
            lft,
            rgt,
        })
    }

    fn nn_sym(&mut self, t: i16, sym: SymId) -> NodeId {
        self.alloc(NodeData {
            ntyp: t,
            sym,
            lft: ZN,
            rgt: ZN,
        })
    }
    fn truth(&mut self) -> NodeId {
        self.nn(TRUE, ZN, ZN)
    }
    fn falsehood(&mut self) -> NodeId {
        self.nn(FALSE, ZN, ZN)
    }

    // ---- equality (tl_cache.c) ----

    /// `isequal`: structural equality where a missing node behaves like `true`,
    /// and AND/OR compare order-independently via [`Self::sameform`].
    fn isequal(&self, a: NodeId, b: NodeId) -> bool {
        if a == ZN && b == ZN {
            return true;
        }
        if a == ZN {
            return self.ntyp(b) == TRUE;
        }
        if b == ZN {
            return self.ntyp(a) == TRUE;
        }
        if self.ntyp(a) != self.ntyp(b) {
            return false;
        }
        if self.sym(a) != ZS && self.sym(b) != ZS && self.sym(a) != self.sym(b) {
            return false;
        }
        if self.isequal(self.lft(a), self.lft(b)) && self.isequal(self.rgt(a), self.rgt(b)) {
            return true;
        }
        self.sameform(a, b)
    }

    /// `sameform`: stronger equality; AND/OR compared as sets via `sametrees`.
    fn sameform(&self, a: NodeId, b: NodeId) -> bool {
        if a == ZN && b == ZN {
            return true;
        }
        if a == ZN || b == ZN {
            return false;
        }
        if self.ntyp(a) != self.ntyp(b) {
            return false;
        }
        if self.sym(a) != ZS && self.sym(b) != ZS && self.sym(a) != self.sym(b) {
            return false;
        }
        match self.ntyp(a) {
            TRUE | FALSE => true,
            PREDICATE => self.sym(a) == self.sym(b),
            NOT | NEXT | CEXPR => self.sameform(self.lft(a), self.lft(b)),
            U_OPER | V_OPER => {
                self.sameform(self.lft(a), self.lft(b)) && self.sameform(self.rgt(a), self.rgt(b))
            }
            AND | OR => self.sametrees(self.ntyp(a), a, b),
            _ => false,
        }
    }

    fn sametrees(&self, ntyp: i16, a: NodeId, b: NodeId) -> bool {
        self.all_lfts(ntyp, a, b) && self.all_lfts(ntyp, b, a)
    }
    fn all_lfts(&self, ntyp: i16, from: NodeId, in_: NodeId) -> bool {
        if from == ZN {
            return true;
        }
        if self.ntyp(from) != ntyp {
            return self.one_lft(ntyp, from, in_);
        }
        if !self.one_lft(ntyp, self.lft(from), in_) {
            return false;
        }
        self.all_lfts(ntyp, self.rgt(from), in_)
    }
    fn one_lft(&self, ntyp: i16, x: NodeId, in_: NodeId) -> bool {
        if x == ZN {
            return true;
        }
        if in_ == ZN {
            return false;
        }
        if self.sameform(x, in_) {
            return true;
        }
        if self.ntyp(in_) != ntyp {
            return false;
        }
        if self.one_lft(ntyp, x, self.lft(in_)) {
            return true;
        }
        self.one_lft(ntyp, x, self.rgt(in_))
    }

    /// `ismatch`: strict structural equality (order-dependent).
    fn ismatch(&self, a: NodeId, b: NodeId) -> bool {
        if a == ZN && b == ZN {
            return true;
        }
        if a == ZN || b == ZN {
            return false;
        }
        if self.ntyp(a) != self.ntyp(b) {
            return false;
        }
        if self.sym(a) != ZS && self.sym(b) != ZS && self.sym(a) != self.sym(b) {
            return false;
        }
        self.ismatch(self.lft(a), self.lft(b)) && self.ismatch(self.rgt(a), self.rgt(b))
    }

    // ---- anywhere (tl_cache.c) ----
    fn any_term(&self, srch: NodeId, in_: NodeId) -> bool {
        if in_ == ZN {
            return false;
        }
        if self.ntyp(in_) == AND {
            return self.any_term(srch, self.lft(in_)) || self.any_term(srch, self.rgt(in_));
        }
        self.isequal(in_, srch)
    }
    fn any_and(&self, srch: NodeId, in_: NodeId) -> bool {
        if in_ == ZN {
            return false;
        }
        if self.ntyp(srch) == AND {
            return self.any_and(self.lft(srch), in_) && self.any_and(self.rgt(srch), in_);
        }
        self.any_term(srch, in_)
    }
    fn any_lor(&self, srch: NodeId, in_: NodeId) -> bool {
        if in_ == ZN {
            return false;
        }
        if self.ntyp(in_) == OR {
            return self.any_lor(srch, self.lft(in_)) || self.any_lor(srch, self.rgt(in_));
        }
        self.isequal(in_, srch)
    }
    /// `anywhere(tok, srch, in)`.
    fn anywhere(&self, tok: i16, srch: NodeId, in_: NodeId) -> bool {
        match tok {
            AND => self.any_and(srch, in_),
            OR => self.any_lor(srch, in_),
            _ => self.any_term(srch, in_),
        }
    }

    // ---- DoDump / sdump (tl_trans.c) ----
    fn sdump(&mut self, n: NodeId) {
        match self.ntyp(n) {
            PREDICATE => {
                let s = self.sym_name(self.sym(n)).to_string();
                self.dumpbuf.push_str(&s);
            }
            U_OPER => {
                self.dumpbuf.push('U');
                self.sdump(self.rgt(n));
                self.sdump(self.lft(n));
            }
            V_OPER => {
                self.dumpbuf.push('V');
                self.sdump(self.rgt(n));
                self.sdump(self.lft(n));
            }
            OR => {
                self.dumpbuf.push('|');
                self.sdump(self.rgt(n));
                self.sdump(self.lft(n));
            }
            AND => {
                self.dumpbuf.push('&');
                self.sdump(self.rgt(n));
                self.sdump(self.lft(n));
            }
            NEXT => {
                self.dumpbuf.push('X');
                self.sdump(self.lft(n));
            }
            CEXPR => {
                self.dumpbuf.push_str("c_expr {");
                self.sdump(self.lft(n));
                self.dumpbuf.push('}');
            }
            NOT => {
                self.dumpbuf.push('!');
                self.sdump(self.lft(n));
            }
            TRUE => self.dumpbuf.push('T'),
            FALSE => self.dumpbuf.push('F'),
            _ => self.dumpbuf.push('?'),
        }
    }

    /// `DoDump(n)`: interned canonical string (predicate → its name, else the
    /// `sdump` prefix form). Returns a [`SymId`] so `==` is C's pointer compare.
    fn do_dump(&mut self, n: NodeId) -> SymId {
        if n == ZN {
            return ZS;
        }
        if self.ntyp(n) == PREDICATE {
            return self.sym(n);
        }
        self.dumpbuf.clear();
        self.sdump(n);
        let s = std::mem::take(&mut self.dumpbuf);
        let id = self.lookup(&s);
        self.dumpbuf = s;
        id
    }
}

/// `**ptr` target in `addcan` insertion: either the `can` root or `prev->rgt`.
enum Ptr {
    Can,
    Rgt(NodeId),
}

// ----- canonicalization: tl_rewrt.c (Canonical/addcan/push_negation/right_linked)
// and the tl_cache.c memoization (in_cache/cached/canonical). -----
impl Tl {
    /// `ini_cache`: reset the memoization cache for a fresh translation.
    pub fn ini_cache(&mut self) {
        self.stored.clear();
    }

    fn strcmp(&self, a: SymId, b: SymId) -> std::cmp::Ordering {
        self.sym_name(a).cmp(self.sym_name(b))
    }

    fn ptr_get(&self, p: &Ptr) -> NodeId {
        match *p {
            Ptr::Can => self.can,
            Ptr::Rgt(prev) => self.rgt(prev),
        }
    }
    fn ptr_set(&mut self, p: &Ptr, v: NodeId) {
        match *p {
            Ptr::Can => self.can = v,
            Ptr::Rgt(prev) => self.set_rgt(prev, v),
        }
    }

    /// `addcan(tok, n)`: flatten `n`'s `tok`-chain into the sorted, deduped
    /// right-linked list `self.can`, by insertion (NOT flatten+sort — the C
    /// insertion's intermediate tree shape is observable downstream).
    fn addcan(&mut self, tok: i16, n: NodeId) {
        if n == ZN {
            return;
        }
        if self.ntyp(n) == tok {
            self.addcan(tok, self.rgt(n));
            self.addcan(tok, self.lft(n));
            return;
        }
        let nnode = self.dupnode(n);
        if self.can == ZN {
            self.can = nnode;
            return;
        }
        let s = self.do_dump(nnode);
        let ptr;
        if self.ntyp(self.can) != tok {
            ptr = Ptr::Can;
        } else {
            let mut prev = ZN;
            let mut m = self.can;
            let mut chosen = None;
            while self.ntyp(m) == tok && self.rgt(m) != ZN {
                let t = self.do_dump(self.lft(m));
                let cmp = if t != ZS {
                    self.strcmp(s, t)
                } else {
                    std::cmp::Ordering::Equal
                };
                if cmp == std::cmp::Ordering::Equal {
                    return; // duplicate
                }
                if cmp == std::cmp::Ordering::Less {
                    if prev == ZN {
                        self.can = self.nn(tok, nnode, self.can);
                        return;
                    } else {
                        chosen = Some(Ptr::Rgt(prev));
                        break;
                    }
                }
                prev = m;
                m = self.rgt(m);
            }
            ptr = chosen.unwrap_or(Ptr::Rgt(prev));
        }
        // insert:
        let cur = self.ptr_get(&ptr);
        let t = self.do_dump(cur);
        let cmp = self.strcmp(s, t);
        if cmp == std::cmp::Ordering::Equal {
            return;
        }
        let node = if cmp == std::cmp::Ordering::Less {
            self.nn(tok, nnode, cur)
        } else {
            self.nn(tok, cur, nnode)
        };
        self.ptr_set(&ptr, node);
    }

    /// `marknode(tok, m)`: tag chain cell `m` as redundant (`-1`); if `m` is a
    /// leaf (not a `tok` cell) drop its `rgt` first.
    fn marknode(&mut self, tok: i16, m: NodeId) {
        if self.ntyp(m) != tok {
            self.set_rgt(m, ZN);
        }
        self.set_ntyp(m, MARKED);
    }

    /// Head operand of chain cell `m` in a right-linked `tok` list: the `lft` of
    /// a `tok` cell, or `m` itself for the final (leaf) operand.
    fn chain_head(&self, tok: i16, m: NodeId) -> NodeId {
        if self.ntyp(m) == tok {
            self.lft(m)
        } else {
            m
        }
    }
    /// Next chain cell after `m`, or `ZN` at the end. A non-`tok` cell (a leaf,
    /// or one just marked redundant) terminates the walk — matching C, whose
    /// `m = (m->ntyp==tok) ? m->rgt : ZN` step likewise stops at a marked/leaf cell.
    fn chain_next(&self, tok: i16, m: NodeId) -> NodeId {
        if self.ntyp(m) == tok {
            self.rgt(m)
        } else {
            ZN
        }
    }

    /// `Canonical(n)`: flatten AND/OR via `addcan`, drop truth-identities, apply
    /// absorption (`a&&(a||b)=a`, `a||(a&&b)=a`), and remove marked cells.
    fn canonical_top(&mut self, n: NodeId) -> NodeId {
        if n == ZN {
            return n;
        }
        let tok = self.ntyp(n);
        if tok != AND && tok != OR {
            return n;
        }
        self.can = ZN;
        self.addcan(tok, n);
        let mut dflt = ZN;

        // AND and OR are duals. For AND: the identity TRUE is dropped, the
        // annihilator FALSE collapses the whole conjunction, and a conjunct is
        // absorbed when it is a disjunct of another (`a && (a||b) = a`, found via
        // `anywhere(OR, ..)`). For OR, swap TRUE<->FALSE and the absorb operator.
        let (ident, annih, absorb) = if tok == AND {
            (TRUE, FALSE, OR)
        } else {
            (FALSE, TRUE, AND)
        };

        // Pass 1: drop identity operands; short-circuit to the annihilator.
        let mut m = self.can;
        while m != ZN {
            let k1 = self.chain_head(tok, m);
            if self.ntyp(k1) == ident {
                self.marknode(tok, m);
                dflt = self.nn(ident, ZN, ZN);
            } else if self.ntyp(k1) == annih {
                return self.nn(annih, ZN, ZN);
            }
            m = self.chain_next(tok, m);
        }

        // Pass 2: drop operands subsumed by another (dedup + absorption).
        let mut m = self.can;
        while m != ZN {
            let mut p = self.can;
            while p != ZN {
                if p != m && self.ntyp(p) != MARKED && self.ntyp(m) != MARKED {
                    let k1 = self.chain_head(tok, m);
                    let k2 = self.chain_head(tok, p);
                    if self.isequal(k1, k2) || self.anywhere(absorb, k1, k2) {
                        self.marknode(tok, p);
                    }
                }
                p = self.chain_next(tok, p);
            }
            m = self.chain_next(tok, m);
        }

        // remove marked nodes (with chain collapse)
        let mut prev = ZN;
        let mut m = self.can;
        while m != ZN {
            if self.ntyp(m) == MARKED {
                let k2 = self.rgt(m);
                if prev == ZN {
                    self.can = self.rgt(self.can);
                    m = self.can;
                } else {
                    self.set_rgt(prev, k2);
                    m = k2;
                    if self.rgt(prev) == ZN
                        && self.lft(prev) != ZN
                        && (self.ntyp(prev) == AND || self.ntyp(prev) == OR)
                    {
                        let k1 = self.lft(prev);
                        self.set_ntyp(prev, self.ntyp(k1));
                        let s = self.sym(k1);
                        self.nodes[prev as usize].sym = s;
                        self.set_rgt(prev, self.rgt(k1));
                        self.set_lft(prev, self.lft(k1));
                    }
                }
                continue;
            }
            prev = m;
            m = self.rgt(m);
        }

        if self.can == ZN {
            return dflt; // (C fatals if dflt is also ZN; cannot happen here)
        }
        self.can
    }

    /// `in_cache(n)`: order-independent (`isequal`) lookup; returns the frozen
    /// canonical form (or `n` unchanged for a structurally-identical `same` hit).
    fn in_cache(&mut self, n: NodeId) -> NodeId {
        for i in 0..self.stored.len() {
            if self.isequal(self.stored[i].before, n) {
                if self.stored[i].same && self.ismatch(n, self.stored[i].before) {
                    return n;
                }
                let after = self.stored[i].after;
                return self.dupnode(after);
            }
        }
        ZN
    }

    /// `cached(n)`: canonicalize `n` (via [`Self::canonical_top`]) and memoize.
    fn cached(&mut self, n: NodeId) -> NodeId {
        if n == ZN {
            return n;
        }
        let m = self.in_cache(n);
        if m != ZN {
            return m;
        }
        let before = self.dupnode(n);
        let after = self.canonical_top(n);
        let (after, same) = if self.ismatch(before, after) {
            (before, true)
        } else {
            (after, false)
        };
        // C prepends (stored is newest-first); match that with insert(0).
        self.stored.insert(
            0,
            Cache {
                before,
                after,
                same,
            },
        );
        self.dupnode(after)
    }

    /// `canonical(n)`: cache lookup first, else canonicalize children bottom-up
    /// (rgt then lft, as in C) and memoize.
    fn canonical(&mut self, n: NodeId) -> NodeId {
        if n == ZN {
            return n;
        }
        let m = self.in_cache(n);
        if m != ZN {
            return m;
        }
        let r = self.canonical(self.rgt(n));
        self.set_rgt(n, r);
        let l = self.canonical(self.lft(n));
        self.set_lft(n, l);
        self.cached(n)
    }

    /// `right_linked(n)`: re-associate AND/OR chains to the right.
    fn right_linked(&mut self, mut n: NodeId) -> NodeId {
        if n == ZN {
            return n;
        }
        if self.ntyp(n) == AND || self.ntyp(n) == OR {
            while self.lft(n) != ZN && self.ntyp(self.lft(n)) == self.ntyp(n) {
                let tmp = self.lft(n);
                self.set_lft(n, self.rgt(tmp));
                self.set_rgt(tmp, n);
                n = tmp;
            }
        }
        let l = self.right_linked(self.lft(n));
        self.set_lft(n, l);
        let r = self.right_linked(self.rgt(n));
        self.set_rgt(n, r);
        n
    }

    /// `rewrite(n)` macro: `canonical(right_linked(n))`.
    fn rewrite(&mut self, n: NodeId) -> NodeId {
        let rl = self.right_linked(n);
        self.canonical(rl)
    }

    /// `Not(a)` macro: `push_negation(tl_nn(NOT, a, ZN))`.
    fn not(&mut self, a: NodeId) -> NodeId {
        let nn = self.nn(NOT, a, ZN);
        self.push_negation(nn)
    }

    /// `push_negation(n)`: push the negation of a `NOT` node toward the leaves.
    fn push_negation(&mut self, mut n: NodeId) -> NodeId {
        debug_assert_eq!(self.ntyp(n), NOT);
        let child = self.lft(n);
        match self.ntyp(child) {
            TRUE => {
                self.set_lft(n, ZN);
                self.set_ntyp(n, FALSE);
            }
            FALSE => {
                self.set_lft(n, ZN);
                self.set_ntyp(n, TRUE);
            }
            NOT => {
                // !!p => p
                n = self.lft(child);
            }
            NEXT => {
                // !X p => X !p
                self.set_ntyp(n, NEXT);
                self.set_ntyp(child, NOT);
                let pushed = self.push_negation(child);
                self.set_lft(n, pushed);
            }
            V_OPER | U_OPER | AND | OR => {
                let dual = match self.ntyp(child) {
                    V_OPER => U_OPER,
                    U_OPER => V_OPER,
                    AND => OR,
                    OR => AND,
                    _ => unreachable!(),
                };
                self.set_ntyp(n, dual);
                // same: m = child->rgt; child->rgt = ZN; n->rgt = Not(m);
                //       child->ntyp = NOT; n->lft = push_negation(child);
                let m = self.rgt(child);
                self.set_rgt(child, ZN);
                let nr = self.not(m);
                self.set_rgt(n, nr);
                self.set_ntyp(child, NOT);
                let nl = self.push_negation(child);
                self.set_lft(n, nl);
            }
            _ => {
                // predicate / c_expr: negation stays on the leaf (no change).
            }
        }
        self.rewrite(n)
    }
}

// ----- parser: tl_parse.c (tl_factor / tl_level / tl_formula + bin_simpler) -----
// prec[0] (tighter): U,V ; prec[1] (looser): OR,AND,IMPLIES,EQUIV. Left assoc.
const PREC: [&[i16]; 2] = [&[U_OPER, V_OPER], &[OR, AND, IMPLIES, EQUIV]];

impl Tl {
    /// Parse an LTL formula into a normalized node tree (root NodeId), or an error
    /// (message only — for the internal/`translate` API). The CLI's `spin -f` uses
    /// [`Self::parse_diag`] for the full `cnt`/`yychar` banner.
    pub fn parse(&mut self, input: &str) -> Result<NodeId, String> {
        self.parse_diag(input).map_err(|e| e.msg)
    }

    /// Parse with full diagnostic context (`cnt`, `yychar`) for the `tl_non_fatal`
    /// error banner. Faithfully mirrors `tl_balanced` → `tl_parse` (`tl_main.c:163`,
    /// `tl_parse.c:393`): balance first, then drive the on-demand scanner.
    pub(crate) fn parse_diag(&mut self, input: &str) -> Result<NodeId, ParseErr> {
        // `tl_main.c::tl_balanced` runs before the parser, with `cnt == 0` and
        // `tl_yychar == 0` (nothing lexed yet → no "saw" suffix).
        if crate::lexer::balanced(input).is_err() {
            return Err(ParseErr {
                msg: "parentheses not balanced".to_string(),
                cnt: 0,
                yychar: 0,
            });
        }
        self.lex = Lexer::new(input);
        self.hasuform = input.chars().count();
        self.cur = Tok::Eof;
        self.yychar = 0;
        self.cnt = 0;
        self.lex_error = None;

        let n = self.formula();

        // A lexer error occurred first in the char stream (the on-demand scanner
        // can't advance past it), so it wins over any later parser confusion.
        if let Some((msg, cnt, yychar)) = self.lex_error.take() {
            return Err(ParseErr { msg, cnt, yychar });
        }
        match n {
            Err(msg) => Err(ParseErr {
                msg,
                cnt: self.cnt,
                yychar: self.yychar,
            }),
            Ok(node) => {
                // `tl_parse.c:404`: `if (tl_Getchar() != -1) syntax error`. `cnt` is
                // the end of the consumed lookahead token; a character still there
                // means trailing junk. The check's `tl_Getchar` itself advances
                // `cnt` by one, so the caret sits one past the lookahead.
                if self.cnt < self.hasuform {
                    Err(ParseErr {
                        msg: "syntax error".to_string(),
                        cnt: self.cnt + 1,
                        yychar: self.yychar,
                    })
                } else {
                    Ok(node)
                }
            }
        }
    }

    /// `tl_yylex` (`tl_parse.c` calls it via `tl_yychar = tl_yylex()`): pull the
    /// next token from the on-demand scanner, tracking `cnt` and `tl_yychar`. On a
    /// lexer error it records `lex_error` (keeping the previous `tl_yychar` unless
    /// `tl_follow` overrode it) and returns `Eof` so the recursion unwinds — C's
    /// `tl_yyerror` never returns, and `parse_diag` surfaces the recorded error.
    fn yylex(&mut self) -> Tok {
        if self.lex_error.is_some() {
            return Tok::Eof;
        }
        match self.lex.next_tok() {
            Ok(tok) => {
                self.cnt = self.lex.cnt();
                self.yychar = tok_code(&tok);
                tok
            }
            Err(e) => {
                self.cnt = self.lex.cnt();
                // `tl_follow` sets tl_yychar = the offending char (`e.saw`); other
                // lexer errors leave it as the previous parser token.
                if let Some(code) = e.saw {
                    self.yychar = code;
                }
                self.lex_error = Some((e.msg, self.cnt, self.yychar));
                Tok::Eof
            }
        }
    }
    fn formula(&mut self) -> Result<NodeId, String> {
        self.cur = self.yylex();
        self.level(1)
    }
    fn cur_binop(&self) -> Option<i16> {
        match self.cur {
            Tok::Or => Some(OR),
            Tok::And => Some(AND),
            Tok::Implies => Some(IMPLIES),
            Tok::Equiv => Some(EQUIV),
            Tok::Until => Some(U_OPER),
            Tok::Release => Some(V_OPER),
            _ => None,
        }
    }
    fn level(&mut self, nr: i32) -> Result<NodeId, String> {
        // `nr` is `i32` (not `usize`) because the recursion intentionally bottoms
        // out at `-1` → `factor()`, mirroring C `tl_level` (`tl_parse.c:365`).
        if nr < 0 {
            return self.factor();
        }
        let mut ptr = self.level(nr - 1)?;
        while let Some(op) = self.cur_binop() {
            if !PREC[nr as usize].contains(&op) {
                break;
            }
            self.cur = self.yylex();
            let rhs = self.level(nr - 1)?;
            let node = self.nn(op, ptr, rhs);
            ptr = self.bin_simpler(node);
        }
        Ok(ptr)
    }

    fn factor(&mut self) -> Result<NodeId, String> {
        let ptr = match self.cur.clone() {
            Tok::LParen => {
                let inner = self.formula()?;
                if self.cur != Tok::RParen {
                    return Err("expected ')'".to_string());
                }
                self.cur = self.yylex();
                inner
            }
            Tok::Not => {
                self.cur = self.yylex();
                let child = self.factor()?;
                let nn = self.nn(NOT, child, ZN);
                self.push_negation(nn)
            }
            Tok::Always => {
                self.cur = self.yylex();
                let f = self.factor()?;
                self.build_always(f)
            }
            Tok::Eventually => {
                self.cur = self.yylex();
                let f = self.factor()?;
                self.build_eventually(f)
            }
            Tok::Next => {
                self.cur = self.yylex();
                let f = self.factor()?;
                self.build_next(f)
            }
            Tok::Cexpr => {
                self.cur = self.yylex();
                let f = self.factor()?;
                if self.ntyp(f) != PREDICATE {
                    return Err("expected {...} after c_expr".to_string());
                }
                self.nn(CEXPR, f, ZN)
            }
            Tok::Ident(name) => {
                self.cur = self.yylex();
                let s = self.lookup(&name);
                self.nn_sym(PREDICATE, s)
            }
            Tok::True => {
                self.cur = self.yylex();
                self.truth()
            }
            Tok::False => {
                self.cur = self.yylex();
                self.falsehood()
            }
            _ => return Err("expected predicate".to_string()),
        };
        Ok(ptr)
    }

    // factor optimizations (tl_factor #ifndef NO_OPT)
    fn build_always(&mut self, f: NodeId) -> NodeId {
        match self.ntyp(f) {
            FALSE | TRUE => f,
            V_OPER => {
                if self.ntyp(self.lft(f)) == FALSE {
                    f // [][]p = []p
                } else {
                    let rgt = self.rgt(f);
                    let ff = self.falsehood();
                    self.nn(V_OPER, ff, rgt) // [](pVq) = []q
                }
            }
            _ => {
                let ff = self.falsehood();
                self.nn(V_OPER, ff, f)
            }
        }
    }
    fn build_eventually(&mut self, f: NodeId) -> NodeId {
        match self.ntyp(f) {
            TRUE | FALSE => f,
            U_OPER => {
                if self.ntyp(self.lft(f)) == TRUE {
                    f // <><>p = <>p
                } else {
                    let rgt = self.rgt(f);
                    let tt = self.truth();
                    self.nn(U_OPER, tt, rgt) // <>(pUq) = <>q
                }
            }
            _ => {
                let tt = self.truth();
                self.nn(U_OPER, tt, f)
            }
        }
    }
    fn build_next(&mut self, f: NodeId) -> NodeId {
        if self.ntyp(f) == TRUE {
            f
        } else {
            self.nn(NEXT, f, ZN)
        }
    }

    /// `bin_simpler`: parse-time simplification of a freshly-built binary node.
    fn bin_simpler(&mut self, ptr: NodeId) -> NodeId {
        match self.ntyp(ptr) {
            U_OPER => self.bin_until(ptr),
            V_OPER => self.bin_release(ptr),
            IMPLIES => self.bin_implies(ptr),
            EQUIV => self.bin_equiv(ptr),
            AND => self.bin_and(ptr),
            OR => self.bin_or(ptr),
            _ => ptr,
        }
    }

    fn bin_until(&mut self, p: NodeId) -> NodeId {
        let (l, r) = (self.lft(p), self.rgt(p));
        if self.ntyp(r) == TRUE
            || self.ntyp(r) == FALSE
            || self.ntyp(l) == FALSE
            || self.isequal(l, r)
        {
            return r;
        }
        if self.ntyp(l) == U_OPER && self.isequal(self.lft(l), r) {
            // (p U q) U p = q U p
            self.set_lft(p, self.rgt(l));
            return p;
        }
        if self.ntyp(r) == U_OPER && self.ntyp(self.lft(r)) == TRUE {
            return r; // p U (T U q) = T U q
        }
        if self.ntyp(r) == NEXT && self.ntyp(l) == NEXT {
            // X p U X q = X (p U q)
            let u = self.nn(U_OPER, self.lft(l), self.lft(r));
            return self.nn(NEXT, u, ZN);
        }
        p
    }

    fn bin_release(&mut self, p: NodeId) -> NodeId {
        let (l, r) = (self.lft(p), self.rgt(p));
        if self.ntyp(r) == FALSE
            || self.ntyp(r) == TRUE
            || self.ntyp(l) == TRUE
            || self.isequal(l, r)
        {
            return r;
        }
        if self.ntyp(l) == FALSE && self.ntyp(r) == V_OPER {
            // F V (p V q) = F V q
            self.set_rgt(p, self.rgt(r));
            return p;
        }
        if self.ntyp(r) == V_OPER && self.ntyp(self.lft(r)) == FALSE {
            // p V (F V q) = F V q
            let ff = self.falsehood();
            self.set_lft(p, ff);
            self.set_rgt(p, self.rgt(r));
            return p;
        }
        p
    }

    fn bin_implies(&mut self, p: NodeId) -> NodeId {
        if self.isequal(self.lft(p), self.rgt(p)) {
            return self.truth();
        }
        let nl = self.not(self.lft(p));
        let or = self.nn(OR, nl, self.rgt(p));
        self.rewrite(or)
    }

    fn bin_equiv(&mut self, p: NodeId) -> NodeId {
        if self.isequal(self.lft(p), self.rgt(p)) {
            return self.truth();
        }
        let (l, r) = (self.lft(p), self.rgt(p));
        let dl = self.dupnode(l);
        let dr = self.dupnode(r);
        let a_and = self.nn(AND, dl, dr);
        let a = self.rewrite(a_and);
        let nl = self.not(l);
        let nr = self.not(r);
        let b_and = self.nn(AND, nl, nr);
        let b = self.rewrite(b_and);
        let or = self.nn(OR, a, b);
        self.rewrite(or)
    }

    fn bin_and(&mut self, p: NodeId) -> NodeId {
        let (l, r) = (self.lft(p), self.rgt(p));
        // p && (q U p) = p
        if self.ntyp(r) == U_OPER && self.isequal(self.rgt(r), l) {
            return l;
        }
        if self.ntyp(l) == U_OPER && self.isequal(self.rgt(l), r) {
            return r;
        }
        // p && (q V p) == q V p
        if self.ntyp(r) == V_OPER && self.isequal(self.rgt(r), l) {
            return r;
        }
        if self.ntyp(l) == V_OPER && self.isequal(self.rgt(l), r) {
            return l;
        }
        // (p U q) && (r U q) = (p && r) U q
        if self.ntyp(r) == U_OPER
            && self.ntyp(l) == U_OPER
            && self.isequal(self.rgt(r), self.rgt(l))
        {
            let a = self.nn(AND, self.lft(l), self.lft(r));
            return self.nn(U_OPER, a, self.rgt(l));
        }
        // (p V q) && (p V r) = p V (q && r)
        if self.ntyp(r) == V_OPER
            && self.ntyp(l) == V_OPER
            && self.isequal(self.lft(r), self.lft(l))
        {
            let a = self.nn(AND, self.rgt(l), self.rgt(r));
            return self.nn(V_OPER, self.lft(r), a);
        }
        // X p && X q == X (p && q)
        if self.ntyp(r) == NEXT && self.ntyp(l) == NEXT {
            let a = self.nn(AND, self.lft(r), self.lft(l));
            return self.nn(NEXT, a, ZN);
        }
        if self.isequal(l, r) || self.ntyp(r) == FALSE || self.ntyp(l) == TRUE {
            return r;
        }
        if self.ntyp(r) == TRUE || self.ntyp(l) == FALSE {
            return l;
        }
        // (p V q) && (r U q) == p V q
        if self.ntyp(r) == U_OPER
            && self.ntyp(l) == V_OPER
            && self.isequal(self.rgt(l), self.rgt(r))
        {
            return l;
        }
        p
    }

    fn bin_or(&mut self, p: NodeId) -> NodeId {
        let (l, r) = (self.lft(p), self.rgt(p));
        // p || (q U p) == q U p
        if self.ntyp(r) == U_OPER && self.isequal(self.rgt(r), l) {
            return r;
        }
        // p || (q V p) == p
        if self.ntyp(r) == V_OPER && self.isequal(self.rgt(r), l) {
            return l;
        }
        // (p U q) || (p U r) = p U (q || r)
        if self.ntyp(r) == U_OPER
            && self.ntyp(l) == U_OPER
            && self.isequal(self.lft(r), self.lft(l))
        {
            let o = self.nn(OR, self.rgt(l), self.rgt(r));
            return self.nn(U_OPER, self.lft(r), o);
        }
        if self.isequal(l, r) || self.ntyp(r) == FALSE || self.ntyp(l) == TRUE {
            return l;
        }
        if self.ntyp(r) == TRUE || self.ntyp(l) == FALSE {
            return r;
        }
        // (p V q) || (r V q) = (p || r) V q
        if self.ntyp(r) == V_OPER
            && self.ntyp(l) == V_OPER
            && self.isequal(self.rgt(l), self.rgt(r))
        {
            let o = self.nn(OR, self.lft(l), self.lft(r));
            return self.nn(V_OPER, o, self.rgt(r));
        }
        // (p V q) || (r U q) == r U q
        if self.ntyp(r) == U_OPER
            && self.ntyp(l) == V_OPER
            && self.isequal(self.rgt(l), self.rgt(r))
        {
            return r;
        }
        p
    }
}

// ----- tableau (tl_trans.c) + Büchi (tl_buchi.c) + driver (tl_main.c) -----
//
// Mirrors `tl_trans.c` (tableau), `tl_buchi.c` (emission/optimization), and
// `tl_main.c` (driver). Obligation lists are `Vec<NodeId>` over the shared arena
// nodes; they use `insert(0)` to emulate C's linked-list prepends, and that order
// is observable in the emitted never-claim — so do not reorder them.
impl Tl {
    fn emit(&mut self, s: &str) {
        self.out.push_str(s);
    }

    fn newname(&mut self) -> String {
        let s = format!("S{}", self.state_cnt);
        self.state_cnt += 1;
        s
    }

    /// `flatten`: AND-fold a chain of obligations (dupnode each) and `rewrite`.
    /// Empty -> ZN.
    fn flatten(&mut self, list: &[NodeId]) -> NodeId {
        let mut z = ZN;
        for &q in list {
            let r = self.dupnode(q);
            z = if z == ZN { r } else { self.nn(AND, r, z) };
        }
        if z == ZN {
            return ZN;
        }
        self.rewrite(z)
    }

    /// `ng`: make a new graph node and push it on the stack.
    fn ng(
        &mut self,
        name: Option<String>,
        incoming: &[String],
        isnew: &[NodeId],
        isold: &[NodeId],
        next: &[NodeId],
    ) {
        let nm = name.unwrap_or_else(|| self.newname());
        let mut g = Graph {
            name: nm,
            ..Graph::default()
        };
        g.incoming = dup_slist(incoming);
        g.new = obligation(self.flatten(isnew));
        // Old: Duplicate (chain copy, dupnode each, NOT flattened).
        g.old = isold.iter().map(|&n| self.dupnode(n)).collect();
        g.next = obligation(self.flatten(next));
        self.nodes_stack.push(g);
    }

    /// `expand_g`: GPVW expansion of one popped graph node.
    fn expand_g(&mut self, mut g: Graph) {
        if g.new.is_empty() {
            if self.not_new(&mut g) {
                return;
            }
            if !g.next.is_empty() {
                let next = g.next.clone();
                let inc = vec![g.name.clone()];
                self.ng(None, &inc, &next, &[], &[]);
            }
            return;
        }

        // AND at the front: replace it with its operands.
        if self.ntyp(g.new[0]) == AND {
            let and = g.new.remove(0);
            let (l, r) = (self.lft(and), self.rgt(and));
            g.new.insert(0, r);
            g.new.insert(0, l);
            self.nodes_stack.push(g);
            return;
        }

        let now = g.new.remove(0);

        // Append `now` to Old unless redundant (skip-last-element check per C).
        if self.ntyp(now) != TRUE {
            let mut found = false;
            if !g.old.is_empty() {
                let last = g.old.len() - 1;
                for &o in &g.old[..last] {
                    if self.isequal(now, o) {
                        found = true;
                        break;
                    }
                }
            }
            if !found {
                g.old.push(now);
            }
        }

        match self.ntyp(now) {
            FALSE | TRUE | PREDICATE | NOT | CEXPR => {
                self.nodes_stack.push(g);
            }
            V_OPER => {
                // now = p V q : g gets (p, q) now; new node gets q now, (pVq) next.
                let p = self.lft(now);
                let q = self.rgt(now);
                let rest_new = g.new.clone();
                let rest_next = g.next.clone();

                let mut n1 = vec![q];
                n1.extend(rest_new.iter().copied());
                let nx_now = self.getnode(now);
                let mut nx = vec![nx_now];
                nx.extend(rest_next);

                let mut n2 = vec![p, q];
                n2.extend(rest_new);
                let fl = self.flatten(&n2);
                g.new = obligation(fl);

                let inc = g.incoming.clone();
                let old = g.old.clone();
                self.nodes_stack.push(g);
                self.ng(None, &inc, &n1, &old, &nx);
            }
            U_OPER => {
                // now = p U q : new node gets p now, (pUq) next; g gets q now.
                let p = self.lft(now);
                let q = self.rgt(now);
                let rest_new = g.new.clone();
                let rest_next = g.next.clone();

                let nx_now = self.getnode(now);
                let mut nx = vec![nx_now];
                nx.extend(rest_next);
                let mut n1 = vec![p];
                n1.extend(rest_new.iter().copied());
                let mut n2 = vec![q];
                n2.extend(rest_new);

                let inc = g.incoming.clone();
                let old = g.old.clone();
                self.ng(None, &inc, &n1, &old, &nx);
                let fl = self.flatten(&n2);
                g.new = obligation(fl);
                self.nodes_stack.push(g);
            }
            OR => {
                // now = p || q : new node gets p now; g gets q now. Same Next.
                let p = self.lft(now);
                let q = self.rgt(now);
                let rest_new = g.new.clone();
                let rest_next = g.next.clone();

                let mut n1 = vec![p];
                n1.extend(rest_new.iter().copied());
                let mut n2 = vec![q];
                n2.extend(rest_new);

                let inc = g.incoming.clone();
                let old = g.old.clone();
                self.ng(None, &inc, &n1, &old, &rest_next);
                let fl = self.flatten(&n2);
                g.new = obligation(fl);
                self.nodes_stack.push(g);
            }
            NEXT => {
                // now = X p : add p to Next.
                let p = self.lft(now);
                g.next.insert(0, p);
                self.nodes_stack.push(g);
            }
            _ => {
                self.nodes_stack.push(g);
            }
        }
    }

    /// `not_new`: has this completed node already been seen?
    fn not_new(&mut self, g: &mut Graph) -> bool {
        let folded = self.flatten(&g.old);
        g.other = g.old.clone();
        g.old = obligation(folded);
        g.oldstring = self.do_dump(folded);

        let nxt = self.flatten(&g.next);
        g.nxtstring = self.do_dump(nxt);

        for i in 0..self.nodes_set.len() {
            if self.nodes_set[i].oldstring != g.oldstring
                || self.nodes_set[i].nxtstring != g.nxtstring
            {
                continue;
            }
            if !g.incoming.is_empty() {
                let merged = cat_slist(&g.incoming, &self.nodes_set[i].incoming);
                self.nodes_set[i].incoming = merged;
            }
            for &n2 in &g.other {
                let present = self.nodes_set[i]
                    .other
                    .iter()
                    .any(|&n1| self.isequal(n1, n2));
                if !present {
                    let d = self.dupnode(n2);
                    self.nodes_set[i].other.insert(0, d);
                }
            }
            self.mapped
                .push((g.name.clone(), self.nodes_set[i].name.clone()));
            return true;
        }

        self.nodes_set.insert(0, g.clone()); // C prepends
        false
    }

    /// `fixinit`: add the `init` start node and build outgoing edges.
    fn fixinit(&mut self, orig: NodeId) {
        self.ng(Some("init".to_string()), &[], &[], &[], &[]);
        if let Some(mut p1) = self.nodes_stack.pop() {
            p1.other = vec![orig];
            p1.old = vec![orig];
            self.nodes_set.insert(0, p1);
        }
        let mut edges: Vec<(String, String)> = Vec::new();
        for g in &self.nodes_set {
            for inc in &g.incoming {
                edges.push((inc.clone(), g.name.clone())); // (from, to)
            }
        }
        for (from, to) in edges {
            self.addout(&to, &from);
        }
        for g in &mut self.nodes_set {
            g.incoming.clear();
        }
    }

    /// `Addout(to, from)`: record `to` as an outgoing edge of `from`.
    fn addout(&mut self, to: &str, from: &str) {
        if let Some(i) = self.findgraph(from) {
            self.nodes_set[i].outgoing.insert(0, to.to_string());
        }
    }

    fn findgraph(&self, nm: &str) -> Option<usize> {
        if let Some(i) = self.nodes_set.iter().position(|g| g.name == nm) {
            return Some(i);
        }
        if let Some((_, to)) = self.mapped.iter().find(|(f, _)| f == nm) {
            let to = to.clone();
            return self.findgraph(&to);
        }
        None
    }

    // ----- acceptance (liveness) -----
    fn liveness(&mut self, n: NodeId) {
        if n == ZN {
            return;
        }
        match self.ntyp(n) {
            NEXT => self.liveness(self.lft(n)),
            U_OPER => {
                self.red_cnt += 1;
                self.mk_red(n);
                self.mk_grn(self.rgt(n));
                self.liveness(self.lft(n));
                self.liveness(self.rgt(n));
            }
            V_OPER | OR | AND => {
                self.liveness(self.lft(n));
                self.liveness(self.rgt(n));
            }
            _ => {}
        }
    }

    fn mk_red(&mut self, n: NodeId) {
        if n == ZN {
            return;
        }
        let dup = self.dupnode(n);
        let n = self.right_linked(dup);
        for i in 0..self.nodes_set.len() {
            if self.nodes_set[i].outgoing.is_empty() {
                continue;
            }
            let other = self.nodes_set[i].other.clone();
            if self.has_clause(0, &other, n) {
                // C `Fatal("too many Untils")` (`tl_trans.c:197`): the per-state
                // red-label array is `unsigned char isred[64]`, so >= 63 reds on
                // one state overflows. Surface it as a translation error.
                // (Unreachable by the corpus/fuzzer — the GPVW tableau spreads
                // Until obligations across states; pathological formulas blow up
                // combinatorially before concentrating 63 reds on one state.)
                if self.nodes_set[i].isred.len() >= 63 {
                    self.too_many_untils = true;
                }
                let rc = self.red_cnt as u8;
                self.nodes_set[i].isred.push(rc);
                self.lab_cnt += 1;
                self.max_red = self.red_cnt;
            }
        }
    }

    fn mk_grn(&mut self, n: NodeId) {
        if n == ZN {
            return;
        }
        let dup = self.dupnode(n);
        let mut cur = self.right_linked(dup);
        loop {
            for i in 0..self.nodes_set.len() {
                if self.nodes_set[i].outgoing.is_empty() {
                    continue;
                }
                let other = self.nodes_set[i].other.clone();
                if self.has_clause(AND, &other, cur) {
                    let rc = self.red_cnt as u8;
                    self.nodes_set[i].isgrn.push(rc);
                    self.lab_cnt += 1;
                }
            }
            if self.ntyp(cur) == U_OPER {
                cur = self.rgt(cur);
                continue;
            }
            break;
        }
    }

    /// `has_clause`: does obligation `n` appear among the `Other` obligations?
    fn has_clause(&mut self, tok: i16, other: &[NodeId], n: NodeId) -> bool {
        match self.ntyp(n) {
            AND => {
                self.has_clause(tok, other, self.lft(n)) && self.has_clause(tok, other, self.rgt(n))
            }
            OR => {
                self.has_clause(tok, other, self.lft(n)) || self.has_clause(tok, other, self.rgt(n))
            }
            _ => {
                for &q in other {
                    let d = self.dupnode(q);
                    let qq = self.right_linked(d);
                    if self.anywhere(tok, n, qq) {
                        return true;
                    }
                }
                false
            }
        }
    }

    // ----- Büchi construction (mkbuchi) -----
    fn mkbuchi(&mut self) {
        for k in 0..=self.max_red {
            for i in 0..self.nodes_set.len() {
                if self.nodes_set[i].outgoing.is_empty() {
                    continue;
                }
                let name = self.nodes_set[i].name.clone();
                if k != 0 && name == "init" && self.max_red != 0 {
                    continue;
                }
                let curnm = if k == self.max_red && name != "init" {
                    format!("accept_{name}")
                } else {
                    format!("T{k}_{name}")
                };
                self.fsm_trans(i, k, &curnm);
            }
        }
        self.fsm_print();
    }

    fn fsm_trans(&mut self, p_idx: usize, count: i32, curnm: &str) {
        let outgoing = self.nodes_set[p_idx].outgoing.clone();
        if outgoing.is_empty() {
            let ff = self.falsehood();
            self.addtrans(curnm, ff, "accept_all");
            return;
        }
        for s in outgoing {
            let Some(r_idx) = self.findgraph(&s) else {
                continue;
            };
            let nwnm = if !self.nodes_set[r_idx].outgoing.is_empty() {
                let (prefix, _) = self.set_prefix(count, r_idx);
                format!("{prefix}_{s}")
            } else {
                "accept_all".to_string()
            };
            let cond = self.nodes_set[r_idx].old.first().copied().unwrap_or(ZN);
            self.addtrans(curnm, cond, &nwnm);
        }
    }

    fn set_prefix(&self, count: i32, r2: usize) -> (String, i32) {
        if self.lab_cnt == 0 || self.max_red == 0 {
            ("accept".to_string(), 0)
        } else if count >= self.max_red {
            ("T0".to_string(), 0)
        } else {
            let incr = self.choueka(r2, count + 1);
            if incr + count >= self.max_red {
                ("accept".to_string(), incr)
            } else {
                (format!("T{}", count + incr), incr)
            }
        }
    }

    fn choueka(&self, p: usize, count: i32) -> i32 {
        let g = &self.nodes_set[p];
        let mut incr_cnt = 0;
        for j in count..=self.max_red {
            let jb = j as u8;
            if g.isgrn.contains(&jb) {
                incr_cnt += 1;
                continue;
            }
            if g.isred.contains(&jb) {
                break;
            }
            incr_cnt += 1;
        }
        incr_cnt
    }

    fn trans(&mut self, p: NodeId) {
        let p = self.twocases(p);
        let op = self.dupnode(p);
        self.ng(None, &["init".to_string()], &[p], &[], &[]);
        while let Some(g) = self.nodes_stack.pop() {
            self.expand_g(g);
        }
        self.fixinit(p);
        let fl = self.flatten(&[op]);
        if fl != ZN {
            self.liveness(fl);
        }
        self.mkbuchi();
    }

    // ----- twocases (tl_trans.c) -----
    fn twocases(&mut self, p: NodeId) -> NodeId {
        if p == ZN {
            return ZN;
        }
        match self.ntyp(p) {
            AND | OR | U_OPER | V_OPER => {
                let l = self.twocases(self.lft(p));
                self.set_lft(p, l);
                let r = self.twocases(self.rgt(p));
                self.set_rgt(p, r);
            }
            NEXT | NOT => {
                let l = self.twocases(self.lft(p));
                self.set_lft(p, l);
            }
            _ => {}
        }
        let is_always = |s: &Self, n: NodeId| s.ntyp(n) == V_OPER && s.ntyp(s.lft(n)) == FALSE;
        let is_eventually = |s: &Self, n: NodeId| s.ntyp(n) == U_OPER && s.ntyp(s.lft(n)) == TRUE;
        if self.ntyp(p) == AND && is_always(self, self.lft(p)) && is_always(self, self.rgt(p)) {
            let a = self.rgt(self.lft(p));
            let b = self.rgt(self.rgt(p));
            let ff = self.falsehood();
            let and = self.nn(AND, a, b);
            self.nn(V_OPER, ff, and)
        } else if self.ntyp(p) == OR
            && is_eventually(self, self.lft(p))
            && is_eventually(self, self.rgt(p))
        {
            let a = self.rgt(self.lft(p));
            let b = self.rgt(self.rgt(p));
            let tt = self.truth();
            let or = self.nn(OR, a, b);
            self.nn(U_OPER, tt, or)
        } else {
            p
        }
    }
}

// ----- Büchi emission + optimization (tl_buchi.c) -----
impl Tl {
    /// `addtrans`: add a transition from `from` to `to` with condition `op`.
    fn addtrans(&mut self, from: &str, op: NodeId, to: &str) {
        let dup = self.dupnode(op);
        let mut cond = self.prune(dup);
        if cond != ZN {
            cond = self.rewrite(cond);
        }
        let t = Transition {
            name: to.to_string(),
            cond,
            redundant: false,
        };
        if let Some(st) = self.never.iter_mut().find(|s| s.name == from) {
            st.trans.insert(0, t);
            return;
        }
        let accepting = from.starts_with("accept");
        self.never.insert(
            0,
            State {
                name: from.to_string(),
                trans: vec![t],
                accepting,
                redundant: false,
                reachable: false,
            },
        );
    }

    fn findstate(&self, nm: &str) -> Option<usize> {
        if let Some(i) = self.never.iter().position(|b| b.name == nm) {
            return Some(i);
        }
        if nm != "accept_all" && !nm.starts_with("accept") {
            if let Some(us) = nm.find('_') {
                let altnm = format!("accept{}", &nm[us..]);
                return self.findstate(&altnm);
            }
        }
        None
    }

    fn dfs(&mut self, idx: Option<usize>) {
        let Some(idx) = idx else {
            return;
        };
        if self.never[idx].reachable {
            return;
        }
        self.never[idx].reachable = true;
        let trans = self.never[idx].trans.clone();
        for t in trans {
            if !t.redundant {
                let j = self.findstate(&t.name);
                self.dfs(j);
                if !self.hitsall && t.name == "accept_all" {
                    self.hitsall = true;
                }
            }
        }
    }

    fn retarget(&mut self, from: &str, to: &str) {
        for b in &mut self.never {
            if b.name == from {
                b.redundant = true;
            } else {
                for t in &mut b.trans {
                    if t.name == from {
                        t.name = to.to_string();
                    }
                }
            }
        }
    }

    fn clr_reach(&mut self) {
        for p in &mut self.never {
            p.reachable = false;
        }
        self.hitsall = false;
    }

    fn all_trans_match(&self, a: &State, b: &State) -> bool {
        if a.accepting != b.accepting {
            return false;
        }
        let mut bmark = vec![false; b.trans.len()];
        for s in a.trans.iter().filter(|s| !s.redundant) {
            let mut found = false;
            for (j, t) in b.trans.iter().enumerate() {
                if t.redundant {
                    continue;
                }
                if self.sametrans(s, t) {
                    found = true;
                    bmark[j] = true;
                    break;
                }
            }
            if !found {
                return false;
            }
        }
        for (j, s) in b.trans.iter().enumerate() {
            if s.redundant || bmark[j] {
                continue;
            }
            let found = a.trans.iter().any(|t| !t.redundant && self.sametrans(s, t));
            if !found {
                return false;
            }
        }
        true
    }

    fn mergestates(&mut self, v: i32) -> i32 {
        let mut cnt = 0;
        loop {
            let mut m = 0;
            cnt += 1;
            for ai in 0..self.never.len() {
                if (v != 0 && !self.never[ai].reachable) || self.never[ai].redundant {
                    continue;
                }
                for bi in (ai + 1)..self.never.len() {
                    if (v != 0 && !self.never[bi].reachable) || self.never[bi].redundant {
                        continue;
                    }
                    let a = self.never[ai].clone();
                    let b = self.never[bi].clone();
                    if self.all_trans_match(&a, &b) {
                        m += 1;
                        self.retarget(&a.name, &b.name);
                        if a.name.starts_with("accept") && self.max_red == 0 {
                            let buf = format!("T0{}", &a.name[6..]);
                            self.retarget(&buf, &b.name);
                        }
                        break;
                    }
                }
            }
            if !(m > 0 && cnt < 10) {
                break;
            }
        }
        cnt - 1
    }

    fn mergetrans(&mut self) -> i32 {
        let mut cnt = 0;
        for bi in 0..self.never.len() {
            if !self.never[bi].reachable {
                continue;
            }
            let n = self.never[bi].trans.len();
            for si in 0..n {
                if self.never[bi].trans[si].redundant {
                    continue;
                }
                for ti in (si + 1)..n {
                    if self.never[bi].trans[ti].redundant {
                        continue;
                    }
                    if self.never[bi].trans[si].name != self.never[bi].trans[ti].name {
                        continue;
                    }
                    let scond = self.never[bi].trans[si].cond;
                    let tcond = self.never[bi].trans[ti].cond;
                    let nc = if scond == ZN || tcond == ZN {
                        self.truth()
                    } else {
                        self.combination(scond, tcond)
                    };
                    let rc = self.rewrite(nc);
                    self.never[bi].trans[ti].cond = rc;
                    self.never[bi].trans[si].redundant = true;
                    cnt += 1;
                    break;
                }
            }
        }
        cnt
    }

    fn all_bucky(&self, a: &State, b: &State) -> bool {
        let mut bmark = vec![false; b.trans.len()];
        for s in a.trans.iter().filter(|s| !s.redundant) {
            let mut found = false;
            for (j, t) in b.trans.iter().enumerate() {
                if t.redundant {
                    continue;
                }
                if self.isequal(s.cond, t.cond) {
                    let mutual = s.name == b.name && t.name == a.name;
                    let same_exit = s.name == t.name && s.name == "accept_all";
                    if mutual || same_exit {
                        found = true;
                        bmark[j] = true;
                        break;
                    }
                }
            }
            if !found {
                return false;
            }
        }
        for (j, s) in b.trans.iter().enumerate() {
            if s.redundant || bmark[j] {
                continue;
            }
            let mut found = false;
            for t in a.trans.iter() {
                if t.redundant {
                    continue;
                }
                if self.isequal(s.cond, t.cond) {
                    let mutual = s.name == a.name && t.name == b.name;
                    let same_exit = s.name == t.name && s.name == "accept_all";
                    if mutual || same_exit {
                        found = true;
                        break;
                    }
                }
            }
            if !found {
                return false;
            }
        }
        true
    }

    fn buckyballs(&mut self) -> i32 {
        let mut cnt = 0;
        loop {
            let mut m = 0;
            cnt += 1;
            for ai in 0..self.never.len() {
                if !self.never[ai].reachable || self.never[ai].redundant {
                    continue;
                }
                for bi in (ai + 1)..self.never.len() {
                    if !self.never[bi].reachable || self.never[bi].redundant {
                        continue;
                    }
                    let a = self.never[ai].clone();
                    let b = self.never[bi].clone();
                    if self.all_bucky(&a, &b) {
                        m += 1;
                        let (c, d) = if a.accepting && !b.accepting {
                            if b.name == "T0_init" {
                                self.never[bi].accepting = true;
                                (a.clone(), b.clone())
                            } else {
                                (b.clone(), a.clone())
                            }
                        } else {
                            (a.clone(), b.clone())
                        };
                        self.retarget(&c.name, &d.name);
                        if c.name.starts_with("accept") && self.max_red == 0 {
                            let buf = format!("T0{}", &c.name[6..]);
                            self.retarget(&buf, &d.name);
                        }
                        break;
                    }
                }
            }
            if !(m > 0 && cnt < 10) {
                break;
            }
        }
        cnt - 1
    }

    fn clutter(&mut self) {
        for pi in 0..self.never.len() {
            let n = self.never[pi].trans.len();
            for si in 0..n {
                let cond = self.never[pi].trans[si].cond;
                let new_cond = self.unclutter(cond);
                let is_false = new_cond != ZN && self.ntyp(new_cond) == FALSE;
                self.never[pi].trans[si].cond = new_cond;
                if is_false && (si != 0 || n > 1) {
                    self.never[pi].trans[si].redundant = true;
                }
            }
        }
    }

    fn dump(&mut self, n: NodeId) {
        match self.ntyp(n) {
            OR => {
                self.emit("(");
                self.dump(self.lft(n));
                self.emit(" || ");
                self.dump(self.rgt(n));
                self.emit(")");
            }
            AND => {
                self.emit("(");
                self.dump(self.lft(n));
                self.emit(" && ");
                self.dump(self.rgt(n));
                self.emit(")");
            }
            U_OPER => {
                self.emit("(");
                self.dump(self.lft(n));
                self.emit(" U ");
                self.dump(self.rgt(n));
                self.emit(")");
            }
            V_OPER => {
                self.emit("(");
                self.dump(self.lft(n));
                self.emit(" V ");
                self.dump(self.rgt(n));
                self.emit(")");
            }
            NEXT => {
                self.emit("X");
                self.emit(" (");
                self.dump(self.lft(n));
                self.emit(")");
            }
            NOT => {
                self.emit("!");
                self.emit(" (");
                self.dump(self.lft(n));
                self.emit(")");
            }
            FALSE => self.emit("false"),
            TRUE => self.emit("true"),
            PREDICATE => {
                let name = self.sym_name(self.sym(n)).to_string();
                self.emit(&format!("({name})"));
            }
            CEXPR => {
                self.emit("c_expr");
                self.emit(" {");
                self.dump(self.lft(n));
                self.emit("}");
            }
            _ => {}
        }
    }

    /// `dump_cond`: write a transition guard; returns `first` (nothing emitted).
    /// Emit a transition condition. `at_start` is true while nothing has been
    /// emitted yet, so `!at_start` guards the ` && ` separators (this is C
    /// `dump_cond`'s `frst` flag, same polarity). Returns the running `at_start`.
    fn dump_cond(&mut self, pp: NodeId, r: NodeId, at_start: bool) -> bool {
        if pp == ZN {
            return at_start;
        }
        let dup = self.dupnode(pp);
        let q = self.rewrite(dup);
        match self.ntyp(q) {
            CEXPR => {
                if !at_start {
                    self.emit(" && ");
                }
                self.emit("c_expr { ");
                self.dump_cond(self.lft(q), r, true);
                self.emit(" } ");
                false
            }
            PREDICATE | NOT | FALSE => {
                if !at_start {
                    self.emit(" && ");
                }
                self.dump(q);
                false
            }
            OR => {
                if !at_start {
                    self.emit(" && ");
                }
                self.dump_cond_or(q, r)
            }
            V_OPER if !self.anywhere(AND, self.rgt(q), r) => {
                self.dump_cond(self.rgt(q), r, at_start)
            }
            AND => {
                let next = self.dump_cond(self.lft(q), r, at_start);
                self.dump_cond(self.rgt(q), r, next)
            }
            _ => at_start,
        }
    }

    /// Emit the body of an `OR` condition (the `((a) || (b))` form). Extracted
    /// from `dump_cond`'s `OR` arm; the leading ` && ` separator is emitted by the
    /// caller. Returns the running `at_start` flag.
    fn dump_cond_or(&mut self, q: NodeId, r: NodeId) -> bool {
        self.emit("((");
        let mut at_start = self.dump_cond(self.lft(q), r, true);
        if !at_start {
            self.emit(") || (");
        } else if self.only_nxt(self.lft(q)) {
            self.emit("1))");
            return false;
        }
        at_start = self.dump_cond(self.rgt(q), r, true);
        if at_start {
            if self.only_nxt(self.rgt(q)) {
                self.emit("1");
            } else {
                self.emit("0");
            }
            at_start = false;
        }
        self.emit("))");
        at_start
    }

    fn rev_trans(&mut self, trans: &[Transition]) {
        for t in trans.iter().rev() {
            if t.redundant {
                continue;
            }
            if t.name == "accept_all" {
                self.emit("\t:: atomic { (");
                if self.dump_cond(t.cond, t.cond, true) {
                    self.emit("1");
                }
                self.emit(") -> assert(!(");
                if self.dump_cond(t.cond, t.cond, true) {
                    self.emit("1");
                }
                self.emit(")) }\n");
            } else {
                self.emit("\t:: (");
                if self.dump_cond(t.cond, t.cond, true) {
                    self.emit("1");
                }
                self.emit(&format!(") -> goto {}\n", t.name));
            }
            self.tcnt += 1;
        }
    }

    fn printstate(&mut self, idx: Option<usize>) {
        let Some(idx) = idx else {
            return;
        };
        if !self.never[idx].reachable {
            return;
        }
        self.never[idx].reachable = false;
        let name = self.never[idx].name.clone();
        self.emit(&format!("{name}:\n"));
        if name.starts_with("accept") && self.max_red == 0 {
            self.emit(&format!("T0{}:\n", &name[6..]));
        }
        self.emit("\tdo\n");
        self.tcnt = 0;
        let trans = self.never[idx].trans.clone();
        self.rev_trans(&trans);
        if self.tcnt == 0 {
            self.emit("\t:: false\n");
        }
        self.emit("\tod;\n");
    }

    /// `fsm_print`: optimize the Büchi automaton and emit the `never` claim.
    fn fsm_print(&mut self) {
        self.clutter();
        if let Some(bi) = self.findstate("T0_init") {
            if self.max_red == 0 {
                self.never[bi].accepting = true;
            }
        }
        self.mergestates(0);

        // C: `fprintf(tl_out, "never %s {    /* ", claim_name?claim_name:"")` —
        // unnamed (`never  {`, two spaces) in `-f` mode; `never <name> {` in claim mode.
        let claim = self.claim_name.clone();
        self.emit(&format!("never {claim} {{    /* "));
        let uform = self.uform.clone();
        self.emit(&uform);
        self.emit(" */\n");

        loop {
            self.clr_reach();
            let b = self.findstate("T0_init");
            self.dfs(b);
            let _cnt1 = self.mergetrans();
            let cnt2 = self.mergestates(1);
            if cnt2 <= 0 {
                break;
            }
        }

        self.buckyballs();
        self.clr_reach();
        let b = self.findstate("T0_init");
        self.dfs(b);

        let b_accepting = b.map(|i| self.never[i].accepting).unwrap_or(false);
        if b_accepting {
            self.emit("accept_init:\n");
        }

        if b.is_none() && self.never.is_empty() {
            self.emit("\t0 /* false */;\n");
        } else {
            self.printstate(b);
            for i in 0..self.never.len() {
                self.printstate(Some(i));
            }
        }
        if self.hitsall {
            self.emit("accept_all:\n\tskip\n");
        }
        self.emit("}\n");
    }

    // ----- condition helpers (methods, arena-aware) -----

    /// `Prune`: drop temporal operators (`U`/`V` -> ZN). ZN means "removed".
    fn prune(&mut self, p: NodeId) -> NodeId {
        if p == ZN {
            return ZN;
        }
        match self.ntyp(p) {
            PREDICATE | NOT | FALSE | TRUE | NEXT | CEXPR => p,
            OR => {
                let l = self.prune(self.lft(p));
                if l == ZN {
                    return ZN;
                }
                let r = self.prune(self.rgt(p));
                if r == ZN {
                    return ZN;
                }
                self.nn(OR, l, r)
            }
            AND => {
                let l = self.prune(self.lft(p));
                if l == ZN {
                    return self.prune(self.rgt(p));
                }
                let r = self.prune(self.rgt(p));
                if r == ZN {
                    return l;
                }
                self.nn(AND, l, r)
            }
            _ => ZN,
        }
    }

    fn only_nxt(&self, n: NodeId) -> bool {
        match self.ntyp(n) {
            NEXT => true,
            OR | AND => self.only_nxt(self.rgt(n)) && self.only_nxt(self.lft(n)),
            _ => false,
        }
    }

    /// `nonxt`: remove `X`/`U`/`V` subterms. ZN means "removed".
    fn nonxt(&mut self, n: NodeId) -> NodeId {
        match self.ntyp(n) {
            U_OPER | V_OPER | NEXT => ZN,
            OR => {
                let l = self.nonxt(self.lft(n));
                let r = self.nonxt(self.rgt(n));
                if l != ZN && r != ZN {
                    self.nn(OR, l, r)
                } else {
                    self.truth()
                }
            }
            AND => {
                let l = self.nonxt(self.lft(n));
                let r = self.nonxt(self.rgt(n));
                if l == ZN && r == ZN {
                    ZN
                } else if l == ZN {
                    r
                } else if r == ZN {
                    l
                } else {
                    self.nn(AND, l, r)
                }
            }
            _ => n,
        }
    }

    fn combination(&mut self, s: NodeId, t: NodeId) -> NodeId {
        let a = self.nonxt(s);
        let b = self.nonxt(t);
        if a != ZN && b != ZN {
            self.nn(OR, a, b)
        } else {
            self.truth()
        }
    }

    fn sametrans(&self, s: &Transition, t: &Transition) -> bool {
        s.name == t.name && self.isequal(s.cond, t.cond)
    }

    /// `unclutter`: simplify an AND-chain of literals containing `q && !q` to false.
    fn unclutter(&mut self, n: NodeId) -> NodeId {
        let Some(lits) = self.collect_and_literals(n) else {
            return n;
        };
        for (i, &v) in lits.iter().enumerate() {
            if self.ntyp(v) == NOT && self.ntyp(self.lft(v)) == PREDICATE {
                let w = self.sym(self.lft(v));
                for (j, &u) in lits.iter().enumerate() {
                    if i != j && self.ntyp(u) == PREDICATE && self.sym(u) == w {
                        return self.falsehood();
                    }
                }
            }
        }
        n
    }

    fn collect_and_literals(&self, n: NodeId) -> Option<Vec<NodeId>> {
        let is_lit = |s: &Self, x: NodeId| matches!(s.ntyp(x), PREDICATE | NEXT | NOT);
        let mut lits = Vec::new();
        let mut cur = n;
        loop {
            if self.ntyp(cur) == AND {
                let l = self.lft(cur);
                if !is_lit(self, l) {
                    return None;
                }
                lits.push(l);
                cur = self.rgt(cur);
            } else {
                if !is_lit(self, cur) {
                    return None;
                }
                lits.push(cur);
                break;
            }
        }
        Some(lits)
    }
}

/// A single-element obligation list, or empty when `id` is the null node.
/// `flatten` returns `ZN` for an empty list; this turns that back into the
/// `Vec<NodeId>` the [`Graph`] obligation fields hold.
fn obligation(id: NodeId) -> Vec<NodeId> {
    if id == ZN {
        vec![]
    } else {
        vec![id]
    }
}

/// `dupSlist`: dedup a name list, first-occurrence order reversed (C prepend).
fn dup_slist(s: &[String]) -> Vec<String> {
    let mut firsts: Vec<String> = Vec::new();
    for name in s {
        if !firsts.iter().any(|x| x == name) {
            firsts.push(name.clone());
        }
    }
    firsts.reverse();
    firsts
}

/// `catSlist(a, b)`: remove names in `a` from `b`, then concatenate per C.
fn cat_slist(a: &[String], b: &[String]) -> Vec<String> {
    let mut b: Vec<String> = b.iter().filter(|x| !a.contains(x)).cloned().collect();
    if a.is_empty() {
        return b;
    }
    if b.is_empty() {
        return a.to_vec();
    }
    if b.len() == 1 {
        b.extend_from_slice(a);
        b
    } else {
        let mut r = a.to_vec();
        r.extend(b);
        r
    }
}

/// Translate an LTL formula to a never claim via the faithful arena translator
/// (`spin -f` mode: unnamed `never  {`).
pub fn translate(formula: &str) -> Result<String, String> {
    translate_named(formula, "")
}

/// Translate to a **named** never claim (`spin -a`'s claim mode, `tl_main -c <name>`):
/// the output opens `never <name> {`. The caller passes the already-negated formula
/// `!(fm)` and the claim name, mirroring `ltl_list` (`Src/main.c:1217-1224`).
pub fn translate_claim(name: &str, formula: &str) -> Result<String, String> {
    translate_named(formula, name)
}

fn translate_named(formula: &str, claim_name: &str) -> Result<String, String> {
    let mut t = Tl::new();
    t.uform = formula.to_string();
    t.claim_name = claim_name.to_string();
    // The Err is C's `tl_non_fatal` BANNER (`tl_main.c:254-278`), not a bare message: when
    // `ltl_list` translates a claim (`main.c:1205` — i.e. under `-a`/`-d`/`-t`) a rejected
    // formula prints those three lines to stdout and `alldone(1)`s with no artifacts. The
    // caller reproduces that; a plain message could not.
    let p = t.parse_diag(formula).map_err(|e| tl_banner(formula, &e))?;
    t.trans(p);
    if t.too_many_untils {
        // C `Fatal`s during liveness; we discard the (now-irrelevant) output.
        return Err("too many Untils".into());
    }
    Ok(t.out)
}

/// Diagnostic context for the `tl_non_fatal` banner (`tl_main.c:254`): the message,
/// the caret column `cnt`, and `tl_yychar` (0 or -1 → no "saw '…'" suffix).
pub(crate) struct ParseErr {
    pub msg: String,
    pub cnt: usize,
    pub yychar: i32,
}

/// C's `tl_yychar` code for a scanned token — stored in `tl_yychar` and passed to
/// [`tl_explain`] for the banner's "saw '…'" suffix. Unrecognized chars carry their
/// own code (`Tok::Other`), and end-of-formula is C's `;` (`tl_lex.c:152`).
pub(crate) fn tok_code(t: &Tok) -> i32 {
    match t {
        Tok::True => TRUE as i32,
        Tok::False => FALSE as i32,
        Tok::Always => ALWAYS as i32,
        Tok::Eventually => EVENTUALLY as i32,
        Tok::Until => U_OPER as i32,
        Tok::Release => V_OPER as i32,
        Tok::Next => NEXT as i32,
        Tok::Not => NOT as i32,
        Tok::And => AND as i32,
        Tok::Or => OR as i32,
        Tok::Implies => IMPLIES as i32,
        Tok::Equiv => EQUIV as i32,
        Tok::Cexpr => CEXPR as i32,
        Tok::Ident(_) => PREDICATE as i32,
        Tok::LParen => '(' as i32,
        Tok::RParen => ')' as i32,
        Tok::Other(c) => *c as i32,
        Tok::Eof => ';' as i32,
    }
}

/// `tl_explain` (`tl_main.c:228`): the printable name of a token code. The default
/// arm mirrors C's `printf("%c", n)` — a raw char is shown as itself.
pub(crate) fn tl_explain(n: i32) -> String {
    match n {
        x if x == ALWAYS as i32 => "[]".to_string(),
        x if x == EVENTUALLY as i32 => "<>".to_string(),
        x if x == IMPLIES as i32 => "->".to_string(),
        x if x == EQUIV as i32 => "<->".to_string(),
        x if x == PREDICATE as i32 => "predicate".to_string(),
        x if x == OR as i32 => "||".to_string(),
        x if x == AND as i32 => "&&".to_string(),
        x if x == NOT as i32 => "!".to_string(),
        x if x == U_OPER as i32 => "U".to_string(),
        x if x == V_OPER as i32 => "V".to_string(),
        x if x == NEXT as i32 => "X".to_string(),
        x if x == CEXPR as i32 => "c_expr".to_string(),
        x if x == TRUE as i32 => "true".to_string(),
        x if x == FALSE as i32 => "false".to_string(),
        59 => "end of formula".to_string(), // ';'
        c => char::from_u32(c as u32)
            .map(|ch| ch.to_string())
            .unwrap_or_default(),
    }
}

/// Reproduce C's `tl_non_fatal` banner (`tl_main.c:254-278`), printed to stdout:
/// ```text
/// tl_spin: <msg>[, saw '<tl_explain(yychar)>']
/// tl_spin: <uform>
/// ---------<cnt dashes>^
/// ```
fn tl_banner(uform: &str, e: &ParseErr) -> String {
    let mut s = String::from("tl_spin: ");
    s.push_str(&e.msg);
    if e.yychar != -1 && e.yychar != 0 {
        s.push_str(", saw '");
        s.push_str(&tl_explain(e.yychar));
        s.push('\'');
    }
    s.push_str("\ntl_spin: ");
    s.push_str(uform);
    s.push_str("\n---------");
    for _ in 0..e.cnt {
        s.push('-');
    }
    s.push_str("^\n");
    s
}

/// The result of a standalone `spin -f`/`-F` translation (no model file): `text` is
/// written to stdout verbatim (never claim on success, error banner on failure) and
/// `errs` is the process exit code (C's `exit(tl_main(...))`).
pub struct TlF {
    pub text: String,
    pub errs: i32,
}

/// `spin -f "<formula>"` standalone (`main.c:1129` → `tl_main(2, {"-f", formula})`):
/// translate the LTL formula to a never claim. `raw` is the formula verbatim; tabs
/// and newlines fold to spaces to form `uform` (`tl_main.c:132-137`), which is what
/// the `/* … */` echo and the error caret line reproduce.
///
/// Byte-exact vs the oracle across the whole ASCII input domain (success + every
/// error banner + CRLF `-F` files). Documented residuals, all on NON-ASCII input
/// (pathological for LTL, out of scope) — C's scanner is byte-oriented (`char*`,
/// `tl_Getchar` returns a signed char) while this port is `char`/UTF-8-oriented:
///  - A byte ≥ 0x80 is negative in C, so `tl_lex`'s `if (c <= 0) Token(';')` treats
///    it as end-of-formula and `cnt`/`hasuform` count bytes; the port sees a Unicode
///    `char` (`Tok::Other`) and counts chars — so a non-ASCII char in a formula
///    diverges (e.g. `-f 'p ä'`).
///  - Non-UTF-8 argv makes the CLI's `std::env::args()` panic before reaching here
///    (a pre-existing E1 limitation affecting every flag, not just `-f`).
pub fn translate_f(raw: &str) -> TlF {
    let uform: String = raw
        .chars()
        .map(|c| if c == '\t' || c == '\n' { ' ' } else { c })
        .collect();
    // `tl_main.c:156`: an empty formula prints the `-f` usage and exits 1, BEFORE
    // any balancing/parsing (`hasuform == 0`).
    if uform.is_empty() {
        return TlF {
            text: "usage:\tspin [-v] [-n] -f formula\n\
                   \t-v verbose translation\n\
                   \t-n normalize tl formula and exit\n"
                .to_string(),
            errs: 1,
        };
    }
    let mut t = Tl::new();
    t.uform = uform.clone();
    t.claim_name = String::new();
    match t.parse_diag(&uform) {
        Ok(root) => {
            t.trans(root);
            if t.too_many_untils {
                // `tl_trans.c:198`: `Fatal("too many Untils")` → the banner at the
                // parse's end position (`cnt`/`yychar` left by the last token).
                let e = ParseErr {
                    msg: "too many Untils".to_string(),
                    cnt: t.cnt,
                    yychar: t.yychar,
                };
                return TlF {
                    text: tl_banner(&uform, &e),
                    errs: 1,
                };
            }
            TlF {
                text: t.out,
                errs: 0,
            }
        }
        Err(e) => TlF {
            text: tl_banner(&uform, &e),
            errs: 1,
        },
    }
}

#[cfg(test)]
mod tests {
    //! White-box tests of the internal node algebra. These build node trees
    //! *directly* in the arena (via `nn`/`nn_sym`), deliberately bypassing the
    //! lexer — recall that `(a || b)` lexes as a single atomic predicate, so the
    //! absorption/canonical rules below can only be exercised from real `OR`/`AND`
    //! nodes built by hand. End-to-end (oracle-matched) behavior is covered by
    //! the golden corpus and `tests/phase2.rs`.
    use super::*;

    /// A fresh predicate node named `name`.
    fn pred(tl: &mut Tl, name: &str) -> NodeId {
        let s = tl.lookup(name);
        tl.nn_sym(PREDICATE, s)
    }

    #[test]
    fn isequal_treats_and_or_as_unordered() {
        let mut tl = Tl::new();
        let (a, b, c) = (pred(&mut tl, "a"), pred(&mut tl, "b"), pred(&mut tl, "c"));
        let ab = tl.nn(AND, a, b);
        let ba = tl.nn(AND, b, a);
        assert!(tl.isequal(ab, ba), "a&&b == b&&a");
        let ac = tl.nn(AND, a, c);
        assert!(!tl.isequal(ab, ac), "a&&b != a&&c");
        // ismatch is order-SENSITIVE (used by the cache `same` short-circuit).
        assert!(!tl.ismatch(ab, ba), "ismatch is strict/ordered");
    }

    #[test]
    fn canonical_identities_and_dedup() {
        let mut tl = Tl::new();
        let (a, b) = (pred(&mut tl, "a"), pred(&mut tl, "b"));
        // a && a == a ; a && true == a ; a && false == false
        let aa = tl.nn(AND, a, a);
        let r = tl.rewrite(aa);
        assert!(tl.isequal(r, a));
        let t = tl.truth();
        let at = tl.nn(AND, a, t);
        let r = tl.rewrite(at);
        assert!(tl.isequal(r, a));
        let f = tl.falsehood();
        let af = tl.nn(AND, a, f);
        let r = tl.rewrite(af);
        assert_eq!(tl.ntyp(r), FALSE);
        // dual for OR: a || false == a ; b || true == true
        let f = tl.falsehood();
        let af = tl.nn(OR, a, f);
        let r = tl.rewrite(af);
        assert!(tl.isequal(r, a));
        let t = tl.truth();
        let at = tl.nn(OR, b, t);
        let r = tl.rewrite(at);
        assert_eq!(tl.ntyp(r), TRUE);
    }

    #[test]
    fn canonical_absorption() {
        let mut tl = Tl::new();
        let (a, b) = (pred(&mut tl, "a"), pred(&mut tl, "b"));
        // a && (a || b) == a
        let aorb = tl.nn(OR, a, b);
        let n = tl.nn(AND, a, aorb);
        let r = tl.rewrite(n);
        assert!(tl.isequal(r, a), "a && (a||b) == a");
        // a || (a && b) == a  (dual)
        let aandb = tl.nn(AND, a, b);
        let n = tl.nn(OR, a, aandb);
        let r = tl.rewrite(n);
        assert!(tl.isequal(r, a), "a || (a&&b) == a");
    }

    #[test]
    fn push_negation_dualities() {
        let mut tl = Tl::new();
        let (a, b) = (pred(&mut tl, "a"), pred(&mut tl, "b"));
        // !!a == a
        let na = tl.not(a);
        let nna = tl.not(na);
        assert!(tl.isequal(nna, a));
        // !(a && b) == !a || !b
        let ab = tl.nn(AND, a, b);
        let lhs = tl.not(ab);
        let na = tl.not(a);
        let nb = tl.not(b);
        let or = tl.nn(OR, na, nb);
        let rhs = tl.rewrite(or);
        assert!(tl.isequal(lhs, rhs), "!(a&&b) == !a||!b");
        // !true == false
        let t = tl.truth();
        let nt = tl.not(t);
        assert_eq!(tl.ntyp(nt), FALSE);
        // !X a == X !a
        let xa = tl.nn(NEXT, a, ZN);
        let nxa = tl.not(xa);
        assert_eq!(tl.ntyp(nxa), NEXT);
        assert_eq!(tl.ntyp(tl.lft(nxa)), NOT);
    }

    #[test]
    fn do_dump_prefix_form() {
        let mut tl = Tl::new();
        let a = pred(&mut tl, "a");
        // A predicate dumps to its own interned name.
        let s = tl.do_dump(a);
        assert_eq!(tl.sym_name(s), "a");
        // NOT a -> "!a" ; X a -> "Xa" (operator prefix, then operand).
        let na = tl.nn(NOT, a, ZN);
        let s = tl.do_dump(na);
        assert_eq!(tl.sym_name(s), "!a");
        let xa = tl.nn(NEXT, a, ZN);
        let s = tl.do_dump(xa);
        assert_eq!(tl.sym_name(s), "Xa");
    }

    #[test]
    fn twocases_combines_box_and_diamond() {
        let mut tl = Tl::new();
        let (a, b) = (pred(&mut tl, "a"), pred(&mut tl, "b"));
        // []a && []b  ==  [](a && b), i.e. (F V a) && (F V b) -> F V (a && b).
        let f1 = tl.falsehood();
        let ba = tl.nn(V_OPER, f1, a);
        let f2 = tl.falsehood();
        let bb = tl.nn(V_OPER, f2, b);
        let conj = tl.nn(AND, ba, bb);
        let r = tl.twocases(conj);
        assert_eq!(tl.ntyp(r), V_OPER);
        assert_eq!(tl.ntyp(tl.lft(r)), FALSE);
        assert_eq!(tl.ntyp(tl.rgt(r)), AND);
    }

    #[test]
    fn parser_until_binds_tighter_than_and() {
        let mut tl = Tl::new();
        // `p && q U r` parses as `p && (q U r)` (U is in the tighter prec level).
        let x = tl.parse("p && q U r").unwrap();
        let y = tl.parse("p && (q U r)").unwrap();
        assert!(tl.isequal(x, y));
        // and NOT as `(p && q) U r` — note `(p && q)` is a single atom anyway.
        let z = tl.parse("(p && q) U r").unwrap();
        assert!(!tl.isequal(x, z));
    }

    #[test]
    fn parser_paren_atom_vs_operator() {
        let mut tl = Tl::new();
        // Booleans inside parens stay a single atomic predicate.
        let atom = tl.parse("(p && q)").unwrap();
        assert_eq!(tl.ntyp(atom), PREDICATE);
        // Without parens it is a genuine conjunction node.
        let conj = tl.parse("p && q").unwrap();
        assert_eq!(tl.ntyp(conj), AND);
    }

    #[test]
    fn parser_factor_and_bin_simplifications() {
        let mut tl = Tl::new();
        // p U p == p ; p -> p == true ; X true == true.
        let n = tl.parse("p U p").unwrap();
        assert_eq!(tl.ntyp(n), PREDICATE);
        let n = tl.parse("p -> p").unwrap();
        assert_eq!(tl.ntyp(n), TRUE);
        let n = tl.parse("X true").unwrap();
        assert_eq!(tl.ntyp(n), TRUE);
        // [][]p == []p and <><>p == <>p (factor optimizations).
        let a = tl.parse("[][]p").unwrap();
        let b = tl.parse("[]p").unwrap();
        assert!(tl.isequal(a, b));
        let a = tl.parse("<><>p").unwrap();
        let b = tl.parse("<>p").unwrap();
        assert!(tl.isequal(a, b));
    }
}
