# M6 adversarial review — findings & resolutions (2026-07-15)

Post-milestone review of the M6 diff (`8f94627..HEAD`): an opus self-review (targeted
edge-case probes vs the C oracle) followed by a codex/gpt-5.5 adversarial pass. Three
byte-divergences were found; all three were fixed byte-exact (commit `ed64a44`).

## Confirmed & fixed

1. **`%c` with a zero low byte** (opus probe). `printf("%c", 256)` (or `%c` of 0)
   emitted a NUL byte; the oracle emits nothing. C renders `%c` via
   `sprintf(lbuf, "%c", j)` then `strcat(GBuf, lbuf)` (run.c:556/575) — a zero byte
   makes `lbuf` an empty C string (NUL terminator), so it contributes nothing while
   the rest of the format still follows (`a%cb\n` with 256 → `ab\n`). Fix: emit the
   byte only when `j & 0xff != 0`. Sim fuzzer `%c` widened to 0..256 (output now
   always NUL-free). Test: `printf_char_zero_low_byte_is_dropped`.

2. **Declaration scalar initializers not scanned** (codex, High). `ParseWarnScan`
   only handled chan-init decls; a scalar init `int x = pc_value(0)` was not a
   parse-time occurrence, so the one-time enabled/pc_value warning was dropped or
   named the wrong builtin (a later statement's builtin won). C reduces
   `ivar : vardcl ASGN expr` (spin.y:460) before later statements. Fix:
   `note_chan_init` → `scan_decl` also scans `Init::Scalar` expressions (post-order),
   interleaved in source order. Test: `decl_scalar_initializer_wins_the_warning`.

3. **Initial-process local-initializer timing** (codex, High). `pc_value()`/
   `enabled()` in an INITIAL (active/init) process's local initializer saw the fully
   built `run_lst`; C's `runnable` (sched.c:74) runs `setlocals` BEFORE linking the
   proc into `run_lst` (after `nproc++`), so the proc is not yet visible. Fix: the
   `run()` startup loop presents `run_lst`/`nproc` as of each proc's creation
   (procs `0..i`, newest-first; `nproc = i+1`) around `eval_proc_inits`. Sole active
   `P`'s `int x = pc_value(0)` → 0, matching the oracle. Run-created procs and all
   statement usages were already faithful. Test:
   `pc_value_in_initial_proc_initializer_sees_creation_time_run_list`.

## Residual — documented (not fixed)

- **`enabled(_pid)` in a local initializer** reports its fatal at line 0 (local inits
  carry no per-init source line) instead of the decl line. A line-only divergence on
  invalid input (using `enabled` on one's own pid) in an exotic spot. Commented at the
  `pc_enabled` fatal site.
- **§3.11 remotelab wrong-proctype** and **D4 `else`+i/o diagnostic** remain
  documented deferrals (error case / needs parser-lookahead `saw` suffix) — see
  `REMAINING-WORK-PLAN.md` §3.11 and `FOUND_DIVERGENCES.md` D4.

## Verdict

The reviewers confirmed the M6 mechanisms faithful to the C oracle (Enabled0 '@'
rule, warn_nn shared-bit collapse, post-order reduction-order scan, init_ok tracking,
Vec<u8> byte output). The three found divergences were real and are now byte-exact.
Gates green: corpus 78/78×7 gen+sim, Stage J 78/78, LTL 2498+2500, third-party 0
MISMATCH, gen-fuzz 40/40, sim_fuzz 1200/1200 (widened), multi-seed 546/546 + 780/780.
