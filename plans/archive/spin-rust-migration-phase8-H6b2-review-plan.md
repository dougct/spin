# H6b-2 review — action plan

## Status: BATCH IS CLEAN — no blocking changes required.

Both commits (`41eead7` logic, `13a52da` floor) are ACCEPTED as-is. The review found
**zero blocking findings**. The three minor findings (F1 MED, F2 LOW, F3 LOW) all sit on
paths that are either **rejected by the C oracle**, **unreachable for valid lowered
symbols**, or **explicitly deferred and gate-protected** — so none of them is a bug or a
hack in this batch, and fixing any of them now would add un-exercised code (against the
NO-HACKS / simplicity directive).

Do **not** modify source, goldens, or floors for this batch. The items below are
**tracking notes** for future batches, not work to do now. Each is recorded with the
exact site, the C mechanism it should eventually mirror, and how to verify when it lands.

---

## Deferred tracking item 1 (from F1) — hidden-local handling

**When:** land together with the global hidden-variable section (`dohidden` /
`/* hidden variable: */` block, pangen1.c:862-880, 249) — NOT in an H6b follow-up.

**What (pick one, matching C's mechanism):**
- Preferred: implement the `dohidden` fatal so a hidden non-global (`hidden&1` with a
  context) is **rejected before** `put_ptype` runs — exactly C's behavior
  (pangen1.c:873: `fatal("cannot hide non-globals (%s)")`). This makes the
  `if m.hidden` branch in `typ2c` UNSIGNED (panh.rs:487) correct (it then only ever fires
  for the global `dohidden` path), and makes the missing `dolocal` guard moot.
- Alternative (if the fatal isn't ported yet): add C's `do_var` PUTV guard to `dolocal`
  — skip emitting a member when `m.hidden` (mirror `if (sp->hidden&1) break;`,
  pangen1.c:894), while still counting `k` (pangen1.c:607). File:
  `crates/spin-pangen/src/panh.rs` `dolocal` (~line 406).

**Verify:** `Src/spin -a` on a model with `hidden byte h` inside a proctype prints
`Error: cannot hide non-globals (h)` and emits no pan.h. The Rust pipeline must either
produce the same error (preferred) or, at minimum, skip the hidden member from the
P-struct (alternative). Add a regression model to the corpus only after the global
hidden section lands (so the global `/* hidden variable: */` rendering is also exercised).

**Do NOT do now:** the branch is dead in the current pipeline (no global hidden section,
and the local case is rejected by C). Adding the guard now would be un-exercised code.

---

## Deferred tracking item 2 (from F2) — `typ2c` unknown-type arm

**When:** next general cleanup pass over `panh.rs` (cosmetic; optional).

**What:** split the catch-all `_ => return` (panh.rs:526) into C's two arms
(pangen1.c:1328-1332):
```rust
PREDEF | CODE_FRAG => return,   // C: case CODE_FRAG: case PREDEF: return;
_ => unreachable!("typ2c: unexpected type {} for {}", m.type_code, m.name), // C: default: fatal()
```
This requires importing/declaring `PREDEF` and `CODE_FRAG` constants (confirm they exist
in `spin-sym`; `PREDEF` does, `CODE_FRAG` may need adding). Mirrors C's mechanism:
silent return for the two known non-emitting codes, abort for the impossible default.

**Verify:** `cargo build -p spin-pangen`; `cargo test -p spin-pangen` (62 unit + the
`panh_section` ratchet must stay at H1-H6b = 36/78). No golden/oracle change — the output
bytes are identical (the default is unreachable for valid symbols).

**Do NOT do now:** zero corpus impact; the default is structurally unreachable. Purely a
mechanism-fidelity nicety.

---

## Deferred tracking item 3 (from F3) — `nclaims > 1` multi-claim tail

**When:** when the walker first supports a model with 2+ claims (multiple `never`/`ltl`).
Already on the H6b deferral list.

**What:** port the multi-claim state struct + `Pclaim`/`NCLAIMS` branch
(pangen1.c:104/133/187-190, `nclaims > 1` arms) in `structs` (panh.rs ~339).

**Verify:** the `panh_section` H6b ratchet will flag the first walked multi-claim model
as a miss; closing it raises the H6b/H6a floors together. Compare against `Src/spin -a`
on that model.

**Do NOT do now:** no walked H6b match has `nclaims > 1`; the single-claim tail is correct
for the entire current green set and is gate-protected.

---

## Confirmation checklist (all already green, no action)

- [x] `cargo build -p spin-pangen` — clean.
- [x] `cargo clippy -p spin-pangen` — clean.
- [x] `cargo test -p spin-pangen` — 62 unit + all integration green.
- [x] `panh_section` ratchet: H1-H4 68, H1-H5 63, H1-H6a 36, H1-H6b 36 — meets all floors.
- [x] Floor commit raises only `FLOOR_H6B` 17→36; no floor lowered; H6a/H5/H1-H4 unchanged.
- [x] Oracle (`Src/spin -a`) byte-match on every uncovered branch (UNSIGNED width>1,
      bit-array, `bit b[1]`, full Types[] reorder, typedef + STRUCT-tail `Air 0`).
