# Handover — spin-rs migration (continuing under a new model)

You are continuing a long-running, high-discipline project: a **faithful line-by-line Rust
port of SPIN 6.5.2** (the C sources live in `Src/`). This doc captures everything needed to
pick up mid-stream. Read it fully before acting. Your auto-memory index
(`~/.claude/projects/-home-dougct-Spin/memory/MEMORY.md`) is the other half of the context —
read the individual memory files it points to; they hold the deep per-milestone history.

---

## 1. What the project is

Port SPIN 6.5.2 to Rust so that the built `spin` binary is a **byte-for-byte drop-in** for
the C `spin` on every mode it supports. The C binary is the ground truth. A vendored copy of
it is the **oracle**: `tools/oracle/spin-oracle` (TRACKED in git — never modify). Every
feature is validated by diffing the Rust binary's output against the oracle over a 78-model
corpus (`tests/corpus/MANIFEST.txt`) plus fuzzers.

Build the port: `cargo build --release -p spin-cli` → `./target/release/spin`.

Workspace crates (`crates/`):
- `spin-ast` — the AST (`Program` tuple, `Unit`, `Stmt`, `Expr`, `Decl`, `DumpSym`, …).
- `spin-lexer`, `spin-parser` — Flex/Bison port; parse-time symbol classification + the
  parse-time side-tables on `Program` (`.1`..`.7`).
- `spin-sym` — post-parse symbol table (`build(program) -> SymbolTable`; `lookup`, `resolve`,
  per-channel `nid`). Rebuilt post-parse; the parser does NOT use it.
- `spin-pp` — preprocessor / `-pp` pretty-printer (reprosrc.c).
- `spin-flow` — flow-graph builder (`Element`/`seqno`, add_el, loose_ends).
- `spin-pangen` — the codegen (`generate` → the 6 `pan.*` files + `gen.txt`), plus the
  utility analyses: `dumptab` (`-d`), `chanaccess` (`-C`), `claims`/`gentxt`/`forsel`/…
- `spin-sim` — the simulator (`-n`/`-t` random & guided), `trail.rs`.
- `spin-cli` — the `spin` binary: arg parser (`Cli`), dispatch, `tests/cli.rs` probes.
- `spin-ltl` — LTL→never-claim translator (`-f`/`-F`). `spin-msc` — EMPTY (E2 not started).

---

## 2. Standing directives — these OVERRIDE default behavior. Follow them exactly.

**The four pillars, in priority order: Correctness > Simplicity > Elegance > NO HACKS.**
- **NO HACKS, ever** (even to satisfy a review comment). Port C's *real mechanism*. Before
  writing any branch, find and cite the `Src/*.c` line it mirrors. NEVER curve-fit output to
  today's corpus (the user has caught this — e.g. a `separate==2 → _spin_nvr.tmp` corpus-fit).
  If you can't derive C's mechanism, say so; don't invent one that happens to match 78 files.
- **TDD**: every feature gets an oracle-verified probe. Build a model, run the oracle, embed
  the exact bytes as the expected output, then make the port match.
- **Faithful residuals**: when C handles an invalid-input corner via `fatal()` (aborts, no
  output) and the port can't cheaply reproduce it, DOCUMENT it as a residual with the C line
  and why — never emit plausible-but-wrong bytes. Prefer rejecting to guessing.
- **Adversarial review after every milestone**: spawn a `code-reviewer` agent with
  `isolation: worktree` (so it builds/tests without touching your tree). Give it the C
  mechanism + file list and tell it to find divergences on inputs NOT in the corpus. Then
  reproduce each finding against the oracle, fix the real ones faithfully, document residuals.
  (This session's review found 2 real valid-input bugs — see §4.)
- **Proceed autonomously** through the plan; don't ping for approval between steps. Keep full
  discipline, just keep going.
- **Gate every milestone** with the FULL command (see §5) → must end `ALL CHECKS PASSED`.
- **DCO sign-off** on every commit: `git commit --signoff`. Commit/push only when work is
  gated. Branch is `spin-rs-migration` (base `master`). Commit subjects: `[spin-rs] …`.
- **Housekeeping**: keep `/.claude/` gitignored. Do NOT delete files you didn't create.
  Leave these pre-existing untracked strays alone: `Examples/pan.pre`,
  `crates/spin-ltl/examples/ltl_strict.rs`, `tools/oracle/__pycache__/`,
  `tools/oracle/feature_catalog.toml`, `tools/oracle/fuzz_campaign.py`, `tools/oracle/fuzz_v2/`.
  Remove any review worktrees you spawn under `.claude/worktrees/` once merged.
- **Verify every recalled memory / audit claim empirically** before relying on it — memory
  is point-in-time and may name a file/flag that has since moved.
- Tooling notes: run `arc lint` before a diff (global rule). `codex` reviewer needs
  `< /dev/null`. Rust `\`-string-continuation EATS leading whitespace of the next line — use
  explicit `\n ` mid-string (do NOT put `\ ` = backslash-space; it's an invalid escape).

---

## 3. The oracle & corpus

- Oracle: `tools/oracle/spin-oracle <flags> <model>`. It shells out to `gcc` for cpp, so
  models with no `#define`/`#include` are simplest for ad-hoc tests.
- Corpus: `tests/corpus/MANIFEST.txt` (78 models, one path per line, `#` comments).
- Quick per-flag corpus diff pattern (used all session):
  ```sh
  BIN=./target/release/spin
  while IFS= read -r m; do case "$m" in \#*|"") continue;; esac
    diff <(./tools/oracle/spin-oracle -C "$m" 2>/dev/null) <("$BIN" -C "$m" 2>/dev/null) >/dev/null \
      || echo "DIFF $m"
  done < tests/corpus/MANIFEST.txt
  ```

---

## 4. LAST COMPLETED — E5-C (`spin -C`, chanaccess). STATUS: **DONE, committed `7105b5d`**,
adversarially reviewed, gate `ALL CHECKS PASSED`. (Kept below in full for continuity; the
next model should START from §6 "Remaining work".)

`-C` = channel-access analysis: C's `chan_check`/`chanaccess` (sym.c:617/655) driven by the
`setaccess` machinery. New module `crates/spin-pangen/src/chanaccess.rs`; public
`spin_pangen::chanaccess(program, model_path, verbose)`; CLI `dispatch_caccess` (main.rs),
`-C` un-gated, precedence `-C` > `-d` > `-a` > sim (C runs `chanaccess` at main.c:1187 before
the `if(!Caccess)` block).

**Design** (mirrors `dumptab`): POST-PARSE pass. `spin_sym::build(program)`; walk each
proctype/init/never/trace body resolving channel refs via `SymbolTable::lookup(ctx, name)`;
accumulate `Access` records keyed by the resolved channel's `(context, name)`; render by
iterating `Program.5` (`Vec<DumpSym>`, the parse-time `all_names`, already byte-exact for
`-d`) filtered to `type_code==CHAN && owner.is_none()`, in `all_names` order. Two passes:
`stmt_access` (statement-level `s`/`r`/`S`/`R`/`L`/`V` + for-in) via `walk::seq_visit_stmts`,
and `expr_access` (`A`/`P` for `run`/`ch?[…]` anywhere) via `walk::seq_visit`. `-g`
(`verbose&1`) forces the full report (balanced + formal-param channels, the `F` section).

**Verified**: `-C` **78/78** and `-C -g` **78/78** byte-exact vs oracle; 22 `spin-cli`
probes pass (`c_chanaccess_full_report`, `c_chanaccess_g_forces_formal_and_run`,
`c_chanaccess_for_in_and_struct_field`, `c_chanaccess_review_regressions`); clippy/fmt clean.
A `-C` live-oracle lane (incl. `-C -g`) was added to `run-tests.sh` after the `-d` lane.

**Adversarial review (worktree) found 2 real valid-input bugs — BOTH FIXED:**
1. `eval(chan)` receive arg recorded a spurious `'R'`. C's `eval(x)` node is `nn(ZN,EVAL,…)`
   with null `sym` → `trackchanuse` skips it. Fix: `track_recv` only records for `RecvArg::Var`.
2. A channel used as an array INDEX on an assignment r-value (`x = arr[c]`, even nested
   `x = y + arr[c]`) missed `'V'`. C's `nochan_manip` RECURSES the r-value tree revisiting a
   `NAME`'s index child at depth 0. Fix: ported the recursion (`nochan_walk` +
   `walk_varref_indices`).
Both reproduced against the oracle, fixed, re-verified 78/78. Review-fix probe added.

**Documented residuals** (invalid input — oracle `fatal()`s at parse time; the `-C` path
builds no flow graph so the port can't surface them; consistent with prior residual policy):
- `x = c + 1` (chan buried in arithmetic) → C `Error: invalid use of chan name`.
- `c = 5` / `c = mtypeconst` (chan LHS = const) → C `Error: invalid asgn to chan`.
- `for (structvar in nonstruct_chan)` → C `fatal("bad channel type …")` (flow.c:990); the
  port branches only on the loop-var type, skipping C's `match_struct` check.
- General: on a syntax error the oracle's yacc `error` production RECOVERS and still prints
  the chan report; the port bails at first parse error. Affects all modes, not just `-C`.
- `-C -v` (`verbose&32`) "variable is never used" warnings (sym.c:682) — `-v` is rejected
  upstream as E3-unsupported, so the combination never reaches the report.
- The diagnostic-line path prints the absolute model path where the oracle prints the arg
  verbatim — PRE-EXISTING shared-prefix issue (identical under `-d`), not a `-C` regression.

**REMAINING for E5-C**: (a) confirm the finishing gate ends `ALL CHECKS PASSED` (running as
`/tmp/gate3.log`); (b) `git commit --signoff` (subject e.g.
`[spin-rs] E5-C: -C chanaccess channel-access analysis` + a follow-up or squashed
`review fixes: eval-arg 'R', chan-index 'V'`); (c) update memory: create
`spin-eclass-C-chanaccess.md`, add its MEMORY.md pointer, and update
`spin-eclass-dropin-binary.md` to mark `-C` done. (d) remove the review worktree if present.

**Reverse-engineered C facts for `-C` (all oracle-verified):** access `typ` chars & sources:
`'s'`/`'r'` (send/recv stmt, nn main.c:1366-7), `'P'` (poll `ch?[…]`, ntyp `'R'`→`'P'`,
main.c:1368-9), `'S'`/`'R'` (chan as send/recv message arg, `cnt` = 1-based FULL-arg-list
position incl. non-chan args, `trackchanuse` sym.c:220), `'A'` (chan as run param, `what` =
run proctype, `cnt` = arg position, spin.y:838), `'F'` (chan formal param, `cnt` =
per-DECL-GROUP position reset per `one_decl` — NOT the list position!, `setptype` sym.c:266),
`'L'`/`'V'` (assign lhs / r-value, `nochan_manip` mesg.c:783). `chan_check`: `verbose&1`
forces report; else skip if `b==3` (both `'r'` and `'s'` seen → balanced) OR `hidden&16`
(formal param → `DumpSym.param_pos>0`). `chname` (sym.c:594): `chan [<ctx>-]<name>[<[nel]>]\t`
(`nel>1 || is_array`). Sections in `xx[]` order A,F,L,V,P,R,S,r,s; each
`\n\t<desc> by: <who>[ to <what>][ par <cnt>][, …]`; else `\n\tnever used under this name`;
trailing `\n`. `setaccess` DEDUPS on `(who,what,cnt,typ)` then PREPENDS (LIFO → reverse
source order). `for (struct in chan)` (for_index flow.c:1013-4) records BOTH `'r'` and `'s'`
(recv+send-back rotate → balanced); `for (nonstruct in array)` records nothing (branch is on
LOOP VAR type == STRUCT). `nochan_manip` returns immediately if the LHS base is a STRUCT.
`chanaccess` skips `owner!=0` channels (struct-field chans never render). Output prefix =
the same `ltl_echo_prefix` (ltl echoes + parse diagnostics, NO `multi_claims`) as `-d`.

---

## 5. The gate (run per milestone; must end `ALL CHECKS PASSED`)

```sh
CLI_DIFF=1 SIM_SEEDS=1,2,3,17,99 ./run-tests.sh
```
Runs: fmt + clippy (no warnings), full workspace tests (~52 binaries), gen/sim/pp corpus
78/78, synthetic corpus 9/9, LTL fuzz (~2498) + echo fuzz (2500), gen fuzz (HARD GATE),
multi-seed sim, and the opt-in `CLI_DIFF` live-oracle lanes (gen-all, sim, sim-p, pp,
`-p -g`, `-s -r`, `-d`, `-C` (+`-C -g`), **`-I`**, `-f`, claim injection). Takes ~10-15 min; it
will exceed a single tool timeout — run it and poll `/tmp/<log>` or let the background
notification arrive. Do NOT combine `&` with `run_in_background` (double-backgrounds it).

---

## 6. Remaining work (the E-class "full drop-in binary" is the active epic)

**E5 `-I` (inlineonly / `repro_src`) — DONE.** `crates/spin-pangen/src/reprosrc.rs`
(a port of reprosrc.c's `repro_src`/`repro_proc`/`repro_seq`/`repro_sub`/`doindent`),
public `spin_pangen::repro_src`, CLI `dispatch_repro` ahead of `-C`. Byte-exact `-I`
78/78 corpus + 14/14 futexes + 29/29 albl (the only third-party diffs are the
`ORACLE-REJECT` rows, which diff identically under `-d` — the pre-existing yacc
error-recovery residual). It needed two new bits of flow-graph state: `ProcEntry.det`
(`D_proctype`) and `FlowGraph.labtab` + `has_lab` (C's global newest-first label list,
flow.c:694 — `L1: L2: stmt` prints `L1`). It also surfaced and FIXED two pre-existing
generate-path bugs: `c_expr [prec]`'s `uerror` line used the keyword's line instead of
`IType.dln` (the body `{`'s line, spinlex.c:1230 — now carried on `CBody.dln`), and
`c_code [prec]` dropped its precondition guard from pan.m entirely (`plunk_inline` is
now one shared helper in `putstmnt.rs`).

Remaining E5 utility flags / E-items (each its own implement → adversarial-review →
gate → commit → memory cycle):
- **E5 `-A`** (AST export / slicing) — needs the AST-export subsystem.
- **E5 `-e`/`-L`** (never-claim product — C's `sync_product`, sched.c:26), **`-O`**
  (old scope rules — ~9 call sites: sym.c:55/89/578, flow.c:617/1153, pangen1.c:681/899,
  pangen2.c:3322, sched.c:854/978).
- **E2** — MSC output `-c` (columns) / `-M` (PostScript); `spin-msc/src/lib.rs` is EMPTY.
- **E4** — `-t` never-claim (`-2 start_claim`) / acceptance-cycle (`-1`) trail replay. Note
  T5.6 already did DEFAULT/non-claim `-t` replay (`crates/spin-sim/src/trail.rs`); the
  claim/acceptance-cycle variants need `comment()` (the statement renderer) — see the
  `spin-tier5-cli-flags` memory for the exact scoped sub-items.

Broader residual audit: `plans/SPIN-RS-REMAINING-GAPS.md` and the per-tier plans
(`plans/TIER5-PLAN.md`, etc.). The core generator/simulator/LTL are DONE and byte-exact
(78/78 × 7 artifacts); this epic is about the remaining CLI surface.

---

## 7. Memory system (your persistent context)

`~/.claude/projects/-home-dougct-Spin/memory/` — one fact per file + `MEMORY.md` index
(loaded each session). Key files to read on startup: `no-hacks-faithful-solutions.md`,
`post-stage-adversarial-review.md`, `run-full-workspace-tests-per-milestone.md`,
`proceed-autonomously-through-plan-steps.md`, `spin-eclass-dropin-binary.md` (the E1-E5
tracker), `spin-tier5-cli-flags.md`, and the per-milestone files. After finishing E5-C,
write `spin-eclass-C-chanaccess.md`, add its one-line MEMORY.md pointer, and update
`spin-eclass-dropin-binary.md`. Keep entries updated (don't duplicate; delete wrong ones).

---

## 8. Git state at handover

Branch `spin-rs-migration`. E5-C is committed as **`7105b5d`**
(`[spin-rs] E5-C: -C chanaccess …`). Working tree otherwise clean except the
pre-existing untracked strays listed in §2 (leave them) and a root `pan.pre`
build artifact the oracle writes to CWD (harmless; not committed). Memory update
(`spin-eclass-C-chanaccess.md` + MEMORY.md pointer + `spin-eclass-dropin-binary.md`)
was done as part of closing E5-C.
