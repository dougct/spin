# pan.h H6b-2 review — P-struct locals (`typ2c`/`dolocal`/`air`) + `putunames` typedefs

Reviewed commits on `spin-rs-migration`:

1. `41eead7` — "pan.h H6b-2: P-struct locals (typ2c/dolocal) + putunames typedefs" (logic).
2. `13a52da` — "pan.h gate: raise FLOOR_H6B 17 -> 36" (floor raise).

Reviewers: Opus-4.8 (primary) + codex/gpt-5.5 (second opinion — **reachable this time**,
no outage). Both reviews cross-checked below.

Authority: the C oracle (`Src/pangen1.c`, `Src/structs.c`) and the byte-exact goldens
under `tests/golden/`. A prebuilt C oracle binary lives at `Src/spin`; I used
`Src/spin -a <model>` on synthetic models to verify every edge case the corpus does
**not** cover (the most valuable part of this review).

## Verdict

**ACCEPT both commits.** The batch is a faithful, mechanism-level port — verified
byte-for-byte against the C oracle on the corpus AND on hand-built models covering
every `typ2c`/`air` branch the corpus misses. No coincidental-match hacks. Two minor
faithfulness gaps, both on input the C oracle **rejects** or that **no valid lowered
symbol can produce** — neither affects any model and both are documented as deferred.

Gate after the batch: pan.h H1-H6b = **36/78**, equal to H6a (the stricter prefix is
capped by the shallower tier — see "Floor discipline"). `cargo test -p spin-pangen`:
62 unit + all integration green; build + clippy clean.

## How I verified (oracle-driven, beyond the goldens)

The 36 walked goldens already pin the corpus paths (byte, short, int, bit-scalar,
uchar-array, no-locals). To test the *mechanism* (not just today's corpus) I drove the
C oracle on synthetic models and diffed the P-struct region against the Rust output:

| Synthetic model | Exercises | C oracle vs Rust |
|---|---|---|
| `unsigned u : 5` | UNSIGNED bitfield + Air `(nBits+7)/8` | **MATCH** |
| `bit ba[4]` | BIT-array fall-through to `uchar` + `nBits += 8*nel` + Air `Offsetof - 4*sizeof(uchar)` | **MATCH** |
| `bit b[1]` | the BIT `nel==1 && isarray==1` oddity: renders `uchar b[1]` but Air uses the `(nBits+7)/8` scalar form (keys on `nel`, not `isarray`) | **MATCH** |
| `bit ba[4]; byte y` | bit-array NOT last; scalar-after-array ordering | **MATCH** |
| `int ia[2]; bit b; short s; byte ya[3]; int i; bit ba[4]` (declared out of order) | full `Types[]` × [scalar,array] × decl-order reordering | **MATCH** (output: `unsigned b:1`, `uchar ba[4]`, `uchar ya[3]`, `short s`, `int i`, `int ia[2]`; Air `Offsetof(P0, ia) - 2*sizeof(int)`) |
| `typedef m {bit;int;byte}` + `m x` local | `putunames` typedef struct + STRUCT-tail Air `0` | **MATCH** (`struct m {...}`, `struct m x;`, `#define Air0 0`) |
| `hidden byte h` local | hidden local | C oracle **fatal**s: `Error: cannot hide non-globals (h)` — see F1 |

Corpus cross-checks confirmed against goldens: `ex_1a` (`uchar i;` +
`Air0 (sizeof(P0) - Offsetof(P0, i) - 1*sizeof(uchar))`), `p104.2` (`short cargo` +
`1*sizeof(short)`), `p248` (`int result` + `1*sizeof(int)`), `sat`/`wordcount`
(`unsigned b:1` bit-scalar tail + `(nBits+7)/8`), `p99` (`uchar qname` array +
`2*sizeof(uchar)`).

## Findings

### F1 — Hidden local: `dolocal`→`typ2c` lacks C's `do_var` PUTV guard — MED — ACCEPT (note/defer)

Both reviewers independently found this and both verified it with `Src/spin -a`.

`dolocal` (panh.rs:406) calls `typ2c` unconditionally for every matching local. C's
PUTV path is `dolocal → do_var → typ2c`, and `do_var` guards `if (sp->hidden&1) break;`
*before* `typ2c` (pangen1.c:894). So in C a hidden local is **omitted** from the
P-struct (member skipped; `k` still ++). The Rust port instead reaches `typ2c`, whose
UNSIGNED arm has an `if m.hidden { uchar x; }` branch (panh.rs:487) — a faithful copy of
the C `typ2c` UNSIGNED arm, but that branch exists for the *globals* path (`dohidden`,
pangen1.c:878), not the locals path.

**Why ACCEPT (not a bug today, not a hack):**
- A hidden local is **invalid input**: `dohidden` (pangen1.c:873) `fatal()`s
  "cannot hide non-globals" during `gensrc`, *before* `put_ptype` runs. I confirmed:
  `Src/spin -a` on `hidden byte h` inside `init` prints
  `Error: cannot hide non-globals (h)` and emits no pan.h. So no valid model ever
  reaches `typ2c` with a hidden local.
- The corpus auto-hide (`hidden&1`, sym.c:680) is globals-only (`!context`); only an
  explicit `:hide:` on a local sets `hidden&1` on a context-bearing symbol, and that is
  exactly what `dohidden` rejects.
- The whole hidden-variable section (the `dohidden` fatal + the `/* hidden variable: */`
  global block) is **not ported yet** — it is a separate pan.h concern, not part of
  H6b-2. The `if m.hidden` branch is dead code in the current pipeline.

**Note for when hidden-handling lands:** either (a) add the `do_var` PUTV guard so
`dolocal` skips `hidden&1` locals (matching C's mechanism exactly), or (b) implement the
`dohidden` fatal so the invalid input is rejected before `put_ptype`. Track it; do not
fix in this batch (would add un-exercised code and the real mechanism is the fatal).

### F2 — `typ2c` `_ => return` collapses C's `return` and `fatal` arms — LOW — ACCEPT (note)

`typ2c` (panh.rs:526) ends `_ => return`, collapsing C's two distinct tails:
`case CODE_FRAG: case PREDEF: return;` and `default: fatal("variable %s undeclared")`
(pangen1.c:1328-1332). C silently returns for PREDEF/CODE_FRAG but **aborts** on any
other (genuinely unknown) type. The Rust silently returns for everything.

**Why ACCEPT:** no valid lowered `Symbol`/`Field` carries a type code outside the
handled set (the symbol builder only assigns BIT/BYTE/SHORT/INT/UNSIGNED/CHAN/MTYPE/
STRUCT/PROCTYPE/LABEL/PREDEF; PROCTYPE/LABEL never enter `dolocal`'s `Types[]` loop),
so the `default→fatal` is unreachable. Not a coincidental match — it's structurally
dead. **Note:** making it `PREDEF | CODE_FRAG => return` + an explicit
`_ => unreachable!()`/panic would mirror C's mechanism (silent-return for the two known
codes, abort for the impossible). Low value, optional; flag for the next cleanup pass.

### F3 — `nclaims > 1` single-claim tail is a latent trap once H6a reaches multi-claim — LOW — ACCEPT (already documented)

gpt-5.5 flagged this. `structs` always emits the single-claim `Pclaim P0`/`NCLAIMS 1`
tail (panh.rs:339) and skips the multi-claim state struct (pangen1.c:104/133/187). This
is **explicitly documented** as deferred ("corpus models that currently reach here are
all `nclaims <= 1`"). Safe today: no walked H6b match has `nclaims > 1`. Not a hack —
a declared, gate-protected deferral. The H6b ratchet (prefix-match) would catch a
multi-claim model as a miss the moment one is walked. No action.

## Per-question answers

1. **`typ2c` per-type output** — byte-exact. UNSIGNED bitfield, scalar BIT
   (`unsigned x : 1`), BIT-array fall-through (`uchar` + `nBits += 8*nel`), MTYPE/BYTE/
   CHAN→`uchar`, SHORT/INT, STRUCT (`struct Snm x`), `[nel]` suffix, `;\n`. Verified
   against `ex_1a` byte local AND synthetic int/short/array/unsigned/bit-array models
   vs the C oracle. ACCEPT.
2. **`dolocal` ordering** — faithful. `Types[] = {UNSIGNED,BIT,BYTE,CHAN,MTYPE,SHORT,
   INT,STRUCT}` (matches pangen1.c:41) × `[false,true]` array split × declaration order.
   Rust `nel>1 || is_array == want_array` matches C's
   `((h==0 && nel==1 && !isarray) || (h==1 && (nel>1 || isarray==1)))` because the two
   branches are exact complements. The `!sp->owner` filter is implicitly satisfied:
   typedef subfields live in `structs[].fields`, never in `syms`, so no owned symbol can
   appear (confirmed in spin-sym `build`). The `s == context` filter is
   `context == Some(context_name)`. Confirmed reordering on a 6-local out-of-order model
   vs oracle. ACCEPT.
3. **`air`** — exact branch-for-branch match to C's nested `if`/`switch`
   (pangen1.c:1012-1045): the `(!LstSet && k>0) → 0` case, the `k==0 → (nBits+7)/8`
   case, the Offsetof-prefix condition `(type != BIT && != UNSIGNED) || nel != 1`, the
   UNSIGNED/BIT-scalar `(nBits+7)/8` form, and the uchar/short/int sizeof tokens.
   `LstSet` stores `nel` (not `is_array`), so the `bit b[1]` oddity (renders `uchar b[1]`
   but Air uses the scalar `(nBits+7)/8` form) is reproduced — verified vs oracle.
   STRUCT-tail `0` verified vs oracle. ACCEPT.
4. **`nBits` accumulation** — faithful: only UNSIGNED (with the `wsbits=64` word-boundary
   padding, identical formula to pangen1.c:1288-1293) and BIT contribute; BYTE/SHORT/INT/
   etc. don't. The padding only matters for an UNSIGNED scalar/bit tail (the
   `(nBits+7)/8` path). **The padding path is dead in the corpus** — no corpus model has
   even one `unsigned : N` (N>1) local, and with header nBits ~15-18 + width ≤16 the
   straddle condition (`64 - nBits%64 < width`) never fires. Faithfully ported, never
   triggered. ACCEPT.
5. **`putunames`** — typedef structs emitted before the P-structs, in declaration order,
   fields via `typ2c`. `syms.structs` IS declaration order (built by iterating `prog.0`
   in source order, spin-sym `build`); C's `putUname` nets declaration order too
   (reverse-built `Unames` + postorder recursion). **No passing golden exercises this**
   — all 3 typedef corpus models (`for_example`, `for_select_example`, `ltl_gen`) miss
   for unrelated upstream reasons (two not walked; `ltl_gen` diverges at H6a `_T5`
   count 86 vs 115). I verified `putunames` byte-for-byte against the C oracle on a
   synthetic walked typedef model — exact match, incl. the STRUCT-tail `Air 0`. typ2c
   side effects are correctly discarded (each `put_ptype` resets `nbits/lstset`; the
   doc comment says so). ACCEPT (correct, but flag: untested by corpus).
6. **`Member` unification** — sound. `hidden = (vis == Vis::Hidden)` is the right proxy
   for `sp->hidden & 1` *for the typ2c shape*, and `false` for a field is correct
   (fields carry no visibility). But a local can NEVER legitimately be hidden (C fatals
   first — see F1), so the hidden UNSIGNED branch is faithful-to-typ2c yet unreachable on
   valid input. ACCEPT with the F1 note.
7. **`_ => return` arm** — see F2. Faithful for PREDEF/CODE_FRAG (C `return`), drops C's
   `fatal` on the impossible default. Unreachable; not a hack. ACCEPT with note.
8. **Floor discipline** — correct. `13a52da` raises ONLY `FLOOR_H6B` 17→36 in a separate
   commit. `FLOOR_H6A` (36), `FLOOR_H5` (63), `FLOOR_H1H4` (68) unchanged. No floor
   lowered. The 36 cap is meaningful, not coincidental: H6b is a strictly deeper prefix
   than H6a, so H6b ≤ H6a always; reaching the full 36 means every walked H6a match also
   renders its complete P-struct/putunames/NCLAIMS section byte-identically. ACCEPT.
9. **NO-HACKS / simplicity** — clean. The `Member`/`From` unification of `Symbol` and
   `Field` is the right abstraction (mirrors C's single `typ2c(Symbol *)` consuming both
   locals and typedef subfields). `LstSet` carrying `{name, type_code, nel}` is the
   minimal slice `air` needs. No magic constants tuned to the corpus; `WSBITS=64`/`G_long`
   are the documented 64-bit-oracle host widths. No coincidental matches found.

## Cross-check: Opus-4.8 vs gpt-5.5

| Finding | Opus-4.8 | gpt-5.5 | Agreement |
|---|---|---|---|
| Hidden-local `do_var` guard missing (F1) | MED, ACCEPT (invalid input; defer) | MED, "real bug" but rejected input / latent | **Agree on substance** (both verified the fatal via `Src/spin -a`); I treat it as ACCEPT-with-note since it only affects input C rejects |
| `_ => return` vs `return`/`fatal` (F2) | LOW, ACCEPT (note) | LOW, hack/defensive mismatch | **Agree** |
| `nclaims > 1` single-claim tail (F3) | LOW, ACCEPT (documented) | LOW, latent trap | **Agree** |
| typ2c arms byte-faithful | ACCEPT | ACCEPT | **Agree** |
| dolocal ordering faithful | ACCEPT | ACCEPT | **Agree** |
| air branch structure (+ bit `[1]` oddity) | ACCEPT | ACCEPT | **Agree** |
| putunames decl-order | ACCEPT | ACCEPT | **Agree** |
| has_state / c_state deferral safe | ACCEPT (0 corpus models use c_state) | ACCEPT | **Agree** |

No disagreements. gpt-5.5 added the explicit `nclaims > 1` latent-trap note (F3);
I added the corpus-coverage caveat that `putunames` is untested by any passing golden
and the oracle-driven synthetic verification of every uncovered branch.

## Bottom line

Both commits are faithful and clean. Accepted findings: **0 blocking**. Three minor
notes (F1 MED, F2/F3 LOW), all on rejected/unreachable/deferred paths, none requiring a
change in this batch. The batch reproduces C's mechanism — confirmed against the C
oracle on every branch, including those the corpus never hits.
