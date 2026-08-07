//! Verifier-generator corpus gate: `spin_pangen::generate` vs `spin -a` over
//! every corpus model, byte-for-byte, **per output file**. Mirrors
//! `crates/spin-sim/tests/corpus_sim.rs`. Each of the seven artifacts
//! (`pan.{c,h,t,m,b,p}` + `gen.txt`) has its own ratchet `FLOOR_*` raised one
//! generation step at a time; a regression on any file fails the build.
//!
//! Current coverage: `pan.p` (the model-invariant BFS_PAR boilerplate) at 78/78.
//! The other files are emitted empty for now (floor 0) and ratcheted up as the
//! Phase-8 steps land.

use std::fs;
use std::path::Path;

// Per-file ratchet floors. Raise each as its generation step lands; never lower.
// 0->33: Stage G — the pan.c runtime engine (genaddproc/genother/genaddqueue/
// genunio/genconditionals/gensvmap/active_procs/Dfa/Xpt/c_wrapper/c_chandump/
// t_id_lkup). All 33 channel-free models that complete the walk now emit a
// byte-exact whole-file pan.c (hello, peterson, bakery, ex_*, loops, ltl_example,
// wordcount, ...).
// 33->62: the channel per-queue machinery — addqueue init (do_var chan), the
// genaddqueue/genunio/c_chandump per-queue bodies, spit_recvs (pure rendezvous),
// dumpclaims (xr/xs), and bare-chan-array inits. Closes the single-claim channel
// models (abp, p10x, eratosthenes, calculator, snoopy, sort, leader0, ...).
// 62->63: mtype constants register in all_names at their `mtype = {…}` source
// position (spin-sym), so c_globals lists them interleaved with the surrounding
// globals (not sorted ahead). Closes p319 (globals declared before its mtype).
// 63->68: multi_init (multi-claim aggregate P{nrRdy+1} "claim select" case +
// `#ifndef NOCLAIM` Air[] entry) closes leader/leader_pre/pftp; the labtab-order
// (post-order) label fix closes train (visstate) and p347.pftp.ses5 (progstate).
// Remaining misses need struct-field channels (App.F.pftp/p337.pftp.ses/dtp/pftp),
// for/select (Stage F: for_example/for_select_example), trace (leader_trace),
// LTL struct-array global init (ltl_gen), a malformed-formula quirk (patterns), and
// a src-map edge (p123).
// 68->69: a labelled inline call's wrapper element takes the inline's start line
// (spin-parser), not the call site. Closes diskhead (`progress_N: Serve_client(N)`).
// 69->70: dolocal's k counts forward `run` targets (C interns a `run Q` with the
// running proc's context when Q is declared later — a type-0 symbol that emits
// nothing but bumps k). Closes dtp pan.c (empty VAR_RANGES for :init:). dtp still
// fails pan.t (Global_ref=1 for atomic-block elements + a mark-down comment).
// 70->71: trace/notrace event-map monitor (8.E17) — the `notrace {}` block is a
// passive monitor process at tn 0, with EVENT_TRACE/in_r_scope/in_s_scope and the
// compact event-scope send/recv form. Closes leader_trace (all five files).
const FLOOR_PAN_C: usize = 78; // +patterns pc10 (comwork temporal token-number leak) — full corpus
                               // pan.h whole-file: 28/78 after 8.H1 (H10-H12 tail). The channel-free models that
                               // match through H1-H9 now complete; channel-bearing models wait on per-channel Q{n}
                               // structs (genaddqueue), and the rest diverge earlier (REM_REFS/event-trace/pftp).
                               // 28->29: counting the SET_P statement + lvalue `_priority` for HAS_PRIORITY (review
                               // fix) makes rtos1's `#define HAS_PRIORITY 11` match — its sole pan.h divergence.
                               // 29->48: per-channel `Q{n}` structs (genaddqueue, 8.H) + Is_Recv[] (pure-rendezvous)
                               // close whole-file pan.h for the channel models that already matched t/m/b (abp,
                               // p101/2, p104.1/2, p105.1/2, p107/8, p248, p312, eratosthenes, ex_1f, ex_2, snoopy, …).
                               // 48->49: `has_io && !nrqs` NQS=1 (review fix) closes wordcount (uninitialized `chan
                               // STDIN;` used for I/O).
                               // 49->51: channel-status ops (len/empty/full/nempty/nfull) are global in has_global
                               // (pangen2.c:2282, xu-aware) — their settr Global_ref was 0, now correct. Closes
                               // diskhead (all four files) and dtp (pan.h; its pan.t still needs ATOMIC I_GLOB).
                               // 51->59: channel ARRAYS expand to N queues (task #29, pangen1.c:925) — `chan c[N]` is
                               // N Q-structs and NQS=N (qid-per-element), while SYNC/ASYNC still count the single
                               // declaration. Closes sort, p99, p319, p329, p330, leader0, ex_6, p347.pftp.ses5.
                               // GAPS remaining for pan.h channel models: struct-typed message expansion — tracked as
                               // a follow-up. (qid ordering across scopes and the never-claim struct are now done.)
                               // 59->65: REM_REFS = formula + generated-claim remote refs (has_remote, main.c:1423) —
                               // recomputed after lowering (was 0 for LTL-remote-ref models). Closes bakery, ex_3a,
                               // mobile1, mobile2, petersonN, zune pan.h.
                               // 65->69: multi-claim (nclaims>1) aggregate P{nrRdy+1} state-struct (task #30,
                               // pangen1.c:133) — the `_n`/c_cur[NCLAIMS] claim-aggregate wrapped in #ifndef NOCLAIM,
                               // instead of the single-claim `#define Pclaim P0` tail. Closes leader, leader_pre,
                               // pftp, train pan.h.
                               // 69->70: the cross-scope channel qid fix (codex review #7, mesg.c qmake — locals before
                               // globals) closes calculator, which mixes a global `chan f` with per-proctype `chan me`.
const FLOOR_PAN_H: usize = 78; // +patterns pc10 — full corpus
                               // Stage E walker: the leaf-linear models — hello, p95.1 (printf/@), p94, p96.1,
                               // p96.2 (global-var `(cond) -> stmt`, which do not merge), plus p95.2 (a *local*-var
                               // `(cond) -> stmt` chain that DOES merge — the FSM merger, 8.F1/8.F2). #7 is ex_3b
                               // (C4 generic-case routing for the `crit: skip` `(1)` guard + `_pid` predef
                               // rendering). #8/#9 are ex_1a/ex_4 (`if`/`do` branches via put_seq + multi-edge
                               // FSM + incr/decr — 8.E8). Raised as more branch/atomic/channel kinds land.
                               // #10 is loops (nested if-in-do: the `has_lab` merge veto for `progress:`/`accept:`
                               // labels + the if-join attached to each option's `last`, so it emits between options).
                               // #11-#16 add `assert` (8.E5): ex_3c, p116, p320, manna_pnueli, peterson, welfare.
                               // #17 is ex_1f (channel async send `ch!val` — 8.E10). Channel async store-form recv
                               // `ch?var` (8.E11) then adds several (p104.1, p104.2, p99-family, …). p105.2/p108/p248
                               // (recv + `run` of a chan-init proctype) then close the pan.t gap once `has_global`'s
                               // `proc_is_safe` makes `run fact/ack(...)` global (the settr `g` flag = 1): the FSM
                               // merger and the settr flag share the same `has_global`, so the empirical pan.t diff
                               // for these three was the `Global_ref` field, not the `tpe` the STATUS had guessed.
                               // wordcount still matches pan.t but not pan.m/pan.b (a separate near-miss).
                               // atomic / `{…}` blocks (8.E14 `put_sub`, ATOMIC + NON_ATOMIC) then add p97.1/p97.2/
                               // ex_5 (full pan.t/m/b) + priorities (pan.t only — its pan.m/pan.b need `priority`
                               // on run, 8.E9). d_step still bails (needs `putcode`); sort/pathfinder emit-but-
                               // diverge (atomic interacting with goto/break/merge).
                               // #29 (pan.t) is sat (8.B, sub-issue #1): the case_cache `.`(Nop)/GOTO nominally-
                               // unreachable special case now emits the real transition + `/* m: */`, so sat's
                               // `.(goto)` join (seqno 12) matches. sort's `goto :b2` is also un-stubbed but sort
                               // still diverges on XU (#3, Batch E).
                               // #30 (pan.t) is life (8.D0): restoring the d_step infrastructure (`put_dstep` +
                               // the single `/*->*/` D_ATOM settr) makes life's pan.t byte-exact.
                               // #28 (pan.b) is life (8.D1): the merge-fold chain walk now `huntele`s gotos through
                               // control-flow elements (case_cache/nrhops/lastfirst), so life's undo (pan.b) and the
                               // print_board folds (pan.m through case 21) match C. (life pan.m's d_step putCode
                               // ordering, case 26, was subsequently closed — life now matches all of t/m/b, 8.E14;
                               // its pan.m is counted in the pan.m floor below.) sort still needs XU (#3, Batch E).
                               // #31/#28/#29 (pan.t/m/b) is sort (8.E, XU exclusive channels): `xs`/`xr` make its
                               // send/recv non-global (has_global xu clause) -> the merger reshapes, and the
                               // q_R_check/q_S_check forward blocks emit. The other 8 xu models still need XX /
                               // never-claims / other features (pftp needs XX from len() in its LTL claim).
                               // #32 (pan.t) is pathfinder (8.F, merger=0): its `provided` clause turns merging off,
                               // so the settr `g` flags are the real I_GLOB (de-hacked from `provided`), each settr
                               // carries a blurb/tr_2_src source annotation, and a `provided()` enabler tail is
                               // emitted.
                               // pan.m 28->30 / pan.b 29->32 is the hidden-variable auto-hide (`chanaccess`,
                               // sym.c:665-680): a GLOBAL scalar that is never *read* is demoted out of the state
                               // vector and rendered bare (no `now.`). New passes: pathfinder (pan.m+pan.b — its
                               // `l_state` is write-only), wordcount (pan.m+pan.b), priorities (pan.b). pan.t is
                               // unaffected (its settr comments carry source text, not a `now.`-qualified ref).
                               // pan.t 32->35 is the LTL->never-claim injection: an `ltl name { f }` is lowered to
                               // its claim proctype (claims::lower_ltl), so the claim's settr transitions now emit.
                               // New passes: ltl_always_eventually, salesman1, salesman2 (their claims are
                               // walker-supported). Verified no regression: the prior 32 (pathfinder/sort/life/…)
                               // all still match. pan.m/pan.b unchanged (those claims diverge in the forward/back C).
                               // #36 (pan.t) is werkplaats: the parser names its anonymous `never {}` `never_0`
                               // (spin.y `optname`, via the `nclaims` counter), fixing its claim's
                               // `/* CLAIM never_0 */` comment.
                               // 36->50: the full async receive statement (8.E12) — const-match (`ch?mtype`/`ch?N`),
                               // eval-match (`ch?eval(x)`), store vars, and the `_` sink, plus the parser's faithful
                               // bare-mtype-as-const-match (8.E12a). New pan.t: the async recv models (p102/p107/p108/
                               // p248/p312/snoopy/leader0/… and, for pan.t topology only, the rendezvous models
                               // whose pan.m still lacks the boq handshake).
                               // 50->52: the full Tpe/EPT settr type-pair (8.E16) values a `timeout` guard as
                               // 6*DELTA (valTpe, pangen2.c:1134) instead of the placeholder 2 the simplified
                               // `valtpe` returned. Closes ex_6.pml and p347.pftp.ses5.pml — both have a
                               // `(timeout)` transition whose settr tpe0 was wrong. (The pair's probe/non-mixing
                               // paths are now faithful too, but have no NEW corpus win yet.)
                               // 52->53: remote label refs (8.E13b) — `proc[i]@label` decomposes to
                               // `(proc[i]._p==label)` in the settr comment (C's rem_lab), closing bakery's pan.t.
                               // 53->54: inline-substituted mtype args render by NUMBER (8.E15) — abp passes mtype
                               // names through `inline phase/recv(...)`; C's substitution drops `ismtyp` so the
                               // settr comment is `receiver?3` not `receiver?msg1`. Closes abp's pan.t.
                               // 54->55: the set_priority statement (8.E9) closes rtos1's pan.t (its settr comment
                               // `set_priority(0, 8)` and the g=1/tpe=casenr fields).
                               // 55->58: channel-status ops global in has_global (pangen2.c:2282) fixes the settr
                               // Global_ref for `len`/`empty`/`full` guards — closes hajek, ltl_example, diskhead.
                               // 58->63: the receive-poll expression `ch?[msg]` (C's 'R' node, pangen2.c:2281) is
                               // global in has_global — fixes the poll-guard settr Global_ref. Closes mobile1,
                               // mobile2, p329, p330, pftp (pan.t).
                               // 63->67: remote-label refs mark states CHECK2 (fix_dest, flow.c:768) -> the settr
                               // I_GLOB for elements at/into a `proc@label` state (pangen2.c:1890/2029/2062). Closes
                               // ex_3a, petersonN, train, zune (pan.t).
                               // 67->68: an mtype CONSTANT renders via the GLOBAL `_unnamed_` list, not its declaring
                               // namespace (8.E15, task #27) — C never sets `sym->mtype_name` on a bare constant, so
                               // `comwork`/`symbolic` resolve its value against the global list (mesg.c:707 sr_buf).
                               // Closes test_mtype pan.t (`snack = pear` -> `snack = two`, `run recipient(pear,...)` ->
                               // `run recipient(two,...)`).
const FLOOR_PAN_T: usize = 78; // +patterns pc10 — full corpus
                               // 30->31: the `spin_assert(...)` source-text arg is rendered by putstmnt-terse
                               // (pangen2.c:3282, `terse=nocast=1`), which space-prefixes unary ops (` !(`), unlike
                               // comwork (the settr/ltl-echo renderer, `!(`). Closes sat's pan.m.
                               // 31->32: `has_priority` now counts each `run/proctype … priority N` (Opt_priority,
                               // spin.y:876), `get_priority`, and `_priority` ref — so priorities.pml gets the
                               // `if (TstOnly) return (II+1 == now._nr_pr)` end-state guard (+ T3/T4 on its
                               // assign/printf). Closes priorities' pan.m.
                               // 32->38: the full async receive statement (8.E12) closes pan.m for the async recv
                               // models (p102/p107/p108/p248/p312/snoopy/…). Rendezvous recv models match pan.t/pan.b
                               // but NOT pan.m (their boq handshake is a separate feature), so they don't count here.
                               // 38->39: channel-status ops (len/full/empty/nfull/nempty, 8.E12) render as the
                               // q_len/q_full executable predicates (pangen2.c:2508-2565), closing hajek's pan.m.
                               // 39->40: inline-substituted mtype args render by NUMBER (8.E15) — the pan.m
                               // `//STATE` comment uses the same source text as the settr, so abp's pan.m closes
                               // alongside its pan.t (its executable body already numbered mtypes).
                               // 40->41: 8.E12b has_xu XUSAFE q_R_check/q_S_check prefix closes sort's pan.m.
                               // 41->48: the rendezvous (u_sync) boq handshake (8.E10) — send publishes `boq`
                               // after qsend, recv pre-guards on `boq` and releases it (Rule-2 fairness) once the
                               // offer is consumed (pangen2.c:2655/2760/3012). Closes pan.m for the 7 rendezvous
                               // models whose only pan.m divergence was the handshake: p101/p105.1/p117/
                               // eratosthenes/ex_2 (pure, u_async==0) and calculator/p347.pftp.ses5 (mixed,
                               // u_async>0). Async-only models are byte-identical (the handshake is u_sync-gated).
                               // 48->50: the channel poll expression (8.E11, C's 'R' node pangen2.c:3039) closes
                               // pan.m for p329/p330 — their `p327.upper.h` guards `r_state==N && flow_to_ses[1]?[c]`
                               // were the last bail. Both are pure-async, so the IF branch (no not_RV/xu prefix) fires.
                               // 50->59: the never-claim per-state reporting block (pangen2.c:1757-1780) + the
                               // IfNotBlocked suppression for claim states (pangen2.c:1741). Closes pan.m for the
                               // claim-bearing walked models whose only divergence was that block: ex_6,
                               // ltl_always_eventually, ltl_example, p123, petersonN, salesman1/2, werkplaats, zune.
                               // 59->61: seeding the mtype table when re-parsing an LTL-lowered claim fixes the
                               // poll/recv mtype-arg classification (`inp?[red]` -> Const match, not a bound var).
                               // Closes mobile1/mobile2, whose sole pan.m divergence was the dropped `qrecv` match.
                               // 61->62: the set_priority statement (8.E9) closes rtos1's pan.m.
                               // 62->64: RemoteLabelNum renders the label NAME in terse context (review fix,
                               // pangen2.c:3242) — fixes the assert source-text of a remote-label assert. Closes
                               // bakery + ex_3a.
                               // 64->66: channel-status ops global in has_global (pangen2.c:2282) — closes
                               // diskhead + dtp (their `//STATE` settr Global_ref for `len`/recv-in-atomic guards).
                               // 66->69: multi-claim `_spin_nvr.tmp` line numbers are cumulative (C appends all claims
                               // to one temp file, ltl_list main.c:1209; lower_ltl now concatenates + parses once).
                               // Closes leader, leader_pre, pftp pan.m.
                               // 69->70: a non-destructive poll STATEMENT `ch?<vars>` on a rendezvous channel emits
                               // `uerror("polling rv chan")` (pangen2.c:2760, now->val>=2), not the boq handshake.
                               // Closes train pan.m (train now fully closed: pan.h/t/m/b).
                               // 70->71: an mtype CONSTANT renders via the GLOBAL `_unnamed_` list (8.E15, task #27) —
                               // the `//STATE` comment uses the same source text as the settr, so test_mtype's pan.m
                               // closes alongside its pan.t. (Its executable body already numbered mtypes via value_of.)
const FLOOR_PAN_M: usize = 78; // +patterns pc10 — full corpus
                               // 32->37: a claim heads its pan.m/pan.b blocks with `/* CLAIM name */`, not `/* PROC
                               // name */` (pangen2.c:1009). This was the sole pan.b diff for the claim-bearing walked
                               // models (ex_6, ltl_always_eventually, salesman1/2, sat, werkplaats).
                               // 37->53: the full async receive statement (8.E12). pan.b (undo: unrecv + restore) has
                               // no boq handshake, so it matches for BOTH async recv models AND rendezvous recv models
                               // (whose pan.m still diverges) — the biggest single jump.
                               // 53->56: channel-status ops (8.E12) — hajek (no xu; its pan.m also closes),
                               // ltl_example (the `len(q)` guard in its LTL claim), and cambridge. cambridge is a
                               // has_xu model: its undo (pan.b) has no channel-status guard, so the deferred `!terse
                               // && has_xu` XUSAFE prefix (pangen2.c:2509-2564, 8.E12b) does not affect pan.b — only
                               // its pan.m diverges (emit-but-diverge). This is why the channel-status op is NOT gated
                               // on has_xu: gating would have lost cambridge's (correct) pan.b.
                               // 56->60: remote label refs (8.E13b) — bakery, ex_3a, petersonN, zune. Their claims
                               // reference `proc[i]@label`, decomposed to `proc[i]._p==<seqno>`; their undo (pan.b)
                               // now matches (bakery's pan.t too). pan.m of these still diverges elsewhere, so no
                               // pan.m floor bump. (train/mobile1/mobile2/p123 still bail on other features.)
                               // 60->61: 8.E6 printm lets test_mtype walk; its pan.b is byte-exact (pan.t/m near-miss).
                               // 61->67: the channel poll expression (8.E11) lets the poll-bearing models walk; their
                               // undo (pan.b: a poll is side-effect-free -> `;`) matches even where pan.m still
                               // diverges. Closes p329/p330 (also pan.m), and mobile1/mobile2/p123/pftp (pan.b only —
                               // their pan.m still needs never-claim reporting / remote-var).
                               // 67->68: the set_priority statement (8.E9) closes rtos1's pan.b (the o_priority undo
                               // case, gated by any_undo(SET_P)=true).
                               // 68->69: the recv `nr_bup` `now->val >= 1` slot for a poll statement (review fix,
                               // pangen2.c:1446) fixes train's poll vector-backup accounting -> train's pan.b closes.
                               // 69->71: channel-status ops global in has_global (pangen2.c:2282) — closes
                               // diskhead + dtp (their undo settr Global_ref).
const FLOOR_PAN_B: usize = 78; // +patterns pc10 — full corpus
const FLOOR_PAN_P: usize = 78;
// 77/78: 61 empty + 16 well-formed non-empty echoes (8.I0). The 78th,
// patterns.pml, diverges by an ORACLE QUIRK: its `pc10` formula contains
// `!R& X(...)` (a bitwise `&` with a temporal `X` operand — malformed), and the
// oracle echoes it with a leaked token id (`(!(R)&337)`). `spin_parser::parse_ltl`
// correctly rejects the malformed formula, so we do not reproduce the bug.
const FLOOR_GEN_TXT: usize = 78; // +patterns pc10 echo — full corpus

fn root() -> String {
    {
        // Normalized, so the path handed to `preprocess` is the SAME one the oracle was
        // invoked with. cpp echoes it verbatim into its `#` line markers and the port now
        // keeps it verbatim (as C's `Fname` does), so a `..`-carrying root would put
        // `crates/spin-pangen/../../Examples/x.pml` into pan.c's `S_F_MAP` and every
        // `file:line` the goldens pin.
        let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
        std::fs::canonicalize(&raw)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(raw)
    }
}

#[test]
fn generation_matches_oracle_ratchet() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    // Both are tracked in git, so their absence is a broken checkout, not a
    // lane to skip: skipping made the headline 78/78 × 7 gate pass silently
    // while comparing nothing (ROADMAP 0e).
    assert!(
        Path::new(&gdir).exists(),
        "no tests/golden — the oracle goldens are tracked; this lane cannot run without them"
    );
    let manifest_path = format!("{root}/tests/corpus/MANIFEST.txt");
    let manifest =
        fs::read_to_string(&manifest_path).unwrap_or_else(|e| panic!("read {manifest_path}: {e}"));

    // (golden filename, accessor, floor, running ok count)
    let mut tally: [(&str, usize, usize); 7] = [
        ("pan.c", FLOOR_PAN_C, 0),
        ("pan.h", FLOOR_PAN_H, 0),
        ("pan.t", FLOOR_PAN_T, 0),
        ("pan.m", FLOOR_PAN_M, 0),
        ("pan.b", FLOOR_PAN_B, 0),
        ("pan.p", FLOOR_PAN_P, 0),
        ("gen.txt", FLOOR_GEN_TXT, 0),
    ];
    let mut total = 0;

    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let base = Path::new(line).file_name().unwrap().to_str().unwrap();
        let model = format!("{root}/{line}");
        // The corpus is known-parseable and `generate` is total over it, so a
        // failure here is a real regression, not a model to silently skip (R4).
        let pre = spin_lexer::preprocess(Path::new(&model), &[])
            .unwrap_or_else(|e| panic!("preprocess {base}: {e:?}"));
        let prog =
            spin_parser::parse_program(&pre).unwrap_or_else(|e| panic!("parse {base}: {e:?}"));
        // Canonical path = how the oracle was invoked (it is embedded in the
        // pan.c/.h banners and pan.m `// STATE` comments — plan D5).
        let fname = std::fs::canonicalize(&model)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(model.clone());
        let pan =
            spin_pangen::generate(&prog, &fname).unwrap_or_else(|e| panic!("generate {base}: {e}"));
        total += 1;

        let got: [&[u8]; 7] = [
            &pan.pan_c,
            &pan.pan_h,
            &pan.pan_t,
            &pan.pan_m,
            &pan.pan_b,
            &pan.pan_p,
            &pan.gen_txt,
        ];
        for (slot, bytes) in tally.iter_mut().zip(got.iter()) {
            // Every model has all seven goldens (verified); a missing one is a
            // setup error that must fail, not silently pass (R4).
            let golden_path = format!("{gdir}/{base}/{}", slot.0);
            let golden =
                fs::read(&golden_path).unwrap_or_else(|e| panic!("read {golden_path}: {e}"));
            if *bytes == golden.as_slice() {
                slot.2 += 1;
            }
        }
    }

    for (name, _floor, ok) in &tally {
        eprintln!("gen corpus {name}: {ok}/{total} match");
    }
    eprintln!("gen corpus: {total} models");
    // The whole corpus must be processed; a shrunk MANIFEST or skipped model
    // would otherwise let a floor pass on fewer models (R4).
    assert_eq!(
        total, 78,
        "expected all 78 corpus models, processed {total}"
    );
    for (name, floor, ok) in &tally {
        assert!(
            *ok >= *floor,
            "gen corpus {name} regressed: {ok} < floor {floor}"
        );
    }
}
