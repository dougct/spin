# Found divergences (spin-rs port vs C oracle)

Cases where `spin_sim::simulate` (or another port component) diverges from the
frozen C oracle (`tools/oracle/spin-oracle`). Recorded for maintainer follow-up;
per the test-suite constraints, no failing/red test is committed for an open one.

## Resolved (folded out — M6.x, 2026-07-15)

- **D1 — `printf("%c", v)` for `v >= 128`** now emits the single raw byte (C
  `putchar`), not the 2-byte UTF-8 encoding. Fixed by making the simulator's
  output a `Vec<u8>` (`spin_sim::simulate_bytes`; the `simulate` `String` wrapper
  is lossy only for these bytes). Regression: `printf_char_ge_128_is_raw_byte`.
- **D2 — `%x`/`%o` of a negative int** now use a 32-bit `unsigned` view (`v as u32`),
  so `-14` → `fffffff2` / `37777777762` (C `int` is 32-bit), not 64-bit-wide.
  Regression: `printf_hex_octal_of_negative_is_32_bit`.
- **D3 — depth-limit dump after a channel receive** (extra loop iteration / wrong
  parked `(state N)`): no longer reproduces — resolved by later step-accounting /
  `silent_moves` work. Verified byte-exact (39-line full dump match) for the D3
  minimal model during M6.x.
- **`enabled(pid)` / `pc_value(pid)` outside a never claim** (was the separate
  `FOUND_DIVERGENCES2.md`, now folded here and retired) — CLOSED (M6.1). The sim
  returned 0; the oracle returns the LIVE value and prints a one-time
  `spin: Warning, using enabled()/pc_value() outside never claim`. Ported in
  `crates/spin-sim/src/sim.rs` (`pc_enabled`/`pc_value_of`/`live_by_index`/`enabled0`)
  + the parse-time warning scan; 17 probes byte-exact, 7 pinned in `sim_integration.rs`.
- **D4 base diagnostic** — the `dubious use of 'else' combined with i/o` line itself is
  now PORTED byte-exact (M7.5d) for the `}` / `;` / `od` / `break` lookaheads, in both
  `spin -a` (gen.txt) and `spin -n` (stderr). Only the `;`-separated `::`/`for`/`skip`
  suffix variant remains (below).

---

> **Note.** This file is the live append target of `tools/oracle/sim_fuzz.sh`
> (`DIVLOG`), so it is kept even though its entries are closed. The single OPEN item
> (D4 suffix, below) is tracked as **W15 in
> [`plans/PENDING-WORK.md`](plans/PENDING-WORK.md)**.

## D4 residual: `else`+i/o suffix for `;`-separated `::`/`for`/`skip` — see W15

**Component:** `spin_parser` / semantic checks (C emits it at parse time in
`flow.c:433`, `if_seq`).

**Summary:** The base diagnostic is byte-exact (see the resolved list above). What
remains: the trailing `saw '…'` / `near '…'` suffix diverges ONLY when a `;`
separates the `if`/`do` from a following `::`/`for`/`skip`, because the port's
recursive-descent `peek` differs from bison's exact reduction-point lookahead. pan.*
stay byte-exact.

**Minimal repro:**

```promela
chan c = [2] of { byte };
init {
  byte v;
  if :: c?v -> printf("got %d\n", v) :: else -> printf("none\n") fi
}
```

**Oracle (`spin -n1 -u200`):**

```
spin: t.pml:5, Error: dubious use of 'else' combined with i/o,	saw ''}' = 125'
      none
1 process created
```

**Port:** the leading `spin: ...: dubious use of 'else' combined with i/o, ...`
line is missing.

**Why deferred (not just the message text):** the trailing `	saw ''}' = 125'`
comes from `non_fatal`'s `if (yychar > 0)` branch printing the parser's *lookahead
token* at the point `if_seq` runs (`explain(yychar)`). That lookahead is
parse-internal state the port's AST does not retain, so the diagnostic cannot be
reproduced byte-exact without threading per-`if`/`do` lookahead tokens through to
the simulator. The bad-else condition itself IS already computed by the generator
(`spin_pangen::walk::stmt_has_chanref` / `facts::opts_are_bad_else`); only this
sim/parse-time *warning line* is unported. It fires only on a discouraged
construct (`else` beside i/o in one selection); the run result is unaffected.
Kept as a scoped diagnostic-only divergence.
