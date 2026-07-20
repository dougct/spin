# Phase 8 Session Handoff — spin-rs `spin -a` verifier generator

**Written 2026-07-07. Read this first, then the pointers below.** This is a
fresh-session pickup document for the C→Rust port of the Spin model checker's
`spin -a` verifier generator (`spin-pangen` crate).

---

## 1. Where we are RIGHT NOW

- **Repo:** `/home/dougct/Spin` — **branch `spin-rs-migration`** (PRs target `master`).
- **Working tree:** clean (verify with `git status`).
- **Goal of Phase 8:** `spin -a` produces byte-for-byte-faithful
  `pan.{c,h,t,m,b,p}` + `gen.txt` vs a frozen C oracle in `Src/`, over a
  **78-model corpus**.

### Corpus ratchet FLOORS (in `crates/spin-pangen/tests/corpus_gen.rs`)
| File | Floor | Notes |
|---|---|---|
| pan.c | **76**/78 | +p123 (fix_dest goto split) |
| pan.h | **76**/78 | +p123 |
| pan.t | **76**/78 | +p123 |
| pan.m | **76**/78 | (p123 already matched) |
| pan.b | **76**/78 | (p123 already matched) |
| pan.p | **78**/78 | complete |
| gen.txt | **77**/78 | |
| sim | **78**/78 | full simulator, never regress |
| LTL fuzz | 2498/2498 | |

`./run-tests.sh` was **green** at last checkpoint (fmt + clippy + workspace
tests + fuzz). Floors are a ratchet — they only go UP, in a **separate commit**
from any logic change.

### The 2 remaining misses (each is a pan.c + pan.t miss — the last features before 78/78)
1. **ltl_gen** — LTL struct-array global init (`iniglobals now.nodes[]`) PLUS a
   flow divergence (transition count 86 vs 115).
2. **patterns** — a 50-claim model with a malformed `!R& X` formula; likely an
   oracle-quirk-blocked case (needs investigation before assuming it's portable).

**DONE 2026-07-07b: p123** — `fix_dest` (flow.c:750) goto split: a remote ref on a
`goto` becomes a `(1)` skip + a new goto with `find_maxel` (local seqno past -end-) +
a LATE `Unique++` (global Seqno mid-claim). Ported faithfully in `spin-flow/build.rs`
(`Builder::fix_dest`, fired from build_stmt's leaf `other` arm on both RemoteLabelNum
and RemoteLabel). Byte-exact on all 5 files. Commits 92a129a (logic) + a069809 (floors).

After these two: **pan.c/pan.t 78/78 → Stage 8.J verdict-equivalence gate**
(`cc -O2`-compile the generated verifiers, match oracle verdict + state/
transition counts; see plan §"Stage J").

---

## 2. STANDING RULES (these override defaults — obey exactly)

1. **Four pillars: correctness, simplicity, elegance, NO HACKS.** Port C's
   *mechanism*, not just its output on today's corpus. A corpus-fit constant
   (e.g. hardcoding status `772`) is a HACK — wire the real flow. Never hack even
   to satisfy a review comment.
2. **NEVER modify `Src/`** — it is the frozen C oracle. Ever.
3. **After every stage: run an EXTRA-thorough adversarial review** (opus does a
   pass, then codex/gpt-5.5), then plan + execute the fixes. See §4 for how.
4. **Proceed autonomously** through plan steps — don't ping for approval between
   steps; keep full discipline, just keep going.
5. **Run `./run-tests.sh` after every milestone** (not just per-crate `cargo test`).
6. **Never combine a ratchet-FLOOR raise with a logic change** — separate commits.
7. **Commits require DCO sign-off** (`git commit --signoff`).
8. **Run the C oracle in mktemp scratch dirs** (`./Src/spin -a model.pml` in a
   throwaway dir — it litters `pan.*` in cwd).
9. `arc lint` is for the Meta monorepo ONLY, NOT this repo (this repo uses
   `cargo fmt` + `cargo clippy`, run by `./run-tests.sh`).
10. **The plan STATUS tables are often STALE** — several steps (8.4, 8.8, 8.E8)
    were already implemented when the table said otherwise. ALWAYS verify against
    the code/section-gates before implementing anything.

---

## 3. Memory & plan POINTERS

### Auto-memory (loaded each session via `MEMORY.md` index)
- `/home/dougct/.claude/projects/-home-dougct-Spin/memory/MEMORY.md` — index.
- **`spin-8e13-remote-refs-design.md`** — THE rolling Phase-8 status log. Read it
  in full; the tail (SESSION 2026-07-07 walk_struct) is the most recent state.
  Contains every session's mechanism notes, review outcomes, and lessons.
- `no-hacks-faithful-solutions.md` — the four pillars.
- `post-stage-adversarial-review.md` — the review loop.
- `proceed-autonomously-through-plan-steps.md` — autonomy.
- `run-full-workspace-tests-per-milestone.md` — `./run-tests.sh` discipline.

**Keep the rolling memory file updated** at the end of each session (append a
`SESSION <date>` block; update the frontmatter `description` corpus counts).

### Plan
- **`plans/spin-rust-migration-phase8.md`** (924 lines) — the master plan. The
  STATUS table near the top and the per-stage sections. Stage J (verdict gate) is
  at the "### Stage J — verdict-equivalence gate" section (~line 736). **Treat
  status columns as stale — verify against code.**
- Sibling `plans/spin-rust-migration-phase8-*.md` files are historical
  review/subplan artifacts (mostly done).

---

## 4. Key WORKFLOWS & commands

### Build / test
```bash
./run-tests.sh                      # fmt + clippy + full workspace tests + fuzz (RUN PER MILESTONE)
cargo test -p spin-pangen           # just the corpus/gen tests
cargo build -q -p spin-pangen --example dump
```

### Synthetic-oracle byte comparison (INVALUABLE for no-corpus features)
```bash
# Rust output:
cargo run -p spin-pangen --example dump -- model.pml /tmp/rust-out
# C oracle output (run in a scratch dir — it litters pan.* in cwd):
d=$(mktemp -d); cp model.pml "$d"; (cd "$d" && /home/dougct/Spin/Src/spin -a model.pml)
diff /tmp/rust-out/pan.c "$d/pan.c"
```
`./Src/spin -a` on a hand-written synthetic model is a VALID oracle for
features no corpus model exercises — codex has repeatedly used this to find
cross-scope/edge-case bugs the corpus masks.

### Adversarial review (codex / gpt-5.5) — the mandatory post-stage step
```bash
# codex reviews take 8-20+ min; Bash tool caps at 2 min, so background it:
nohup codex exec --dangerously-disable-linux-sandbox "<review prompt>" \
  > /tmp/<name>-review.md 2>&1 &
# then poll the file; when done, read it, plan the fixes, execute, re-review if needed.
```
Recent review outputs live in `/tmp/*-review.md` (e.g. `/tmp/walkstruct-review.md`,
`/tmp/forsel-review.md`, `/tmp/scan-review.md`). The walk_struct review
(`/tmp/walkstruct-review.md`) is the most recent — all 4 findings were addressed
(3 zero-corpus, gated/documented; 1 MAJOR Nid-order fixed).

---

## 5. Architecture cheat-sheet (spin-pangen)

Pipeline (`spin-pangen generate`): parse → lower_ltl → remote::decompose → syms →
**forsel::lower** → structexp::expand → flow::build → emit.

Module ownership of output files:
- **`panh.rs`** — all of `pan.h` (facts, state-vector, Q{n} structs, macros).
- **`pant.rs`** — `pan.t` / `pan.m` / `pan.b` (transition tables) + srcmap +
  code_lookup. **Builds its OWN `spin_flow::build`** (gen-only; sim is unaffected).
  Home of scan_seq/find_target/seq_has_el (atomic goto-escape) and patch_atomic.
- **`pang.rs`** — the `pan.c` runtime engine (`emit_engine`): genheader tail,
  genaddproc, genother, genaddqueue, genunio, genconditionals, gensvmap,
  dolocal/doglobal/do_var/c_var, walk_struct/c_struct, spit_recvs, dumpclaims.
- **`putstmnt.rs`** — statement/expression rendering (settr text, comwork).
- **`comment.rs`** — comment/comwork rendering; `Plain::put` applies simplify_name.
- **`forsel.rs`** — for-in-channel lowering (pre-flow AST pass).
- **`facts.rs` / `globals.rs`** — ModelFacts (has_*, chans, remote refs, hidden).
- **`mtype.rs`** — MtypeTable (value↔name).
- **`templates.rs`** — transcribed C static arrays (mirror of pangen; generated by
  `tools/transcribe_templates.py`, guarded byte-exact vs Src/ via --check/--selftest).

Cross-crate: `spin-parser` (lexer tracks scope_seq/scope_level for block-scope
temp names), `spin-ast`, `spin-sym` (Nid assignment, `Symbol.no_init`), `spin-flow`
(build.rs: build_for_range/build_for_in), `spin-fsm` (dead-var ana).

---

## 6. Recent commits (most recent first)
```
9832cfa Stage F: address walk_struct review (struct-array gate, docs)
baf66d5 Stage F: fix struct-field Nid first-touch order (locals before globals)
7e82d54 plans: for/select fully closed (pan.c 75/78) via walk_struct
8884e39 Stage F: raise pan.c ratchet floor 73 -> 75 (for/select walk_struct)
3c60b49 Stage F: walk_struct — struct locals in pan.c (for/select done)
b313236 Stage F: address forsel review (dead-var struct-field, temp type)
2a7e8d4 plans: for/select lowering closes pan.t/h/m/b
e0b233f Stage F: raise pan.h/t/m/b floors to 75/75/76/76 (for/select)
0fa7c62 Stage F: for-in-channel lowering + block-scope temp
```

---

## 7. Suggested NEXT step

The for/select + walk_struct chain AND p123 (fix_dest) are CONCLUDED. Two misses
remain (§1) — **ltl_gen** (LTL struct-array global + flow divergence) and
**patterns** (50-claim + malformed `!R& X` formula, likely oracle-quirk). Then
Stage 8.J (verdict gate). Both are larger/quirkier than p123 was; investigate the
`patterns` oracle-quirk before assuming it is portable.

Follow the loop for each step: read the memory + plan, verify status against code,
implement faithfully (port the C mechanism), run `./run-tests.sh`, launch the
adversarial review, address findings, raise the floor in a separate signed-off
commit, update the rolling memory file.
