# Found Divergences (2) — RESOLVED

All entries here are closed. Kept as a short record until the `FOUND_DIVERGENCES*`
files are retired in M8.

## `enabled(pid)` / `pc_value(pid)` outside a never claim — CLOSED (M6.1, 2026-07-15)

The simulator returned 0 for `enabled()`/`pc_value()` used outside a never claim;
the C oracle returns the LIVE value (`enabled(p)=1`, `pc_value(p)=2` for the repro
below) and prints a one-time parse-time warning
`spin: Warning, using enabled()/pc_value() outside never claim`.

```promela
proctype W() { skip }
init { int p; p = run W(); printf("en=%d\n", enabled(p)) }   /* now en=1 */
init { int p; p = run W(); printf("pc=%d\n", pc_value(p)) }  /* now pc=2 */
```

Ported in `crates/spin-sim/src/sim.rs` (`pc_enabled`/`pc_value_of`/`live_by_index`/
`enabled0`) + the parse-time warning scan (`parse_time_warnings`/`ParseWarnScan` in
`crates/spin-sim/src/lib.rs`). Verified byte-exact across 17 probes; 7 pinned in
`crates/spin-sim/tests/sim_integration.rs`. See `plans/FINISH-PORT-PLAN.md` M6.1.
