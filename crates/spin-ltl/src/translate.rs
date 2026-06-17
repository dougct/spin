//! LTL → never-claim translation: the GPVW tableau (`tl_trans.c`), Büchi
//! optimization + emission (`tl_buchi.c`), and the driver glue (`tl_main.c`).
//!
//! # What this does
//!
//! Given a normalized LTL formula (from [`crate::parser`], already simplified to
//! the leaf operators `PREDICATE/TRUE/FALSE/NOT/AND/OR/U/V/NEXT`), produce the
//! ProMeLa `never { ... }` claim that the C `spin -f` emits, **byte-for-byte**.
//!
//! # Algorithm (Gerth–Peled–Vardi–Wolper tableau)
//!
//! The translation builds a graph of *tableau nodes* ([`Graph`]), then converts
//! that graph into a Büchi automaton ([`State`]/[`Transition`]) and prints it.
//!
//! Each tableau node carries four obligation lists (the C `->nxt` chains, here
//! `Vec<Node>`):
//!   * `new`  — obligations still to be decomposed for the *current* time step,
//!   * `old`  — obligations already decomposed and committed to *now*,
//!   * `next` — obligations that must hold in the *successor* (the `X` part),
//!   * `incoming` — names of predecessor nodes (edges point here from there).
//!
//! [`Translator::trans`] drives the whole pipeline:
//!   1. [`twocases`] — pre-combine `[]a && []b == [](a&&b)` and `<>a || <>b ==
//!      <>(a||b)` (one structural pass).
//!   2. Seed one node whose `new` is the formula, `incoming = [init]`, and run
//!      the worklist: pop a node, [`Translator::expand_g`] it until its `new` is
//!      empty, at which point [`Translator::not_new`] either merges it into an
//!      existing node (same `old`/`next` signature) or records it.
//!   3. [`Translator::fixinit`] adds the distinguished `init` start node and
//!      turns each node's `incoming` list into the predecessors' `outgoing`.
//!   4. [`Translator::liveness`] colours nodes red/green per `U` sub-formula for
//!      the acceptance (Streett→Büchi) construction.
//!   5. [`Translator::mkbuchi`] walks the node graph and emits Büchi
//!      states/transitions ([`Translator::addtrans`]), then [`Translator::fsm_print`]
//!      optimizes (merge equivalent states/transitions) and writes the claim.
//!
//! # Faithfulness notes
//!
//! Correctness is judged ONLY by matching the frozen oracle, so every ordering,
//! list direction, and naming choice mirrors C exactly (see the per-function
//! comments — e.g. `nodes_set` is *prepended*, `addtrans`/`trans` lists are
//! prepended and printed in reverse). Heavy C global state and raw-pointer
//! graphs become one [`Translator`] with `Vec` lists and name-based lookup;
//! `releasenode` is handled by Rust ownership.
//!
//! Known gap (see `plans/codex-ltl-remaining.md`): C's pointer *sharing* plus
//! the `tl_cache.c` memoization can freeze a non-canonical intermediate AND/OR
//! shape during expansion, which our clone-based deterministic [`crate::norm`]
//! canonicalization does not reproduce. On rare deeply-nested formulas this
//! changes how many transient nodes [`Translator::not_new`] merges, yielding a
//! semantically-equivalent claim with different state numbering / disjunct order.

use crate::ast::{Node, NodeType};
use crate::norm::{anywhere, do_dump_opt, isequal};
use crate::parser::parse;
use crate::rewrite::{rewrite, right_linked};

/// Translate an LTL formula to a never claim, matching `spin -f <formula>`.
pub fn translate(formula: &str) -> Result<String, String> {
    // Reset the canonicalization cache so each translation is independent
    // (mirrors `ini_cache()` in tl_main.c). Must precede `parse`, which already
    // canonicalizes during simplification.
    crate::rewrite::ini_cache();
    let p = parse(formula)?;
    let mut t = Translator::new(formula);
    t.trans(p);
    Ok(t.out)
}

// ----- tableau graph node -----

#[derive(Default, Clone)]
struct Graph {
    name: String,
    incoming: Vec<String>,
    outgoing: Vec<String>,
    old: Vec<Node>,
    next: Vec<Node>,
    other: Vec<Node>,
    new: Vec<Node>,
    oldstring: String,
    nxtstring: String,
    isred: Vec<u8>,
    isgrn: Vec<u8>,
}

// ----- Büchi automaton -----

#[derive(Clone)]
struct Transition {
    name: String,
    cond: Option<Node>,
    redundant: bool,
    merged: bool,
    marked: bool,
}

#[derive(Clone)]
struct State {
    name: String,
    trans: Vec<Transition>,
    accepting: bool,
    redundant: bool,
    reachable: bool,
}

struct Translator {
    uform: String,
    out: String,
    nodes_set: Vec<Graph>,
    nodes_stack: Vec<Graph>,
    mapped: Vec<(String, String)>, // from-name -> to graph name
    state_cnt: usize,
    base: i32,
    max_red: i32,
    lab_cnt: i32,
    red_cnt: i32,
    total: i32,
    // Büchi
    never: Vec<State>,
    hitsall: bool,
    tcnt: i32,
}

impl Translator {
    fn new(uform: &str) -> Self {
        Translator {
            uform: uform.to_string(),
            out: String::new(),
            nodes_set: Vec::new(),
            nodes_stack: Vec::new(),
            mapped: Vec::new(),
            state_cnt: 0,
            base: 0,
            max_red: 0,
            lab_cnt: 0,
            red_cnt: 0,
            total: 0,
            never: Vec::new(),
            hitsall: false,
            tcnt: 0,
        }
    }

    fn emit(&mut self, s: &str) {
        self.out.push_str(s);
    }

    fn newname(&mut self) -> String {
        let s = format!("S{}", self.state_cnt);
        self.state_cnt += 1;
        s
    }

    // ----- tableau -----

    /// `ng`: make a new graph node and push it on the stack.
    fn ng(
        &mut self,
        name: Option<String>,
        incoming: &[String],
        isnew: &[Node],
        isold: &[Node],
        next: &[Node],
    ) {
        let mut g = Graph {
            name: name.unwrap_or_else(|| self.newname()),
            ..Graph::default()
        };
        g.incoming = dup_slist(incoming);
        if let Some(n) = flatten(isnew) {
            g.new = vec![n];
        }
        g.old = isold.to_vec(); // Duplicate: list copy (not flattened)
        if let Some(n) = flatten(next) {
            g.next = vec![n];
        }
        self.nodes_stack.push(g);
    }

    /// `expand_g`: GPVW expansion of one popped graph node.
    fn expand_g(&mut self, mut g: Graph) {
        if g.new.is_empty() {
            // not_new adds g to nodes_set (prepended) when it is genuinely new.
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

        // AND at the front: replace it with its (right-linked) operands.
        if g.new[0].ntyp == NodeType::And {
            let and = g.new.remove(0);
            let (l, r) = (*and.lft.expect("and lft"), *and.rgt.expect("and rgt"));
            g.new.insert(0, r);
            g.new.insert(0, l);
            self.nodes_stack.push(g);
            return;
        }

        let now = g.new.remove(0);

        // Append `now` to Old unless redundant (Canonical dedups anyway, so this
        // is a faithfulness detail: C skips the check on the last Old element).
        if now.ntyp != NodeType::True {
            let mut found = false;
            if !g.old.is_empty() {
                let last = g.old.len() - 1;
                for o in &g.old[..last] {
                    if isequal(Some(&now), Some(o)) {
                        found = true;
                        break;
                    }
                }
            }
            if !found {
                g.old.push(now.clone());
            }
        }

        match now.ntyp {
            NodeType::False | NodeType::True | NodeType::Pred | NodeType::Not | NodeType::Cexpr => {
                self.nodes_stack.push(g);
            }
            NodeType::Release => {
                // now = p V q : g gets (p, q) now; new node gets q now, (pVq) next.
                let p = (*now.lft.clone().expect("V lft")).clone();
                let q = (*now.rgt.clone().expect("V rgt")).clone();
                let rest_new = g.new.clone();
                let rest_next = g.next.clone();

                let mut n1 = vec![q.clone()];
                n1.extend(rest_new.clone());
                let mut nx = vec![now.clone()];
                nx.extend(rest_next);

                let mut n2 = vec![p, q];
                n2.extend(rest_new);
                g.new = flatten(&n2).into_iter().collect();

                let inc = g.incoming.clone();
                let old = g.old.clone();
                self.nodes_stack.push(g);
                self.ng(None, &inc, &n1, &old, &nx);
            }
            NodeType::Until => {
                // now = p U q : new node gets p now, (pUq) next; g gets q now.
                let p = (*now.lft.clone().expect("U lft")).clone();
                let q = (*now.rgt.clone().expect("U rgt")).clone();
                let rest_new = g.new.clone();
                let rest_next = g.next.clone();

                let mut nx = vec![now.clone()];
                nx.extend(rest_next);
                let mut n1 = vec![p];
                n1.extend(rest_new.clone());
                let mut n2 = vec![q];
                n2.extend(rest_new);

                let inc = g.incoming.clone();
                let old = g.old.clone();
                self.ng(None, &inc, &n1, &old, &nx);
                g.new = flatten(&n2).into_iter().collect();
                self.nodes_stack.push(g);
            }
            NodeType::Or => {
                // now = p || q : new node gets p now; g gets q now. Same Next.
                let p = (*now.lft.clone().expect("or lft")).clone();
                let q = (*now.rgt.clone().expect("or rgt")).clone();
                let rest_new = g.new.clone();
                let rest_next = g.next.clone();

                let mut n1 = vec![p];
                n1.extend(rest_new.clone());
                let mut n2 = vec![q];
                n2.extend(rest_new);

                let inc = g.incoming.clone();
                let old = g.old.clone();
                self.ng(None, &inc, &n1, &old, &rest_next);
                g.new = flatten(&n2).into_iter().collect();
                self.nodes_stack.push(g);
            }
            NodeType::Next => {
                // now = X p : add p to Next.
                let p = (*now.lft.expect("X lft")).clone();
                g.next.insert(0, p);
                self.nodes_stack.push(g);
            }
            _ => {
                self.nodes_stack.push(g);
            }
        }
    }

    /// `not_new`: has this completed node already been seen? If so, merge and
    /// return true; otherwise record it in `nodes_set` and return false.
    fn not_new(&mut self, g: &mut Graph) -> bool {
        let folded = flatten(&g.old);
        g.other = g.old.clone();
        g.old = folded.clone().into_iter().collect();
        g.oldstring = do_dump_opt(folded.as_ref());

        let nxt = flatten(&g.next);
        g.nxtstring = do_dump_opt(nxt.as_ref());

        for i in 0..self.nodes_set.len() {
            if self.nodes_set[i].oldstring != g.oldstring
                || self.nodes_set[i].nxtstring != g.nxtstring
            {
                continue;
            }
            // Match: merge incoming and Other into the existing node, map name.
            if !g.incoming.is_empty() {
                let merged = cat_slist(&g.incoming, &self.nodes_set[i].incoming);
                self.nodes_set[i].incoming = merged;
            }
            for n2 in &g.other {
                let present = self.nodes_set[i]
                    .other
                    .iter()
                    .any(|n1| isequal(Some(n1), Some(n2)));
                if !present {
                    self.nodes_set[i].other.insert(0, n2.clone());
                }
            }
            self.mapped
                .push((g.name.clone(), self.nodes_set[i].name.clone()));
            return true;
        }

        self.base += 1;
        self.nodes_set.insert(0, g.clone()); // C prepends: g->nxt = Nodes_Set
        false
    }

    /// `fixinit`: add the `init` start node and build outgoing edges.
    fn fixinit(&mut self, orig: Node) {
        self.ng(Some("init".to_string()), &[], &[], &[], &[]);
        if let Some(mut p1) = self.nodes_stack.pop() {
            p1.other = vec![orig.clone()];
            p1.old = vec![orig];
            self.nodes_set.insert(0, p1); // C prepends the init node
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
    //
    // Each `U` (until) sub-formula is an "eventuality" that must eventually be
    // discharged, so it needs a Büchi acceptance class. `liveness` walks the
    // original formula assigning each `U` a class number (`red_cnt`), and for
    // each class colours the graph nodes:
    //   * RED   (`isred`) — nodes whose obligations still owe this `U` (the `U`
    //                       itself is pending in them),
    //   * GREEN (`isgrn`) — nodes that discharge it (its right-hand side holds).
    // `mkbuchi`/`set_prefix` later turn these colours into the `accept_`/`T<n>_`
    // state prefixes (the Streett→Büchi "counting" construction).

    /// `liveness`: assign an acceptance class to every `U` and colour the graph.
    fn liveness(&mut self, n: &Node) {
        match n.ntyp {
            NodeType::Next => self.liveness(n.left()),
            NodeType::Until => {
                self.red_cnt += 1; // new acceptance class for this eventuality
                self.mk_red(n); // nodes still owing this U
                self.mk_grn(n.right()); // nodes discharging it
                self.liveness(n.left());
                self.liveness(n.right());
            }
            NodeType::Release | NodeType::Or | NodeType::And => {
                self.liveness(n.left());
                self.liveness(n.right());
            }
            _ => {}
        }
    }

    /// `mk_red`: tag every outgoing node whose `Other` obligations still contain
    /// `n` (the pending `U`) with the current acceptance class. Note: uses
    /// `right_linked` (NOT full `rewrite`), matching tl_trans.c — the clause
    /// search compares against un-canonicalized obligations.
    fn mk_red(&mut self, n: &Node) {
        let n = right_linked(n.clone());
        for i in 0..self.nodes_set.len() {
            if !self.nodes_set[i].outgoing.is_empty()
                && has_clause(NodeType::True /*tok 0*/, &self.nodes_set[i], &n, true)
            {
                let rc = self.red_cnt as u8;
                self.nodes_set[i].isred.push(rc);
                self.lab_cnt += 1;
                self.max_red = self.red_cnt;
            }
        }
    }

    fn mk_grn(&mut self, n: &Node) {
        let mut cur = right_linked(n.clone());
        loop {
            for i in 0..self.nodes_set.len() {
                if !self.nodes_set[i].outgoing.is_empty()
                    && has_clause(NodeType::And, &self.nodes_set[i], &cur, false)
                {
                    let rc = self.red_cnt as u8;
                    self.nodes_set[i].isgrn.push(rc);
                    self.lab_cnt += 1;
                }
            }
            if cur.ntyp == NodeType::Until {
                cur = (*cur.rgt.expect("U rgt")).clone();
                continue;
            }
            break;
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
            self.addtrans(curnm, Some(Node::falsehood()), "accept_all");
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
            let cond = self.nodes_set[r_idx].old.first().cloned();
            self.addtrans(curnm, cond, &nwnm);
        }
    }

    /// `set_prefix`: choose a target state's name prefix in the Streett→Büchi
    /// "counting" construction. A run cycles through acceptance classes `0..Max_Red`;
    /// `count` is the class this state is currently waiting on. The prefix encodes
    /// the next class still owed:
    ///   * no eventualities at all  -> `accept` (everything is accepting),
    ///   * already past the last class (`count >= Max_Red`) -> `T0` (wrap to 0),
    ///   * otherwise advance by [`choueka`] over the classes the target already
    ///     satisfies; if that reaches the last class -> `accept`, else `T<n>`.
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

    /// `choueka`: from class `count`, count how many consecutive classes the
    /// target node `p` already discharges (GREEN, or simply not RED) — i.e. how
    /// far the run's class counter can advance in one hop. Stops at the first
    /// class the node still owes (RED and not GREEN).
    fn choueka(&self, p: usize, count: i32) -> i32 {
        let g = &self.nodes_set[p];
        let mut incr_cnt = 0;
        for j in count..=self.max_red {
            let jb = j as u8;
            let mut delta = g.isgrn.contains(&jb);
            if delta {
                incr_cnt += 1;
                continue;
            }
            delta = g.isred.contains(&jb);
            if delta {
                break;
            }
            incr_cnt += 1;
        }
        incr_cnt
    }

    fn trans(&mut self, p: Node) {
        let p = twocases(p);
        let op = p.clone();
        self.ng(None, &["init".to_string()], &[p], &[], &[]);
        while let Some(g) = self.nodes_stack.pop() {
            self.expand_g(g);
        }
        self.fixinit(op.clone());
        if let Some(fl) = flatten(&[op]) {
            self.liveness(&fl);
        }
        self.mkbuchi();
    }
}

// ----- free functions -----

/// `flatten`: AND-fold a list of obligations and `rewrite` (Canonical sorts, so
/// the fold order does not matter). Empty list -> None.
fn flatten(list: &[Node]) -> Option<Node> {
    let mut z: Option<Node> = None;
    for q in list {
        let r = q.clone();
        z = Some(match z {
            None => r,
            Some(z) => Node::bin(NodeType::And, r, z),
        });
    }
    z.map(rewrite)
}

/// `dupSlist`: dedup a name list, preserving first-occurrence order reversed
/// (matching C's prepend-build).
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

/// `catSlist(a, b)`: remove names in `a` from `b`, then concatenate per C's
/// (asymmetric) rules.
fn cat_slist(a: &[String], b: &[String]) -> Vec<String> {
    let mut b: Vec<String> = b.iter().filter(|x| !a.contains(x)).cloned().collect();
    if a.is_empty() {
        return b;
    }
    if b.is_empty() {
        return a.to_vec();
    }
    if b.len() == 1 {
        // b single: [b0, a...]
        b.extend_from_slice(a);
        b
    } else {
        // b multi: [a..., b...]
        let mut r = a.to_vec();
        r.extend(b);
        r
    }
}

/// `has_clause`: does obligation `n` (or its AND/OR structure) appear among the
/// `Other` obligations of graph `p`? `tok` selects AND/OR; `red` uses tok 0.
fn has_clause(tok: NodeType, p: &Graph, n: &Node, red: bool) -> bool {
    match n.ntyp {
        NodeType::And => has_clause(tok, p, n.left(), red) && has_clause(tok, p, n.right(), red),
        NodeType::Or => has_clause(tok, p, n.left(), red) || has_clause(tok, p, n.right(), red),
        _ => {
            let search_tok = if red {
                NodeType::True /* tok 0 -> any_term */
            } else {
                tok
            };
            for q in &p.other {
                let qq = right_linked(q.clone());
                if anywhere(search_tok, n, Some(&qq)) {
                    return true;
                }
            }
            false
        }
    }
}

// ----- Büchi emission + optimization (tl_buchi.c) -----

impl Translator {
    /// `addtrans`: add a transition from `from` to `to` with condition `op`
    /// (pruned of temporal operators, then rewritten).
    fn addtrans(&mut self, from: &str, op: Option<Node>, to: &str) {
        let cond = op.and_then(prune).map(rewrite);
        let t = Transition {
            name: to.to_string(),
            cond,
            redundant: false,
            merged: false,
            marked: false,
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
                if sametrans(s, t) {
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
            let found = a.trans.iter().any(|t| !t.redundant && sametrans(s, t));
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
                    let scond = self.never[bi].trans[si].cond.clone();
                    let tcond = self.never[bi].trans[ti].cond.clone();
                    let nc = match (scond, tcond) {
                        (Some(s), Some(t)) => combination(&s, &t),
                        _ => Node::truth(),
                    };
                    self.never[bi].trans[ti].cond = Some(rewrite(nc));
                    self.never[bi].trans[ti].merged = true;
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
                if isequal(s.cond.as_ref(), t.cond.as_ref()) {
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
                if isequal(s.cond.as_ref(), t.cond.as_ref()) {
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
                let cond = self.never[pi].trans[si].cond.clone();
                let new_cond = cond.map(unclutter);
                let is_false = new_cond
                    .as_ref()
                    .map(|c| c.ntyp == NodeType::False)
                    .unwrap_or(false);
                self.never[pi].trans[si].cond = new_cond;
                if is_false && (si != 0 || n > 1) {
                    self.never[pi].trans[si].redundant = true;
                }
            }
        }
    }

    fn dump(&mut self, n: &Node) {
        match n.ntyp {
            NodeType::Or => {
                self.emit("(");
                self.dump(n.left());
                self.emit(" || ");
                self.dump(n.right());
                self.emit(")");
            }
            NodeType::And => {
                self.emit("(");
                self.dump(n.left());
                self.emit(" && ");
                self.dump(n.right());
                self.emit(")");
            }
            NodeType::Until => {
                self.emit("(");
                self.dump(n.left());
                self.emit(" U ");
                self.dump(n.right());
                self.emit(")");
            }
            NodeType::Release => {
                self.emit("(");
                self.dump(n.left());
                self.emit(" V ");
                self.dump(n.right());
                self.emit(")");
            }
            NodeType::Next => {
                self.emit("X");
                self.emit(" (");
                self.dump(n.left());
                self.emit(")");
            }
            NodeType::Not => {
                self.emit("!");
                self.emit(" (");
                self.dump(n.left());
                self.emit(")");
            }
            NodeType::False => self.emit("false"),
            NodeType::True => self.emit("true"),
            NodeType::Pred => {
                let name = n.sym.clone().unwrap_or_default();
                self.emit(&format!("({name})"));
            }
            NodeType::Cexpr => {
                self.emit("c_expr");
                self.emit(" {");
                self.dump(n.left());
                self.emit("}");
            }
            _ => {}
        }
    }

    /// `dump_cond`: write a transition guard; returns whether nothing was
    /// emitted yet (`first`). The caller emits "1" if so.
    fn dump_cond(&mut self, pp: Option<&Node>, r: &Node, first: bool) -> bool {
        let Some(pp) = pp else {
            return first;
        };
        let q = rewrite(pp.clone());
        match q.ntyp {
            NodeType::Cexpr => {
                if !first {
                    self.emit(" && ");
                }
                self.emit("c_expr { ");
                self.dump_cond(q.lft.as_deref(), r, true);
                self.emit(" } ");
                false
            }
            NodeType::Pred | NodeType::Not | NodeType::False => {
                if !first {
                    self.emit(" && ");
                }
                self.dump(&q);
                false
            }
            NodeType::Or => {
                if !first {
                    self.emit(" && ");
                }
                self.emit("((");
                let mut frst = self.dump_cond(q.lft.as_deref(), r, true);
                if !frst {
                    self.emit(") || (");
                } else if only_nxt(q.left()) {
                    self.emit("1))");
                    return false;
                }
                frst = self.dump_cond(q.rgt.as_deref(), r, true);
                if frst {
                    if only_nxt(q.right()) {
                        self.emit("1");
                    } else {
                        self.emit("0");
                    }
                    frst = false;
                }
                self.emit("))");
                frst
            }
            NodeType::Release if !anywhere(NodeType::And, q.right(), Some(r)) => {
                self.dump_cond(q.rgt.as_deref(), r, first)
            }
            NodeType::And => {
                let frst = self.dump_cond(q.lft.as_deref(), r, first);
                self.dump_cond(q.rgt.as_deref(), r, frst)
            }
            _ => first,
        }
    }

    fn rev_trans(&mut self, trans: &[Transition]) {
        for t in trans.iter().rev() {
            if t.redundant {
                continue;
            }
            if t.name == "accept_all" {
                self.emit("\t:: atomic { (");
                let cond = t.cond.clone();
                if self.dump_cond(cond.as_ref(), cond.as_ref().unwrap_or(&Node::truth()), true) {
                    self.emit("1");
                }
                self.emit(") -> assert(!(");
                if self.dump_cond(cond.as_ref(), cond.as_ref().unwrap_or(&Node::truth()), true) {
                    self.emit("1");
                }
                self.emit(")) }\n");
            } else {
                self.emit("\t:: (");
                let cond = t.cond.clone();
                if self.dump_cond(cond.as_ref(), cond.as_ref().unwrap_or(&Node::truth()), true) {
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
        self.total += 1;
    }

    /// `fsm_print`: optimize the Büchi automaton and emit the `never` claim.
    /// The optimization order mirrors tl_buchi.c exactly (it affects output):
    ///   1. `clutter` — drop contradictory transitions (`q && !q`); `T0_init`
    ///      becomes accepting when there are no eventualities (`Max_Red == 0`).
    ///   2. `mergestates(0)` — collapse structurally-identical states.
    ///   3. print the header `never  {    /* <formula> */`.
    ///   4. fixpoint loop: re-mark reachable (`Dfs`), `mergetrans` (OR-combine
    ///      transitions to the same target), `mergestates(1)` — until stable.
    ///   5. `buckyballs` — merge mutually-pointing / shared-exit states.
    ///   6. emit `accept_init`, the init state first, then the rest; finally the
    ///      `accept_all` sink if any transition reaches it.
    fn fsm_print(&mut self) {
        self.clutter(); // tl_clutter == 1 for `spin -f`
        if let Some(bi) = self.findstate("T0_init") {
            if self.max_red == 0 {
                self.never[bi].accepting = true;
            }
        }
        self.mergestates(0);

        self.emit("never  {    /* ");
        let uform = self.uform.clone();
        self.emit(&uform);
        self.emit(" */\n");

        // Fixpoint: merging transitions can make more states equivalent, and
        // vice versa, so repeat until mergestates finds nothing.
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
}

/// `Prune`: drop temporal operators (`U`/`V` -> None), keeping the immediate
/// (now) part of a condition. `X`, predicates, `!`, `c_expr` are kept.
fn prune(p: Node) -> Option<Node> {
    match p.ntyp {
        NodeType::Pred
        | NodeType::Not
        | NodeType::False
        | NodeType::True
        | NodeType::Next
        | NodeType::Cexpr => Some(p),
        NodeType::Or => {
            let l = prune(*p.lft.expect("or lft"))?;
            let r = prune(*p.rgt.expect("or rgt"))?;
            Some(Node::bin(NodeType::Or, l, r))
        }
        NodeType::And => {
            let l = prune(*p.lft.expect("and lft"));
            match l {
                None => prune(*p.rgt.expect("and rgt")),
                Some(l) => match prune(*p.rgt.expect("and rgt")) {
                    None => Some(l),
                    Some(r) => Some(Node::bin(NodeType::And, l, r)),
                },
            }
        }
        _ => None,
    }
}

/// `only_nxt`: is `n` built solely from `X(...)` under AND/OR?
fn only_nxt(n: &Node) -> bool {
    match n.ntyp {
        NodeType::Next => true,
        NodeType::Or | NodeType::And => only_nxt(n.right()) && only_nxt(n.left()),
        _ => false,
    }
}

/// `nonxt`: remove `X`/`U`/`V` subterms (they become `true`) from a condition.
fn nonxt(n: Node) -> Option<Node> {
    match n.ntyp {
        NodeType::Until | NodeType::Release | NodeType::Next => None,
        NodeType::Or => {
            let l = nonxt(*n.lft.expect("or lft"));
            let r = nonxt(*n.rgt.expect("or rgt"));
            match (l, r) {
                (Some(l), Some(r)) => Some(Node::bin(NodeType::Or, l, r)),
                _ => Some(Node::truth()),
            }
        }
        NodeType::And => {
            let l = nonxt(*n.lft.expect("and lft"));
            let r = nonxt(*n.rgt.expect("and rgt"));
            match (l, r) {
                (None, None) => None,
                (None, Some(r)) => Some(r),
                (Some(l), None) => Some(l),
                (Some(l), Some(r)) => Some(Node::bin(NodeType::And, l, r)),
            }
        }
        _ => Some(n),
    }
}

fn combination(s: &Node, t: &Node) -> Node {
    match (nonxt(s.clone()), nonxt(t.clone())) {
        (Some(a), Some(b)) => Node::bin(NodeType::Or, a, b),
        _ => Node::truth(),
    }
}

fn sametrans(s: &Transition, t: &Transition) -> bool {
    s.name == t.name && isequal(s.cond.as_ref(), t.cond.as_ref())
}

/// `unclutter`: simplify an AND-chain of literals containing `q && !q` to false.
fn unclutter(n: Node) -> Node {
    let Some(lits) = collect_and_literals(&n) else {
        return n;
    };
    for (i, v) in lits.iter().enumerate() {
        if v.ntyp == NodeType::Not && v.left().ntyp == NodeType::Pred {
            let w = v.left().sym.clone();
            for (j, u) in lits.iter().enumerate() {
                if i != j && u.ntyp == NodeType::Pred && u.sym == w {
                    return Node::falsehood();
                }
            }
        }
    }
    n
}

/// Collect the literals of a right-linked AND chain, or `None` if it is not such
/// a chain of `PREDICATE`/`NEXT`/`NOT` literals.
fn collect_and_literals(n: &Node) -> Option<Vec<Node>> {
    fn is_lit(n: &Node) -> bool {
        matches!(n.ntyp, NodeType::Pred | NodeType::Next | NodeType::Not)
    }
    let mut lits = Vec::new();
    let mut cur = n;
    loop {
        if cur.ntyp == NodeType::And {
            let l = cur.left();
            if !is_lit(l) {
                return None;
            }
            lits.push(l.clone());
            cur = cur.right();
        } else {
            if !is_lit(cur) {
                return None;
            }
            lits.push(cur.clone());
            break;
        }
    }
    Some(lits)
}

/// `twocases`: `[]a && []b == [](a && b)`; `<>a || <>b == <>(a || b)`.
fn twocases(mut p: Node) -> Node {
    match p.ntyp {
        NodeType::And | NodeType::Or | NodeType::Until | NodeType::Release => {
            p.lft = p.lft.map(|n| Box::new(twocases(*n)));
            p.rgt = p.rgt.map(|n| Box::new(twocases(*n)));
        }
        NodeType::Next | NodeType::Not => {
            p.lft = p.lft.map(|n| Box::new(twocases(*n)));
        }
        _ => {}
    }
    let is_always = |n: &Node| n.ntyp == NodeType::Release && n.left().ntyp == NodeType::False;
    let is_eventually = |n: &Node| n.ntyp == NodeType::Until && n.left().ntyp == NodeType::True;
    if p.ntyp == NodeType::And && is_always(p.left()) && is_always(p.right()) {
        let a = p.lft.unwrap().rgt.unwrap();
        let b = p.rgt.unwrap().rgt.unwrap();
        Node::bin(
            NodeType::Release,
            Node::falsehood(),
            Node::bin(NodeType::And, *a, *b),
        )
    } else if p.ntyp == NodeType::Or && is_eventually(p.left()) && is_eventually(p.right()) {
        let a = p.lft.unwrap().rgt.unwrap();
        let b = p.rgt.unwrap().rgt.unwrap();
        Node::bin(
            NodeType::Until,
            Node::truth(),
            Node::bin(NodeType::Or, *a, *b),
        )
    } else {
        p
    }
}
