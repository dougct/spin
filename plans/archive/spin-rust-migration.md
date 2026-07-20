# Plan: Rewrite Spin (ProMeLa Model Checker) in Rust

**Goal**: Produce `spin-rs`, a Rust workspace that is a behavior-equivalent reimplementation of Spin 6.5.2 — same CLI surface, same ProMeLa parsing, same pretty-printer output, same simulation traces, same generated `pan.c` verifier, validated against the original C binary as a golden oracle.

**Architecture**:
- **Oracle-driven differential testing.** The existing C `spin` binary is built once and frozen as `spin-oracle`. Every Rust module is validated by diffing its output against `spin-oracle` on a fixed corpus (the 78 `Examples/` models — 25 directly under `Examples/` plus more in subdirectories such as `Examples/LTL/`, gathered by `find Examples -name '*.pml'` — plus crafted unit fixtures). No behavioral guesswork — the oracle is ground truth.
- **Bottom-up, subsystem-by-subsystem port.** Migrate self-contained leaves first (LTL→Büchi), then the front end (lexer → parser → AST → symbol table), then the back ends (pretty-printer, simulator, verifier generator), then wire the CLI. The C binary stays the production tool until the last phase; each phase ships an independently testable Rust crate.
- **Rust workspace of focused crates**, mirroring the C module boundaries so the C→Rust mapping is 1:1 and reviewable.

**Tech Stack**: Rust (edition 2021), Cargo workspace. Dependencies kept minimal and justified per crate: `logos` (lexer) or hand-written DFA, `clap` (CLI), `insta` (snapshot tests), `assert_cmd` + `predicates` (binary integration tests), `pretty_assertions` (readable diffs). Original toolchain: `gcc`/`clang` + `yacc`/`byacc` (to build the oracle only).

---

## Module Mapping (C → Rust)

| C source | Lines | Responsibility | Rust crate / module |
|---|---|---|---|
| `tl_*.c` (8 files) | 3,372 | LTL formula → never-claim (Büchi) | `crates/spin-ltl` |
| `spinlex.c` | 2,020 | ProMeLa + preprocessor lexer | `crates/spin-lexer` |
| `spin.y` | 1,165 | ProMeLa grammar → AST | `crates/spin-parser` (AST node types live in `crates/spin-ast`) |
| `sym.c`,`vars.c`,`structs.c` | 1,787 | Symbol table, variables, user structs | `crates/spin-sym` |
| `flow.c` | 1,158 | Control-flow graph (sequences, options) | `crates/spin-flow` |
| `mesg.c`,`run.c`,`sched.c`,`dstep.c`,`guided.c` | 3,836 | Simulator + scheduler + channels + trail replay | `crates/spin-sim` |
| `pangen1-7.c/.h` | 28,211 | Verifier (`pan.c`) code generator | `crates/spin-pangen` |
| `reprosrc.c` | 388 | Reproduce/pretty-print source (the `-pp` flag) | `crates/spin-pp` |
| `msc_tcl.c` | 380 | Message-sequence-chart TCL output (the `-M` flag) | `crates/spin-msc` |
| `main.c` | 1,579 | CLI, option parsing, orchestration | `crates/spin-cli` (binary `spin`) |
| (shared) `spin.h`,`tl.h` | 590 | Shared types | `crates/spin-ast` + distributed into the crates above |

> **Scope reality check (read before starting).** This is a ~43.3 KLOC rewrite of a mature formal-verification tool with subtle semantics (partial-order reduction, d_step atomicity, channel semantics, LTL translation). It is a multi-engineer, multi-month effort. This plan front-loads the *test infrastructure* and the *self-contained leaf subsystem (LTL)* with full bite-sized TDD detail so work can start immediately and correctly. The heavy phases (parser, simulator, pangen) are decomposed into a rigorous, repeatable **per-construct TDD loop** plus an explicit sub-planning instruction, because enumerating every one of the thousands of micro-steps up front would be inaccurate before the AST and oracle corpus exist. Each heavy phase begins by generating its own detailed sub-plan from the real construct inventory.

---

## Task Dependencies

| Group | Phase / Steps | Can Parallelize |
|---|---|---|
| 0 | Phase 0 — Oracle harness (Steps 0.1–0.6) | No (foundation for everything) |
| 1 | Phase 1 — Workspace scaffold (Steps 1.1–1.4) | No (depends on Group 0) |
| 2 | Phase 2 — LTL→Büchi crate (Steps 2.1–2.9) | Yes, internally per-module; independent of front end |
| 3 | Phase 3 — Lexer (Steps 3.1–3.6) | Parallel with Group 2 |
| 4 | Phase 4 — Parser + AST (Steps 4.1–4.x) | No (depends on lexer, Group 3) |
| 5 | Phase 5 — Symbol table & types (Steps 5.1–5.x) | No (depends on AST, Group 4) |
| 6 | Phase 6 — Pretty-printer (Steps 6.1–6.x) | No (depends on AST+sym, Groups 4–5) |
| 7 | Phase 7 — Simulator (Steps 7.1–7.x) | No (depends on Groups 4–5) |
| 8 | Phase 8 — Verifier generator pangen (Steps 8.1–8.x) | No (depends on Groups 4–5); largest phase |
| 9 | Phase 9 — CLI integration (Steps 9.1–9.x) | No (depends on all back ends) |
| 10 | Phase 10 — Full differential equivalence (Steps 10.1–10.4) | No (final gate) |

**Rules**: Steps within a group can run in parallel. Groups execute sequentially. Test steps always precede/accompany their implementation. The final phase verifies the complete tool end-to-end against the oracle.

---

# Phase 0 — Oracle Test Harness (do this first)

> Builds the golden oracle and the differential-test plumbing every later phase depends on. The user explicitly asked for integration + unit tests **before** the migration — this is that phase.

## Step 0.1: Build and freeze the C oracle binary

**File**: `tools/oracle/build_oracle.sh`

### 0.1a. Write failing test
```bash
# tools/oracle/test_oracle_exists.sh
#!/usr/bin/env bash
set -euo pipefail
test -x tools/oracle/spin-oracle || { echo "FAIL: spin-oracle missing"; exit 1; }
tools/oracle/spin-oracle -V | grep -q "Spin Version 6.5.2" || { echo "FAIL: wrong version"; exit 1; }
echo "PASS"
```

### 0.1b. Run test to verify it fails
```bash
bash tools/oracle/test_oracle_exists.sh   # expect FAIL: spin-oracle missing
```

### 0.1c. Write implementation
```bash
# tools/oracle/build_oracle.sh
#!/usr/bin/env bash
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT/Src"
make clean >/dev/null 2>&1 || true
make CFLAGS="-O2 -DNXT" spin
mkdir -p "$ROOT/tools/oracle"
cp spin "$ROOT/tools/oracle/spin-oracle"
echo "oracle built: $ROOT/tools/oracle/spin-oracle"
```

### 0.1d. Run test to verify it passes
```bash
bash tools/oracle/build_oracle.sh && bash tools/oracle/test_oracle_exists.sh   # expect PASS
```

### 0.1e. Commit
```bash
git add tools/oracle && git commit -m "[spin-rs] Step 0.1: build and freeze C spin oracle"
```

## Step 0.2: Assemble the test corpus

**File**: `tests/corpus/MANIFEST.txt`

### 0.2a. Write failing test
```bash
# tests/corpus/test_manifest.sh
#!/usr/bin/env bash
set -euo pipefail
n=$(grep -cve '^\s*$' -e '^#' tests/corpus/MANIFEST.txt)
[ "$n" -ge 25 ] || { echo "FAIL: only $n corpus entries"; exit 1; }
while read -r f; do [[ "$f" =~ ^#|^$ ]] && continue; test -f "$f" || { echo "FAIL: missing $f"; exit 1; }; done < tests/corpus/MANIFEST.txt
echo "PASS ($n entries)"
```

### 0.2b. Run test to verify it fails
```bash
bash tests/corpus/test_manifest.sh   # expect FAIL (no manifest yet)
```

### 0.2c. Write implementation
```bash
# Generate MANIFEST from the shipped examples + crafted edge cases later added under tests/corpus/units/
mkdir -p tests/corpus/units
find Examples -name '*.pml' | sort > tests/corpus/MANIFEST.txt
# Add a header comment line at top:
sed -i '1i # Differential test corpus: one .pml path per line. Lines starting with # are ignored.' tests/corpus/MANIFEST.txt
```

### 0.2d. Run test to verify it passes
```bash
bash tests/corpus/test_manifest.sh   # expect PASS (>=25 entries)
```

### 0.2e. Commit
```bash
git add tests/corpus && git commit -m "[spin-rs] Step 0.2: assemble differential test corpus"
```

## Step 0.3: Golden-capture script (oracle → fixtures)

**File**: `tools/oracle/capture_golden.sh`

Captures, for each corpus model, the oracle's output under each mode we will port. Modes (from `main.c` option survey):
- **pretty-print** — `spin -pp < model.pml`. The genuine reproduce-source path; it reads the model on **stdin**. ⚠️ Bare `spin model.pml` is **not** a pretty-printer — it runs an *unbounded random simulation* (it will hang and emit megabytes of output on many models). Use `-pp`.
- **simulation** — `spin -n1 -u200 model.pml` (fixed seed `-n1`, depth bound `-u200` for determinism).
- **verifier generation** — `spin -a model.pml`, producing `pan.c` plus `pan.h/.m/.t/.b/.p`.

Robustness rules baked into the harness (learned the hard way): run each invocation in its own temp CWD (Spin writes transient `pan.pre`/`_spin_nvr.tmp` into the CWD), feed `</dev/null` (some models, e.g. `wordcount.pml`, block reading a `STDIN` channel), and wrap every call in a `timeout` (default 120s — the `-u` bound does not stop a model blocked on I/O, and gen of `patterns.pml` with 50 `ltl` claims takes ~57s). A symbol-table dump (`spin -d`) is deferred to Phase 5.

### 0.3a. Write failing test
```bash
# tools/oracle/test_golden.sh
#!/usr/bin/env bash
set -euo pipefail
test -s tests/golden/hello.pml/pp.txt || { echo "FAIL: no golden for hello.pml pretty-print"; exit 1; }
test -s tests/golden/hello.pml/pan.c || { echo "FAIL: no golden pan.c for hello.pml"; exit 1; }
echo "PASS"
```

### 0.3b. Run test to verify it fails
```bash
bash tools/oracle/test_golden.sh   # expect FAIL
```

### 0.3c. Write implementation
```bash
# tools/oracle/capture_golden.sh
#!/usr/bin/env bash
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"
TIMEOUT="${SPIN_ORACLE_TIMEOUT:-120}"  # seconds per invocation
while read -r f; do
  [[ "$f" =~ ^#|^$ ]] && continue
  out="$ROOT/tests/golden/$(basename "$f")"
  mkdir -p "$out"
  ( cd "$out"   # CWD-isolate: Spin drops pan.pre/_spin_nvr.tmp into the CWD
    # Pretty-print / reproduce source (reads the model from stdin).
    timeout "$TIMEOUT" "$ORACLE" -pp < "$ROOT/$f"           > pp.txt  2>&1 || true
    # Bounded, fixed-seed random simulation for determinism.
    timeout "$TIMEOUT" "$ORACLE" -n1 -u200 "$ROOT/$f" </dev/null > sim.txt 2>&1 || true
    # Verifier generation: emits pan.c (+ pan.h/.m/.t/.b/.p) into the CWD.
    timeout "$TIMEOUT" "$ORACLE" -a "$ROOT/$f" </dev/null   > gen.txt 2>&1 || true
    rm -f pan.pre _spin_nvr.tmp   # transient artifacts
  )
done < "$ROOT/tests/corpus/MANIFEST.txt"
echo "golden captured under tests/golden/"
```

### 0.3d. Run test to verify it passes
```bash
bash tools/oracle/capture_golden.sh && bash tools/oracle/test_golden.sh   # expect PASS
```

### 0.3e. Commit
```bash
git add tools/oracle/capture_golden.sh tools/oracle/test_golden.sh tests/golden && git commit -m "[spin-rs] Step 0.3: capture oracle golden outputs"
```

## Step 0.4: Differential test driver (compares spin-rs vs oracle)

**File**: `tools/oracle/diff_run.sh`

### 0.4a. Write failing test
```bash
# tools/oracle/test_diff_driver.sh — drives the diff tool against the oracle vs itself (must report zero diffs)
#!/usr/bin/env bash
set -euo pipefail
# Self-consistency: oracle vs oracle on hello.pml pretty-print must be identical.
bash tools/oracle/diff_run.sh tools/oracle/spin-oracle pp Examples/hello.pml \
  | grep -q "MATCH" || { echo "FAIL: driver did not report MATCH"; exit 1; }
echo "PASS"
```

### 0.4b. Run test to verify it fails
```bash
bash tools/oracle/test_diff_driver.sh   # expect FAIL (no driver yet)
```

### 0.4c. Write implementation
```bash
# tools/oracle/diff_run.sh <candidate-binary> <mode:pp|sim|gen> <model.pml>
#!/usr/bin/env bash
# Invocations MUST mirror capture_golden.sh exactly (flags, stdin, CWD, timeout).
set -euo pipefail
CAND="$1"; MODE="$2"; MODEL="$3"
ROOT="$(git rev-parse --show-toplevel)"
TIMEOUT="${SPIN_ORACLE_TIMEOUT:-120}"
case "$CAND"  in /*) ;; *) CAND="$ROOT/$CAND";; esac     # absolutize (we run in a temp CWD)
case "$MODEL" in /*) MDL="$MODEL";; *) MDL="$ROOT/$MODEL";; esac
golden="$ROOT/tests/golden/$(basename "$MODEL")"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
case "$MODE" in
  pp)  ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -pp < "$MDL"               > out 2>&1 || true ); ref="$golden/pp.txt";;
  sim) ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -n1 -u200 "$MDL" </dev/null > out 2>&1 || true ); ref="$golden/sim.txt";;
  gen) ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -a "$MDL" </dev/null >/dev/null 2>&1 || true; mv -f pan.c out 2>/dev/null || : ); ref="$golden/pan.c";;
  *) echo "unknown mode $MODE"; exit 2;;
esac
if diff -u "$ref" "$tmp/out" >/dev/null 2>&1; then echo "MATCH $MODE $(basename "$MODEL")"; else echo "DIFF $MODE $(basename "$MODEL")"; diff -u "$ref" "$tmp/out" || true; exit 1; fi
```

### 0.4d. Run test to verify it passes
```bash
bash tools/oracle/test_diff_driver.sh   # expect PASS (MATCH)
```

### 0.4e. Commit
```bash
git add tools/oracle/diff_run.sh && git commit -m "[spin-rs] Step 0.4: differential test driver"
```

## Step 0.5: Corpus-wide differential runner (the integration test)

**File**: `tools/oracle/diff_all.sh`

### 0.5a. Write failing test
```bash
# tools/oracle/test_diff_all.sh
#!/usr/bin/env bash
set -euo pipefail
# Running the full suite against the oracle itself must be 100% MATCH (self-equivalence baseline).
out="$(bash tools/oracle/diff_all.sh tools/oracle/spin-oracle pp)"
echo "$out" | grep -q "ALL MATCH" || { echo "FAIL: $out"; exit 1; }
echo "PASS"
```

### 0.5b. Run test to verify it fails
```bash
bash tools/oracle/test_diff_all.sh   # expect FAIL
```

### 0.5c. Write implementation
```bash
# tools/oracle/diff_all.sh <candidate-binary> <mode>
#!/usr/bin/env bash
set -euo pipefail
CAND="$1"; MODE="$2"; ROOT="$(git rev-parse --show-toplevel)"
fail=0; total=0
while read -r f; do
  [[ "$f" =~ ^#|^$ ]] && continue
  total=$((total+1))
  bash "$ROOT/tools/oracle/diff_run.sh" "$CAND" "$MODE" "$f" >/dev/null 2>&1 || { echo "DIFF: $f"; fail=$((fail+1)); }
done < "$ROOT/tests/corpus/MANIFEST.txt"
if [ "$fail" -eq 0 ]; then echo "ALL MATCH ($total models, mode=$MODE)"; else echo "$fail/$total DIFFER (mode=$MODE)"; exit 1; fi
```

### 0.5d. Run test to verify it passes
```bash
bash tools/oracle/test_diff_all.sh   # expect PASS (ALL MATCH — oracle vs oracle)
```

### 0.5e. Commit
```bash
git add tools/oracle/diff_all.sh && git commit -m "[spin-rs] Step 0.5: corpus-wide differential runner"
```

## Step 0.6: CI wiring for the oracle harness

**File**: `.github/workflows/spin-rs.yml`

### 0.6a. Write failing test
```bash
test -f .github/workflows/spin-rs.yml || echo "FAIL: workflow missing"
```

### 0.6b. Write implementation
Create `.github/workflows/spin-rs.yml` that on push: installs `gcc`/`byacc`/Rust, runs `build_oracle.sh`, `capture_golden.sh`, then `diff_all.sh tools/oracle/spin-oracle pp|sim|gen` (self-equivalence) and (once crates exist) `cargo test --workspace` plus `diff_all.sh target/release/spin <mode>`.

### 0.6c. Run to verify
```bash
# Locally emulate the core gate:
bash tools/oracle/build_oracle.sh && bash tools/oracle/capture_golden.sh && \
  bash tools/oracle/diff_all.sh tools/oracle/spin-oracle pp
```

### 0.6d. Commit
```bash
git add .github/workflows/spin-rs.yml && git commit -m "[spin-rs] Step 0.6: CI wiring for oracle harness"
```

---

# Phase 1 — Rust Workspace Scaffold

## Step 1.1: Create the Cargo workspace

**File**: `Cargo.toml` (workspace root)

### 1.1a. Write failing test
```bash
cargo metadata --no-deps >/dev/null 2>&1 && echo "unexpected pass" || echo "FAIL: no workspace yet (expected)"
```

### 1.1c. Write implementation
```toml
# Cargo.toml
[workspace]
resolver = "2"
members = [
  "crates/spin-ast", "crates/spin-lexer", "crates/spin-parser",
  "crates/spin-sym", "crates/spin-flow", "crates/spin-ltl",
  "crates/spin-pp", "crates/spin-msc", "crates/spin-sim",
  "crates/spin-pangen", "crates/spin-cli",
]

[workspace.package]
edition = "2021"
version = "0.0.1"
license = "See ../LICENSE"

[workspace.dependencies]
clap = { version = "4", features = ["derive"] }
insta = "1"
assert_cmd = "2"
predicates = "3"
pretty_assertions = "1"
```

### 1.1d. Run test to verify it passes
```bash
mkdir -p crates && cargo metadata --no-deps >/dev/null && echo "PASS"   # will pass after member crates exist (Step 1.2)
```

### 1.1e. Commit
```bash
git add Cargo.toml && git commit -m "[spin-rs] Step 1.1: cargo workspace root"
```

## Step 1.2: Scaffold each member crate (lib stubs)

**File**: `crates/<name>/Cargo.toml` + `crates/<name>/src/lib.rs` (one per workspace member; `spin-cli` gets `src/main.rs`)

### 1.2a. Write failing test
```bash
cargo build --workspace 2>&1 | grep -q "error" && echo "FAIL (expected: crates missing)" || true
```

### 1.2c. Write implementation
For each crate, minimal `Cargo.toml` (name, `edition.workspace = true`) and a `lib.rs` containing only `#![allow(dead_code)]` plus a `#[cfg(test)] mod smoke { #[test] fn it_builds() {} }`. `spin-cli` gets a `main.rs` printing the version string to match `spin -V` later.

### 1.2d. Run test to verify it passes
```bash
cargo build --workspace && cargo test --workspace && echo "PASS"
```

### 1.2e. Commit
```bash
git add crates && git commit -m "[spin-rs] Step 1.2: scaffold member crates"
```

## Step 1.3: Wire `cargo xtask diff` convenience

**File**: `crates/spin-cli/tests/differential.rs`

### 1.3c. Write implementation
Add an `#[ignore]`-by-default integration test that shells out to `tools/oracle/diff_all.sh target/release/spin <mode>` via `assert_cmd`, so `cargo test -- --ignored differential` runs the full oracle comparison once the binary exists.

### 1.3e. Commit
```bash
git add crates/spin-cli/tests && git commit -m "[spin-rs] Step 1.3: differential integration-test hook"
```

## Step 1.4: `rustfmt`/`clippy` config + pre-commit

**File**: `rustfmt.toml`, `clippy.toml`

### 1.4c. Write implementation
`max_width = 100`; deny warnings in CI via `cargo clippy --workspace -- -D warnings`. Add to the Phase 0 workflow.

### 1.4e. Commit
```bash
git add rustfmt.toml clippy.toml && git commit -m "[spin-rs] Step 1.4: lint/format config"
```

---

# Phase 2 — LTL → Büchi Translator (`spin-ltl`)

> The most self-contained subsystem (`tl_*.c`). It has its own lexer/parser/cache and a tight CLI surface (`spin -f '<ltl>'` emits a never-claim). Ideal first real port: small, pure, trivially differential-testable.

## Step 2.0: Capture LTL-specific golden corpus

**File**: `tests/golden_ltl/MANIFEST.txt`

### 2.0a. Write failing test
```bash
test -s tests/golden_ltl/formulas.txt || echo "FAIL: no LTL formula corpus"
```

### 2.0c. Write implementation
Create `tests/golden_ltl/formulas.txt` with representative formulas (`[]p`, `<>q`, `p U q`, `[]<>p -> <>[]q`, `!(p && X q)`, nested/edge cases). Capture each oracle output: `for f in $(cat formulas.txt); do tools/oracle/spin-oracle -f "$f" > golden_ltl/<hash>.nvr; done`.

### 2.0e. Commit
```bash
git add tests/golden_ltl && git commit -m "[spin-rs] Step 2.0: LTL golden corpus"
```

## Step 2.1: Port the LTL lexer (`tl_lex.c` → `spin-ltl/src/lexer.rs`)

### 2.1a. Write failing test
```rust
// crates/spin-ltl/src/lexer.rs  (#[cfg(test)])
#[test]
fn tokenizes_until_and_globally() {
    let toks = lex("[]p U q").unwrap();
    assert_eq!(toks, vec![Tok::Always, Tok::Ident("p".into()), Tok::Until, Tok::Ident("q".into()), Tok::Eof]);
}
```

### 2.1b. Run test to verify it fails
```bash
cargo test -p spin-ltl lexer::tests::tokenizes_until_and_globally
```

### 2.1c. Write implementation
Port the token set and scanning rules from `tl_lex.c` (operators `[] <> U V W X -> <-> ! && ||`, parentheses, identifiers, `true`/`false`). Hand-written scanner, returning `Vec<Tok>`.

### 2.1d. Run test to verify it passes
```bash
cargo test -p spin-ltl lexer
```

### 2.1e. Commit
```bash
git commit -am "[spin-rs] Step 2.1: LTL lexer"
```

## Step 2.2: Port the LTL parser (`tl_parse.c` → `spin-ltl/src/parser.rs`)

### 2.2a. Write failing test
```rust
#[test]
fn parses_precedence_until_binds_tighter_than_and() {
    // U/V are the TIGHTER precedence level in tl_parse.c, so
    //   p && q U r  ==  p && (q U r)   (verified against the oracle)
    let ast = parse("p && q U r").unwrap();
    assert_eq!(format!("{ast:?}"), "And(P, Until(Q, R))"); // adjust to real Debug
}
```
> **Done (hindsight):** Implemented as `crates/spin-ltl/src/tl.rs` — a single
> module over an **index arena**, not the separate `rewrite/trans/buchi/cache`
> files anticipated below. Byte-identity requires reproducing C's pointer
> *sharing*: `tl_cache.c`'s memoization can freeze a non-canonical AND/OR form
> that a clone-based AST would re-canonicalize differently. See
> `plans/spin-rust-migration-review.md`. Entry point: `spin_ltl::tl::translate`.

### 2.2c. Write implementation
Port the operator-precedence grammar from `tl_parse.c` into a Pratt/recursive-descent parser producing an `LtlNode` enum (`crates/spin-ltl/src/ast.rs`). Match the exact precedence/associativity Spin uses.

### 2.2d–e. Run + commit
```bash
cargo test -p spin-ltl parser && git commit -am "[spin-rs] Step 2.2: LTL parser"
```

## Step 2.3: Port formula rewriting (`tl_rewrt.c` → `rewrite.rs`)
TDD per rewrite rule (e.g. `!!p → p`, `!<>p → []!p`, pushing negations inward). One failing unit test per identity, then implement, then verify. Commit per rule group.

## Step 2.4: Port the translation core (`tl_trans.c` → `trans.rs`)
The LTL→generalized-Büchi tableau construction. Decompose by node-expansion case; unit-test the closure/expansion on small formulas; validate intermediate automaton structurally.

## Step 2.5: Port Büchi optimization (`tl_buchi.c` → `buchi.rs`)
State minimization / fairness handling. Unit tests assert state/edge counts on canonical formulas.

## Step 2.6: Port the cache (`tl_cache.c` → `cache.rs`)
Memoization of sub-results. Unit-test cache hit/miss equivalence (result identical with cache on vs off).

## Step 2.7: Port memory/arena (`tl_mem.c`)
Replace bespoke allocator with idiomatic Rust ownership; no behavioral surface — covered by upstream tests.

## Step 2.8: Port never-claim emission (`tl_main.c` → `emit.rs` + CLI glue)
Emit the `never { ... }` text byte-for-byte as Spin does.

### 2.8a. Write failing test (the differential one)
```rust
// crates/spin-ltl/tests/golden.rs
#[test]
fn never_claim_matches_oracle() {
    for (formula, golden) in load_ltl_corpus() {
        assert_eq!(spin_ltl::translate(&formula).unwrap(), golden, "formula: {formula}");
    }
}
```

### 2.8d. Run + 2.8e. Commit
```bash
cargo test -p spin-ltl --test golden && git commit -am "[spin-rs] Step 2.8: never-claim emission matches oracle"
```

## Step 2.9: Phase-2 gate — full LTL differential pass
```bash
# Once spin-cli routes `-f`: build and diff every formula vs oracle.
cargo build --release -p spin-cli
for f in $(cat tests/golden_ltl/formulas.txt); do
  diff <(./target/release/spin -f "$f") <(tools/oracle/spin-oracle -f "$f") || echo "DIFF: $f"
done
git commit -am "[spin-rs] Step 2.9: LTL subsystem reaches oracle equivalence"
```

---

# Phase 3 — Lexer (`spin-lexer`)

> Front end begins. ProMeLa lexer including the `#define`/`#include` preprocessor handling and inline expansion bookkeeping from `spinlex.c`.

## Step 3.1: Token enum + spans (`spin-lexer/src/token.rs`)
Define `Tok` covering all ProMeLa tokens declared in `spin.y`'s `%token` list (extract them: `grep -E '^%token' Src/spin.y`). Unit-test the enum is exhaustive vs that list.

## Step 3.2: Core scanner (keywords, idents, numbers, strings, operators)
Per-category TDD: one failing test per token class against hand-picked inputs, then implement, then pass.

## Step 3.3: Comment + whitespace handling
Match Spin's `/* */` and line-tracking behavior; unit-test line numbers (used in diagnostics that must match oracle).

## Step 3.4: Preprocessor (`#define`, `#include`, `#if`) — shell out, do NOT reimplement
⚠️ The oracle does **not** preprocess internally: for both `spin -a` and
simulation it shells out to an external CPP (default `gcc -std=gnu99 ... -E -x c`,
`main.c:106`, invoked at `main.c:606`), honoring the `-P` override. The resulting
`# <line> "file"` directives set `Fname` (`spinlex.c:1131-1150`), which is
embedded verbatim into `pan.c` and simulation output. A hand-written Rust CPP
would diverge from gcc on macro edge cases and line directives, breaking
byte-identity downstream. **Therefore spin-rs must invoke the same external
preprocessor (and honor `-P`), not port CPP.** TDD: same pre-processed token
stream as the oracle on `grep -l '#define' Examples/*.pml`.

## Step 3.5: `inline` and `c_code`/`c_expr` lexing — **deferred to Phase 4**
⚠️ This is **not** a standalone-lexer concern. Embedded-C block bodies
(`c_code`/`c_decl`/`c_expr`/`c_state`/`c_track`) are captured by a **grammar
action** that calls `prep_inline` (`spin.y:312`, `spinlex.c:1183`) to raw-scan the
brace-balanced `{...}` at the right reduction point; `inline` definition/expansion
(`def_inline`/`pickup_inline`) is likewise parser- and symbol-table-driven. The
scanner emits the `C_CODE`/`C_EXPR`/… keyword tokens (done in Step 3.2); the body
capture and inline substitution are implemented in Phase 4 where they belong.

## Step 3.6: Lexer differential harness — **done**
No oracle token dump exists, so the lexer is validated *transitively*:
`spin_lexer::preprocess` (shells out to `gcc -E`, Step 3.4) + `lex` over the whole
corpus must tokenize every model without error (`crates/spin-lexer/tests/corpus_lex.rs`
→ 78/78), and end-to-end byte-identity lands at the Phase-6 pretty-print diff.
```bash
cargo test -p spin-lexer
git commit -am "[spin-rs] Step 3.x: ProMeLa lexer"
```

---

# Phase 4 — Parser + AST (`spin-ast`, `spin-parser`)

> **Generate a sub-plan first.** Before coding, produce `plans/spin-rust-migration-phase4.md` by enumerating every grammar production in `Src/spin.y` (`grep -nE '^[a-z_]+\s*:' Src/spin.y`) and mapping each to: (1) an AST node in `spin-ast`, (2) a parser rule, (3) a unit test, (4) a pretty-print round-trip check. ~60–80 productions ⇒ ~60–80 bite-sized TDD steps.

## Step 4.1: Define the AST (`spin-ast/src/lib.rs`)
Mirror Spin's `Lextok`/`Symbol`/`Sequence` structures (`spin.h`) as a typed Rust AST (enums for statements/expressions, structs for proctype/init/never/typedef/mtype). Unit-test construction + `Debug`.

## Step 4.2 … 4.N: One production at a time (TDD loop)
For each grammar rule, in dependency order (expressions → statements → options/sequences → unit/proctype → program):
- **a.** Write a failing parser unit test: input snippet → expected AST (`insta` snapshot).
- **b.** Run `cargo test -p spin-parser <rule>` (fails).
- **c.** Implement the production in the recursive-descent/`lalrpop` parser.
- **d.** Run the test (passes).
- **e.** `git commit -am "[spin-rs] Step 4.k: parse <rule>"`.

Representative early rules: `varref`, `expr` (with full operator precedence table copied from `spin.y` `%left/%right`), `send`/`recv`, `assign`, `if`/`do` options, `atomic`/`d_step`, `proctype`, `init`, `never`, `mtype`, `typedef`, `inline`.

## Step 4.N+1: Parser differential gate (via pretty-print)
Equivalence is asserted in Phase 6 (parse → pretty-print must equal oracle pretty-print byte-for-byte over the whole corpus). Add the failing corpus test now; it goes green at end of Phase 6.

---

# Phase 5 — Symbol Table & Types (`spin-sym`)

> Ports `sym.c`, `vars.c`, `structs.c`: scopes, mtype tables, user-defined structs (typedef), channel typing, array sizing, and the name-resolution that pretty-print and codegen depend on.

## Step 5.1: Symbol table data model
`Scope`, `Symbol` (with type, dimensions, init, owner-proctype), nested-scope stack. Unit-test insert/lookup/shadowing semantics matching `sym.c`.

## Step 5.2: mtype handling
Port mtype declaration + numbering (must match oracle numbering exactly — it appears in generated code). Unit tests on multi-`mtype` models (`Examples/test_mtype.pml`).

## Step 5.3: typedef / user structs (`structs.c`)
Field layout, nested struct refs (`a.b.c`), arrays of structs. TDD against `grep -l typedef Examples/*.pml`.

## Step 5.4: Channel + variable typing (`vars.c`)
Channel message-field types, variable widths (`bit`/`byte`/`short`/`int`/`unsigned`), array bounds. Unit tests on declarations.

## Step 5.5: Name resolution pass over the AST
Annotate the AST with resolved symbols; emit the same "undeclared variable" / scope diagnostics as the oracle (these strings must match in differential tests).

---

# Phase 6 — Pretty-Printer (`spin-pp`)

> First end-to-end differential gate: `spin -pp < model.pml` reformats the source
> on stdin. Pretty-print is the `-pp` flag, which reads stdin. (Bare `spin
> model.pml` runs the *simulator* — Phase 7.)
>
> **Correction (verified in source):** `-pp` is **NOT** an AST walk. `main.c:939`
> (`case 'p'`, `pp`) calls `reprosrc.c::pretty_print()`, a **token-level
> reformatter**: it re-lexes the source (`pp_mode=1`, so `#` directives are
> *preserved* not expanded — no cpp) and emits text via `blip`/`purge`/`doindent`
> using token-adjacency spacing rules. It uses **only the lexer** — not the parser
> or symbol table — so this phase does **not** need the AST→source bridge. (The
> AST walker `repro_src()` is a *different* feature, used for `-J`/inlineonly.)
> Therefore `spin-pp` ports `pretty_print`+`blip`+`purge` driven by `spin-lexer`
> (with a new `pp_mode` that returns `#` lines as a `Preproc` token). Note the
> lexer's pp-time rewrites also apply: `'c'`→its char code, `timeout`→`(timeout)`,
> and `select`/`for` range expansion — the golden gate will surface these.

## Step 6.1: Statement/expression printer
TDD per AST node: snapshot the rendered text, then assert equality with the oracle's rendering for that construct.

## Step 6.2: Whole-model printer
Wire `spin-cli` so `spin -pp` (reading the model from stdin) routes to `spin-pp`. (Bare `spin model.pml` routes to the simulator — Phase 7.)

## Step 6.3: Corpus differential gate (go green here)
```bash
cargo build --release -p spin-cli
bash tools/oracle/diff_all.sh target/release/spin pp   # must print "ALL MATCH"
git commit -am "[spin-rs] Step 6.3: pretty-print reaches oracle equivalence (front end validated)"
```
> Iterate Phases 3–5 against any DIFFs surfaced here until the whole corpus matches. This is the checkpoint that the **front end** is correct before tackling the simulator and codegen.

---

# Phase 7 — Simulator (`spin-sim`)

> **Generate a sub-plan first** (`plans/...-phase7.md`) from `sched.c`, `run.c`, `mesg.c`, `dstep.c`, `guided.c`. Determinism is enforced by fixed seed (`-n1`) + step bound (`-u`); golden `sim.txt` already captured in Phase 0.

## Step 7.1: Runtime state model
Process table, variable store, channel queues, program counters. Unit-test state init for a 2-proctype model.

## Step 7.2: Statement executability + effect (`run.c`)
For each statement kind: `executable()` predicate + `apply()` effect. TDD per kind (assign, send, recv, expr-guard, else, printf, assert).

## Step 7.3: Scheduler + interleaving (`sched.c`)
Process selection with the fixed RNG ported bit-exactly. The generator is **not**
libc `rand()` — it is a self-contained Park–Miller "minimal standard" PRNG
(`run.c:38-43`: `Seed = 16807*(Seed%127773) - 2836*(Seed/127773); if (Seed<=0)
Seed += 2147483647`), seeded by `-n<N>` via `Srand` (`main.c:1152`), with choices
made by `Rand()%k` (`sched.c:441,461,800`, `run.c:176`). Port exactly this; it is
portable/bit-reproducible. ⚠️ The default seed (no `-n`) is `time()`
(`main.c:888`) — the harness must ALWAYS pass `-n<seed>`. Unit-test the `Rand()`
sequence for a known seed in isolation before wiring the scheduler.

## Step 7.4: Channels (`mesg.c`)
Rendezvous + buffered send/recv, `len`/`full`/`empty`/`nfull`/`nempty`, sorted send, random recv. TDD per channel op.

## Step 7.5: atomic / d_step (`dstep.c`)
Atomic-sequence and deterministic-step semantics (no interleaving inside; runtime errors on blocking in d_step). TDD the atomicity boundary.

## Step 7.6: Guided/trail replay (`guided.c`)
Replay a `.trail` produced by the verifier. TDD against a captured trail.

## Step 7.7: Simulation differential gate
```bash
bash tools/oracle/diff_all.sh target/release/spin sim   # ALL MATCH
git commit -am "[spin-rs] Step 7.7: simulator reaches oracle equivalence"
```

---

# Phase 8 — Verifier Generator (`spin-pangen`) — largest phase

> ~26 KLOC across `pangen1-7.c/.h`. **Generate a sub-plan first** (`plans/...-phase8.md`): inventory every emitted code fragment by section. The differential target is byte-identical `pan.c` (+ `pan.h`, `pan.m`, `pan.t`, `pan.b`, `pan.p`) and — stronger — that the *generated verifier compiles and produces the same verification result*.

## Step 8.1: Output-buffer + emit infrastructure
Port the templating/emit helpers shared across `pangen*`. Unit-test trivial emission equals oracle byte-for-byte.

## Step 8.2: pan.h / type & macro preamble (`pangen6/7` headers)
Emit state-vector struct, channel structs, macros. Differential per-section against `tests/golden/<m>/pan.h`.

## Step 8.3: Transition tables (`pangen2.c`, the core)
Per-proctype transition encoding — the heart of `pan.c`. Decompose by statement type; one TDD step per transition kind, diffing the emitted C against the golden.

## Step 8.4: Process/init/never generation (`pangen1.c`)
## Step 8.5: Forward-move / reverse-move / state merging (`pangen3/4/5`)
## Step 8.6: Auxiliary outputs (`pan.m/.t/.b`, `pangen6/7`)
Each sub-step: failing test = "emitted section equals golden section", implement, pass, commit.

## Step 8.7: Generated-verifier equivalence gate (strongest test)
```bash
# For each model: generate pan.c with spin-rs, compile, run; compare verification verdict + state counts vs oracle's.
for f in $(grep -ve '^#' tests/corpus/MANIFEST.txt); do
  d=$(mktemp -d)
  (cd "$d" && /abs/target/release/spin -a "/abs/$f" && cc -O2 -o pan pan.c && ./pan > rs.out 2>&1)
  (cd "$d" && tools/oracle/spin-oracle -a "/abs/$f" && cc -O2 -o pano pan.c && ./pano > or.out 2>&1)
  diff "$d/rs.out" "$d/or.out" || echo "VERDICT DIFF: $f"
done
git commit -am "[spin-rs] Step 8.7: generated verifier matches oracle verdicts"
```

---

# Phase 9 — CLI Integration (`spin-cli`)

> Port `main.c`: full option parsing, mode dispatch, and the exact help/version/error text.

## Step 9.1: Option parsing parity
Enumerate every flag from `main.c` (`-a -A -B -b -C -c -d -DNAME -Equalifier -f -F -g -h -i -I -J -j -k -l -M -m -N -n -O -o -P -p -r -s -T -t -u -v -V -w -X -Y -Z ...`; extract authoritatively from the `usage()` block). TDD one flag per step: `spin <flag> ...` output equals oracle.

## Step 9.2: Mode dispatch + exit codes
Route to `spin-pp` / `spin-sim` / `spin-pangen` / `spin-ltl`; match exit codes and stderr.

## Step 9.3: `spin -V` and `usage` byte-match
```bash
diff <(./target/release/spin -V) <(tools/oracle/spin-oracle -V)
git commit -am "[spin-rs] Step 9.x: CLI parity"
```

---

# Phase 10 — Full Differential Equivalence (final gate)

## Step 10.1: All-modes corpus sweep
```bash
for m in pp sim gen; do bash tools/oracle/diff_all.sh target/release/spin "$m"; done   # all "ALL MATCH"
```

## Step 10.2: Generated-verifier verdict sweep (Phase 8.7 over full corpus, all flag combos: `-a`, `-a -DSAFETY`, `-a -DBFS`, bitstate `-a -DBITSTATE`)

## Step 10.3: Fuzz differential
Generate random valid ProMeLa snippets; assert spin-rs ≡ oracle on pretty-print + codegen. Triage every divergence as a bug.

## Step 10.4: Performance + final sign-off
Benchmark spin-rs vs oracle on the largest models; document any intentional deviations; update `README.md`/`Doc/`. Tag `spin-rs v0.1`.
```bash
git commit -am "[spin-rs] Step 10.4: full oracle equivalence; spin-rs v0.1"
```

---

## End-to-End Verification (definition of done)

`spin-rs` is complete when, on the full corpus and a fuzz set:
1. `diff_all.sh target/release/spin pp` → **ALL MATCH**
2. `diff_all.sh target/release/spin sim` → **ALL MATCH** (fixed seed/bound)
3. `diff_all.sh target/release/spin gen` → **ALL MATCH** (byte-identical `pan.*`,
   modulo the documented normalization: `pan.c` embeds the **absolute source
   path** (`pangen2.c:462`) and the version/release-date constant
   (`version.h:9`). Pass an identical path to both, and either normalize the
   `From source:`/`PanSource`/version lines before diffing or regenerate goldens
   locally — do not commit path-bearing goldens.)
4. Generated verifiers compile and report **identical verdicts + state-space counts** as the oracle across safety/liveness/BFS/bitstate modes
5. `spin -V`, `usage`, and error/diagnostic text are byte-identical
6. `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` are green
