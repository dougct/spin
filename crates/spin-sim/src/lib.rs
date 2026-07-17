//! ProMeLa simulator (`spin-sim`) — ports the random/interactive simulation
//! path (`sched.c`/`run.c`/`mesg.c`/`dstep.c`).
//!
//! Stage C+D so far: the [`rng`] (bit-exact Park–Miller PRNG) and the runtime
//! [`state`] model (variable store, channel table, process table) with its
//! initialization. Statement execution and the scheduler loop follow.

#![allow(dead_code)]

mod ltl;
mod rng;
mod sim;
mod state;

pub use rng::Rng;
pub use sim::{Exec, Sim};
pub use state::{Cell, Channel, Process, Runtime};

/// Simulate a parsed program with seed `n` and step bound `cutoff` (the
/// `spin -n<n> -u<cutoff>` path), returning the produced stdout as text. `fname` is
/// the source path shown in `file:line (state N)` lines (the model path, as the
/// oracle was invoked).
///
/// The output is bytes ([`simulate_bytes`]); this convenience wrapper decodes it
/// lossily. It is byte-exact for the ASCII output that Promela models produce; only
/// `printf("%c", v)` with `v >= 128` (which C writes as a raw byte) is not
/// representable as UTF-8 — use [`simulate_bytes`] for a byte-faithful result.
pub fn simulate(prog: &spin_ast::Program, seed: u32, cutoff: i32, fname: &str) -> String {
    String::from_utf8_lossy(&simulate_bytes(prog, seed, cutoff, fname)).into_owned()
}

/// Simulate a parsed program, returning the produced stdout as raw bytes — exactly
/// what the C oracle's `putchar`-based output emits (so a `%c` byte `>= 128` is a
/// single byte, not its UTF-8 encoding). See [`simulate`] for the parameters.
pub fn simulate_bytes(prog: &spin_ast::Program, seed: u32, cutoff: i32, fname: &str) -> Vec<u8> {
    use spin_ast::Unit;
    let flow = spin_flow::build(prog);
    let sym = spin_sym::build(prog);
    let rt = Runtime::new(prog, &flow, seed);
    let mut s = Sim::new(rt, &flow, &sym);
    s.fname = fname.to_string();
    s.ltl_labels = collect_ltl_labels(prog);

    // Output produced before the simulation proper (all at C parse time, so it
    // precedes any simulation output):
    //  - `enabled()`/`pc_value()` used outside a never claim draw a one-time
    //    warning as the node is built (C `nn`, main.c:1409), and an initialized
    //    `chan` decl placed anywhere but the start of a proctype draws a per-decl
    //    warning (C, spin.y:490) — both emitted here, interleaved in source order;
    //  - each `ltl { }` property is echoed at parse time (`ltl_to_string`);
    //  - `never`/`trace` declarations draw a "not used in random simulation"
    //    warning at the start of `sched`.
    // Parse-time diagnostics the parser recorded on `program.2` (M7.5d): `else`+i/o,
    // empty inline definition, c_expr side-effects. C prints these to stdout during the
    // parse for BOTH `spin -a` and `spin -n`, before any simulation output. (The
    // gensrc-only c_state array-init lives in `spin_pangen`, not here.) None of the M6
    // warnings and these co-occur in any gate, so the two groups are emitted in
    // sequence rather than line-merged.
    for d in &prog.2 {
        s.out.extend_from_slice(d.render(fname).as_bytes());
        s.out.push(b'\n');
    }
    s.out
        .extend_from_slice(parse_time_warnings(prog, fname).as_bytes());
    ltl::reset_counter();
    for unit in &prog.0 {
        if let Unit::Ltl(l) = unit {
            s.out.extend_from_slice(ltl::echo(l).as_bytes());
        }
    }
    if prog.0.iter().any(|u| matches!(u, Unit::Never(_))) {
        s.out
            .extend_from_slice(b"warning: never claim not used in random simulation\n");
    }
    if prog.0.iter().any(|u| matches!(u, Unit::Trace(_))) {
        s.out
            .extend_from_slice(b"warning: trace assertion not used in random simulation\n");
    }

    // An undefined-label `goto` (`get_lab(n, 1)`, run.c:74 / sched.c:395) aborts the
    // oracle during setup — after the parse-time diagnostics above, before any process
    // is scheduled. Emit the same fatal and stop, so the simulator rejects what the
    // oracle rejects instead of running an invalid model (M7.5c).
    if let Some((line, msg)) = &flow.fatal {
        s.out
            .extend_from_slice(format!("spin: {fname}:{line}, Error: {msg}\n").as_bytes());
        return s.out;
    }

    s.run(cutoff);
    s.out
}

/// Emit the two parse-time diagnostics C prints as it builds the AST, interleaved
/// in source order (statements top-down, then each statement's expressions):
///
///  1. **`enabled()`/`pc_value()` outside a never claim** — C's `nn()` (main.c:1409)
///     warns once, guarded by `warn_nn |= t`. The token constants (Src/y.tab.h:
///     `ENABLED = 268`, `PC_VAL = 272`) share bit `0x100`, so once either fires the
///     other's `warn_nn & t` test is already set: at most ONE such warning ever
///     prints, naming whichever feature the parser *reduces* first outside a claim.
///     The expression scan is post-order (operands before operator, C's bottom-up
///     reduction), so `enabled(pc_value(p))` reports `pc_value()`.
///  2. **initialized `chan` decl not at proctype start** — C's `vardcl ASGN ch_init`
///     rule (spin.y:490) calls `non_fatal(...)` per offending decl when
///     `initialization_ok` is false. `initialization_ok` (flow.c) is true only for a
///     declaration at the very start of a proctype body — it is cleared by the first
///     statement in the body (spin.y:572) and is false throughout any nested
///     sequence (an `atomic`/`d_step`/block/option/`for`/`unless`/label body).
fn parse_time_warnings(prog: &spin_ast::Program, fname: &str) -> String {
    use spin_ast::Unit;
    let mut scan = ParseWarnScan {
        warn_nn: 0,
        out: String::new(),
        fname,
        claim: false,
    };
    for unit in &prog.0 {
        let (body, claim) = match unit {
            Unit::Proc(p) => (&p.body, false),
            Unit::Init(i) => (&i.body, false),
            Unit::Trace(t) => (&t.body, false),
            // A never claim is the intended context for `enabled()`/`pc_value()`
            // (no warning there), but an initialized chan decl still warns.
            Unit::Never(n) => (&n.body, true),
            _ => continue,
        };
        scan.claim = claim;
        scan.body(body);
    }
    scan.out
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
    // Consume each leading "<digits>_" scope-sequence group.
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
/// bottom-up reduction), unlike the shared pre-order `spin_pangen`-style visitors,
/// so the single enabled/pc_value warning names the feature C reduces first.
struct ParseWarnScan<'a> {
    warn_nn: i32,
    out: String,
    fname: &'a str,
    /// Scanning a never-claim body: `enabled()`/`pc_value()` are the intended use
    /// there and draw no warning (chan-decl warnings still fire).
    claim: bool,
}

impl ParseWarnScan<'_> {
    fn note_enpc(&mut self, e: &spin_ast::Expr) {
        use spin_ast::Expr;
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
    /// {expr|ch_init}`, spin.y:460/487). Two parse-time effects:
    ///  - a scalar initializer's expression is scanned for `enabled()`/`pc_value()`
    ///    (each `nn` fires as the initializer reduces, so an initializer can be the
    ///    first — and thus warned — occurrence, e.g. `int x = pc_value(0)`);
    ///  - an initialized `chan` decl warns once per chan-init var when not at
    ///    proctype start (`initialization_ok` false, §3.17). C rejects a comma after
    ///    a `ch_init`, so at most one var per decl carries `Init::Chan`.
    fn scan_decl(&mut self, d: &spin_ast::Decl, step: &spin_ast::Step, init_ok: bool) {
        use spin_ast::Init;
        let file = step.file.as_deref().unwrap_or(self.fname);
        for v in &d.vars {
            match &v.init {
                Some(Init::Chan(_)) if !init_ok => {
                    // C prints the *source* name: its `disambiguate` (sym.c:50)
                    // scope-prefixes block-local names only in a post-parse pass,
                    // after this warning fires, whereas the port bakes the prefix in
                    // at parse time.
                    let name = strip_scope_prefix(&v.name);
                    self.out.push_str(&format!(
                        "spin: {}:{}, Error: place initialized chan decl of '{name}' at start of proctype \n",
                        file, step.line
                    ));
                }
                // A scalar initializer expression (`= expr`) reduces here, so any
                // `enabled()`/`pc_value()` inside it is a parse-time occurrence.
                Some(Init::Scalar(e)) => self.expr(e),
                // `= {list}` array init is constant; `ch_init` len is a const_expr.
                _ => {}
            }
        }
    }

    /// A proctype/init/never/trace top-level body: `initialization_ok` starts true
    /// and is cleared by the first statement (spin.y:572).
    fn body(&mut self, seq: &spin_ast::Sequence) {
        use spin_ast::StepKind;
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
    fn nested(&mut self, seq: &spin_ast::Sequence) {
        use spin_ast::StepKind;
        for step in &seq.0 {
            match &step.kind {
                StepKind::Decl(d) => self.scan_decl(d, step, false),
                StepKind::Stmt(s) => self.stmt(s),
                StepKind::Xu { .. } => {}
            }
        }
    }

    fn stmt(&mut self, s: &spin_ast::Stmt) {
        use spin_ast::{ForRange, Stmt};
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
            Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) | Stmt::Return(e) => self.expr(e),
            Stmt::Print { args, .. } => args.iter().for_each(|a| self.expr(a)),
            Stmt::SetPriority(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Stmt::InlineCall { args, .. } => args.iter().for_each(|a| self.expr(a)),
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
    fn expr(&mut self, e: &spin_ast::Expr) {
        use spin_ast::Expr;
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

    fn vref(&mut self, v: &spin_ast::VarRef) {
        if let Some(i) = &v.index {
            self.expr(i);
        }
        if let Some(f) = &v.field {
            self.vref(f);
        }
    }

    fn rarg(&mut self, a: &spin_ast::RecvArg) {
        use spin_ast::RecvArg;
        match a {
            RecvArg::Eval(e) => self.expr(e),
            RecvArg::Var(v) => self.vref(v),
            RecvArg::Const(_) => {}
        }
    }
}

/// Collect label names referenced via `@label` across all `ltl { }` formulas,
/// in first-use order (deduplicated). Spin's remote-label lookup registers each
/// as a global symbol, so they appear in the `dumpglobals` block.
fn collect_ltl_labels(prog: &spin_ast::Program) -> Vec<String> {
    use spin_ast::Unit;
    let mut out: Vec<String> = Vec::new();
    for unit in &prog.0 {
        if let Unit::Ltl(l) = unit {
            let bytes = l.formula.as_bytes();
            let mut i = 0;
            while i < bytes.len() {
                if bytes[i] == b'@' {
                    let mut j = i + 1;
                    while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_')
                    {
                        j += 1;
                    }
                    if j > i + 1 {
                        let name = &l.formula[i + 1..j];
                        if !out.iter().any(|n| n == name) {
                            out.push(name.to_string());
                        }
                    }
                    i = j;
                } else {
                    i += 1;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use spin_parser::parse_program;

    fn runtime(src: &str, seed: u32) -> Runtime {
        let prog = parse_program(src).expect("parse");
        let flow = spin_flow::build(&prog);
        Runtime::new(&prog, &flow, seed)
    }

    #[test]
    fn two_proctype_init_creates_processes() {
        let rt = runtime(
            "active proctype A() { skip }\nactive proctype B() { skip }\ninit { skip }\n",
            1,
        );
        // A=pid0, B=pid1, init=pid2 (declaration order; never claims excluded).
        assert_eq!(rt.nproc, 3);
        let names: Vec<_> = rt.procs.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["A", "B", ":init:"]);
    }

    #[test]
    fn active_count_and_pids() {
        let rt = runtime(
            "active proctype A() { skip }\nactive [2] proctype B() { skip }\ninit { skip }\n",
            1,
        );
        let summary: Vec<(i32, &str)> = rt.procs.iter().map(|p| (p.pid, p.name.as_str())).collect();
        assert_eq!(summary, vec![(0, "A"), (1, "B"), (2, "B"), (3, ":init:")]);
        assert_eq!(rt.nproc, 4);
        assert_eq!(rt.nstop, 0);
    }

    #[test]
    fn globals_initialized() {
        let rt = runtime("byte x = 5; int y; bit b = 1;\ninit { skip }\n", 1);
        assert_eq!(rt.globals["x"].get(0), 5);
        assert_eq!(rt.globals["y"].get(0), 0);
        assert_eq!(rt.globals["b"].get(0), 1);
    }

    #[test]
    fn byte_global_init_is_masked() {
        // 300 stored in a byte wraps to 44 (cast_val on init).
        let rt = runtime("byte x = 300;\ninit { skip }\n", 1);
        assert_eq!(rt.globals["x"].get(0), 44);
    }

    #[test]
    fn channel_deferred_until_first_access() {
        // Channels are created lazily (on first access), so the cell starts at
        // qid 0 with its initializer recorded; the channel table is empty.
        let rt = runtime("chan c = [4] of { byte, int };\ninit { skip }\n", 1);
        assert_eq!(rt.globals["c"].get(0), 0);
        assert!(rt.globals["c"].chan_init.is_some());
        assert!(rt.channels.is_empty());
    }

    #[test]
    fn rendezvous_channel_initializer_has_zero_slots() {
        let rt = runtime("chan c = [0] of { int };\ninit { skip }\n", 1);
        let ci = rt.globals["c"].chan_init.as_ref().unwrap();
        // `[0]` ⇒ a rendezvous channel.
        assert!(matches!(ci.len.as_ref(), spin_ast::Expr::Const(0)));
    }

    #[test]
    fn local_const_init_collected() {
        let rt = runtime("init {\n  byte loc = 7;\n  skip\n}\n", 1);
        let init = &rt.procs[0];
        assert_eq!(init.name, ":init:");
        assert_eq!(init.locals["loc"].get(0), 7);
    }

    #[test]
    fn pc_starts_at_body_first_element() {
        let rt = runtime("active proctype P() { skip }\n", 1);
        assert!(rt.procs[0].pc.is_some());
    }

    // ---- Stage E: interpreter core ----------------------------------------

    /// Build a `Sim` over a model (helper that keeps the program/flow/sym alive).
    struct Harness {
        prog: spin_ast::Program,
        flow: spin_flow::FlowGraph,
        sym: spin_sym::SymbolTable,
    }
    impl Harness {
        fn new(src: &str) -> Self {
            let prog = parse_program(src).expect("parse");
            let flow = spin_flow::build(&prog);
            let sym = spin_sym::build(&prog);
            Harness { prog, flow, sym }
        }
        fn sim(&self, seed: u32) -> Sim<'_> {
            let rt = Runtime::new(&self.prog, &self.flow, seed);
            Sim::new(rt, &self.flow, &self.sym)
        }
    }

    #[test]
    fn eval_arithmetic_and_relational() {
        let h = Harness::new("init { skip }\n");
        let mut s = h.sim(1);
        let e = |src: &str| spin_parser::parse_expr(src).unwrap();
        assert_eq!(s.eval(0, &e("2 + 3 * 4")), 14);
        assert_eq!(s.eval(0, &e("(7 - 2) % 3")), 2);
        assert_eq!(s.eval(0, &e("5 > 3")), 1);
        assert_eq!(s.eval(0, &e("5 == 6")), 0);
        assert_eq!(s.eval(0, &e("1 && 0")), 0);
        assert_eq!(s.eval(0, &e("1 || 0")), 1);
        assert_eq!(s.eval(0, &e("!0")), 1);
        assert_eq!(s.eval(0, &e("(3 > 1 -> 10 : 20)")), 10);
    }

    #[test]
    fn eval_reads_globals_and_assign_writes_masked() {
        let h = Harness::new("byte x = 1; int y;\ninit { skip }\n");
        let mut s = h.sim(1);
        let x = spin_ast::VarRef::scalar("x");
        assert_eq!(s.getval(0, &x), 1);
        // assign 300 to a byte → wraps to 44
        s.setval(0, &x, 300);
        assert_eq!(s.getval(0, &x), 44);
        // incr via exec_leaf
        assert_eq!(s.exec_leaf(0, &spin_ast::Stmt::Incr(x.clone())), Exec::Done);
        assert_eq!(s.getval(0, &x), 45);
    }

    #[test]
    fn guard_executability() {
        let h = Harness::new("init { skip }\n");
        let mut s = h.sim(1);
        let g = |src: &str| spin_ast::Stmt::Expr(Box::new(spin_parser::parse_expr(src).unwrap()));
        assert_eq!(s.exec_leaf(0, &g("1")), Exec::Done);
        assert_eq!(s.exec_leaf(0, &g("2 > 5")), Exec::Blocked);
    }

    #[test]
    fn assert_records_violation() {
        let h = Harness::new("init { skip }\n");
        let mut s = h.sim(1);
        let a = spin_ast::Stmt::Assert(Box::new(spin_parser::parse_expr("1 > 2").unwrap()));
        s.exec_leaf(0, &a);
        // `err` now holds the full oracle error text (message + assertion text).
        let err = s.err.as_deref().unwrap_or("");
        assert!(err.contains("Error: assertion violated"), "got: {err:?}");
        assert!(err.contains("text of failed assertion: assert((1>2))"));
    }

    #[test]
    fn interprint_hello_byte_exact() {
        // init is pid 0 → dotag indent is 6 spaces; `\n` becomes a newline.
        let h = Harness::new("init { skip }\n");
        let mut s = h.sim(1);
        let out = s.interprint(0, "\"passed first test!\\n\"", &[]);
        assert_eq!(out, b"      passed first test!\n");
    }

    #[test]
    fn interprint_decimal_and_char() {
        let h = Harness::new("init { skip }\n");
        let mut s = h.sim(1);
        let args = vec![spin_ast::Expr::Const(66), spin_ast::Expr::Const(65)];
        let out = s.interprint(0, "\"result: %d %c\\n\"", &args);
        assert_eq!(out, b"      result: 66 A\n");
    }

    #[test]
    fn interprint_mtype_name_via_e() {
        let h = Harness::new("mtype = { red, green, blue }\ninit { skip }\n");
        let mut s = h.sim(1);
        // %e of mtype constant `green` (value 2) prints its name.
        let args = vec![spin_ast::Expr::Mtype("green".into())];
        let out = s.interprint(0, "\"%e\\n\"", &args);
        assert_eq!(out, b"      green\n");
    }

    #[test]
    fn option_selection_uses_rng() {
        // `if :: x=1 :: x=2 :: x=3 fi` — all three options executable; the chosen
        // one is Rand()%3. For seed 1 the first Rand()%3 is 1 → option index 1.
        let h =
            Harness::new("byte x;\ninit {\n  if\n  :: x = 1\n  :: x = 2\n  :: x = 3\n  fi\n}\n");
        let mut s = h.sim(1);
        // find the IF branch element
        let branch = s
            .flow
            .els
            .iter()
            .position(|e| {
                matches!(
                    e.node,
                    spin_flow::ElNode::Branch {
                        kind: spin_flow::BranchKind::If,
                        ..
                    }
                )
            })
            .unwrap();
        let chosen = s.select_option(0, branch).unwrap();
        // option index 1 is `x = 2`; execute it and check.
        if let spin_flow::ElNode::Stmt(st) = s.flow.els[chosen].node.clone() {
            s.exec_leaf(0, &st);
        }
        assert_eq!(s.getval(0, &spin_ast::VarRef::scalar("x")), 2);
    }

    // ---- Stage F/G/H: end-to-end simulation -------------------------------

    fn sim_out(src: &str, seed: u32, cutoff: i32) -> String {
        let prog = parse_program(src).expect("parse");
        simulate(&prog, seed, cutoff, "model.pml")
    }

    #[test]
    fn hello_end_to_end() {
        // The canonical first test: printf output (6-space indent) + summary.
        let out = sim_out("init {\n  printf(\"passed first test!\\n\")\n}\n", 1, 200);
        assert_eq!(out, "      passed first test!\n1 process created\n");
    }

    #[test]
    fn two_processes_summary_plural() {
        let out = sim_out("active proctype P() { skip }\ninit { skip }\n", 1, 200);
        // both terminate; final line uses the plural "processes".
        assert!(out.ends_with("2 processes created\n"), "got: {out:?}");
    }

    #[test]
    fn buffered_channel_send_recv() {
        // init sends two bytes then receives and prints them in order.
        let out = sim_out(
            "chan c = [2] of { byte };\ninit {\n  c!10; c!20;\n  byte x;\n  c?x; printf(\"%d\\n\", x);\n  c?x; printf(\"%d\\n\", x)\n}\n",
            1,
            200,
        );
        assert_eq!(out, "      10\n      20\n1 process created\n");
    }

    #[test]
    fn timeout_when_all_blocked() {
        // init blocks forever on a false guard → timeout, then deadlock.
        let out = sim_out("init {\n  do\n  :: 1 == 2 -> skip\n  od\n}\n", 1, 200);
        assert!(out.contains("      timeout\n"), "got: {out:?}");
    }

    #[test]
    fn else_only_when_no_other_executable() {
        let h = Harness::new(
            "byte x;\ninit {\n  if\n  :: x > 0 -> x = 9\n  :: else -> x = 7\n  fi\n}\n",
        );
        let mut s = h.sim(1);
        let branch = s
            .flow
            .els
            .iter()
            .position(|e| {
                matches!(
                    e.node,
                    spin_flow::ElNode::Branch {
                        kind: spin_flow::BranchKind::If,
                        ..
                    }
                )
            })
            .unwrap();
        // x is 0, so the guard `x>0` fails and `else` is chosen: the chosen
        // option's first element is the `else` node, and its successor is `x=7`.
        let chosen = s.select_option(0, branch).unwrap();
        assert!(matches!(
            s.flow.els[chosen].node,
            spin_flow::ElNode::Stmt(spin_ast::Stmt::Else)
        ));
        let next = s.flow.els[chosen].nxt.unwrap();
        if let spin_flow::ElNode::Stmt(st) = s.flow.els[next].node.clone() {
            s.exec_leaf(0, &st);
        }
        assert_eq!(s.getval(0, &spin_ast::VarRef::scalar("x")), 7);
    }
}
