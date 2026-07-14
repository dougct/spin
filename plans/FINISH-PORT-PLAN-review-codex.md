VERDICT: NEEDS_REVISION

## Summary Assessment
The plan is close, and most backlog mapping, milestone ordering, and out-of-scope exclusions are defensible. But M1’s central C-mechanism claim is materially wrong: C’s FSM analysis does walk into `D_STEP` bodies and explicitly splices the d_step body-last `nxt` to the outer successor, so the proposed “C has no chainable edge” root cause risks steering the fix toward an unfaithful FSM-construction hack.

## Critical Issues

1. **M1 root-cause overclaims the C mechanism and proposes a potentially unfaithful fix path.**

   The plan says C treats a `d_step` as one atomic transition whose inner-last element has no chainable edge into the outer join ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:226)) and suggests not exposing that edge in FSM construction ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:248)).

   The C source contradicts that. `ana_seq` handles `ATOMIC`, `D_STEP`, and `NON_ATOMIC` identically for FSM construction: it sets `t->last->nxt = e->nxt`, emits an FSM edge from wrapper to body start, and then recursively analyzes the body ([Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:840), [Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:846), [Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:850)). Rust’s current `Seq` handling is analogous: it edges wrapper to body start and recurses body ([fsm.rs](/home/dougct/Spin/crates/spin-pangen/src/fsm.rs:306), [fsm.rs](/home/dougct/Spin/crates/spin-pangen/src/fsm.rs:321)).

   So “remove the d_step inner-last edge” is not a faithful port of the C FSM. The plan should revise M1 to treat the raw edge as present in both systems and re-root the divergence in merge eligibility/order/status/target state selection after instrumentation. The existing HARNESS note is more careful: it says both sides build the same raw edge and the divergence is in merge-chain decision, not raw FSM edges ([HARNESS-FINDINGS.md](/home/dougct/Spin/plans/HARNESS-FINDINGS.md:734)).

2. **The plan omits the still-documented valid-input `d_step` × `unless` clean-bail deferral from M5/M8 completeness.**

   `REMAINING-WORK-PLAN.md` says `d_step` interacting with `unless` is valid oracle-accepted input but currently gated to an empty bail because `put_sub`/`putcode` unless handling is unported ([REMAINING-WORK-PLAN.md](/home/dougct/Spin/plans/REMAINING-WORK-PLAN.md:344)). There is an explicit regression test asserting the bail, not byte equivalence ([stagek_oracle.rs](/home/dougct/Spin/crates/spin-pangen/tests/stagek_oracle.rs:192)).

   The finishing plan’s open table and M5 list do not include this gap ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:53), [FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:382)). That makes the completion audit incomplete, especially because M4 says the fuzzer should run with `GENFUZZ_UNLESS=1` and all closed features ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:362)). Either M5 must port or explicitly scope `d_step`×`unless`, or M4 must prove the fuzzer cannot generate that currently-bailed valid shape.

## Suggestions

- Tighten M1 wording: “d_step renders as one transition” is correct for `pan.m`/`pan.t` emission ([pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:820)), but not for C FSM analysis. Keep those concepts separate.
- In M1 exit criteria, add a direct assertion/log comparison that the relevant join remains `merge_single` and not `merge`, not only byte diffs. That prevents a coincidental byte match.
- M2’s “immediate successor suppression” should be re-verified with C tracing before implementation. The cited C code definitely has multiple goto-emission sites around `Dested` and `LastGoto` ([Src/dstep.c](/home/dougct/Spin/Src/dstep.c:326), [Src/dstep.c](/home/dougct/Spin/Src/dstep.c:417)); the mechanism may be subtler than the plan states.
- Fix small stale/loose refs: `pant.rs` does not contain `build_step`; that is in `fsm.rs` ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:240)).

## Verified Claims

- `eligible()` does veto `DO` and `D_STEP` ([Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:142)).
- `put_el`’s generic/non-generic split checks only `merge_start || merge`, not `merge_single` ([Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:1897)).
- The five live futexes mismatches map to M1/M2/M3 as claimed: `drepper_mutex2`, `drepper_mutex3`, `drepper_mutex3b`, `gustedt_mutex1`, `gustedt_mutex2` ([manifest.tsv](/home/dougct/Spin/tests/thirdparty/futexes/manifest.tsv:24)).
- albl is currently fully ratcheted to `MATCH` or `ORACLE-REJECT`, with no live mismatches ([manifest.tsv](/home/dougct/Spin/tests/thirdparty/albl/manifest.tsv:6)).
- The out-of-scope exclusions are defensible for default `spin -a`: `-S*`, `-m`, `-r`, `-o*`, `-t`, and verifier compile variants require non-default CLI/compiler surfaces, not ordinary valid Promela input.
tokens used
146,606
VERDICT: NEEDS_REVISION

## Summary Assessment
The plan is close, and most backlog mapping, milestone ordering, and out-of-scope exclusions are defensible. But M1’s central C-mechanism claim is materially wrong: C’s FSM analysis does walk into `D_STEP` bodies and explicitly splices the d_step body-last `nxt` to the outer successor, so the proposed “C has no chainable edge” root cause risks steering the fix toward an unfaithful FSM-construction hack.

## Critical Issues

1. **M1 root-cause overclaims the C mechanism and proposes a potentially unfaithful fix path.**

   The plan says C treats a `d_step` as one atomic transition whose inner-last element has no chainable edge into the outer join ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:226)) and suggests not exposing that edge in FSM construction ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:248)).

   The C source contradicts that. `ana_seq` handles `ATOMIC`, `D_STEP`, and `NON_ATOMIC` identically for FSM construction: it sets `t->last->nxt = e->nxt`, emits an FSM edge from wrapper to body start, and then recursively analyzes the body ([Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:840), [Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:846), [Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:850)). Rust’s current `Seq` handling is analogous: it edges wrapper to body start and recurses body ([fsm.rs](/home/dougct/Spin/crates/spin-pangen/src/fsm.rs:306), [fsm.rs](/home/dougct/Spin/crates/spin-pangen/src/fsm.rs:321)).

   So “remove the d_step inner-last edge” is not a faithful port of the C FSM. The plan should revise M1 to treat the raw edge as present in both systems and re-root the divergence in merge eligibility/order/status/target state selection after instrumentation. The existing HARNESS note is more careful: it says both sides build the same raw edge and the divergence is in merge-chain decision, not raw FSM edges ([HARNESS-FINDINGS.md](/home/dougct/Spin/plans/HARNESS-FINDINGS.md:734)).

2. **The plan omits the still-documented valid-input `d_step` × `unless` clean-bail deferral from M5/M8 completeness.**

   `REMAINING-WORK-PLAN.md` says `d_step` interacting with `unless` is valid oracle-accepted input but currently gated to an empty bail because `put_sub`/`putcode` unless handling is unported ([REMAINING-WORK-PLAN.md](/home/dougct/Spin/plans/REMAINING-WORK-PLAN.md:344)). There is an explicit regression test asserting the bail, not byte equivalence ([stagek_oracle.rs](/home/dougct/Spin/crates/spin-pangen/tests/stagek_oracle.rs:192)).

   The finishing plan’s open table and M5 list do not include this gap ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:53), [FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:382)). That makes the completion audit incomplete, especially because M4 says the fuzzer should run with `GENFUZZ_UNLESS=1` and all closed features ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:362)). Either M5 must port or explicitly scope `d_step`×`unless`, or M4 must prove the fuzzer cannot generate that currently-bailed valid shape.

## Suggestions

- Tighten M1 wording: “d_step renders as one transition” is correct for `pan.m`/`pan.t` emission ([pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:820)), but not for C FSM analysis. Keep those concepts separate.
- In M1 exit criteria, add a direct assertion/log comparison that the relevant join remains `merge_single` and not `merge`, not only byte diffs. That prevents a coincidental byte match.
- M2’s “immediate successor suppression” should be re-verified with C tracing before implementation. The cited C code definitely has multiple goto-emission sites around `Dested` and `LastGoto` ([Src/dstep.c](/home/dougct/Spin/Src/dstep.c:326), [Src/dstep.c](/home/dougct/Spin/Src/dstep.c:417)); the mechanism may be subtler than the plan states.
- Fix small stale/loose refs: `pant.rs` does not contain `build_step`; that is in `fsm.rs` ([FINISH-PORT-PLAN.md](/home/dougct/Spin/plans/FINISH-PORT-PLAN.md:240)).

## Verified Claims

- `eligible()` does veto `DO` and `D_STEP` ([Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:142)).
- `put_el`’s generic/non-generic split checks only `merge_start || merge`, not `merge_single` ([Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:1897)).
- The five live futexes mismatches map to M1/M2/M3 as claimed: `drepper_mutex2`, `drepper_mutex3`, `drepper_mutex3b`, `gustedt_mutex1`, `gustedt_mutex2` ([manifest.tsv](/home/dougct/Spin/tests/thirdparty/futexes/manifest.tsv:24)).
- albl is currently fully ratcheted to `MATCH` or `ORACLE-REJECT`, with no live mismatches ([manifest.tsv](/home/dougct/Spin/tests/thirdparty/albl/manifest.tsv:6)).
- The out-of-scope exclusions are defensible for default `spin -a`: `-S*`, `-m`, `-r`, `-o*`, `-t`, and verifier compile variants require non-default CLI/compiler surfaces, not ordinary valid Promela input.
