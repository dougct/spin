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
mod trail;

pub use rng::Rng;
pub use sim::{Exec, Sim};
pub use state::{Cell, Channel, Process, Runtime};

/// Command-line simulation options (Tier 5, T5.0) — a mirror of the C globals the
/// `spin -n`/`spin -t` driver sets (`Src/main.c`). [`SimOpts::default`] reproduces
/// the default random simulator EXACTLY, so [`simulate_bytes`] (which passes it) is
/// byte-identical to the pre-Tier-5 code. A non-default field is honored only once
/// its milestone lands (`m_loss` → T5.2, `s_trail`/`ntrail`/`trailfile` → T5.6).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SimOpts {
    /// `-m` message loss: a send to a full channel drops the message instead of
    /// blocking (`q_full` returns `m_loss`, mesg.c:316). [T5.2]
    pub m_loss: bool,
    /// `-t` guided-trail replay: drive step selection from a `.trail` file instead of
    /// the random scheduler (`s_trail`, main.c:1013; `match_trail`, guided.c). [T5.6]
    pub s_trail: bool,
    /// `-tN` trail number (`ntrail`, main.c:1013-1015 in `case 't'`); selects
    /// `<base>.trailN`. [T5.6]
    pub ntrail: i32,
    /// `-k file` explicit trail filename (`trailfilename`, main.c:925). [T5.6]
    pub trailfile: Option<String>,
    /// `-b` no_print: a `printf`/`printm` executes but emits NO output (`run.c:494/522`
    /// gate `printm`/`interprint` on `!no_print`). The step still advances. [E3]
    pub no_print: bool,
    /// `-B` no_wrapup: suppress the entire end-of-run wrapup — the `final state` details
    /// AND the `N processes created` line (C `goto short_cut`, sched.c:349). [E3]
    pub no_wrapup: bool,
    /// `-p`/`-g`/`-l`/`-r`/`-s`/`-v`/`-w` verbose display bitset (C's global `verbose`,
    /// main.c:918-1025): `1`=-g (globals each step), `2`=-l (locals), `4`=-p (statements),
    /// `8`=-r (recv), `16`=-s (send), `32`=-v (all + d_step talk + no setat gate), `64`=-w
    /// (very verbose — dump all vars regardless of setat). Off by default. [E3]
    pub verbose: u32,
    /// `-jN` jumpsteps (C's `jumpsteps`, main.c:923): suppress the per-step verbose
    /// display for the first N steps (`depth >= jumpsteps` gates every talk/dump). [E3]
    pub jumpsteps: i32,
    /// `-q<N>` hidden queues — C's `qh_lst` (mesg.c:25), filled by `qhide`
    /// (main.c:944-946 -> mesg.c:628-633). `sr_talk` returns without printing when the
    /// event's queue number is in this list (`qishidden`, mesg.c:636-641, :644-649), so
    /// `-q1` drops queue 1 from the `-r`/`-s` channel-i/o printout, and a number that
    /// matches no live queue changes nothing. [E3]
    pub qhide: Vec<i32>,
}

impl SimOpts {
    /// The first field set to a non-default value that the simulator does not yet
    /// implement, or `None` when every set field IS wired. [`simulate_with_opts`]
    /// asserts this is `None`, so a half-wired option can never silently run the wrong
    /// scheduler / drop-vs-block path (mirrors the generator's
    /// [`spin_pangen::GenOpts::unsupported`]). Each milestone deletes its line here:
    /// `m_loss` at T5.2, the trail fields at T5.6.
    fn unsupported(&self) -> Option<&'static str> {
        // `-m` message loss (T5.2), `-t`/`-tN`/`-k` guided-trail replay (T5.6), and
        // `-b`/`-B` no_print/no_wrapup (E3) are all implemented: no gate. A `-tN`/`-k`
        // without `-t` is meaningless (the file selectors only apply on the replay path),
        // but the replay path reads them only when `s_trail`, so it is harmless.
        //
        // E3 verbose display: `-p` (statement trace, bit 4, part 2a), `-g` (global var
        // dump each step, bit 1, part 2b), and the send/recv-event bits (`-r`=8, `-s`=16,
        // part 2c) are wired. Still NOT wired: `-l` (bit 2 — needs C's access-order
        // `r->symtab`), `-v` (32 — also enables unused-variable warnings + d_step talk) and
        // `-w` (64). Reject them so a half-supported verbose run never emits a subtly wrong
        // trace. `jumpsteps` only gates the (implemented) display, so it needs no gate.
        const WIRED: u32 = 4 | 1 | 8 | 16;
        if self.verbose & !WIRED != 0 {
            return Some("-l / -v / -w (verbose local-var dump) [E3]");
        }
        None
    }
}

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
/// single byte, not its UTF-8 encoding). See [`simulate`] for the parameters. This is
/// the default `spin -n` path: `simulate_with_opts(.., &SimOpts::default())`.
pub fn simulate_bytes(prog: &spin_ast::Program, seed: u32, cutoff: i32, fname: &str) -> Vec<u8> {
    simulate_with_opts(prog, seed, cutoff, fname, &SimOpts::default())
}

/// Simulate a parsed program under the command-line options `opts` (Tier 5).
/// `opts == &SimOpts::default()` reproduces the default random simulator
/// byte-for-byte. See [`simulate_bytes`] for the return value and parameters.
pub fn simulate_with_opts(
    prog: &spin_ast::Program,
    seed: u32,
    cutoff: i32,
    fname: &str,
    opts: &SimOpts,
) -> Vec<u8> {
    simulate_with_status(prog, seed, cutoff, fname, opts).0
}

/// [`simulate_with_opts`] plus the process EXIT STATUS the oracle would use.
///
/// C leaves the simulation path through `alldone(nr_errs)` (main.c:1196), where `nr_errs`
/// counts `non_fatal` calls (main.c:1256) — so three out-of-range assignments and no
/// assertion exit **3**, not 1. The exceptions are the paths that never reach that line:
/// a violated assertion goes through `wrapup(1)` -> `alldone(1)` (run.c:469, sched.c:368)
/// and a `fatal()` through `alldone(1)` (main.c:1273), both pinning the status at 1
/// however many `non_fatal`s came first. Under `-t` an assertion does NOT wrap up
/// (run.c:468 returns), so the run still ends in `alldone(nr_errs)`.
pub fn simulate_with_status(
    prog: &spin_ast::Program,
    seed: u32,
    cutoff: i32,
    fname: &str,
    opts: &SimOpts,
) -> (Vec<u8>, i32) {
    use spin_ast::Unit;
    // Never run a half-wired option: a non-default field whose milestone has not landed
    // would silently produce wrong bytes (e.g. `s_trail` would run the RANDOM scheduler
    // instead of trail replay). Mirrors `generate_with_opts`'s `unsupported()` reject
    // (the sim returns bytes, not `Result`, so this is a debug-build invariant; the only
    // callers are internal tests/examples, which run debug). Each milestone un-gates its
    // field. (T5.0 review, opus+codex.)
    debug_assert!(
        opts.unsupported().is_none(),
        "SimOpts flag not yet wired: {:?}",
        opts.unsupported()
    );
    let flow = spin_flow::build(prog);
    let sym = spin_sym::build(prog);
    let rt = Runtime::new(prog, &flow, seed);
    let mut s = Sim::new(rt, &flow, &sym);
    s.fname = fname.to_string();
    // `-m` message loss (mesg.c:316); off by default (consumed by the send path, T5.2).
    // Guided-trail replay (`opts.s_trail`, `-t`) is a separate scheduler that lands in
    // T5.6; until then only the random path runs (guarded above).
    s.m_loss = opts.m_loss;
    // `-b` gates printf/printm output; `-B` suppresses the whole end-of-run wrapup
    // (reusing `suppress_wrapup`, which the `-t` replay path may also set). [E3]
    s.no_print = opts.no_print;
    s.suppress_wrapup = opts.no_wrapup;
    // `-p`/`-v` verbose per-step display + `-j` jumpsteps (E3 part 2a). Off by default,
    // so the default `spin -n` path is byte-identical.
    s.verbose = opts.verbose;
    s.jumpsteps = opts.jumpsteps;
    s.qhide = opts.qhide.clone();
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
    // `-m` xs-tag warning (sym.c:354, T5.2): C emits it during parse, so it precedes
    // every other parse-time diagnostic. Off by default -> empty.
    if opts.m_loss {
        s.out
            .extend_from_slice(spin_ast::xs_tag_m_loss_warnings(prog, fname).as_bytes());
    }
    // `flow.parse_diags` are C's `close_seq(6)` label-on-option warnings — also parse-time
    // (`close_seq` is a grammar action, spin.y:760), but decidable only once the option
    // sequence is BUILT, so the port raises them in `spin_flow`. Same grouping caveat as
    // the generator's `gen.txt` (see `gentxt::ltl_echo_prefix`).
    for d in spin_ast::in_source_order(&prog.2, &flow.parse_diags) {
        s.out.extend_from_slice(d.render(fname).as_bytes());
        s.out.push(b'\n');
        // A parse-time `fatal()` (flow.c:429) prints and then `alldone(1)`s — nothing
        // after it runs, and the simulation never starts.
        if matches!(d, spin_ast::Diagnostic::Fatal { .. }) {
            s.nr_errs += 1;
            s.hard_exit = true;
            let st = s.status();
            return (s.out, st);
        }
        // A `non_fatal` diagnostic also bumps C's `nr_errs` (main.c:1256), which becomes
        // the exit status — except at the one site that decrements it again
        // (flow.c:436). `close_seq(6)` and the `%3d: … warning` forms are plain
        // `printf`s, so they never contribute.
        if matches!(d, spin_ast::Diagnostic::NonFatal { counts: true, .. }) {
            s.nr_errs += 1;
        }
    }
    let (ptw, ptw_errs) = spin_ast::parse_time_warnings_counted(prog, fname);
    s.out.extend_from_slice(ptw.as_bytes());
    s.nr_errs += ptw_errs;
    // The `ltl {}` echo is a PARSE-time diagnostic (emitted as the formula is translated
    // to a never claim), so it appears in every mode — random `-n` AND guided `-t`.
    // `-p` (E3 part 2a): C's `announce(":root:")` prints a `creates proc` line for every
    // initial (active/`init`) process at PARSE time (spin.y:150/196). This runs during the
    // MAIN parse, so it precedes the ltl echoes below — a `ltl {}` block is DEFERRED to a
    // temp file (`put_deferred`, spinlex.c:1398) and re-parsed only AFTER the main parse, so
    // its echo trails every creates-proc line even when the `ltl` is first in the source. A
    // no-op unless `-p` is set.
    // The creates block is interleaved with parsing, so the fatals C raises during the
    // parse (and in `runnable`'s own `huntele`) land INSIDE it — see
    // `Sim::emit_creates_and_startup_fatals`. A `true` return means C never reached
    // `sched()`.
    if s.emit_creates_and_startup_fatals() {
        let st = s.status();
        return (s.out, st);
    }
    ltl::reset_counter();
    for unit in &prog.0 {
        if let Unit::Ltl(l) = unit {
            // A body that did not parse reaches neither `ltl_to_string`'s echo nor
            // `ltl_list` (`spin.y:202`'s `if ($4)`); `yyerror`'s `non_fatal` takes the
            // echo's place in the stream and bumps `nr_errs` (`spin_ast::LtlProp::reject`).
            // The unnamed-`ltl` counter still advanced inside `ltl::echo`'s caller — see
            // the `optname2` note there — so it is bumped here too.
            if let Some(d) = &l.reject {
                if l.name.is_none() {
                    ltl::bump_unnamed_counter();
                }
                s.out.extend_from_slice(d.render(fname).as_bytes());
                s.out.push(b'\n');
                s.nr_errs += 1;
                continue;
            }
            s.out.extend_from_slice(ltl::echo(l).as_bytes());
        }
    }
    // `ana_src(dataflow, merger)` (main.c:1193) runs between the parse and `sched()`, so
    // AFTER every `creates proc`/`ltl` echo above but BEFORE the `sched` warnings below.
    // It walks every element through `huntele`, which is where an undefined-label `goto`
    // (`get_lab(n, 1)`, flow.c:688) or a `d_step` boundary crossing (`cross_dsteps`,
    // pangen1.c:1246) surfaces if `runnable`'s narrower start-chain walk missed it. Both
    // reject the model before a single step runs, as the oracle does (M7.5c / C3).
    if s.emit_ana_src_fatal() {
        let st = s.status();
        return (s.out, st);
    }
    // Guided-trail replay needs the per-element merge linkage + `has_code` from the
    // generator's analysis (`spin_pangen::trail_info` = C's `ana_src(0,1)`); the random
    // path needs only `has_code`. Compute whichever ONCE here so `-t` does not run the
    // model analysis twice (once for the warning, once for the merge linkage).
    let tinfo = opts
        .s_trail
        .then(|| spin_pangen::trail_info(prog, &flow, &sym));
    let has_code = match &tinfo {
        Some(info) => info.has_code,
        None => spin_pangen::model_has_code(prog),
    };
    // `sched()` prints its warnings in a fixed order (sched.c:636-666): the embedded-C
    // "uninterpreted" warning FIRST, THEN never, THEN trace. Embedded C (`c_code`/
    // `c_expr`) is uninterpreted in a `spin` simulation — printed but not executed — so a
    // `has_code` model draws this once up front, in BOTH `-n` and `-t` (it precedes the
    // `s_trail` branch in `sched`). `analyze` is always false in the simulator. (The
    // c_code/c_expr fragments themselves are printed as they are reached — `exec_leaf`'s
    // `Stmt::CCode` arm / `eval`'s `Expr::CExpr` arm.)
    if has_code {
        s.out.extend_from_slice(
            b"spin: warning: c_code fragments remain uninterpreted\n\
              \x20     in random simulations with spin; use ./pan -r instead\n",
        );
    }
    // The "never/trace not used in random simulation" warnings, by contrast, are specific
    // to the RANDOM `sched` path: a guided-trail replay (`-t`) actually RUNS the claim
    // (via `start_claim`), so it never prints them.
    if !opts.s_trail {
        if prog.0.iter().any(|u| matches!(u, Unit::Never(_))) {
            s.out
                .extend_from_slice(b"warning: never claim not used in random simulation\n");
        }
        if prog.0.iter().any(|u| matches!(u, Unit::Trace(_))) {
            s.out
                .extend_from_slice(b"warning: trace assertion not used in random simulation\n");
        }
    }

    // Guided-trail replay (`-t`, T5.6) drives step selection from a `.trail` file via
    // `match_trail` (guided.c); the default path runs the random scheduler.
    if let Some(info) = &tinfo {
        let loc = trail::TrailLoc {
            trailfile: opts.trailfile.as_deref(),
            ntrail: opts.ntrail,
        };
        s.replay_trail(cutoff, info, &loc);
    } else {
        s.run(cutoff);
    }
    let st = s.status();
    (s.out, st)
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

    /// Every `SimOpts` field is now wired: `m_loss` (T5.2) and the `s_trail`/`ntrail`/
    /// `trailfile` guided-trail fields (T5.6). `unsupported()` therefore returns `None`
    /// for all combinations — the guard remains as a forward tripwire for any FUTURE
    /// half-wired option.
    #[test]
    fn simopts_all_fields_wired() {
        assert!(SimOpts::default().unsupported().is_none());
        assert!(SimOpts {
            m_loss: true,
            ..Default::default()
        }
        .unsupported()
        .is_none());
        assert!(SimOpts {
            s_trail: true,
            ntrail: 3,
            trailfile: Some("m.pml.trail".into()),
            ..Default::default()
        }
        .unsupported()
        .is_none());
        assert!(SimOpts {
            no_print: true,
            no_wrapup: true,
            ..Default::default()
        }
        .unsupported()
        .is_none());
    }

    /// E3 `-b` (no_print) suppresses printf/printm OUTPUT while the step still executes;
    /// `-B` (no_wrapup) suppresses the whole end-of-run wrapup ("N processes created").
    #[test]
    fn no_print_and_no_wrapup() {
        let prog = spin_parser::parse_program(
            "active proctype P() {\n  int i = 0;\n  do :: i < 2 -> printf(\"i=%d\\n\", i); i++ :: else -> break od\n}\n",
        )
        .unwrap();
        let text =
            |o: &SimOpts| String::from_utf8(simulate_with_opts(&prog, 1, 50, "m.pml", o)).unwrap();
        // Default: the printf lines AND the wrapup are present.
        let base = text(&SimOpts::default());
        assert!(
            base.contains("i=0") && base.contains("i=1"),
            "base printf: {base:?}"
        );
        assert!(base.contains("process created"), "base wrapup: {base:?}");
        // -b: no printf output, but the wrapup still prints.
        let b = text(&SimOpts {
            no_print: true,
            ..Default::default()
        });
        assert!(!b.contains("i="), "-b must suppress printf: {b:?}");
        assert!(b.contains("process created"), "-b keeps wrapup: {b:?}");
        // -B: printf output present, but no wrapup line.
        let cap = text(&SimOpts {
            no_wrapup: true,
            ..Default::default()
        });
        assert!(cap.contains("i=0"), "-B keeps printf: {cap:?}");
        assert!(
            !cap.contains("process created"),
            "-B must suppress wrapup: {cap:?}"
        );
    }

    /// E3 part 2a: `-p` (verbose&4) verbose per-step statement trace. Checks the whole
    /// shape against a hand-verified expectation (matches the oracle `spin -p -n1`): the
    /// parse-time `creates proc` line, one `depth:\tproc pid (name:prio) file:line (state N)
    /// \t[<comment>]` line per step (statement rendered by C's `comment()`, incl. the
    /// `((guard))` double-paren and the `else` step at its own state), and the `terminates`
    /// line. The default (`verbose == 0`) path stays byte-identical (guarded elsewhere).
    #[test]
    fn verbose_p_statement_trace() {
        let src = "byte x = 1;\nactive proctype P() {\n  if\n  :: x == 1 -> x = 2\n  :: else -> x = 3\n  fi\n}\n";
        let prog = parse_program(src).unwrap();
        let out = String::from_utf8(simulate_with_opts(
            &prog,
            1,
            50,
            "m.pml",
            &SimOpts {
                verbose: 4,
                ..Default::default()
            },
        ))
        .unwrap();
        // Oracle-verified (`spin -p -n1`): guard true -> x=2, then the `fi` join `.(goto)`
        // to `-end-` is its own step, then terminates.
        assert_eq!(
            out,
            "  0:\tproc  - (:root:) creates proc  0 (P)\n\
             \x20 1:\tproc  0 (P:1) m.pml:4 (state 1)\t[((x==1))]\n\
             \x20 2:\tproc  0 (P:1) m.pml:4 (state 2)\t[x = 2]\n\
             \x20 3:\tproc  0 (P:1) m.pml:7 (state 6)\t[.(goto)]\n\
             \x20 3:\tproc  0 (P:1)       terminates\n\
             1 process created\n",
            "got:\n{out}"
        );
    }

    /// E3 part 2b: `-g` (verbose&1) dumps a global only on the step that CHANGES it
    /// (`setat == depth`); rewriting the same value shows nothing (C `setglobal`'s
    /// `if (oval != nval)`, vars.c:208). Oracle-verified (`spin -p -g -n1`).
    #[test]
    fn verbose_g_dumps_only_changed_globals() {
        let src = "byte x;\nactive proctype P() {\n  x = 5;\n  x = 5;\n  x = 6\n}\n";
        let prog = parse_program(src).unwrap();
        let out = String::from_utf8(simulate_with_opts(
            &prog,
            1,
            50,
            "m.pml",
            &SimOpts {
                verbose: 4 | 1,
                ..Default::default()
            },
        ))
        .unwrap();
        assert_eq!(
            out,
            "  0:\tproc  - (:root:) creates proc  0 (P)\n\
             \x20 1:\tproc  0 (P:1) m.pml:3 (state 1)\t[x = 5]\n\
             \t\tx = 5\n\
             \x20 2:\tproc  0 (P:1) m.pml:4 (state 2)\t[x = 5]\n\
             \x20 3:\tproc  0 (P:1) m.pml:5 (state 3)\t[x = 6]\n\
             \t\tx = 6\n\
             \x20 3:\tproc  0 (P:1)       terminates\n\
             1 process created\n",
            "got:\n{out}"
        );
    }

    /// E3 part 2a: a rendezvous handshake prints BOTH the sender's and the receiver's step
    /// line at the same depth (C `complete_rendez`, sched.c:816-829) — the send element then
    /// the recv element, in that order.
    #[test]
    fn verbose_p_rendezvous_shows_both_steps() {
        let src = "chan c = [0] of { byte };\nactive proctype S() { c!5 }\nactive proctype R() { byte y; c?y }\n";
        let prog = parse_program(src).unwrap();
        let out = String::from_utf8(simulate_with_opts(
            &prog,
            1,
            50,
            "m.pml",
            &SimOpts {
                verbose: 4,
                ..Default::default()
            },
        ))
        .unwrap();
        // The send and its matching receive appear as two consecutive step lines at one depth.
        let snd = out.find("[c!5]").expect("send step shown");
        let rcv = out.find("[c?y]").expect("recv step shown");
        assert!(snd < rcv, "sender step precedes receiver step:\n{out}");
    }

    /// E3 part 2c: `-s`/`-r` (verbose&16/&8) async send/receive events (`sr_talk`,
    /// mesg.c:645). Each event is `depth:\tproc pid (name:prio) file:line {Send|Recv} v
    /// \t{->|<-} queue N (chan)`. Oracle-verified (`spin -s -r -n1`).
    #[test]
    fn verbose_s_r_async_send_recv() {
        let src = "chan q = [2] of { byte };\nactive proctype P() {\n  q!5;\n  byte x;\n  q?x\n}\n";
        let prog = parse_program(src).unwrap();
        let out = String::from_utf8(simulate_with_opts(
            &prog,
            1,
            50,
            "m.pml",
            &SimOpts {
                verbose: 16 | 8,
                ..Default::default()
            },
        ))
        .unwrap();
        assert_eq!(
            out,
            "  1:\tproc  0 (P:1) m.pml:3 Send 5\t-> queue 1 (q)\n\
             \x20 3:\tproc  0 (P:1) m.pml:5 Recv 5\t<- queue 1 (q)\n\
             1 process created\n",
            "got:\n{out}"
        );
    }

    /// E3 part 2c: `-s`/`-r` render an mtype value as its NAME (`sr_mesg`) and a channel-
    /// array reference with its EVALUATED index (`q[1]`, C's `channm`). The displayed queue
    /// id is the channel var's value (2), not the array index. Oracle-verified.
    #[test]
    fn verbose_s_r_mtype_and_chan_array() {
        let src = "mtype = { red, green };\nchan q[2] = [2] of { mtype };\nactive proctype P() {\n  q[1]!red;\n  mtype m;\n  q[1]?m\n}\n";
        let prog = parse_program(src).unwrap();
        let out = String::from_utf8(simulate_with_opts(
            &prog,
            1,
            50,
            "m.pml",
            &SimOpts {
                verbose: 16 | 8,
                ..Default::default()
            },
        ))
        .unwrap();
        assert_eq!(
            out,
            "  1:\tproc  0 (P:1) m.pml:4 Send red\t-> queue 2 (q[1])\n\
             \x20 3:\tproc  0 (P:1) m.pml:6 Recv red\t<- queue 2 (q[1])\n\
             1 process created\n",
            "got:\n{out}"
        );
    }

    /// E3 part 2c: a rendezvous handshake prints the sender's `Sent` events then the
    /// receiver's `Recv` events (s_snd, mesg.c:492-537), a `_` arg shown as 0. C nests the
    /// receiver's `Recv` loop inside the `verbose&16` block, so `-r` ALONE prints nothing.
    #[test]
    fn verbose_s_r_rendezvous_with_underscore() {
        let src = "chan c = [0] of { byte, byte };\nactive proctype S() { c!5,6 }\nactive proctype R() { byte a; c?a,_ }\n";
        let prog = parse_program(src).unwrap();
        let both = String::from_utf8(simulate_with_opts(
            &prog,
            1,
            50,
            "m.pml",
            &SimOpts {
                verbose: 16 | 8,
                ..Default::default()
            },
        ))
        .unwrap();
        assert_eq!(
            both,
            "  1:\tproc  0 (S:1) m.pml:2 Sent 5,6\t-> queue 1 (c)\n\
             \x20 1:\tproc  1 (R:1) m.pml:3 Recv 5,0\t<- queue 1 (c)\n\
             2 processes created\n",
            "got:\n{both}"
        );
        // `-r` alone: the rendezvous `Recv` is gated behind `-s`, so no events at all.
        let r_only = String::from_utf8(simulate_with_opts(
            &prog,
            1,
            50,
            "m.pml",
            &SimOpts {
                verbose: 8,
                ..Default::default()
            },
        ))
        .unwrap();
        assert_eq!(r_only, "2 processes created\n", "got:\n{r_only}");
    }

    /// E3 part 2c: the send/recv param-count warnings (`missing`/`too many params`,
    /// mesg.c:346-351/416-423) and the 0-padding of unfilled fields. `q!7` on a 2-field
    /// channel shows `Send 7,0` + "missing params in send"; the recv fills the second field
    /// with the (unstored) 0. Oracle-verified.
    #[test]
    fn verbose_s_r_param_warnings() {
        let src = "chan q = [2] of { byte, byte };\nactive proctype P() {\n  q!7;\n  byte a, b;\n  q?a,b\n}\n";
        let prog = parse_program(src).unwrap();
        let out = String::from_utf8(simulate_with_opts(
            &prog,
            1,
            50,
            "m.pml",
            &SimOpts {
                verbose: 16 | 8,
                ..Default::default()
            },
        ))
        .unwrap();
        assert_eq!(
            out,
            "  1:\tproc  0 (P:1) m.pml:3 Send 7,0\t-> queue 1 (q)\n\
             \x20 1: warning: missing params in send\n\
             \x20 4:\tproc  0 (P:1) m.pml:5 Recv 7,0\t<- queue 1 (q)\n\
             1 process created\n",
            "got:\n{out}"
        );
    }

    /// T5.6 review (opus): `sched()` prints the embedded-C "uninterpreted" warning BEFORE
    /// the "never claim not used" warning (sched.c:637 precedes :663). A c_code + never
    /// model exercises the order — no corpus/sim-corpus model has both, so this guards
    /// the shared random-`-n` path directly.
    #[test]
    fn c_code_warning_precedes_never_warning_in_random_sim() {
        let prog = parse_program(
            "int x;\nnever { do :: true od }\nactive proctype P(){ c_code { now.x = 1; }; (false) }\n",
        )
        .expect("parse");
        let out = simulate(&prog, 1, 10, "m.pml");
        let unint = out.find("c_code fragments remain uninterpreted");
        let never = out.find("never claim not used in random simulation");
        assert!(
            unint.is_some() && never.is_some(),
            "both warnings present: {out:?}"
        );
        assert!(
            unint < never,
            "c_code warning must precede never warning:\n{out}"
        );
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
