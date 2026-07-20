# Phase 8 Sub-Plan — Verifier Generator (`spin-pangen`) — CONSOLIDATED

> **This is the canonical Phase 8 sub-plan** (the file the master plan,
> `plans/spin-rust-migration.md` §"Phase 8", asks for). It is the synthesis of two
> independent plans — `plans/spin-rust-migration-phase8-claude.md` (Opus) and
> `plans/spin-rust-migration-phase8-codex.md` (gpt-5.5) — keeping the stronger half
> of each. See the **Appendix (Synthesis decisions)** for what was taken from where
> and how conflicts were resolved.
>
> **Differential target.** `spin -a model.pml` emits six files — `pan.c`, `pan.h`,
> `pan.m`, `pan.t`, `pan.b`, `pan.p` — plus `gen.txt` (captured stdout/stderr),
> each **byte-for-byte identical** to `tests/golden/<model>/{…}` over all 78 corpus
> models. **Stronger gate (master Step 8.7):** the emitted `pan.c` must compile with
> `cc -O2` and produce the same verification verdict + state/transition counts as
> the oracle's `pan.c`.
>
> This is the largest, hardest phase: ~26 KLOC of C across `pangen1-7.c/.h`. Read §0
> and the verified anchors box before writing any code.

### Verified empirical anchors (independently re-checked against the goldens)

| Fact | Value | Why it matters |
|---|---|---|
| distinct content per file | pan.c **78/78**, pan.h **78/78**, pan.m **78/78**, pan.t **77/78**, pan.b **73/78** | each file gated independently; a passing pan.t ≠ passing pan.m |
| **`pan.p`** | **1 distinct / 78** (2391 lines, constant) | a pure-template **freebie** — the first byte-exact rung |
| `gen.txt` | **61 empty / 17 non-empty** | cheapest end-to-end win after pan.p |
| banner line 1 | **1 distinct across all 78** | version is a fixed `const`; **no `__DATE__`/`__TIME__`/timestamp anywhere** |
| only host/path-varying text | absolute source path + version const | caller passes the same abs path the diff harness uses (as in Phase 7) |

> **Validation applied (2026-06-24).** An independent adversarial review
> (`plans/spin-rust-migration-phase8-validation.md`; verdict *sound with noted
> fixes* — 0 Critical / 3 Major / 7 Minor / 4 Nit) reproduced **every** empirical
> anchor exactly and confirmed all 41 template citations, and surfaced fixes now
> folded in below — chiefly: merging is **always-on and NOT flag-gateable** (D7),
> `has_provided → merger=0` for pathfinder.pml (D7b), the `putcode` citation
> correction (dstep.c:205-312), and several anchor nits. See that report for the
> full finding list with evidence.
>
> **review2 fixes folded in (2026-06-24).** A second adversarial review
> (`plans/spin-rust-migration-phase8-review2.md`) re-verified the above and surfaced
> five new findings, all applied here: **CRITICAL-1** — `eventmap`/`EVENT_TRACE` is
> **in-corpus** (`leader_trace.pml`'s `notrace` block), so it is no longer deferred
> (new D10 + step 8.E17); **MAJOR-1** — the merge-annotation pass is renumbered as
> **8.F0, ahead of the Stage E walker** that consumes its `merge_*` fields;
> **MINOR-1** — multi-claim `gen.txt` list is `ready`-order (reverse of ltl decl
> order) with a leading space; **MINOR-2** — the ignored CLI differential moves to
> `gen-all`; **NIT-1** — the DoD now requires the seven per-file corpus lines that
> are actually printed.

---

## STATUS (2026-06-25) — done / partial / missing

**Whole-file byte-exact vs the oracle (78-model corpus):**

| File | Match | Notes |
|---|---|---|
| `pan.p` | **78/78** ✅ | invariant template (8.1b) |
| `gen.txt` | **77/78** ✅ | the 78th (patterns.pml) is an oracle quirk — a malformed `!R& X(...)` formula leaks a token id; correctly not reproduced |
| `pan.t` | **28/78** | leaf/merge/branch/assert + channel send/recv + p105.2/p108/p248 (`proc_is_safe` `g` flag) + atomic p97.1/p97.2/ex_5/priorities (8.E14 `put_sub`) |
| `pan.m` | **26/78** | the pan.t set minus priorities/sat/wordcount (priorities needs `priority`-on-run; pan.t-only near-misses) |
| `pan.b` | **27/78** | + sat.pml (backward moves match; pan.t/m diverge); atomic p97.1/p97.2/ex_5 match all three |
| `pan.h` | **28/78** whole-file ✅ | prefix tiers (`panh_section`): H1-H4 69, H1-H5 64, H1-H6a 56, H1-H6b 54, H1-H9 54. **8.H1 tail landed → whole-file 28/78** (channel-free). Remaining: per-channel `Q{n}` structs (channel models) + earlier divergers (REM_REFS/event-trace/pftp) |
| `pan.c` | 0/78 whole-file | **C1-C6 prefix 78/78** (`panc_section` gate); C7+ not emitted |

The 10 fully-matching models exercise `printf` (±args), `'c'` guards (incl. `run` and
`(1)` skip-true), `else`, `ASGN`, `incr`/`decr`, the `@` end state, the `_pid`/`_p`/
`_priority` predefs, **local-var `(cond)->stmt` merge chains**, and **`if`/`do`
branches** (the recursive `put_seq` + multi-edge `put_branch` + `huntele` + `DONE`
tracking, the `has_lab` merge veto, and `ElNode::Break` do break-targets). i.e. the
Stage-E walker + Stage-F merger + multi-edge FSM are proven end-to-end on the
branch + leaf subset. Remaining: **63 bail** (channels/atomic/assert/printm), **5
emit-but-diverge** (never-claims: ltl_example, ltl_always_eventually, patterns,
ex_3a, bakery). (✅ = byte-exact/landed · 🟡 = partial · ⬜ = not started)

**Session 2026-06-25 commits:** `2ef3e23` C4 generic-routing + `_pid` (6→7) ·
`3493c76` S1–S5 walker refactor (`Walk`/`CaseBackup`, byte-identical) · `3b59179`
`ElNode::Break` (branch phase 1) · `32ee14e` fsm multi-edge build (phase 2) ·
`6267faf` `put_seq` + incr/decr (phase 3a, 7→9: ex_1a/ex_4) · `adfb077` `has_lab` +
if-join order (phase 3b, 9→10: loops) · `3cc4ab2` assert (10→16: +ex_3c, p116,
p320, manna_pnueli, peterson, welfare) · `dea527c` channel async send (16→17:
+ex_1f; spin-sym `Symbol.nid`, ModelFacts `mpars`/`u_async`/`u_sync`) · `10a7d58`
channel async recv (17→21/23/24) · `dbb397e` `proc_is_safe` for `run` (21→24:
+p105.2/p108/p248; settr `g` flag via the target's `unsafe`/`has_ini` flag) ·
`3c07895` atomic/`{}` blocks (8.E14 `put_sub`, ATOMIC + NON_ATOMIC; `Tt0`/`Tt1`
threading, `typ_seq`/`scan_seq`/`mark_seq`) 24→28/26/27: +p97.1/p97.2/ex_5 (all
three) + priorities (pan.t). d_step (`putcode`) next; sort/pathfinder near-miss.

**Channels (8.E10-E12) — in progress.** Send (ex_1f, `dea527c`) and async store-form
recv (`10a7d58`, 17→21/23/24) done. **`proc_is_safe` for `run`** (pan.t 21→24:
p105.2/p108/p248) landed: `has_global(run X)` (`pangen2.c:2253`) is the target
proctype's `unsafe` flag (`spin.y:160`) — set when its body's last initializer is a
channel/array init or a scalar init that may read a global. `fact`/`ack` declare a
local `chan child = [1] of {…}`, so `run fact/ack(...)` is global and the settr `g`
flag is 1. **NB — the empirical pan.t diff for these three was the `Global_ref`
field, not the `tpe` this STATUS had guessed** (verified via per-line diff: tpe was
already correct; only `g` was 0-vs-1). The same `has_global` is now threaded through
the FSM merger (`eligible`/`canfill_in`) so the merge analysis and the settr flag
agree, as in C (it was a no-op on the corpus — pan.m/pan.b unchanged). Remaining next
sub-steps, in order: **channel-status guards** (`full`/`empty`/`nfull`/`nempty`/`len`
in `'c'` conditions, feeding `Tpe`'s `hidden()` mixing logic — for OTHER models, e.g.
ltl_example; 8.E12), then **const/eval recv-match** + the `_` sink + multi-field/mtype
message args, then rendezvous (`u_sync`) and sorted (`!!`)/random (`??`)/poll.
`wordcount` matches pan.t
but not pan.m/pan.b — a separate near-miss to chase.

**CURRENT (2026-07-07, + for/select FULLY closed — pan.c 75/78, pan.t 75/78).**
Corpus **pan.c 75**, pan.h **75**, **pan.t 75**, pan.m **76**, pan.b **76**, pan.p 78, gen.txt 77.
**Stage F for/select is DONE**: **for_example** and **for_select_example** are byte-exact on
ALL 7 files. Two parts: (1) the **forsel lowering** (`for (structvar in chan)` → C's
`for_index` STRUCT branch + `for_body`, a pre-flow pass with block-scope `_f0r_t3mp` temp
naming + struct recv/send rotation + a dead-var struct-field identity fix); (2) **walk_struct**
(struct-LOCAL variable dumping in pan.c: per-field INIV/LOGV/c_var byte-dump + genconditionals
walk2_struct/Done_case with per-instance `ini_struct`/`cpnn` field Nids + the `logval("m")`
typedef-leak fix + `Symbol.no_init` synthetic-temp INIV skip + the for-body-close DO src_ln
line). The **3 remaining pan.c misses**: ltl_gen (LTL struct-array global), patterns (50-claim +
malformed formula), p123 (fix_dest). pan.t also misses those 3.

**Older CURRENT (scan_seq goto-escape — pan.t 73).**
The **scan_seq goto-ESCAPE** (pangen2.c:2207 — a goto leaving an atomic marks the body
I_GLOB via mark_seq and prints `/* mark-down line N status 772 = 0 */` before the head
settr) is now DONE, closing **dtp** and **cambridge** FULLY (all 7 files each). Ported
faithfully: `find_target` (2140) follows GOTO/BREAK chains (not the direct label);
`seq_has_el` (2178) walks the raw `nxt` chain that `loose_ends` extends past the atomic
into the proc continuation (a forward jump is internal, a backward jump escapes),
descending only `f->sub` = branch/unless (not nested atomic bodies), with persistent
CHECK3 breaking do-loop cycles; status 772 = L_ATOM(4, patch_atomic) | 512 (find_min) |
256 (seq_has_el). The earlier flat port over-fired (14 vs 9) precisely because it lacked
find_target chaining + the forward-into-continuation boundary. Codegen-only (pant's own
flow; sim stays 78/78).

**Earlier this session (pan.c 62→73):**
8.E17 (trace/notrace) closed leader_trace (all 5 files, 2 review findings + 3 more
addressed). The `add_el` special-label-goto skip (accept/end/progress label on a
`goto` → preceding `(1)` skip that marks a real state, flow.c:559) closed p337.pftp.ses
fully + App.F.pftp's pan.c/h/m/b. Remaining 5 pan.c misses: for/select (for_example,
for_select_example), ltl_gen (struct-array + flow divergence), patterns (50-claim +
malformed formula), p123 (fix_dest). Plus 3 pan.t-only misses (App.F.pftp, dtp,
cambridge) that all need the ATOMIC-EXIT-BOUNDARY feature: when a goto/break exits an
atomic, C marks the last in-atomic element L_ATOM (settr atom=4) and the exit
transition non-atomic (atom=0). A dedicated atomic-flow step.
This session closed 8 pan.c misses (7 full models): **p319** (mtype consts registered
at their `mtype={}` source position in all_names → c_globals order), **leader/leader_pre/
pftp** (multi_init aggregate claim-select case + `#ifndef NOCLAIM` Air[] entry), **train**
(+ labtab post-order label ordering for visstate), **p347.pftp.ses5** (labtab post-order
for progstate), **diskhead** (labelled-inline wrapper takes the inline's start line), and
**dtp pan.c** (dolocal k counts forward `run` targets). The **5 remaining misses** (each
missing BOTH pan.c and pan.t) all need substantial features: **for/select** (for_example,
for_select_example — Stage F), **LTL struct-array + flow divergence** (ltl_gen, 86 vs 115
transitions), **malformed-formula + 50-claim** (patterns), and **fix_dest goto-split** with
mid-claim global-Seqno timing (p123). See tasks #37/#39/#41/#42 for per-model analyses.

| Stage | Step | Status |
|---|---|---|
| 0 wiring | 8.0 | ✅ |
| A emit | 8.1a/b/c | ✅ ntimes, pan.p 78/78, transcription guard |
| B gen.txt | 8.2 | ✅ empty path |
| C pan.h | 8.3 / 8.3b (H1-H4) | ✅ preamble + feature flags (prefix 68/78) |
| C pan.h | 8.4 (H5-H6) | ✅ `_nstatesN`/min/max/`_endstateN` (`states`), `T_ID`/`_T5`/`_T2`/WS/SYNC/ASYNC/NCORE (`header_defs`); prefix H1-H5 64/78, H1-H6a 53/78 |
| C pan.h | 8.5 (H7-H9) | ✅ H7 P-structs + H8-H9 state-vector (`state_vector`: Head0/Header/Header0/Head1 + StackSize + `doglobal` + sv[] + `} State;` + TRIX_v6 + HAS_TRACK + `dohidden`); prefix H1-H9 **54/78 == H6b** — byte-exact for every model that reaches it. `doglobal`/`dohidden` consult the dead-var auto-hide set (`globals::hidden_globals`), agreeing with `putstmnt`'s `now.` rule. Remaining pan.h misses diverge earlier (REM_REFS/event-trace/pftp/patterns), not H8-H9 |
| D pan.c | 8.6 (C1-C6) | ✅ head (prefix 78/78) |
| D pan.c | 8.7 (C7 Air/procname) | ✅ `code_lookup[]` + `Air[]`/`procname[]`/btypes-enum/`Btypes[]` (`panc::code_lookup_and_air`, after the walk's src-map). pan.c C1-C8 prefix 60/78 |
| D pan.c | 8.8 (C9 src/reached) | ✅ `src_ln`/`src_file`(S_F_MAP)/`reached`/`loopstate` + `src_all`/`flref` (`srcmap`: putsrc/putskip/unskip during the walk). pan.c C1-C7 prefix 60/78 |
| F merge | 8.F0 (annotation pass) | ✅ (superseded by 8.F1/8.F2) |
| E walker | 8.E0 scaffold | ✅ |
| E | 8.E1 CONST/NAME (`now.`/`Pn`/Index) | ✅ |
| E | 8.E2 unary/binary | ✅ |
| E | 8.E3 ASGN + undo | ✅ |
| E | 8.E4 `'c'` / ELSE | ✅ `'c'` (incl. `(1)` skip-true), ELSE (generic case 2 — C4 done) |
| E | 8.E5 ASSERT | ✅ `spin_assert(<exec>, "<terse>", II, tt, t)` (+6 models) |
| E | 8.E6 PRINT / PRINTM | ✅ PRINT (±args) + PRINTM (`/* YY */ printm(<arg>, "<list>"\|0)`; settr/STATE txt with in_settr `'`/`"`; list = arg symbol's mtype_name). test_mtype now walks → pan.b 60→61 (pan.t/m near-miss: recv mtype fields/tpe) |
| E | 8.E7 `.`/BREAK/GOTO/`@` | ✅ `@`, `.`(`.(goto)`), `do` break-target (`ElNode::Break`), `goto`/`break` (generic case 1 via `huntele`) |
| E | 8.E8 if/do options | ✅ recursive `put_seq` + multi-edge `put_branch` + `DONE` + `incr`/`decr` + `has_lab` veto (ex_1a/ex_4/loops). `put_sub` (atomic) now ✅ via 8.E14 (all 5 atomic/d_step models byte-exact) |
| E | 8.E9 RUN/SET_P/GET_P/priority | ✅ RUN→`addproc` (w/ priority arg, priorities.pml); GET_P/`get_priority` (8.E13a); **SET_P** `set_priority(a,b)` (pan.m `if(TstOnly)return 1;/*T30*/`+`set_priority`; pan.b `o_priority` undo w/ `any_undo=1`; pan.t comment; `has_global=1`); **`_priority` write** (`_priority=9`); `has_priority` facts now count SET_P + lvalue `_priority` (`walk::seq_visit_stmts`) → **rtos1.pml t/m/b/h all byte-exact**. `active proctype … priority N` uses the `Addproc(x,y)` macro (pan.h ✅); the call-site priority arg is a pan.c-startup detail (verified when whole-file pan.c lands) |
| E | 8.E10 send `'s'` | ✅ async `ch!args` (`q_full`/`qsend`/`unsend`) + sorted `!!` (qsend arg + xr-violation uerror) + **rendezvous `u_sync` boq handshake** (send `{ boq=ch }` post-qsend; recv pre-guard `if (boq!=ch) continue` + release `if (q_zero(ch)) { boq=-1; Rule-2 fairness }`; pure & mixed forms). Closes pan.m for 7 rendezvous models (p101/p105.1/p117/eratosthenes/ex_2 pure; calculator/p347.pftp.ses5 mixed) → pan.m 41→48. `m_loss`/`rvopt` never set by `spin -a` (deferred branches) |
| E | 8.E11 recv `'r'`/`'R'` | ✅ async store-form `ch?var` (`q_len`/`qrecv`/`unrecv`); const/eval match + `_` sink; **poll EXPRESSION** `ch?[a]`/`ch??[a]` (C's `'R'` node: IF `(q_len>0 && qrecv==k)` / ELSE `Q_has`, branch by `!random\|\|var_args==len`) → p329/p330; **non-destructive poll STATEMENT** `ch?<vars>` (keep-flag qrecv, no `unrecv` undo, `val>=1` nr_bup slot). REMAINING: random recv STATEMENT `??` (its `Q_has`/`XX` undo path) — **no corpus model** |
| E | 8.E12 LEN/FULL/EMPTY/… | ✅ executable `q_len`/`q_full` forms + has_xu XUSAFE `q_R_check`/`q_S_check` prefix (8.E12b, `!terse && has_xu`, per-op asymmetry) → closes sort pan.m (40→41). +hajek/ltl_example/cambridge |
| E | 8.E13 remote/PC_VAL/ENABLED/TIMEOUT | ✅ builtins enabled/pc_value/get_priority/timeout/np_ (8.E13a); remote label `@label` → `EQ(RemotePc,RemoteLabelNum)` (8.E13b, +bakery/ex_3a/petersonN/zune); **remote VAR** `proc[i]:var[j]` (C's `'p'`/`rem_var`: `putremote` render always-cast, `:`-parse gated on PNAME + shared `remote_var_suffix`, cross-cutting `REM_VARS`/`REM_REFS`/`merger=0`/`dataflow=0`; **byte-exact vs `./Src/spin -a` on synthetic models — NO corpus model**; the plan's "blocks train/mobile/p123" was a MISDIAGNOSIS); SET_P done via 8.E9. GAP: remote var inside `ltl {}` (needs proctype-seeded LTL parse + `ltl_mode` `:` render — no corpus model) |
| E | 8.E14 atomic/d_step | ✅ ATOMIC + NON_ATOMIC (`put_sub`, `Tt0`/`Tt1`, `typ_seq`/`scan_seq`/`mark_seq`) + d_step `putCode`/`put_dstep` — all 5 corpus atomic/d_step models byte-exact (p97.1/p97.2/ex_5/priorities/**life** t/m/b). No `unless` model in corpus (`put_escp` deferred); sort/pathfinder emit-but-diverge on XU/merger (separate steps) |
| E | 8.E15 comment/comwork sweep | ✅ (task #27 DONE) comwork switch complete for the corpus; inline-substituted mtype args render by NUMBER (C `ismtyp=0`). **mtype CONSTANT renders via the GLOBAL `_unnamed_` list** (C never sets `mtype_name` on a bare const — sym.c:261/mesg.c:817 — so `sr_buf(v,1,"_unnamed_")` mesg.c:707 resolves value→global-name-or-int; `pear`→`two`, out-of-range→int) → **closes test_mtype pan.t+pan.m** (floors 67→68, 70→71). `printm(<bare const>)`→`printm(<val>,0)`. Remaining comwork cases are documented no-corpus deferrals (ltl_mode `:` remote var, c_code, unless, annotate, old_priority `1`) |
| E | 8.E16 settr tpe0/tpe1 + I_GLOB | 🟡 full `Tpe`/`EPT`/`valTpe`/`hidden`/`cnt_seq`/`typ_seq` ✅ (timeout=6D, probe pair, >2→5D non-mixing; pan.t 50→52 ex_6/pftp); `I_GLOB` reduces to `has_global`, which now includes the decomposed remote refs (`RemotePc`/`RemoteVar` → 1, 8.E13 landed) |
| E | 8.E17 trace/notrace event-map | ✅ leader_trace.pml (all 5 files byte-exact). `notrace{}` = a passive monitor process at tn 0 (spin-flow ProcKind::ETrace/NTrace, active=0 so sim ignores it); EVENT_TRACE/endevent/NEGATED_TRACE + nstates_event/in_s_scope/src_event/reached_event/start_event (panh); the walk emits the compact event-scope send/recv guard + in_r_scope, `return 0` at `@`, IfNotBlocked-suppressed, no undo |
| F | 8.F1 data-flow (`dead`/`use`) | ✅ |
| F | 8.F2 full merger (`FSM_MERGER`) | ✅ leaf-linear + multi-edge FSM build (recursive `ana_seq`, branch options + `do` loop-backs) |
| G pan.c engine | 8.G1-8.G13 | ✅ whole-file **pan.c 73/78** — all templates transcribed (Code2*/Dfa/Xpt/Addq*/R*/SvMap, guarded) + `pang::emit_engine` + dolocal/doglobal/end_labs/do_var/spit_recvs/dumpclaims + channel per-queue machinery + **multi_init** (multi-claim claim-select case + Air[] wrap) + **labtab post-order** labels (visstate/progstate) + **mtype source-order** c_globals + **labelled-inline start-line** + **forward-`run` k** + 8.E17 trace + special-label-goto skip + **patch_atomic**/**scan_seq goto-escape** (dtp/cambridge full). 5 codex reviews addressed. Remaining 5 (each pan.c+pan.t): for/select (for_example/for_select_example), LTL struct-array+flow (ltl_gen), malformed-formula+50-claim (patterns), fix_dest goto-split (p123) |
| H pan.h tail | 8.H1 (H10-H12) | ✅ move macros + np_/`_startN` + ACCEPT_LAB/PROG_LAB (Code1/Code3) + NQS/Q0/Proto/qsend/Addproc + LOCAL..ALPHA_F + NTRANS + BFS/NCORE + end-guard. Whole-file pan.h 0→28/78. Per-channel `Q{n}` structs + Is_Recv landed later (28→49, genaddqueue) |
| H channels | 8.H (task #29 channel completeness) | ✅ (DONE) channel ARRAYS `chan c[N]` = N queues (nrqs, pangen1.c:925); cross-scope qid order (locals-first, mesg.c qmake — closes calculator); **struct-typed message expansion** `chan x of {m}; x!foo`→`x!foo.b,foo.i,foo.c` (C's `expand`/`mk_explicit` structs.c:576, via `structexp` pre-flow pass + facts leaf-code expansion + source-order Nid for typedef chan fields + `name_fields` executable render + base-symbol logval). Byte-exact vs `./Src/spin -a` on synthetic scalar/nested/array models; **zero corpus move** (for_example/for_select also need `for`/`select`, Stage F). Gated bails (never wrong bytes): array-of-struct (C fatals), chan-field-as-channel `foo.c!msg` (per-instance cpnn Nid + field queue unported), struct `run` args |
| I | 8.I0 multi-claim/LTL gen.txt | ✅ (77/78) |
| I | 8.I1 spin-cli `spin -a` | ⬜ |
| I | 8.I2 corpus_gen gate | ✅ |
| J verdict gate | 8.J1 | ⬜ |
| K | 8.K0 | scan codebase for "DEFERRED" or "GAP" comments and tackle those | ⬜ |

**Biggest remaining blocks (rough order):**
1. **Stage E remainder** (grows pan.t/m/b 6→78): branches (8.E8 + multi-edge FSM
   build), generic routing for `.`/goto/break/else (C4), atomic/d_step (8.E14),
   channel send/recv + ops (8.E10-E12), assert/printm/set_p, full `Tpe`/I_GLOB
   (8.E16), remote refs (8.E13), event-trace (8.E17).
2. **pan.h H5-H12** (8.4 / 8.5 / 8.H1) — per-proctype P-structs + state-vector +
   queue structs + tail.
3. **pan.c C7-C20 / Stage G** (8.7 / 8.8 + 8.G1-8.G13) — the runtime-engine bulk
   (mostly template arrays + structural tables).
4. **spin-cli `spin -a`** (8.I1) and the **verdict-equivalence gate** (8.J1).

**Review remediation (this session):** a codex/GPT-5 deep review of Stage E
(`plans/spin-rust-migration-phase8-stageE-review.md`) → 6 fixes applied
(C1/C2/C3/C5/C6/C7, all latent gate-holes/order divergences); deferred **C4**
(generic routing — folds into 8.E7/8.E8), **C8** (`hidden&64`), and cleanups
**S1-S5** (notably **S2** `WalkCtx` + **S3** unified `CaseBackup`, recommended
before the branch/atomic/goto work).

---

## 0. Scope reality (read first)

### 0.1 What `spin -a` does (the pipeline)

`spin -a model.pml` runs (`Src/main.c:1180-1196`):

```
parse (spin.y) → loose_ends() → chanaccess()
  → ana_src(dataflow, merger)   [Src/pangen5.c:713 — FSM analysis & statement merging]
  → sched()                     [Src/sched.c:622]
       └─ if (analyze) gensrc(); [Src/sched.c:651 → Src/pangen2.c:207]
          multi_claims();        [Src/sched.c:602-619 — only stdout besides ltl lines]
```

Core entry point: **`gensrc()`** (`Src/pangen2.c:207`), preceded by **`ana_src()`**
(`Src/pangen5.c:713`), which annotates the `spin-flow` `Element`/`Sequence` graph
with data-flow (`dead`/`use`) info and performs **statement merging** that
materially changes the emitted transition tables. (`ana_src` is guarded —
`main.c:1188-1196` runs it only when `!s_trail && (dataflow||merger) &&
(!replay||has_code)`; with the defaults on it always runs for `-a`, but keep the
guard in the Rust structure for when `-S`/replay land — Validation gap 2.) `gensrc` opens five files at
`Src/pangen2.c:214-218`, creates `pan.p` at `Src/pangen2.c:756-762`, and closes
`pan.c` after `t_id_lkup` + end marker at `Src/pangen2.c:764-770`. `gen.txt` is the
captured stdout/stderr (`tools/oracle/capture_golden.sh:33-35`), **not** a pangen
file.

### 0.2 The output surface — six files + gen.txt

| fd | file | role | distinct |
|---|---|---|---|
| `fd_tc` | `pan.c` | main routines, banner, src tables, gen* sections | 78 |
| `fd_th` | `pan.h` | `#define`s, P-structs, State struct, macros | 78 |
| `fd_tt` | `pan.t` | `settable()`/`settr()` transition topology | 77 |
| `fd_tm` | `pan.m` | forward-move `switch(t->forw)` (executable C) | 78 |
| `fd_tb` | `pan.b` | backward-move `switch(t->back)` (undo) | 73 |
| (late) | `pan.p` | BFS_PAR boilerplate — **invariant** | 1 |

### 0.3 Templating engine — `ntimes` + `static const char *X[]`

The `pangen1.h..pangen7.h` files (~18 KLOC) are **not headers** — they are arrays of
C source-text lines, emitted verbatim by `ntimes` (`Src/pangen1.c:486-493`):

```c
ntimes(FILE *fd, int n, int m, const char *c[]) {
  for (j=0; c[j]; j++)
    for (i=n; i<m; i++) { fprintf(fd, c[j], i,i,i,i,i,i); fprintf(fd, "\n"); }
}
```

Each line is a `printf` format whose `%d`s are filled with loop counter `i` (passed
up to **6** times). Most calls are `ntimes(fd,0,1,X)` (emit once); some iterate per
proctype. **Audit the arrays first** — they use only `%d`/`%%`/literal text, so the
Rust `ntimes` needs only a tiny formatter, not a full printf.

### 0.4 Two distinct AST→C renderers (do not conflate; neither is `spin-pp`)

1. **`putstmnt(fd, now, m)`** (`Src/pangen2.c:2389-3315`) — emits **executable C**
   into pan.m (`now.ncrit = (((int)now.ncrit)+1);`): resolves names to `now.<g>` /
   `((Pn *)_this)-><l>`, inserts `Index(...)` bound checks, masks, etc. Giant switch
   over `ntyp`.
2. **`comment`/`comwork`** (`Src/pangen3.c:286-545`) — emits the **human-readable
   source text** (the `tp` string in `settr`, and the `// STATE n - file:line -
   [text]` comment in pan.m), e.g. `"ncrit = (ncrit+1)"`. Its own spacing/paren
   rules; `in_settr` tweaks string-literal escaping.

Both must be byte-exact.

### 0.5 Prerequisites already built, and gaps to close

Built: `spin-flow` (`Element`/`Sequence`, `seqno`/`Seqno`, status bits, if/do `sub`,
goto/break fixups — Phase 8 must reuse the **same** numbering Phase 7's sim uses, so
pan.m `// STATE N` matches the sim's `(state N)`), `spin-sym` (typed/sized/scoped
symbols, mtype numbering, channel typing/`Nid`, struct layout), `spin-ast`/
`spin-parser`/`spin-ltl` (AST + ltl strings for gen.txt).

**Gaps to close *in Phase 8* (surfaced by diffs, not assumed):** `ana_src`
data-flow (`dead`/`use` → `FSM_use`), statement merging
(`merge`/`merge_start`/`merge_single`/`merge_mark`/`merge_in`), per-element
global/local classification (`I_GLOB`, `AllGlobal`, `Tpe`/`EPT` op-class tags for
`settr`'s tpe0/tpe1). These live in `pangen5.c` (`FSM_ANA`/`FSM_MERGER`/`ana_stmnt`/
`ana_var`) and `pangen2.c` (`Tpe`/`cnt_seq`/`typ_seq`). They are **codegen-only**, so
they belong in `spin-pangen` (or a shared `spin-flow::ana` module) — **not**
retro-fit into the simulator. Note `spin-flow`'s `Element` exposes no
`dead`/`use`/merge fields today, so this needs **either** adding per-element
analysis state to `spin-flow` **or** (preferred, to keep `spin-flow` stable) a
side-table keyed by `ElId` inside `spin-pangen` (Validation gap 3).

### 0.6 Decisions

- **D1 — Buffer type is `Vec<u8>`, not `String`.** Defensive: C emits the source
  *path* byte-by-byte (`fprintf("%c", oFname->name[i])`, `pangen2.c:226-234`), and
  future models could carry non-ASCII literals. (Every *current* golden pan.* is
  pure ASCII — Validation M1 — so `String` would suffice for the corpus today;
  `Vec<u8>` removes a latent UTF-8 hazard for ~free.) Append via ASCII-only helpers.
  *(Adopted from codex.)*
- **D2 — API:** `generate(program: &spin_ast::Program, model_path: &str) ->
  Result<GeneratedPan, Error>` returning `GeneratedPan { pan_c, pan_h, pan_m, pan_t,
  pan_b, pan_p, gen_txt: Vec<u8> }`. `generate` owns the internal pipeline
  (`sym::build` → `flow::build` → `ana_src`), and exposes sub-emitters for section
  tests. *(codex signature; Opus's explicit-deps form kept available for tests.)*
- **D3 — Mirror C's interleaved multi-file write order exactly.** Six in-memory
  `Vec<u8>` buffers, written in the **same statement order** as `gensrc()` (a single
  logical step often writes 2-3 files). Flush at end. Do **not** reorder emits to
  "tidy" — byte-identity depends on C's exact sequencing **and** on shared counters
  (`uniq`, `Unique`, `Pid_nr`, `multi_oval`, source skip lists) advancing in order.
- **D4 — Templates ported verbatim as Rust `pub const X: &[&str]`** in one
  `templates.rs`, transcribed character-for-character (incl. `\t`, `%d`, `%%`).
  Guarded by a transcription check (Step 8.1c). `ntimes` ported once.
- **D5 — Path & version.** `oFname->name` (abs source path) appears in the pan.c/.h
  banners, `src_file0`/`PanSource`, and pan.m `// STATE` comments; goldens embed
  `/home/dougct/Spin/Examples/...`. The diff harness invokes with the same abs path
  (as Phase 7), so it matches naturally — document that relocating the repo requires
  regenerating goldens. `SpinVersion` is a fixed `const`
  (`"Spin Version 6.5.2 -- 18 September 2025"`, `Src/version.h:9`) — **verified: one
  distinct banner across all 78, no timestamp**.
- **D6 — Host width is explicit.** `WS`/`G_long`/`G_int` come from C `sizeof`
  (`Src/pangen1.c:85`, `Src/pangen2.c:237-238`); the 64-bit-Linux goldens are
  **8 / 8 / 4** (`hello.pml/pan.h:7-8,146`). `typ2c`/`put_ptype` also key off
  `sizeof(long)*8` (`pangen1.c:1279`) for bitfield widths — a fourth host-width
  input (Validation N4). Emit all as named consts; a cross-arch run needs
  regenerated goldens.
- **D7 — `merger=1`/`dataflow=1` are ON by default (`main.c:55`) and merging is
  NOT flag-gateable for byte-identity.** `#define MERGED 1` is emitted
  *unconditionally* whenever `merger` is on (`pangen2.c:414-415`), so **77/78
  goldens carry it** (all but pathfinder — see D7b). The merge/flow-lowering pass
  must therefore be **always-on** (a no-op-capable pass) and land **before the
  Stage E walker** — it is numbered **8.F0** for exactly this reason (review2 —
  MAJOR-1), since the walker reads `FSM_MERGER`'s `merge_*` fields and C runs
  `ana_src` before `gensrc` (`main.c:1188-1194`). You cannot turn it off for
  "simple" models without deleting their `#define MERGED 1` line and changing their
  transition shape. Even the smallest non-trivial models renumber — ex_1a's pan.m
  jumps STATE 1→5, ex_4 jumps 22→26; only hello and p95.1 are contiguous.
  (Validation Major-1.)
- **D7b — `has_provided` forces `merger=0` (pathfinder.pml).** `main.c:1188-1190`:
  `if (has_provided && merger) merger = 0;`. The sole corpus model with a `provided`
  clause is **pathfinder.pml** — therefore the **only** `merger=0` model and the
  **only `pan.h` without `#define MERGED`**. Compute `has_provided`, set
  `merger=0`, suppress `#define MERGED`, and skip merging for it; use pathfinder.pml
  as the dedicated test of this path. (`rtos1.pml`'s "provided" is only a comment —
  genuine count is 1.) (Validation Major-2.)
- **D8 — `separate=0`** (no `-S`); `unless` (0 models), `c_code`/`c_expr`
  (0 models) are **deferred** — but port **branch stubs** so the Rust structure
  stays 1:1 with C and the dead branches are obvious. **`eventmap`/`EVENT_TRACE` is
  NOT deferred (review2 — CRITICAL-1): `leader_trace.pml` is a corpus model with a
  `notrace { … }` block** (`Examples/leader_trace.pml:15`), so its golden carries
  `#define EVENT_TRACE 0` / `#define endevent _endstate0` / `#define NEGATED_TRACE 1`
  (`tests/golden/leader_trace.pml/pan.h:128-130`). `grep -Rsl '#define EVENT_TRACE'
  tests/golden/*/pan.h` → exactly that one model. The trace path is in-corpus scope —
  see **D10** and Stage E step **8.E17**.
- **D10 — `trace`/`notrace` event-map support is in scope (review2 — CRITICAL-1).**
  `spin.y:244-255` sets `eventmap` and creates an `E_TRACE`/`N_TRACE` ready process
  (process kinds added to `btypes` at `Src/spin.h:23`). `pangen2.c:449-455` emits the
  `EVENT_TRACE`/`endevent`/`NEGATED_TRACE` `#define`s (`NEGATED_TRACE` only when
  `eventmap[2]=='o'`, i.e. `:notrace:`); `eventmapnr = fproc(eventmap)`. The
  event-trace process is handled like a claim in `putproc`
  (`pangen2.c:1009` shares the `N_CLAIM || E_TRACE || N_TRACE` path; extra
  `Pid_nr==eventmapnr` lines at `1004`, `1021-1026`), gets `dumpsrc` special-casing
  (`pangen3.c:193`, `252`), `in_s_scope`/`in_r_scope` overrides, send/recv `II ==
  -EVENT_TRACE` guards (`pangen2.c:2568-2572`, `2672-2675`), `@`/stop guards
  (`pangen2.c:3291-3297`), undo short-circuits (`pangen4.c:54`, `62`), and is excluded
  from various local/global emit branches across `pangen1.c`/`pangen6.c` (e.g.
  `pangen1.c:742,763,1138`, `pangen6.c:700,793,1739,1817,1851`). Use
  **`leader_trace.pml`** as the dedicated ratchet model for this path.
- **D9 — No seed/hash dependence in codegen.** `spin -a` is deterministic and
  seed-free (no RNG to port). Static hash constants in pan.c come from templates —
  **copy them, never regenerate algorithmically**. `./pan` is run-to-run
  deterministic (verified), enabling the verdict gate.

---

## 1. Output inventory — section-by-section map

Sections in **emission order**, producing C (`Src/file:line`), feeding template,
and a concrete golden anchor. Verified against `tests/golden/{hello,peterson,
calculator,test_mtype,patterns,leader}.pml/*`. *(Re-open each C block before porting
— some `putstmnt` branch spans are long; confirm exact local line ranges.)*

### 1.1 `pan.h`
| # | Section | C source | Template | Golden anchor |
|---|---|---|---|---|
| H1 | guard / `SpinVersion` / `PanSource` / `G_long`/`G_int` | pangen2.c:223-247 | — | hello/pan.h:1-18 |
| H2 | BFS/BFS_PAR + uchar/uint typedef macros | pangen2.c:249-317 | inline | hello/pan.h:19-85 |
| H3 | feature `#define`s (`HAS_*`,`NTIM`,`REM_*`,`M_LOSS`,`MERGED`,`VERI`,claims,`EVENT_TRACE`/`endevent`/`NEGATED_TRACE`) — model-specific | pangen2.c:340-455 | flags | hello/pan.h:86-128; multi-claim patterns/pan.h:129-130 (`NCLAIMS 50`); event-trace leader_trace/pan.h:128-130 (review2 — D10) |
| H4 | `S_F_MAP` typedef | pangen2.c:457-459 | — | hello/pan.h:129-133 |
| H5 | per-proctype `_nstatesN`/`minseqN`/`maxseqN`/`_endstateN` | putproc pangen2.c:996-1007 | flow min/max/last | test_mtype/pan.h:135-148 |
| H6 | `T_ID`/`_T5`/`_T2` | pangen2.c:637-648; tm_predef_np:165-181 | — | hello/pan.h:143-145 |
| H7 | per-proctype P-structs `typedef struct Pn{…}` + `Air n` | genheader pangen1.c:127-131; put_ptype pangen1.c:990-1048 | sym locals | hello/pan.h:160-179; locals test_mtype/pan.h:167-208 |
| H8 | multi-claim `Pclaim`/`NCLAIMS` wrapper struct | genheader pangen1.c:133-175 | — | patterns/pan.h:1039-1051 |
| H9 | core `Trans`/state-vector/trace types | genheader pangen1.c:194-242 | `Head0`,`Header`,`Header0`,`Head1` | hello/pan.h: `Trans`@193, `_Stack`@293, `State`@340-377 (spans past 240) |
| H10 | queue structs + prototypes | genaddqueue pangen1.c:1370-1423,1592-1604 | `Proto` | patterns/pan.h:1361,1383,1675 |
| H11 | move-file macros + `NTRANS` | pangen2.c:655-668,689 | — | patterns/pan.h:1269-1271,1687 |
| H12 | final decls / end guard | pangen2.c:741-750 | `Head1` | tail of every pan.h |

### 1.2 `pan.c`
| # | Section | C source | Template | Golden anchor |
|---|---|---|---|---|
| C1 | banner `/*** Generated …***/` + `/*** From source: …***/` | pangen2.c:461-462 | version+path | hello/pan.c:1-2 |
| C2 | includes/base macros + `#include "pan.h"` | pangen2.c:464-472 | `Pre0` | hello/pan.c:4-31 |
| C3 | `plunk_c_decls` (c_code — empty corpus stub) | pangen2.c:466 | — | hello/pan.c |
| C4 | global verifier vars (`now`,`q_*`,`p_name`,…) | pangen2.c:474-496 | `Preamble`,`Separate` | hello/pan.c:32-48 |
| C5 | `plunk_c_fcts` (c_update/c_revert stub block) | pangen2.c:496; do_locinits pangen1.c:320-333 | — | hello/pan.c:48-78 |
| C6 | `Index(x,y)` macro | pangen2.c:506-510 | — | — |
| C7 | `Air[]`/`procname[]`/`Btypes[]` | genheader pangen1.c:100-125 | — | per model |
| C8 | runtime search engine | pangen1.c:409-412 | `Code2a`(p1.h:9),`Code2e`(p6.h:9),`Code2c`(p6.h:95),`Code2d`(p1.h:1873) | hello/pan.c bulk |
| C9 | per-proctype `src_lnN[]`/`src_fileN[]`/`reachedN[]` | dumpsrc pangen3.c:163-257 ← putproc:1030 | — | patterns/pan.h:397-498 decls; pan.c defs |
| C10 | `active_procs` (Addproc reverse/forward) | pangen2.c:675-685 | — | every active_procs() |
| C11 | `Dfa`/`Xpt` templates | pangen2.c:686-687 | `Dfa`(p4.h:16),`Xpt`(p5.h:9) | — |
| C12 | `genaddproc` (switch, iniglobals calls) | pangen1.c:253-336 | `Addp0`,`Addp1` | — |
| C13 | `genother` (Code0/1/3/2*, do_reach R4, **iniglobals** body, R0/R00) | pangen1.c:337-427 | `Code*`,`R*` | — |
| C14 | `genaddqueue` (Addq*) | pangen1.c:1365-1604 | `Addq*` | calculator/pan.m:23-38 needs |
| C15 | `genunio` (unsend/unrecv/Q_has/do_dump) | pangen4.c:248-321 | — | chan models |
| C16 | `genconditionals` (`Docase`/`Done_case` PO-reduction) | pangen2.c:842-964 | — | — |
| C17 | `gensvmap` (state-vector map) | pangen1.c:428-485 | `SvMap` | — |
| C18 | `c_wrapper` (c_globals/c_locals dumps — model-specific) | pangen1.c:779- | — | — |
| C19 | `c_chandump` | pangen1.c:620- | — | — |
| C20 | `t_id_lkup[globmax+1]` + `#include "pan.p"` guard + `/* end of pan.c */` | pangen2.c:764-770 | — | end of every pan.c |

### 1.3 `pan.t`
| # | Section | C source | Golden anchor |
|---|---|---|---|
| T1 | `#ifdef PEG` T_SRC/tr_2_src/putpeg | pangen2.c:517-535 | hello/pan.t:1-18 |
| T2 | `void settable(void){` + `trans=emalloc(...)` | pangen2.c:536-540 | hello/pan.t:20-25 |
| T3 | per-proctype `trans[N]=emalloc`; per-element `trans[N][seqno]=settr(...)` | putproc:1017-1030 → put_el:1877-1960 / put_seq:1994-2089 → `settr` text 2021-2068; comments pangen3.c:539-545 | hello/pan.t:27-38 |
| T4 | branch alts (`if`/`do`) + dead-link `#if 0` | put_seq:2018-2071 | ex_*, leader |
| T5 | `unless` escapes | put_escp:1165-1183 | unless models (deferred) |
| T6 | `np_` demon transitions | tt_predef_np pangen2.c:184 | — |
| T7 | closing `}` + `Tail` (settr/cpytr defns) | pangen2.c:649,655-656 | `Tail`(p2.h:512); hello/pan.t:40+ |

`settr(t_id, atom, st, forw, back, "txt", glob, tpe0, tpe1)`: `t_id`=`e->Seqno`,
`st`=next-state seqno, `forw`/`back`=`uniq` case numbers, `txt`=`comment()`,
`glob`=`I_GLOB`, `tpe0/tpe1` from `typ_seq`/`Tpe`.

### 1.4 `pan.m`
| # | Section | C source | Golden anchor |
|---|---|---|---|
| M1 | `#define rand pan_rand`/pthread/VERBOSE + switch prologue + generic cases (if-empty/goto-skip/else) | pangen2.c:551-593 | hello/pan.m:1-20 |
| M2 | per-proctype `/* PROC name */` + per-element `case K: // STATE n - file:line - [text] (tpe)` + `IfNotBlocked` + `reached[..]=1;` + `putstmnt(...)` + `_m=3; goto P999;` | putproc:1009-1025, case_cache:1680-1873, doforward:1528-1578 → putstmnt:2389 | hello/pan.m:22-32; send calculator/pan.m:23-38 |
| M3 | atomic/d_step wrapper cases | put_sub:1187-1283; putcode `Src/dstep.c:205-312` | atomic/d_step models |
| M4 | merge-chain forward bodies | case_cache:1783-1827; FSM merger pangen5.c | patterns/pan.m |
| M5 | `np_` predef cases + `#undef rand` + closing `}` | tm_predef_np:165-181; pangen2.c:651-652 | hello/pan.m:33-38 |

### 1.5 `pan.b`
| # | Section | C source | Golden anchor |
|---|---|---|---|
| B1 | `switch(t->back){` + default + `case 0: goto R999;` | pangen2.c:595-600 | hello/pan.b:1-4 |
| B2 | per-proctype comments + per-element undo via `undostmnt` (restore `trpt->bup.oval`) | putproc:1009-1016, dobackward:1580-1616 → undostmnt `Src/pangen4.c:21-207` | hello/pan.b:9-14 |
| B3 | multi-backup restore / ungrab | case_cache:1832-1858 | queue/recv models |
| B4 | closing `}` | pangen2.c:653 | — |

### 1.6 `pan.p` — fully invariant
Single `ntimes(fd_th,0,1,pan_par)` (`pangen2.c:756-762`, template `pangen7.h:9`).
**Verified byte-identical across all 78 (2391 lines).** One step, done.

### 1.7 `gen.txt`
- `ltl <name>: <formula>` per ltl claim, in **declaration order** (`spin.y:1114`;
  formula via `spin-ltl`). e.g. leader/gen.txt:1-4 is `p0,p1,p2,p3`.
- `multi_claims` block when `nclaims>1` (`sched.c:602-619`). **Ordering nuance
  (review2 — MINOR-1): the claim list here is in `ready`-list order, which is the
  *reverse* of the `ltl` declaration order** for these generated claims — leader's
  list is `p3, p2, p1, p0` (`leader.pml/gen.txt:5`). The C walk
  (`sched.c:606-613`) prints the **first** name with a leading **space** (`" %s"`)
  and every later name with `", %s"` (the `q?", ":" "` ternary), so reproduce
  `" p3, p2, p1, p0"` exactly. The `defaults to -N` line and the final
  `spin -search -ltl <name> <abs_path>` line both use the **last printed** `q`
  (`p0` here), defaulting to `"--"` only if no claim was printed.
- 61/78 empty. Edge warnings (e.g. `never claim has side-effect`) — none in corpus.
- Anchors: leader/gen.txt:1-8, patterns/gen.txt:1-54.

---

## 2. Template inventory (port verbatim as `pub const X: &[&str]`)

| File | Arrays (`name`@line) |
|---|---|
| `Src/pangen1.h` | `Code2a`@9, `Code2d`@1873 |
| `Src/pangen2.h` | `Pre0`@9, `Separate`@41, `Preamble`@89, `Tail`@512 |
| `Src/pangen3.h` | `Head0`@9, `Header`@71, `Header0`@176, `Head1`@184, `Addp0`@235, `Addp1`@260, `Addq0`@360, `Addq1`@377, `Addq11`@441, `Addq2`@469, `Addq3`@490, `Addq4`@594, `Addq5`@638, `Code0`@656, `R0`@718, `R00`@731, `R0a`@736, `Code1`@741, `Code3`@777, `R2`@782, `R3`@795, `R4`@799, `R5`@803, `R6`@807, `R7a`@835, `R7b`@858, `R8a`@966, `R8b`@989, `R12`@1018, `R13_`@1023, `R14_`@1052, `R15_`@1082, `Proto`@1088, `SvMap`@1412 |
| `Src/pangen4.h` | `Dfa`@16 |
| `Src/pangen5.h` | `Xpt`@9 |
| `Src/pangen6.h` | `Code2e`@9, `Code2c`@95 |
| `Src/pangen7.h` | `pan_par`@9 |

**Acceptance rule:** every template `const` is checked either by a transcription
guard (Step 8.1c — a committed `tools/transcribe_templates.py` that re-extracts each
array from `Src/pangen*.h` and asserts equality) or by the byte-exact golden slice
that first consumes it. Transcribe **incrementally, as each step needs it**, so a
typo surfaces at that step's diff, not en masse.

---

## 3. Step sequence (bite-sized TDD)

Each step: **(a)** failing test, **(b)** run red, **(c)** implement, **(d)** run
green, **(e)** commit. Byte-exact diff vs the named golden is the passing criterion.
Commit prefix `[spin-rs] Step 8.k:`. **Never raise a ratchet FLOOR and change
generator logic in the same commit.**

### Stage 0 — crate wiring
- **8.0** `Cargo.toml`: deps `spin-ast`,`spin-sym`,`spin-flow`,`spin-parser`,
  `spin-ltl`. `lib.rs`: `generate(program, model_path) -> Result<GeneratedPan>`
  (D2) with `GeneratedPan{ pan_c,…,gen_txt: Vec<u8> }` (D1). *Test:* `cargo build`
  green + smoke-constructs `GeneratedPan`. *Commit:* crate wiring + skeleton.

### Stage A — emit infrastructure (master Step 8.1)
- **8.1a** `emit.rs`: `Buffers{tc,th,tt,tm,tb,tp: Vec<u8>}` + `ntimes(buf,n,m,tmpl)`
  reproducing `pangen1.c:486-493` (up-to-6 `%d` fill; only `%d`/`%%`/literal).
  *Test:* `ntimes(&["a%d","b%%c"],0,2)` → `a0\na1\nb%c\nb%c\n`. *Commit:* ntimes.
- **8.1b** `templates.rs`: transcribe `pan_par` (pangen7.h) → `PAN_PAR`. *Test:*
  `corpus_gen::pan_p_matches` — emit pan.p, assert `== golden hello/pan.p`, and
  assert all 78 goldens' pan.p identical. *Commit:* **pan.p 78/78** (first rung).
- **8.1c** transcription guard (`tools/transcribe_templates.py` + a unit test that
  re-derives ported consts from `Src/pangen*.h`). *Commit:* template guard.

### Stage B — gen.txt (partial: 61 empty now; 17 echoes deferred to 8.I0)
- **8.2** produce `gen.txt`: empty for 61 models; `ltl <name>: <formula>\n` per
  claim (decl order, `spin.y:1114`); `multi_claims` block when `nclaims>1`
  (`sched.c:602-619`) — **the claim list is `ready`-order = reverse of the ltl
  declaration order, leading space before the first name, `, ` thereafter (review2 —
  MINOR-1; see §1.7)**. *Test:* `corpus_gen::gen_txt_matches` ratchet — 61 empty +
  single-ltl, then multi-claim (leader → `p3, p2, p1, p0`, patterns).
  > **FINDING (impl 2026-06-24) — the 17 non-empty echoes are NOT a Stage-B "cheap
  > win"; they depend on Stage E's `comment()` renderer.** The echoed formula is C's
  > `recursive()` (`spin.y:1030`) over the *parsed* ltl tree, which (a) expands `->`
  > to `(!L) || (R)` at grammar level (verified: no `->` ever appears in a gen.txt
  > formula) and (b) renders propositional **leaves through `comment()`** — e.g.
  > `mutex == 1` → `(mutex==1)`, `seen < N` → `(seen<4)`, with type-dependent
  > parenthesization (binary exprs get parens, bare var/array/remote refs do not).
  > `spin-ltl` keeps predicates as **raw text** (verified: `translate("[] (mutex ==
  > 1)")` echoes `mutex == 1` verbatim, and its tree leaves are un-normalized), so it
  > **cannot** produce this echo. **Done at 8.2:** the empty-`gen.txt` path (61/78,
  > `FLOOR_GEN_TXT=61`) + the `gentxt::build_gen_txt` seam. **Deferred to 8.I0** (after
  > the `comment()` port at **8.E15**): the per-claim echo + `multi_claims` block →
  > `FLOOR_GEN_TXT` to 78. The block itself is formula-independent (names/path only)
  > and can be written at 8.I0 alongside the formula renderer. Unnamed `ltl`s get
  > auto-names (`mobile1.pml` → `ltl_0`, `spin.y` `optname2`).

### Stage C — pan.h preamble & feature flags
- **8.3** pan.h **H1-H4** (`gensrc` prologue pangen2.c:223-459): fixed guard…`S_F_MAP`
  + conditional `#define`s from model flags (`has_sorted`/`has_random`/`has_xu`/
  `has_unless`/`has_provided`/`has_enabled`/`has_pcvalue`/`has_np`/`has_ltl`/
  `has_priority`/`has_badelse`/`Ntimeouts`/`Etimeouts`/`claimnr`/`eventmapnr`).
  *Test:* pan.h lines 1..S_F_MAP for hello, calculator, leader, patterns (incl.
  `NCLAIMS 50`). *Commit:* pan.h preamble + feature macros.
- **8.4** pan.h **H5-H6** (per-proctype `_nstatesN`/min/max/`_endstateN`
  pangen2.c:996-1007; `T_ID`/`_T5`/`_T2`). *Test:* test_mtype/pan.h:135-148.
  *Commit:* process state inventory.
- **8.5** pan.h **H7-H9** via `genheader`+`Head0`/`Header`/`Header0`/`Head1` and
  `put_ptype` (P-structs with `blog()`-sized bitfields `_pid:8/_t:N/_p:M`, `Air n`;
  `blog` pangen1.c:68; `typ2c` pangen1.c:1278-1339; doglobal/dolocal layout). *Test:*
  full struct block hello + peterson (2 proctypes) + test_mtype locals
  (pan.h:167-208). *Commit:* structs + state-vector + Head templates.
> H10-H12 (queue structs, move macros, NTRANS, tail) finish in Stage E/H.

### Stage D — pan.c skeleton (templates + structural tables)
- **8.6** pan.c **C1-C6**: banner, `Pre0`, decls, `Preamble`/`Separate`, `Index`,
  c_code stub block (hello/pan.c:48-75 `c_update`/`c_revert`/`#undef C_States`).
  *Test:* pan.c lines 1..~480 vs hello (model-invariant but banner path). *Commit:*
  pan.c head.
- **8.7** pan.c **C7** (`Air[]`/`procname[]`/`Btypes[]` via reverse_names/types,
  pangen1.c:100-125). *Test:* hello (`:init:`) + peterson (`user`). *Commit:*
  Air/procname/Btypes.
- **8.8** pan.c **C9** src tables: `dumpsrc`/`dumpskip` (`pangen3.c:163-257`) →
  `src_lnN[]`/`src_fileN[]` (the `S_F_MAP {"abs/path",from,upto}`)/`reachedN[]`/
  `src_all`/`flref`. **This is where the abs path + per-element line numbers land**;
  watch the `%3d, ` field width (`putnr`) and `\n\t` wrapping every 8 entries. *Test:*
  hello, ex_4, peterson. *Commit:* src/reached tables.
  > **FINDING (impl 2026-06-24) — C9 cannot land as a clean pan.c prefix extension
  > before the Stage E walker; the `reachedN[]` arrays are walker-coupled via
  > `putskip`.** `src_lnN[]`/`src_fileN[]` ARE computable now from spin-flow
  > (`Element.seqno`/`line`/`file`; verified: hello → `src_ln0 = {0,2,3,0}`,
  > maxel=3). But `reachedN[]` (`dumpskip`) is the set of states that "need not be
  > reached", and `putskip` is called **only from the element walker / d_step**
  > (`pangen2.c:1193,1904,1910,1926,2034,3293`; `dstep.c:382`) for sub-sequence
  > entry states, do/if join states, atomic boundaries, `@`-stop, etc. **65/78
  > goldens carry a non-zero `reachedN[]` entry**, so the array is not defaultable
  > to all-zero. Because src_ln/src_file/reached are interleaved per proctype in the
  > file, C9 can't be split to land src_ln/src_file alone without regressing the
  > pan.c prefix (it would drop from 78/78 to the ~13 all-zero-`reached` models).
  > **Therefore 8.8 is resequenced after the Stage E walker** (which produces
  > `putskip`/`unskip` naturally), or needs a standalone `putskip` analysis ported
  > first. The pan.c head (8.6) stays the prefix boundary until then. *(Same class
  > of finding as gen.txt's §Stage B note: a "Stage D" item is actually Stage-E
  > coupled.)* `code_lookup` (gencodetable) is invariant for the no-c_code corpus
  > (1 distinct/78). C7 (8.7) follows C9 in file order, so it is likewise gated.

### Stage E — transition tables (the core: `put_seq`/`putstmnt`)
> Hardest stage. Build the per-element walker once, then add **one statement kind
> per step**, each diffing the relevant fragment of **pan.t + pan.m + pan.b**.
> Use the smallest model exercising each kind. Where a kind needs the `"txt"` field,
> port the matching `comment`/`comwork` case **in the same step**.
>
> **Merge pass precedes the walker (review2 — MAJOR-1).** In C, `main.c:1188-1194`
> runs `ana_src()` (→ `FSM_MERGER`) **before** `sched()`→`gensrc()`. `FSM_MERGER`
> writes `merge_in`/`merge_single`/`merge_start`/`merge` (`pangen5.c:270,289,
> 345-348`), and the per-element walker consumes exactly those fields to suppress
> unreachable merge-chain states and emit merged bodies (`case_cache`/`put_el` at
> `pangen2.c:1689-1695,1731-1736,1788-1822`). The minimal merge-annotation pass is
> therefore numbered **first**, as **8.F0 below**, before the walker scaffold —
> deeper data-flow/merger refinement stays in Stage F (8.F1/8.F2).

- **8.F0 minimal `ana_src` + merge-annotation side-table (review2 — MAJOR-1):**
  port the always-on, no-op-capable merge pass that produces the per-`ElId`
  side-table the walker reads (`merge_in`/`merge_single`/`merge_start`/`merge`/
  `merge_mark`). Mirror C's pre-generation call order (`main.c:1188-1194` →
  `ana_src` `pangen5.c:713-737` → `FSM_MERGER` `pangen5.c:261-352`). For the first
  rung it runs as a **no-op** on the contiguous models (hello/p95.1); ex_1a/ex_4
  then exercise light renumbering. Honor the `has_provided → merger=0` short-circuit
  (D7b, pathfinder.pml) here so its `#define MERGED` and merge chains are correctly
  suppressed. *Test:* side-table dump = no-op on hello/p95.1; ex_1a STATE 1→5,
  ex_4 STATE 22→26. *Commit:* merge-annotation side-table (always-on). **Stage F's
  8.F1/8.F2 are the data-flow + full-merger refinements layered on top of this.**

- **8.E0 walker scaffold:** `putproc`(967), `put_seq`(1994), `put_el`/
  `case_cache`/`doforward`/`dobackward`(1527-1700), `/* PROC */` headers,
  settable/forward/backward switch open+close (536-600,649-653), `uniq` counter.
  Frame only (no bodies) for one trivial proctype. *Test:* hello pan.t skeleton +
  pan.m/pan.b case frames. *Commit:* walker frame.

| Step | Kind(s) | C anchor | Smallest model | Golden anchor |
|---|---|---|---|---|
| 8.E1 | CONST, NAME (`now.x`/`((Pn*)_this)->x`/`Index`) | putstmnt:2398, NAME ~3231-3499 | ex_1a | — |
| 8.E2 | unary `!`/`~`/UMIN + binary arith/rel/logic | putstmnt:2399-2420 | ex_4 | — |
| 8.E3 | ASGN (bup `(trpt+1)->bup.oval`, width mask, `nr_bup` 1436-1473) + undo (pangen4.c:164-170) | putstmnt:3139-3189; doforward bup 1537-1577 | peterson (`flag[_pid]=1`); also ex_1a, bakery, test_mtype | — |
| 8.E4 | `'c'` condition/guard (`if(!(..))continue;`) + ELSE | putstmnt:3111-3127 | peterson | — |
| 8.E5 | ASSERT (`spin_assert(...)`) | putstmnt:3278 | peterson | — |
| 8.E6 | PRINT/PRINTM (`Printf`/`printm`) | putstmnt:3191-3286 | hello, test_mtype | hello/pan.m:22-32 |
| 8.E7 | `.`/BREAK/GOTO/`@` stop (case 0/1 dispatch) | putstmnt:3288-3308; put_el generic 1877-1936 | loops | — |
| 8.E8 | if/do options: `put_sub`, `T->nxt=settr`, dead-link `#if 0` | put_seq:2018-2071; put_sub:1187 | ex_4 | — |
| 8.E9 | RUN/SET_P/GET_P/`provided`/priority | putstmnt:2433-2471; genaddproc 274-309; active 147-161,675-685 | leader, priorities, mobile1 | — |
| 8.E10 | send `'s'` (`qsend`,m_loss,q_full,sorted,rendezvous boq) | putstmnt `'s'`@2567 | calculator | calculator/pan.m:23-38 |
| 8.E11 | recv `'r'`+poll `'R'` (random, poll-no-side-effect, `_`, `eval`, XU, `Q_has`) + undo (pangen4.c:61-154) | putstmnt `'r'`@2671 / `'R'`@3039 | calculator, wordcount, leader | **must test D3 shape** (`FOUND_DIVERGENCES.md`) |
| 8.E12 | LEN/FULL/EMPTY/NFULL/NEMPTY (+`q_R/S_check` when has_xu) | putstmnt:2508-2565 | ltl_example | — |
| 8.E13 | remote `'p'`/`'q'`, PC_VAL, ENABLED, NONPROGRESS, GET/SET_P, TIMEOUT | putstmnt:2422-2506, ~3238 | bakery, diskhead (`@CS`) | — |
| 8.E14 | atomic/d_step status (`ATOM`/`L_ATOM`/`D_ATOM`, `IfNotBlocked` suppression, `patch_atomic` 2092-2118, `mark_seq` 2121-2138, `put_escp` 1165-1183, `putcode` dstep.c:205-312) | put_sub/put_seq | atomic/d_step models (33/1) | generated C must compile |
- **8.E15 `comment`/`comwork` parity sweep:** ✅ DONE (task #27) — full switch
  (`pangen3.c:286-538`) + `sr_mesg`/`symbolic`; a bare mtype CONSTANT resolves value→
  GLOBAL-list name-or-int (mesg.c:707; closes test_mtype). Remaining switch cases are
  documented no-corpus deferrals (ltl_mode `:` remote var, c_code, unless, annotate).
- **8.E16 `settr` tpe0/tpe1 + I_GLOB:** `Tpe`/`EPT`/`cnt_seq`/`typ_seq`/`addTpe`
  (pangen2.c:1033-1164) + `I_GLOB`/`CHECK2` classification. *Test:* full pan.t for a
  multi-type model. *Commit:* settr tpe/glob.
- **8.E17 `trace`/`notrace` event-map process (review2 — CRITICAL-1, D10):** parse
  `trace`/`notrace` into an `E_TRACE`/`N_TRACE` ready process (`spin.y:244-255`,
  `Src/spin.h:23`); compute `eventmapnr = fproc(eventmap)`; emit the pan.h
  `#define EVENT_TRACE`/`endevent`/`NEGATED_TRACE` triple (`pangen2.c:449-455` —
  `NEGATED_TRACE` only for `:notrace:`, `eventmap[2]=='o'`); route the event process
  through the claim path in `putproc` (`pangen2.c:1009`) plus the extra
  `Pid_nr==eventmapnr` emits (`nstates_event` @1004; `in_s_scope`/`in_r_scope`
  overrides @1021-1026); `dumpsrc` special-casing (`pangen3.c:193,252`); the
  `II == -EVENT_TRACE` send/recv guards (`pangen2.c:2568-2572`, `2672-2675`); the
  `@`/stop guards (`pangen2.c:3291-3297`); undo short-circuits (`pangen4.c:54,62`);
  and the event-process exclusions across `pangen1.c`/`pangen6.c`
  (`pangen1.c:742,763,1138`; `pangen6.c:700,793,1739,1817,1851`). *Test:*
  `leader_trace.pml` — all 6 files + gen.txt. *Commit:* event-trace parity.

### Stage F — data-flow & statement merging (`ana_src`) — refinements on 8.F0
> The **minimal always-on merge-annotation pass is 8.F0** (numbered ahead of the
> Stage E walker — review2 — MAJOR-1). Stage F's 8.F1/8.F2 layer the deeper
> data-flow and full-merger logic onto that side-table; they do **not** introduce a
> new "land it later" pass.
- **8.F1** `ana_src`/`ana_seq`/`ana_stmnt`/`ana_var` (`pangen5.c:530-712`) → per-
  element `use`/`dead` (`FSM_use`) driving `/* dead N: var */` + the bup undo.
  Extends the 8.F0 side-table with data-flow fields. *Test:* a model with a
  dead-after-write var (diff pan.m bup region). *Commit:* data-flow.
- **8.F2** full statement merging `FSM_MERGER`/`FSM_ANA`/graph build
  (`pangen5.c:40-524, 810-884`) + merge flags in `case_cache`/`put_el`
  (`pangen2.c:1285-1873`). Completes the merged shape + `#define MERGED 1` started
  by 8.F0. **Attack via an internal FSM-state debug dump** compared to pan.m case
  order before full `patterns.pml`. *Test:* a merged-golden model; diff full
  pan.m/.t. *Commit:* merger parity.
> **Sequencing (corrected — review2 — MAJOR-1; Validation Major-1):** merging is
> **NOT flag-gateable** (D7) — `#define MERGED 1` is unconditional and even
> ex_1a/ex_4 renumber (STATE 1→5, 22→26). The merge/flow-lowering is implemented as
> an **always-on, no-op-capable** pass numbered as **8.F0, before the Stage E walker
> scaffold (8.E0)** — because the walker consumes `FSM_MERGER`'s `merge_*` fields
> (`pangen2.c:1689-1695,1731-1736,1788-1822`) and C runs `ana_src` before `gensrc`
> (`main.c:1188-1194`). Exercise it first as a **no-op** on the contiguous models
> (hello, p95.1), then validate the light renumbering on ex_1a/ex_4, before the
> heavier do-loop/chan/atomic models. Do **not** promise Stage E reaches any model
> "without F." The sole `merger=0` path (pathfinder.pml, D7b) is the exception that
> skips merging and the `#define`.

### Stage G — pan.c gen* sections (parallelizable — independent contiguous regions)
| Step | Section | C source | Template |
|---|---|---|---|
| 8.G1 | `gencodetable` (do_transit dispatch) | spinlex.c:237 ← pangen2.c:635 | — |
| 8.G2 | `active_procs` (Addproc reverse/forward) | pangen2.c:676-685 | — |
| 8.G3 | `Dfa`+`Xpt` | pangen2.c:686-687 | `Dfa`,`Xpt` |
| 8.G4 | `genaddproc` (switch, iniglobals calls) | pangen1.c:253-336 | `Addp0`,`Addp1` |
| 8.G5 | `genother` p1: Code0/1/3/2*, R0/R00 | pangen1.c:337-410 | `Code*`,`R0*` |
| 8.G6 | `genother` p2: `do_reach`(R4), **`iniglobals`** body (`now.x=0`+`logval`) | pangen1.c:411-427 | `R4` |
| 8.G7 | `gensvmap` | pangen1.c:428-485 | `SvMap` |
| 8.G8 | `genaddqueue` (Addq*, qlen_type, sorted, Q_has, rendezvous, mtype comments, Proto) | pangen1.c:1365-1604 | `Addq*`,`Proto` |
| 8.G9 | `genunio` (unsend/unrecv/Q_has/do_dump) | pangen4.c:248-321 | — |
| 8.G10 | `genconditionals` (Docase/Done_case) | pangen2.c:842-964 | — |
| 8.G11 | `c_wrapper` (c_globals/c_locals dumps) | pangen1.c:779- | — |
| 8.G12 | `c_chandump` | pangen1.c:620- | — |
| 8.G13 | `t_id_lkup` + pan.p include guard + `/* end of pan.c */` | pangen2.c:764-770 | — |

### Stage H — pan.h tail
- **8.H1** H10-H12 (queue structs/`Proto`, move macros, `NTRANS`, `Head1`, end
  guard). Most wired during E; close gaps so **full pan.h** matches. *Test:* full
  pan.h hello, peterson, a chan model, an ltl model (incl. patterns/pan.h:1687).
  *Commit:* pan.h full-file parity.

### Stage I — multi-claim/LTL, CLI, corpus gate
- **8.I0** multi-claim/LTL never-claims: reuse Phase-2 ltl translation; `multi_init`
  (pangen1.c:1075-1116), claim wrapper (genheader 133-175), pangen7.c helpers
  (493-532,757-923) as needed. *Test:* leader + patterns all outputs + gen.txt.
- **8.I1** wire `spin-cli`: `spin -a model.pml` → preprocess (`spin_lexer::
  preprocess`) → parse → `generate` → write 6 files to cwd + print gen_txt; mirror
  oracle cwd/stdin/timeout so `diff_run.sh gen-all` works. **Update the ignored CLI
  differential (review2 — MINOR-2): switch `crates/spin-cli/tests/differential.rs`'s
  `differential_gen` from `run_diff_all("gen")` to `run_diff_all("gen-all")` (or add
  a separate ignored `differential_gen_all`), so the developer-facing shell gate
  checks all six pan files + gen.txt — the current `gen` mode compares only `pan.c`
  and discards stdout (`tools/oracle/diff_run.sh:28`).** *Test:* `assert_cmd`
  round-trip on hello. *Commit:* spin -a CLI.
- **8.I2** `tests/corpus_gen.rs` (model `crates/spin-sim/tests/corpus_sim.rs`):
  per-file `FLOOR_*` consts, compare all 6 files + gen.txt; print `gen corpus
  pan.X: K/78 match`; ratchet, never regress. *Commit:* corpus_gen gate.

### Stage J — verdict-equivalence gate (master Step 8.7, strongest)
- **8.J1** `tools/oracle/diff_gen_compile.sh` (new) + `crates/spin-pangen/tests/
  compile_verifier.rs` (`#[ignore]`): generate 6 files, `cc -O2 -o pan pan.c`,
  `./pan`; do the same with the oracle's pan.c; compare the **normalized** core
  (verdict + State-vector/stored-states/matched/transitions/errors; strip memory +
  `elapsed time`). Verified `./pan` deterministic. Ratchet compile modes:
  default → `-DSAFETY` → `-DBFS` → `-DBITSTATE`. *Commit:* verdict gate.

---

## 4. Differential gates & `run-tests.sh` wiring

Two new gates, added **without** editing the oracle/goldens/MANIFEST:

1. **Per-file byte gate** — `crates/spin-pangen/tests/corpus_gen.rs` (mirrors
   `corpus_sim.rs`): read MANIFEST, for each model
   preprocess→parse→`generate`, compare each of the 6 files **+ gen.txt** to
   `tests/golden/<base>/`. Per-file `FLOOR_{GEN_TXT,PAN_P,PAN_H,PAN_C,PAN_T,PAN_M,
   PAN_B}` consts, each `assert!(ok >= FLOOR)`, raised as coverage grows. Report via
   `eprintln!("gen corpus pan.X: K/78 match")`.
2. **Shell file gate** — extend `tools/oracle/diff_run.sh` (today its `gen` mode
   diffs only pan.c, line :28, and discards stdout) with a **`gen-all`** mode that
   diffs gen.txt + all six pan.* against the golden dir, plus
   `gen-file:<name>`/`SPIN_GEN_FILE=pan.m` for focused debugging; extend
   `diff_all.sh` to accept `gen-all`. **Mechanics (Validation M5):** capture the
   candidate's stdout+stderr to compare against `gen.txt` (mirror
   `capture_golden.sh:34` `> gen.txt 2>&1`) and `rm -f pan.pre _spin_nvr.tmp` after
   each run (capture removes both, line :35) so transient files don't pollute the
   diff. **Also repoint the existing ignored CLI differential to this mode
   (review2 — MINOR-2):** `crates/spin-cli/tests/differential.rs:44-46`'s
   `differential_gen` currently calls `run_diff_all("gen")` (which compares only
   `pan.c`); switch it to `"gen-all"` (or add a sibling `differential_gen_all`) once
   8.I1 lands so the developer shell gate checks all seven files.
3. **Verdict gate** — Stage J (`diff_gen_compile.sh` + `compile_verifier.rs`
   `#[ignore]`), runnable via `cargo test -- --ignored`; promoted in `run-tests.sh`
   only when stable (it compiles 78 C files).

**`run-tests.sh`** (append under the "headline corpus gates" block, ~lines 55-59):
```sh
cargo test -p spin-pangen --test corpus_gen -- --nocapture 2>&1 \
  | grep -oE "gen corpus (pan\.[a-z]|gen\.txt): [0-9]+/[0-9]+ match" | sed 's/^/    /'
```
Keep the verdict gate behind `--ignored` (CI runs it separately, like master Step
8.7/10.2). Do **not** make `run-tests.sh` `cc` all 78 by default until Step 8.J1 is
stable.

**Ratchet path** (feature counts: chan 42, mtype 26, atomic 33, ltl 18, typedef 3,
d_step 1, trace 1, unless 0, c_code 0):
1. `pan.p` (78) + `gen.txt` (78) — Stages A/B.
2. 6 files for hello + p95.1 (contiguous STATE numbering — the always-on merge pass
   runs as a no-op here), then ex_1a + ex_4 (light renumbering) — Stages C-E with
   the merge/flow-lowering landed. *(Not "no merging" — Validation Major-1.)*
3. + single-proctype no-chan (bakery, ex_3a/b/c, life, loops…) — ASGN/assert/guard/
   goto/do (E + F merging).
4. + chan (42) — send/recv/poll/len-full (E10-E12).
5. + mtype (26), atomic (33), ltl/never (18), trace (1: leader_trace — step 8.E17,
   review2 — CRITICAL-1) — remaining kinds + claims + event-map.
6. last: typedef (3), d_step (1). → 78/78 on all 6 files, then the verdict gate.

---

## 5. Hazards & de-risking

- **Hardest sub-area: Stage E + F (transition tables under merging)** — pan.m/.t/.b
  are the most model-specific (78/77/73 distinct); merging makes case numbers, STATE
  comments, and `#if 0` dead-links non-obvious. *First attack:* implement the
  merge/flow-lowering as an **always-on no-op-capable** pass (D7 — it is NOT
  flag-gateable) **numbered 8.F0, before the Stage E walker (review2 — MAJOR-1)**;
  validate it as a no-op on hello/p95.1, then on ex_1a/ex_4's renumbering, before
  heavier models; build an internal FSM-state debug dump;
  cross-check `// STATE N` against Phase-7's `(state N)` — they share `seqno`, and
  the **78/78 sim gate already proves that numbering correct for every corpus
  model**, so this risk is lower for the corpus than its raw distinct-file size
  suggests (Validation gap 4).
- **Ordering-sensitive emission (D3).** Five fds written interleaved in `gensrc`/
  `putproc`/`put_el`; order *within* each file is load-bearing, and shared counters
  (`uniq`/`Unique`/`Pid_nr`/`multi_oval`/source skip lists) must advance in C's
  order. Port statement-by-statement; never batch-reorder.
- **printf width (FOUND_DIVERGENCES D1/D2).** Pangen mostly emits C *source*, but
  (a) `comment`/`interprint`-derived strings in pan.m and (b) numeric `fprintf`
  widths can reintroduce the bug. C `%d` on `int` is 32-bit — emit via `i32`/`i64`
  deliberately; audit every numeric emit (`val`/`seqno`/`Seqno`/case numbers). The
  `src_lnN[]` array uses specific field widths + `\n\t` wrapping.
- **Receive state (D3).** Source maps + receiver case ordering depend on the same
  `Element` positions D3 implicates — add D3-shaped section tests before ratcheting
  receive-heavy models.
- **Else/IO diagnostic (D4).** If `spin -a` emits the "dubious else with i/o"
  diagnostic for a model, it lands in `gen.txt` — capture it. (Verified absent in
  the current corpus — Validation gap 6 — so it is not a gate risk today; a future
  model addition could surface it.)
- **Abs path & version (D5), host width (D6).** Only host/path-varying text; caller
  passes the canonical abs path; version is a const; widths are 8/8/4. Document
  goldens must be regenerated on relocation/cross-arch. Don't commit normalized
  goldens.
- **No seed/hash dependence (D9).** Static hash constants are template bytes — copy,
  never regenerate. `./pan` deterministic (verified) → verdict gate is stable.
- **pan.b undo correctness.** Even byte-matching pan.b can hide an `undostmnt`
  (pangen4.c) bug that compiles but corrupts state restoration — the verdict gate
  (8.J1) is the backstop.
- **Deferred / out-of-corpus (D8).** `separate`(`-S`), `unless` (0),
  `c_code`/`c_expr` (0), `-DSAFETY/BFS/BITSTATE` variants (master Step 10.2). Port
  branch stubs (structure stays 1:1) but defer bodies. **`eventmap`/`EVENT_TRACE` is
  in-corpus (review2 — CRITICAL-1, see D10): `leader_trace.pml` exercises it; it is a
  real Stage E sub-step (8.E17), not deferred.**
- **Confirm line spans before porting.** Several `putstmnt`/`pangen5.c` spans are
  long; re-open the exact C block immediately before each step (the two source plans
  cite a few spans approximately — marked "*reconfirm span*").

---

## 6. Effort / risk / order

| Group | Steps | Effort | Risk |
|---|---|---|---|
| Wiring + ntimes + pan.p | 8.0-8.1 | S | Low |
| gen.txt | 8.2 | S | Low (reuses ltl) |
| pan.h/.c preamble + tables | 8.3-8.8 | M | Med (feature matrix, dumpsrc spacing) |
| **Walker + putstmnt (incl. event-trace 8.E17)** | 8.E0-8.E17 | **XL** | **High** (~15 kinds × 3 files + event-map) |
| **ana_src + merging (8.F0 before walker; 8.F1/F2 refine)** | 8.F0-8.F2 | L | **Very High** (subtle; couples with E) |
| gen* sections (parallel) | 8.G1-8.G13 | L | Med (template-heavy) |
| pan.h tail | 8.H1 | S | Low |
| multi-claim + CLI + corpus gate | 8.I0-8.I2 | M | Low-Med |
| verdict gate | 8.J1 | M | Med (C harness, normalization) |
| template transcription (§2) | ongoing | L (volume) | Low-if-guarded |

Rough calendar (single engineer, from codex): ~8-12 weeks; merger+multi-claim is the
biggest single block (~2-3 weeks).

**Recommended order:** 8.0 → 8.1 (pan.p win) → 8.2 (gen.txt win) → 8.3-8.8 (pan.h/.c
frame) → **8.F0 (minimal always-on merge-annotation pass, before the walker —
review2 — MAJOR-1) → 8.E0 + E1-E7, no-op on hello/p95.1 then renumbering
ex_1a/ex_4** → finish E8-E16, then 8.E17 (event-trace, leader_trace — review2 —
CRITICAL-1) + 8.F1/8.F2 refinements on do-loop/chan/atomic → Stage G (parallel) →
8.H1 → 8.I → 8.J. Ratchet FLOORs up every step.

**Parallelizable** (only after 8.1, with a **single owner for shared counters**
`uniq`/`Unique`/`Pid_nr`/`multi_oval`/source-skip lists): template transcription;
Stage G regions; section-diff harness. **Not** parallelizable: E vs F (tight
coupling), transition numbering, source maps, merging.

**Explicitly deferred:** `separate`/`-S`; `unless`/`c_code`/`c_expr` bodies (stubs
only); `-DSAFETY`/`-DBFS`/`-DBITSTATE` verdict variants (master Step 10.2);
`pan_s.*`/`pan_t.*` separate-compilation; guided-trail replay (`guided.c`, Phase 7
Stage K — unblockable once 8.J1 emits trails, but out of scope). **`eventmap`/trace
is NOT deferred (review2 — CRITICAL-1): it is in-corpus via `leader_trace.pml` and
handled in step 8.E17.**

---

## 7. Definition of Done

1. `cargo test -p spin-pangen` green.
2. `crates/spin-pangen/tests/corpus_gen.rs` prints all **seven** per-file lines
   `gen corpus pan.c|pan.h|pan.t|pan.m|pan.b|pan.p|gen.txt: 78/78 match` (review2 —
   NIT-1: this matches the actual `eprintln!` spelling and the `run-tests.sh` regex
   `gen corpus (pan\.[a-z]|gen\.txt): …`; the prior aggregate `gen corpus: 78/78`
   spelling was never emitted). All seven at `78/78`.
3. `bash tools/oracle/diff_all.sh target/release/spin gen-all` → `ALL MATCH`.
4. `./run-tests.sh` includes and passes the pangen corpus headline.
5. Generated verifiers `cc -O2`-compile and match oracle verdicts + state/transition
   counts for the full corpus in default mode; flag-matrix (`-DSAFETY`/`-DBFS`/
   `-DBITSTATE`) as follow-up (master Step 10.2).

---

## Appendix — Synthesis decisions (what came from where)

Both source plans agreed on the pipeline (`gensrc`/`ana_src`), the 6-file+gen.txt
surface, the two-renderer split (`putstmnt` vs `comment`), the template-array
approach, the two gates, and that the FSM merger is the hardest sub-area. Where they
differed, this plan chose:

| Topic | Decision | Source |
|---|---|---|
| Buffer type | **`Vec<u8>`** (byte-exact, non-UTF-8-safe) over `String` | codex |
| `generate` signature | `(program, model_path)`, pipeline owned internally | codex |
| Stage structure | named Stages 0/A/B/C/D/E(E0-E16)/F/G/H/I/J | Opus |
| Per-kind step table + smallest-model exemplars | merged; enriched with codex golden-line anchors (e.g. calculator/pan.m:23-38) | both |
| Template array table | complete `name@line` listing | codex |
| Merger sequencing | always-on no-op-capable pass numbered **8.F0, before the Stage E walker** (NOT flag-gated — Validation Major-1, review2 — MAJOR-1); pathfinder.pml is the sole `merger=0` path (D7b) | Opus + validation + review2 |
| Merger attack | internal FSM-state debug dump before patterns.pml | codex |
| Gates | rust `corpus_gen.rs` ratchet **+** `diff_run.sh gen-all` extension **+** verdict gate | Opus + codex |
| Empirical anchors | pan.p invariant, version const, distinct-file counts, ./pan determinism — **all independently re-verified here** | Opus (verified) |
| host width 8/8/4, `putcode` dstep.c, explicit Definition of Done | adopted | codex |

**Discrepancies reconciled:** the two plans cite `gensrc` at `pangen2.c:207`
(codex) vs `:208` (Opus) and a few `putstmnt`/`pangen5.c` spans slightly
differently — this plan uses the conservative span and marks "*reconfirm span*"
where they diverge, per both plans' own "re-open the C block before porting" rule.
