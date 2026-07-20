# Phase 8 H6a review — pan.h `T_ID`/`_T5`/`_T2`/`WS`/`SYNC`/`ASYNC`/`NCORE` + never-claim de-hack

Reviewer: Opus-4.8 (primary) + gpt-5.5/codex (second opinion).
Commits: `ac8b935` (H6a batch) and `45c0216` (parser-level never-claim naming).
Scope: review only — no source/golden/floor edits.

## Verdict

**ACCEPT both commits.** They reproduce C's mechanism, not just the corpus output.
H6a is byte/semantic-faithful to the oracle (`pangen2.c:593/637-643/164-181`,
`pangen1.c:85-96`); the de-hack faithfully ports `spin.y`'s `optname`/`nclaims`
ordering. Build clean (`cargo build -p spin-pangen`); gate green at
H1-H4 68 / H1-H5 63 / H1-H6a 36; parser + panh unit tests pass.

No HIGH findings. One MED finding (a **pre-existing**, fully-masked mechanism gap
in spin-flow's remote-label `Unique` counting — not introduced by either commit,
not affecting H6a today). The rest are LOW (staged-port debt and cleanup).

The two reviewers agree on every finding. Both independently confirmed the
`_T5`/`_T2` capture moment, the `ccache`-off-by-default reasoning, the `optname`
ordering, the ltl-reparse-after-main ordering, and the gate-marker honesty.

---

## Findings (severity / ACCEPT-REJECT)

### F1 — remote-label `Unique` counting matches by name only, not (proctype, label) — MED — ACCEPT (latent, pre-existing, masked; do NOT block this batch)

- C `fix_dest(c, a)` (`Src/flow.c:726-767`) inserts the extra skip element (a
  second `Unique++` at `flow.c:759`) only when it finds a label matching BOTH the
  label name `c` AND the proctype name `a` (`flow.c:737-738`).
- Rust collects only label **names** into a `HashSet<String>`
  (`crates/spin-flow/src/build.rs:164,311-312`) and inserts the synthetic skip for
  any `goto`-bearing label whose name is in that set
  (`build.rs:546-552`). It ignores which proctype the `P@L` reference targeted.
- Consequence: a model with `P@L` and an UNRELATED `L:` label on a `goto` in a
  different proctype Q would make Rust insert an extra skip in Q that C would not
  → `flow.els.len()` off by one vs C's `Unique` → a wrong T_ID width is *possible*
  in principle.
- **Why it does not affect H6a (or the current corpus):** any `P@L` remote-ref
  expression makes the walker bail (`Expr::RemoteLabel` is unsupported,
  `crates/spin-pangen/src/pant.rs:203`), so `emit_tables` returns `None` and **no
  H6a is emitted**. Verified: the 8 corpus models with `@` remote refs (bakery,
  ex_3a, mobile1/2, p123, petersonN, train, zune) are exactly the REM_REFS
  divergers already below the H1-H4 floor and are all in the H6a-miss list. None
  of the 36 H6a-passing models uses a remote ref.
- **Disposition:** real mechanism divergence, but **pre-existing** (untouched by
  both diffs) and fully masked for H6a. Record for the spin-flow remote-label
  sub-plan; it must be fixed before `flow.els.len()` can be relied on as globally
  exact (e.g. once remote refs are walked). Not a defect in this batch.
- Also note (LOW, related): C's `fix_dest` gives the inserted skip the HIGHEST
  `Seqno`, while Rust numbers the skip BEFORE the goto. This changes individual
  `Seqno` VALUES but not the total count, so T_ID (which reads only the count) is
  unaffected. Both reviewers flagged this and agree it is count-neutral.

### F2 — `emit_tables` returns `Option<i32>`; `None` ⇒ no H6a ⇒ pan.h ends at H5 — LOW — ACCEPT (clean enough for staged port)

- `crates/spin-pangen/src/pant.rs:48-57,92,106` + `crates/spin-pangen/src/lib.rs:120-133`.
- This is faithful in spirit: when the walker cannot produce a real transition
  count, fabricating `_T5`/`_T2` would be the hack — emitting a shorter (still
  valid) golden prefix is the honest staged behavior. It is NOT C's behavior for an
  unsupported model (C would emit the full file), but the port is explicitly
  staged, and the shorter prefix is a true prefix of the oracle output.
- gpt-5.5 prefers a typed `Result<WalkStats, UnsupportedWalk>` over a bare
  `Option<i32>` so the bail cannot be confused with a "0 transitions" no-op.
  Reasonable polish, not required — the `Option` is documented and the call site
  is the single guarded `if let Some(uniq)`. **ACCEPT as-is**; the typed-result
  suggestion is optional ergonomics, tracked in the plan as a nice-to-have.

### F3 — `WS` hardcoded to `8` rather than `sizeof(void*)` — LOW — ACCEPT (matches the 64-bit oracle convention)

- `crates/spin-pangen/src/panh.rs:286` emits `#define WS\t\t8`; C emits
  `(int) sizeof(void *)` (`Src/pangen1.c:85`).
- Byte-exact for the 64-bit oracle the goldens were frozen against, and consistent
  with the existing `G_LONG=8` convention (plan D6). It is a target assumption, not
  C's portable mechanism, but the whole differential harness already pins the
  64-bit oracle, so this is consistent project policy, not a new hack.
- **Disposition:** ACCEPT. Same standing as the other 64-bit width assumptions; if
  the project ever supports a 32-bit oracle, all of them move together.

### F4 — leftover `:never:` fallbacks after the de-hack — LOW — ACCEPT (dead fallback, harmless; optional cleanup)

- After `45c0216`, the parser always names every claim (`n.name` is always
  `Some`), so the `:never:` defaults in the lookup paths are now dead:
  - `crates/spin-sim/src/state.rs:411` `n.name.as_deref().unwrap_or(":never:")`
  - `crates/spin-flow/src/build.rs:72` `n.name.clone().unwrap_or_default()`
  - (gpt-5.5 also points at `crates/spin-sym/src/lib.rs:~473` and
    `crates/spin-pangen/src/globals.rs:~366` — same dead-fallback pattern.)
- The commit message argues the `:never:` mismatch is the very thing being fixed,
  so leaving the fallbacks is a minor narrative inconsistency. They are never
  reached for parsed programs, so behavior is correct. **ACCEPT**; a follow-up
  could replace them with `expect`/`unreachable` to make the invariant explicit.

### F5 — H6a gate-marker uniqueness is not asserted — LOW — ACCEPT (honest today, mildly fragile)

- The H5 truncation marker `extern S_F_MAP src_file0[];\n\n`
  (`crates/spin-pangen/tests/panh_section.rs:44`) lands exactly at the H5/H6a
  boundary: `states()` emits the externs (reverse loop ends at `src_file0`) then a
  trailing blank (`panh.rs:255-261`), and `header_defs` appends `#define T_ID`
  immediately after. `src_file0[];` followed by the framing blank is unique in the
  emitted file. The H6a-present marker `#ifndef NCORE\n` (`panh_section.rs:46`) is
  emitted ONLY by `header_defs`, so its presence ⟺ the walk completed ⟺ H6a was
  emitted — an honest, non-deceptive measure.
- The test does not *assert* either marker's uniqueness, so it is mildly fragile
  to future sections that might reuse the strings. Today it is correct.
  **ACCEPT.**

---

## Cross-check: reviewer agreement

| Question | Opus-4.8 | gpt-5.5 | Agree? |
|---|---|---|---|
| `flow.els.len()` == C `Unique`? | Equals the Rust builder's own counter; diverges only on the remote-label name/proc mismatch (F1), masked for H6a | Same — flags the remote-label proc/label mismatch as MED | Yes |
| `_T5`/`_T2` captured post-walk, pre-`np_demon`? | Correct (pant.rs:92); matches C `pangen2.c:164-168` after `uniq=3` reset (593) | Correct, same line refs | Yes |
| `uniq` increments once per real case, not generic 1/2? | Yes (pant.rs:710/727, 458 for d_step); generic at 629 skips | Yes, same | Yes |
| `ccache`/`prev_case` unported path matter? | No — off by default (`main.c:56`), dead for `spin -a` | No — same | Yes |
| `Option<i32>` bail faithful/clean? | Faithful staged behavior; valid shorter prefix | Acceptable migration gate; prefers typed Result | Yes (minor style nuance) |
| Three-tier gate honest, floors preserved? | Yes; 68/63 preserved, 36 new, markers honest | Yes; 68/63 preserved, 36 new deeper tier | Yes |
| `WS=8` faithful? | 64-bit oracle convention, project-consistent | Faithful to oracle, not portable C | Yes |
| De-hack matches `optname`/`nclaims` ordering, counts all claims, ltl ordering? | Yes — reads `nclaims` before `++`, counts every claim; ltl claims appended after source matches reparse-after-main | Yes — same | Yes |

No disagreements. gpt-5.5 surfaced F1 (remote-label proc/label scoping) more
sharply; Opus-4.8 confirmed it against `flow.c:736-740` and verified it is
pre-existing and masked. Opus-4.8 surfaced the `ccache` analysis and the exact
ltl-reparse mechanism (`main.c:1203-1229`); gpt-5.5 independently reached the
same conclusion.

---

## Mechanism notes confirmed against the C oracle (for the record)

- **T_ID** (`pangen2.c:637-643`): width gates on the GLOBAL `Unique`
  (`< 2^8` → `unsigned char`, `< 2^16` → `unsigned short`, else `unsigned int`).
  `Unique` = `flow.els.len()` because `new_el` is the sole element allocator and it
  bumps `unique` exactly once per `add_el` (build.rs:371-378, model.rs:187-197).
- **`_T5`/`_T2`** (`pangen2.c:164-168`): `_T5 = uniq`, `_T2 = uniq+1` where `uniq`
  is the post-walk value (`uniq=3` reset at `pangen2.c:593`, `uniq++` per emitted
  pan.m case). Verified `NTRANS = uniq+2` in the hello.pml golden (`_T5 5`, `_T2 6`,
  `NTRANS 7`).
- **WS/SYNC/ASYNC/NCORE** (`pangen1.c:85-96`): `u_sync`/`u_async` counted per
  channel initializer (`[len] of {...}`, `len!=0` → async else sync) in
  `spin.y:495-499`, matched by `crates/spin-pangen/src/facts.rs:127-138`.
- **`optname`/`nclaims`** (`spin.y:211-233`): the empty `optname` production reads
  `nclaims` (line 228) during its own reduction — BEFORE the enclosing `claim`
  rule's mid-rule `nclaims++` (line 214). The Rust reads `self.nclaims` then `+=1`
  (`unit.rs:213-218`). Named claims still advance the counter (both C and Rust).
- **ltl → claim** (`main.c:1203-1229`): `ltl name {f}` writes the negated formula
  to `_spin_nvr.tmp`, re-parsed AFTER the main file, so each generated claim runs
  the same `claim` rule (named, `nclaims++`) and is appended after source claims.
  A source anonymous `never` is therefore numbered by the count of prior SOURCE
  claims only — which is exactly what the Rust parser's `nclaims` produces, since
  `claims::lower_ltl` appends ltl claims after parsing without touching `nclaims`.
