# AUDIT-2 — Rust code quality & faithfulness (`crates/`) — supersedes `AUDIT-RUST-QUALITY.md`

**STATUS: COMPLETE** (2026-08-04, branch `spin-rs-migration`)

Read-only audit. The only file written by this audit is this one.
**The deliverable is §8 — the sequenced remediation plan.** §0 first if you are about to act.

## Contents
| § | Section | One-line takeaway |
|---|---------|-------------------|
| **§0** | The tree moved while this audit ran | probes are pinned to a 02:30 binary; rebuild before acting |
| **§1** | Re-verification of `AUDIT-RUST-QUALITY.md` | **1 of 24** CONFIRMED findings is FIXED; the rest reproduce |
| **§2** | New findings (N1–N11) | 1 non-compiling `pan.m`, 1 stream divergence, 3 missing sim messages |
| **§3** | Comment-vs-code drift (D1–D9) | 5 false-confident, 3 stale-pessimistic, 1 imprecise — out of 1828 citations |
| **§4** | Panics reachable from valid Promela | **none found**; 212 of 288 `unwrap()`s are infallible `write!` |
| **§5** | Non-idiomatic Rust that costs something | 1472 pedantic warnings → ≈170 worth fixing; 9 structural items |
| **§6** | Test hygiene | 1 tautological assertion, 5 lanes that pass vacuously, 16 justified `#[ignore]`s |
| **§7** | Measurements | LOC, longest functions, panic census, all 30 `#[allow]`s, citation census |
| **§8** | **REMEDIATION PLAN (sequenced)** | 9 phases, per-step files + verify + rollback + a 14-item *do NOT* list |
| **§9** | NOT COVERED | `spin-ltl` internals, `-pp`, `-S1/-S2`, `-t`, performance |

---

## Executive summary

**The port is in far better shape than a raw finding-count suggests.** The generator core is
byte-exact on 24 hand-written feature models it has never seen (§2.2); `spin -f` matched on 20
formulas; `cargo fmt` and default `cargo clippy` are clean; and a blind sample of 22 `Src/*.c`
citations was **22/22 accurate** across 1828 of them. There is no sprinkled hackery here.

What is wrong is concentrated and structural:

1. **One false reject** (B22 — a newline after an inline/typedef/proctype name). A drop-in
   binary that refuses valid input is the worst failure mode there is.
2. **One `pan.m` that does not compile** (N4 — `q??eval(<struct>)`), produced by a comment that
   calls the wrong bytes *"the common case"*.
3. **Two whole C mechanisms never ported** — `prune_opts`/`check_sequence` (B19, zero hits
   workspace-wide) and the ltl-body feature scan (B1, whose absence changes `q_cond`, i.e.
   verifier semantics).
4. **Nine silent-accepts** where the oracle rejects with no artifacts.
5. **Everything above is invisible to the gate**, because the gate is *valid input, absolute
   paths, stdout only, 78 models*. §8 Phase 0 closes those four holes in about a day and makes
   every later fix verifiable.

**AUDIT-1 was right about almost all of this and has been acted on for exactly one finding.**
Its weakness was that it ended in a priority list rather than an executable plan. §8 is that plan.

---

## Findings at a glance

* Tree state at start: HEAD `0c42aa0` + uncommitted WIP; mid-audit HEAD moved to `26a0cbd` and
  the tree went dirty again (§0). All probes are pinned to `target/release/spin` @ 02:30.
* AUDIT-1 re-verification: **1 of 24 CONFIRMED findings FIXED** (B23 `dont_simplify`, `21d90ca`);
  **21 reproduce verbatim**; B51 partly fixed; 2 not re-probed. §1.
* **N1** — parse errors go to **stderr** in the port and **stdout** in C: a stream divergence on
  top of the known text divergence, and a 1-line fix.
* **N4** — `q??eval(<struct>)` emits `pan.m` that `gcc` rejects, and flips the simulator to the
  `else` branch. The one *"plausible-but-wrong bytes"* hack this audit found.
* **N7/N8** — the simulator drops C's uninitialized-channel errors and never prints a poll's
  `[Recv]` line under `-r`.
* **N2/N9/N10/N11** — `_spin_nvr.tmp` not written; `creates proc` printed before a fatal; a
  collapsed for-in fatal message; one AUDIT-1 repro I could not reproduce.
* **D1** — `walk.rs:5-8` promises the ltl feature flags are *"handled when the ltl renderer
  lands"*. It landed; they were not. The most misleading comment in the tree.
* **D2** — `dumptab.rs:232`'s `l->c` claim is wrong about the C struct (`Src/spin.h:166-172`),
  and AUDIT-1 contradicts itself about it.
* **T1** — `corpus_sym.rs:44`'s assertion is structurally incapable of failing.

---

# §0 IMPORTANT — the tree moved while this audit ran

A parallel session is committing to `spin-rs-migration` **right now**. Observed during this audit:

* start: HEAD `0c42aa0`, dirty (10 files);
* mid-audit: HEAD `26a0cbd` *(“mov_lab (special label on a goto) + the simulation exit status”* —
  the WIP I read at the start), tree dirty again in `crates/spin-flow/src/build.rs` (mtime 03:21).

Consequences you must respect when acting on this document:

1. **All probe results are pinned to `target/release/spin` built at 02:30**, i.e. HEAD~1 + the
   then-current WIP. Anything landed after 02:30 is NOT reflected. Rebuild and re-run before
   acting on any single row.
2. At least one finding I reproduced (**N5**, `for (x in <non-array>)` silently accepted) appears
   to be **already fixed in the uncommitted tree** — `build.rs` now carries a `bad arrayname`
   `Fatal` that the 02:30 binary does not. Treat N5 as "verify first".
3. Two untracked build artifacts are sitting in the repo root and `Examples/`: `pan.pre` and
   `Examples/pan.pre`. They are `-Z`/`-P` preprocessor leftovers and should be gitignored or
   cleaned (`tools/oracle/__pycache__/` likewise).

---

# §1 Re-verification of `AUDIT-RUST-QUALITY.md`

**Method.** Every AUDIT-1 finding with a stated repro was re-run against
`tools/oracle/spin-oracle` vs `target/release/spin` (built 02:30, includes the current WIP)
from `/tmp/aud2`, comparing rc + stdout + stderr + the six `pan.*`. Findings without a repro
were re-verified by reading the code at the cited line and the cited `Src/*.c`.

**Headline: 1 of 24 CONFIRMED findings is FIXED. The rest reproduce today, unchanged.**
AUDIT-1's technical content holds up; what it lacks is an executable plan, which is §8 here.

## 1.1 Part-B CONFIRMED findings

| ID | Status | Evidence (this audit) |
|----|--------|-----------------------|
| **B23** `dont_simplify` | **FIXED** (`21d90ca`) | `comment.rs:145-172` now models `dont_simplify` with the `spin.y:1098-1100` + `pangen2.c:3386` citations; probe `byte _x; … ltl a{[](_x<3)}` is byte-identical incl. `pan.m`. A `stagek_oracle.rs:5227` probe locks it. |
| **B1** ltl body not feature-scanned | **STILL-VALID** | `lib.rs` still computes `ModelFacts::analyze` on the pre-lowering program and retro-patches only `has_remote`; see 1.4. |
| **B2** `NTIM` write-never | **STILL-VALID** | `never{do :: timeout -> break :: else od}` → oracle `pan.h #define NTIM 1`, port omits it. |
| **B3** `#line` canonicalization | **STILL-VALID** | relative-path `spin -a rel.pml`: oracle `{ "rel.pml", 1, 2 }`, port `{ "/tmp/aud2/rel/rel.pml", 1, 2 }`. |
| **B4** `priority 0` on `run` | **STILL-VALID** | `proctype Q(){skip} init{run Q() priority 0}` → oracle has `HAS_PRIORITY 1`, `HAS_ENABLED 1`, `NOREDUCE 1` and two `if (TstOnly) return (II+1 == now._nr_pr);` blocks in `pan.m`; port omits all. |
| **B5** priority range fatal | **STILL-VALID** | `active proctype Q() priority 0 {skip}` → oracle rc=1 + `bad process priority, valid range: 1..255`, no artifacts; port rc=0 + all six `pan.*`. |
| **B6/A1** parse-error text | **STILL-VALID + WORSE THAN REPORTED** | see **N1** in §2 — it is also a *stream* divergence (stderr vs stdout). |
| **B18** non-struct `.field` | **STILL-VALID** | `byte g; active proctype P(){g.f=1}` → oracle rc=1 + 3 error lines, no artifacts; port rc=0 + six `pan.*`. |
| **B19** `prune_opts`/`check_sequence` | **STILL-VALID** | `grep -rn 'prune_opts\|check_sequence' crates/` = **0 hits**. Probe: `src_ln0` `0,2,0,2,…` vs `0,2,2,2,…`; `src_file0` 3 rows vs 1; `pan.t` has one extra `settr` in the port. |
| **B20** `has_chanref` over-recursion | **STILL-VALID** | `if :: atomic{full(q)->skip} :: else->skip fi` → port prints a spurious `dubious use of 'else' …` and adds `HAS_BADELSE 1` + `NOREDUCE 1` to `pan.h`. |
| **B21a** `xr`+`else`+i/o | **STILL-VALID** | oracle rc=1 `invalid use of 'else' combined with i/o and xr/xs assertions,`, no artifacts; port rc=0, `dubious…`, six `pan.*`. |
| **B21b** duplicate `else` | **STILL-VALID** | oracle rc=1 ``duplicate `else'``; port rc=0 + artifacts. |
| **B22** implied-semicolon false reject | **STILL-VALID — highest user-visible severity** | `inline foo(){skip}` + `foo⏎();` → oracle rc=0 + six `pan.*`; **port rc=1** `spin: expected an expression, found Char(')')`, no artifacts. |
| **B24** `_spin_nvr.tmp` `separate==2` branch | **STILL-VALID** | `gentxt.rs:73-79` still has `if separate == 2 && nevers.is_empty() { b"_spin_nvr.tmp" }`. |
| **B25** `/tmp` Büchi cache salt | **STILL-VALID** | `claims.rs` still has the hand-bumped version const; no env kill-switch. |
| **B33** `select` in an inline | **STILL-VALID** | `inline sel(x){select(x:1..3)}` → `_nstates0` 9 (port) vs 11 (oracle); `pan.b`/`pan.c`/`pan.t` all differ. |
| **B34** array `= expr` warning | **STILL-VALID** | `active proctype P(){byte y=2; y=3; byte a[3]=7; a[0]=a[1]}` → oracle **stderr** `warning: …:1 initialization of a[] could fail if placed here`; port silent. `pan.*` identical. |
| **B42** `run` priority fallback | **STILL-VALID** | `-n1`: oracle `prio=1`, port `prio=5`. |
| **B43** actuals before `nproc++` | **STILL-VALID** | `-n1`: oracle `k=2`, port `k=1`. |
| **B44** `enabled()` on a rendezvous | **STILL-VALID** | `-n1`: oracle `en=0`, port `en=1`. |
| **B47** `enabled()`+sync-chan error | **STILL-VALID (message)**, rc now matches | oracle prints `spin: error, cannot use 'enabled()' in models with synchronous channels.`; port silent. The **rc** now agrees (1 vs 1) thanks to the uncommitted `nr_errs` WIP — so a gate that checked only rc would now pass with the line still missing. |
| **B50** `-q<N>` no-op | **STILL-VALID (code)**, repro unverified | `main.rs:332` is still a literal no-op comment. I could not construct an observable `-s`/`-r` divergence in the time available. The code gap is certain; the observable is **unverified by me**. |
| **B52** `verbose \|=` vs `+=` | **STILL-VALID** | `main.rs:295/308/330/350/362/371/376` all use `\|=`; `Src/main.c` `case 'g'/'l'/'p'/'r'/'s'/'v'/'w'` all use `+=`. |
| **B53** `unwrap_or(0)` vs `atoi` | **STILL-VALID** | `-n1 -u3x`: oracle stops at `depth-limit (-u3 steps) reached`; **the port ignores the limit entirely** (cutoff silently becomes 0). AUDIT-1 called this a hang; on a terminating model it is instead a silently-unbounded run — same root cause, `main.rs:300/315/352/370`. |
| **B54** `-P<cpp>` no-op | **STILL-VALID** | `main.rs:322`. Probe `-P/bin/true`: oracle rc=1 `syntax error` (it really ran `/bin/true` as the preprocessor and got empty input), port rc=0 `1 process created`. |
| **B45/B46/B48/B49** | **NOT RE-PROBED** | Code inspection only; the cited lines are unchanged. |
| **B51** long flag forms | **PARTLY FIXED** | `-run`/`-search` were fixed by `21d90ca`. `-simulate`/`-replay` not re-probed. |

## 1.2 Part-B SUSPICIOUS findings — spot re-checks

| ID | Status |
|----|--------|
| **B7/A3** `nottop: u8` + catch-all | **STILL-VALID** (`spin-flow/src/model.rs`); the WIP does not touch it. |
| **B27** `dumptab` `l->c` comment | **STILL-VALID**; the comment's C claim is still wrong (see §3). |
| **B32** `pang.rs:973` stale comment | **STILL-VALID** — `pang.rs:979` still says *"declaration order (matches the corpus; documented assumption for cross-proc mixes)"* while `:1052`'s comment and the code implement the other, correct order. |
| **B26/B28/B29/B30/B35/B36/B37/B38/B39** | **STILL-VALID** by inspection; none is touched by `21d90ca`/`0c42aa0`/the WIP. |

## 1.3 AUDIT-1 Part-A (idiom) items

Spot-checked; all still present except where noted:

* **A2a** `find_max` duplicated in `pang.rs` + `panh.rs` — **STILL-VALID**.
* **A6** double `hidden_globals` call — **STILL-VALID**.
* **A4** `Program` positional tuple — **STILL-VALID** (see §5, count re-measured).
* **A18** `walk.rs:7` stale note — **STILL-VALID**.
* **A19** `model.rs:236` stale note — **partly**: the WIP rewrote the neighbourhood; re-check
  after it lands.
* **A17** `panc.rs` char-vs-byte 1024 cap — **STILL-VALID**.

## 1.4 Where AUDIT-1 was imprecise (not wrong, but re-state it)

* **B1's severity is understated.** AUDIT-1 says "7 flags diverge". The `ETIM`/`NTIM` pair also
  changes `pan.c`'s `q_cond`, i.e. **verifier semantics**, and `HAS_ENABLED`/`HAS_PRIORITY`
  change `pan.m` bodies. This is not a cosmetic set.
* **B53's failure mode.** "Currently hangs the port" is only true for a non-terminating model;
  the general statement is "the depth limit is silently discarded".
* **B50's repro is unverified.** AUDIT-1 states one; I could not reproduce it.
* **B21c "undeclared variable"** is a much larger item than its one table row suggests — it
  needs a real name-resolution pass and should be its own milestone, not a bullet in a cluster.
* **AUDIT-1's plan is a priority list, not a plan.** It has no per-step file list, no
  verification command, no rollback, and no "do not do this" list. §8 replaces it.

---


# §2 New findings (not in AUDIT-1)

Severity key: **S1** = wrong/no output on input the oracle accepts (incl. non-compiling `pan.*`);
**S2** = missing diagnostic or wrong stream on valid input; **S3** = invalid input silently
accepted; **S4** = cosmetic/hygiene.

| ID | Sev | Finding | Evidence | C mechanism | Fix |
|----|-----|---------|----------|-------------|-----|
| **N1** | **S2** | **Parse errors are written to `stderr`; C writes them to `stdout`.** | `active proctype P(){ if :: skip }` → oracle: **stdout** two lines; port: **stderr** one line. Same for `spin: expected a top-level unit, found Name("y")`. A caller doing `spin -a m.pml > log` captures the oracle's errors and loses the port's. | C's `non_fatal`/`yyerror` go through `printf` (`Src/main.c:1256`), i.e. stdout. `Src/spin.y` `yyerror` likewise. Only `Src/spin.y:475-479`'s array-init warning and `Src/spinlex.c:1584`'s `value out of range` use `fprintf(stderr,…)`. | Route parse/semantic errors through the same stdout sink the rest of the diagnostics use. This is **independent of, and much cheaper than, B6's message-text work** — do it first. |
| **N2** | **S4** | `spin -a` on an `ltl` model leaves `_spin_nvr.tmp` on disk in C; the port never writes it. | `ls` after `spin -a b23.pml`: oracle has `_spin_nvr.tmp`, port does not. | `Src/main.c` writes the generated never claim to `_spin_nvr.tmp` and re-reads it; nothing unlinks it on the `-a` path. The port models the round-trip in memory (`claims.rs`). | Either write the file for drop-in parity, or document it as a deliberate residual. Note it also means the `#line`/`// STATE … _spin_nvr.tmp:N` references in the port's `pan.m` point at a file that does not exist. |
| **N4** | **S1** | **`q??eval(t)` where `t` is a struct emits `pan.m` that does not compile**, and changes the *simulator's* semantics. | `typedef T{byte a; byte b}; chan q=[2] of {T}; … q!t; if :: q??eval(t) :: else fi`. Oracle `pan.m`: `Q_has(now.q, 1, ((int)…->t.a), 1, ((int)…->t.b))`, comment `[q??eval(t.a)]`, `qrecv(…,1,1)`; port: `Q_has(now.q, 1, ((P0 *)_this)->t, 0, 0)`, `[q??eval(t)]`, `qrecv(…,0,1)`. `gcc -c pan.c` → **`error: incompatible type for argument 3 of 'Q_has'… expected 'int' but argument is of type 'struct T'`**. The oracle's output compiles cleanly. In `-n1 -p` the port takes the `else` branch where the oracle matches — a whole-trace divergence. | `Src/pangen2.c:2822-2829` (`usertype2` eval expansion). The port's `putstmnt.rs:1344` comment openly says *"no corpus/probe hits it, so a single `, 1, <e>` mirrors the common case"* — that is precisely the **"emit plausible-but-wrong bytes instead of an honest refusal"** hack pattern, and here the bytes are not even plausible. | Expand a struct-typed `eval` operand into one `1,<field>` pair per field (`pangen2.c:2822-2829`); until then, **reject**. |
| **N7** | **S2** | The simulator never prints C's **`Error: sending to an uninitialized chan`** / **`Error: receiving from an uninitialized chan <name>`**. | `chan c; active proctype P(){ c!1 }` → oracle prints the line twice (once per attempt), port silent; likewise for `c?v`. | `Src/mesg.c:142` and `Src/mesg.c:222`. | Port both `printf`s. Note C prints them and *continues* (the process just blocks), so the surrounding trace is otherwise identical — a narrow, safe fix. |
| **N8** | **S2** | **A channel *poll* never prints its `[Recv]` line under `-r`.** Both `q?[…]` and `q??[…]`. | `chan q=[2] of {byte,byte}; q!1,2; if :: q?[1,b] -> … :: else fi` with `-n1 -p -r -s`: oracle has `2: proc 0 (P:1) …:2 [Recv] 1,2  <- queue 1 (q)`, port omits it. Identical for `q??[1,b]`. | `Src/mesg.c:435-438` and `:456-459`: the `sr_talk` call is gated only on `(verbose&8) && !Rvous && depth >= jumpsteps` — **not** on `full`; `full` only selects the label `"Recv "` vs `"[Recv] "`. The port's `sim.rs:1491` has the label logic but the caller apparently skips the poll path. | Call the printer on the poll path too. |
| **N9** | **S3** | On a flow-build `fatal`, the port prints `0: proc - (:root:) creates proc 0 (P)` **before** the error; C prints only the error. | `-n1 -p` on any `bad arrayname`/`bad channel type` model: port emits the `creates proc` line first. | C's `fatal()` (`Src/main.c:1273`) exits via `alldone(1)` from *parse/flow* time, i.e. before `sched()` announces anything. | The flow-build fatal must short-circuit before `emit_initial_creates`. |
| **N10** | **S3** | Wrong fatal text for a for-in-channel type mismatch: port `bad arrayname q`, oracle `bad channel type q in for`. | `typedef E{byte v}; chan q=[3] of {byte}; E e; for (e in q)…` | `Src/flow.c:986-989` (`bad channel type %s in for`) vs `:1037` (`bad arrayname %s`) — two different C fatals; the port collapses them. | Port the STRUCT-index branch's three fatals (`for ( %s in .channel_name )`, `bad channel type %s in for`, `type of %s does not match chan`, `flow.c:981-993`). |
| **N11** | **S4** | `plans/AUDIT-RUST-QUALITY.md` says B50's `-q<N>` repro is `-n1 -s -r -q1` printing an extra `Send`. **I could not reproduce it** — neither binary printed any io line for that model. | see §1.1 | — | Re-derive the repro or downgrade the finding to "code gap, unproven observable". |

## 2.1 Findings re-confirmed with *stronger* evidence than AUDIT-1 had

* **B1 (ltl body not feature-scanned)** — three concrete artifact diffs, all on `-a`:
  * `ltl a { [] (timeout) }` → oracle `pan.h` has `#define NTIM 2` + `#define ETIM 1`; port omits
    both, **and** `pan.c`'s `q_cond` becomes `return 1;` instead of `return (!(trpt->tau&1));`
    — a **verifier-semantics** change, not a cosmetic one.
  * `ltl a { [] (enabled(0)) }` → oracle `pan.h` `HAS_ENABLED 1` + `NOREDUCE 1`, and `pan.m` has
    `if (TstOnly) return 1; /* T7 */`; port omits all three.
  * `ltl a { [] (_last == 0) }` → oracle `HAS_LAST 3` + `NOREDUCE 1`; port omits both.
* **B48 (`Escape taken`)** — reproduced on `-n1 -p`: `{x=1;x=2} unless {x>0->x=9}` drops
  `\tEscape taken <file>:<line>` (`Src/run.c:276-282`).
* **B22** — reproduced; it is a **hard reject with no artifacts**, i.e. the port is unusable as a
  drop-in for any model with a newline after an inline/typedef/proctype name.

## 2.2 Areas probed and found CLEAN (record so they are not re-audited)

* **`spin -f` LTL translation**: 20 hand-written formulas (`U`, `V`, `X`, nesting, `<->`, `->`,
  precedence corners) — **0 mismatches**.
* **`spin -a` over 24 hand-written feature models** — `provided`, `unless`, `xr`/`xs`,
  `hidden`/`local`/`show`, `typedef`, `unsigned:N`, `for(i:a..b)`, `d_step`+`atomic`,
  `q??[…]` random poll, sorted send `!!` / `?<v>`, two `d_step`s in different proctypes,
  channel arrays, remote refs `Q[0]@L`, `mtype`, `c_decl`/`c_code`/`c_expr`, `trace`, `np_`+
  `never`, `_last`/`_pid`/`_nr_pr`, header+`run` priority, `inline`, nested struct arrays with a
  chan field, `printf` with `%d %c %% %u %o %x` — **all six `pan.*` byte-identical**. The
  generator core is in very good shape; the gaps are at the edges, exactly as AUDIT-1 said.
* **Citation discipline**: 1828 `Src/<file>:<line>` citations across `crates/*/src`; **none is
  out of range** for its file, and a blind random sample of **22** was read against the C —
  **22/22 accurate**, including subtle ones (`pangen2.c:172` `separate==2` bare `o_pm`,
  `pangen4.c:64` `j==0 && val>=2`, `spinlex.c:1587` `ValToken((int)nr, CONST)` truncation).
  This is the best-cited port I have audited; do not "clean up" the comments.

---

# §3 Comment-vs-code drift

**Baseline is good.** 1828 `Src/<file>:<line>` citations; none out of range; a blind random
sample of 22 was read against the C and **all 22 were accurate**. So the items below are
exceptions, not a pattern — but each one actively misleads.

## 3.1 FALSE-CONFIDENT (the comment claims a mechanism the code does not implement)

| ID | Location | The comment says | The code / C actually | Impact |
|----|----------|------------------|-----------------------|--------|
| **D1** | `crates/spin-pangen/src/walk.rs:5-8` | *"expressions appearing only inside ltl claims … are not visited here. C counts those too; **the affected flags are handled when the ltl renderer lands (8.I0)**."* | The ltl renderer landed (E5-a/E5-b). The flags were **never** handled — this is B1, still live, and `lib.rs:423-425` retro-patches exactly one of them (`has_remote`) with a comment that states the general problem and then fixes one case. | **This is the single most misleading comment in the tree**: it converts a live 7-flag correctness bug into a "done elsewhere" note. Fix the code (B1) or rewrite the comment to say the gap is open. |
| **D2** | `crates/spin-pangen/src/dumptab.rs:232-233` | *"C only dumps a label whose element exists (`l->c != 0`)"* | `Src/spin.h:166-172`: `typedef struct Label { Symbol *s; Symbol *c; Element *e; … }` — **`l->c` is the label's *context* (proctype) symbol**, which `Src/flow.c:1148-1151` then prints as `<%s>`/`<%s i%d>`. C's guard is "the label has a context", and C prints `l->e->seqno` unconditionally. The port instead implements "the seqno map has an entry", silently skipping otherwise. | The comment's C claim is simply wrong, and the substituted predicate can hide a flow-builder gap as a missing `-d` line. AUDIT-1's own systematic scan marked this "verified correct" — it is not. **Note AUDIT-1 contradicts itself here** (B27 says wrong, the §"scan result" section says correct); this audit sides with B27. |
| **D3** | `crates/spin-pangen/src/pant.rs:2330-2331` | *"atomic/`{…}` wrapper text (pangen3.c:523-525). **D_STEP appends the line number (`D_STEP%d`) but d_step is gated out of the walker for now.**"* | (a) d_step is **not** gated out — `pant.rs:1050` and `:1074` both emit `D_STEP{line}`; (b) the arm three lines below (`:2340-2343`) emits a bare `b"D_STEP"` with **no line number**, contradicting the same comment's own description of `Src/pangen3.c:523` (`fprintf(fd, "D_STEP%d", now->ln)`). | Either the arm is dead (then delete it) or it is reachable from `render_comment` (used by `-t` `talk_step` and the `nrhops` note) and **emits wrong bytes**. Latent S1. |
| **D4** | `crates/spin-pangen/src/putstmnt.rs:1341-1344` | *"a `usertype2` eval comma-list (`eval((a,b))`, pangen2.c:2822-2829) would expand to several pairs; no corpus/probe hits it, so **a single `, 1, <e>` mirrors the common case**."* | It does not mirror anything: the emitted `pan.m` **fails to compile** (N4). "Mirrors the common case" reads as "safe approximation"; it is a hard breakage. | Rewrite as an explicit unsupported-input reject, or implement the expansion. |
| **D5** | `crates/spin-pangen/src/forsel.rs:28-32` | *"ZERO-CORPUS GAP … The temp name (and its state-vector member) **would then differ**."* | The observable is not a name difference. For a scalar index the whole classification is wrong (N5/N10) and, at the 02:30 binary, the port silently accepted models C fatals on. | Understates by a severity class. Re-word after the in-flight G09 fix lands. |

## 3.2 STALE-PESSIMISTIC (the comment describes a gap that is actually closed)

| ID | Location | Says | Reality |
|----|----------|------|---------|
| **D6** | `crates/spin-flow/src/model.rs:243-244` | *"(`nottop` 6, a label on a do/if option, is a WARNING not a fatal — **not modelled here**.)"* | It **is** modelled: `build.rs:1730-1734` pushes `spin_ast::Diagnostic::LabelOnOption`, rendered at `spin-ast/src/diag.rs:87`. "here" makes it literally true and globally misleading; it also hides the two-crate split (AUDIT-1 A2c). |
| **D7** | `crates/spin-pangen/src/pang.rs:979` | *"declaration order (**matches the corpus**; documented assumption for cross-proc mixes)"* | The code at `:1055-1060` implements the *other*, correct order, and the comment at `:1052` describes it accurately. The `:979` sentence is left over from an earlier design and is the one carrying a "matches the corpus" hedge — i.e. it makes a correct implementation look like a corpus fit. |
| **D8** | `crates/spin-sym/src/lib.rs:13-15` | *"C's `lookup` also keys on `owner`/block scope (`bscp`); that finer block-level scoping is **not yet modeled**"* | Partly stale: `bscp` **is** tracked and printed (`spin -d` emits `{scope _2_}` for a variable in a nested block, byte-identical to the oracle). What is not modelled is `lookup` *keying* on it. Probe `{byte y; …}{byte y; …}` in one proctype is byte-exact today. Re-word to "resolution does not key on `bscp`; the dump does carry it". |

## 3.3 IMPRECISE (comment omits a term of the C condition; code is observationally right)

| ID | Location | Note |
|----|----------|------|
| **D9** | `crates/spin-sim/src/sim.rs:2801` | Quotes C as `(verbose&4) && !(verbose&64) && sp->setat < depth` (vars.c:263/277). C's real condition is `… && (sp->setat < depth && jumpsteps != depth)` (`Src/vars.c:263-265` / `:277-279`) — the `jumpsteps != depth` term is dropped from the quote. Probes at `-p -g -j2` and `-j3` are **byte-identical to the oracle**, so the behaviour appears to be obtained by another route (the enclosing `depth >= jumpsteps` guard at `sim.rs:2253`). **UNSURE** — I could not construct a divergence; treat as a comment fix, and add a `-g -jN` probe rather than changing code blind. |

## 3.4 Method note for whoever repeats this

The cheap, high-yield check is *not* "does the cited line exist" (it always does here) — it is
"does the cited C line say what the comment says". Sampling 22 at random found 0 problems; the 9
above were found by targeting comments that (a) use the word *corpus* as a justification, (b) say
*not modelled / for now / would then*, or (c) name a struct field. Those three greps are the
whole technique.

---

# §4 Panics reachable from valid Promela

**Method.** Counted `unwrap`/`expect`/`panic!`/`unreachable!`/`todo!` per crate, then split
production code from `tests.rs`/`#[cfg(test)]` regions, then classified the production residue by
reading each site. Also fuzzed ~40 hand-written models (valid and invalid) through `-a`, `-n1`,
`-p -g -s -r`, `-d`, `-f`: **no panic was observed**.

## 4.1 Counts (production code only — `#[cfg(test)]` and `tests.rs` excluded)

| Crate | `unwrap()` prod | of which `write!`/`writeln!` into `Vec<u8>` (infallible) | real | `expect` | `panic!` | `unreachable!` | `todo!` |
|---|---|---|---|---|---|---|---|
| spin-ast | 2 | 0 | 2 | 0 | 0 (1 in tests) | 0 | 0 |
| spin-cli | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| spin-flow | 2 | 0 | 2 | 3 | 0 (1 in tests) | 0 | 0 |
| spin-lexer | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| spin-ltl | 0 | 0 | 0 | 0 | 0 | 1 | 0 |
| spin-msc | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| spin-pangen | 274 | 212 | 62 | (102 incl. tests) | 1 (test helper) | 5 | 0 |
| spin-parser | 0 | 0 | 0 | 1 | 0 (33 in `tests.rs`) | 2 | 0 |
| spin-pp | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| spin-sim | 6 | 0 | 6 | 6 | 0 | 1 | 0 |
| spin-sym | 0 | 0 | 0 | 2 | 0 | 0 | 0 |
| **total** | **288** | **212** | **76** | — | — | — | **0** |

`212 / 288` production `unwrap()`s are `write!(…, …).unwrap()` into a `Vec<u8>`, which is
infallible. Reporting them as a risk would be noise; the *real* production surface is 76 sites.

## 4.2 Classification of the production residue

| Class | Sites | Reachable from valid Promela? | Verdict |
|---|---|---|---|
| `write!`/`writeln!` into `Vec<u8>` | 212 | never (`io::Write` for `Vec<u8>` cannot fail) | **safe** — but see §5 for the cheaper `write!` style AUDIT-1's A5 recommends |
| `String::from_utf8(b).unwrap()` on generated ASCII | ~25 | only if a model injects invalid UTF-8 into a `printf`/`c_code` string. `spin-sim` already has a `simulate_bytes` path for `%c >= 128`; the **codegen** side is unproven. | **UNSURE / low** — worth one probe (`c_code { /* \xff */ }`) before dismissing |
| `HashMap::get_mut(..).unwrap()` in `fsm.rs` (`per_el`, `fsm`) | 9 | keys are inserted by the same pass immediately before | **safe** |
| `struct_name_of(..).unwrap()` in `structexp.rs:63/81/133` | 3 | guarded by `expandable_arg(..)` in the same `match` guard | **safe** |
| `channel_mut(q).unwrap()` in `sim.rs:1090/1107/1125/1320` | 4 | a null/uninitialized `chan` variable resolves to id 0. **Probed** `chan c; c!1` and `c?v`: no panic (the port blocks, like C). | **safe on the probe**; see N7 — the real bug there is the *missing message*, not a panic |
| `cur.field.as_mut().unwrap()` (`sim.rs:3148`) | 1 | inside `while cur.field.is_some()` | **safe** |
| `unreachable!("… walker should bail")` (`putstmnt.rs:704`, `:1059`) | 2 | **two-list invariant**: `expr_supported`/`stmt_supported` (`pant.rs:469+`) must stay a superset of what `putstmnt` handles. Nothing enforces it. | **latent** — if a new `Expr`/`Stmt` variant is added to the walker's allow-list and not to `putstmnt`, a *valid* model panics. Add a `#[test]` that walks every variant, or make these return `Err(Unsupported)`. |
| `unreachable!("put_sub on non-Seq")` (`pant.rs:880`) | 1 | caller matches `ElNode::Seq` first | **safe** |
| `unreachable!()` in `forsel.rs:107/110` | 2 | immediately after the `matches!` guard that established the shape | **safe** (idiomatic `let-else` would be clearer) |
| `BinOp::And \| BinOp::Or => unreachable!()` (`sim.rs:505`) | 1 | short-circuit ops are handled before the arithmetic table | **safe** |
| `panic!("token {name} not found in y.tab.h")` (`ast/ltl.rs:116`, `dstep.rs:780`) | 2 | operates on a checked-in `y.tab.h`; a build-time invariant | **safe**, but it is a *startup* panic on a corrupt tree — an `expect` with the same text is equivalent |
| `panic!("no matching element in {pname}")` (`fsm.rs:1113`) | 1 | test helper (`find_el`, sits next to `const P95_2`) | **test-only** |
| `expect("goto el")`, `expect("proc")` etc. | ~12 | all in test modules or immediately-after-construction | **safe** |

## 4.3 Verdict

**No panic reachable from valid Promela was found.** The one item worth acting on is the
`putstmnt` ↔ `node_supported` two-list invariant (make it a compile-time or test-time
obligation), and one probe to retire the `from_utf8` question. This is a *good* result and
should not consume plan budget ahead of §2/§1 correctness work.

---

# §5 Non-idiomatic Rust that costs something

`cargo fmt --all -- --check`: **clean**. `cargo clippy --workspace --all-targets` (default
lints): **0 warnings**. Under `-W clippy::pedantic -W clippy::nursery`: **1472 warnings**
(AUDIT-1 measured 1461 — essentially unchanged).

## 5.1 Clippy pedantic/nursery triage

**Noise on this port (≈1100 of 1472) — do NOT fix:**

| Count | Lint | Why it is noise here |
|---|---|---|
| 327 | `doc_markdown` "missing backticks" | the doc comments quote C identifiers and `Src` paths by design |
| 56 | `too_long_first_doc_paragraph` | the long first paragraphs *are* the C-mechanism citations |
| 52+52+31+29+24+17+16+8+8+7+6+6 (≈256) | the `cast_*` family | C's arithmetic is `int`; the casts are the fidelity |
| 74 | `struct_field_names`/`use_self` "unnecessary structure name repetition" | cosmetic |
| 61 | `missing_const_for_fn` | cosmetic |
| 53+9 | `pub(crate)` inside a private module | cosmetic |
| 35+28 | `must_use_candidate` | cosmetic |
| 27 | missing `# Errors` doc section | cosmetic |
| 24 | `unreadable_literal` | several are C constants (`2147483647`); changing them hurts grep-ability against `Src` |
| 17 | `many_single_char_names` | mirrors C's `i`/`j`/`e`/`g` |

**Worth fixing (≈170), in descending value:**

| Count | Lint | Why it is worth it | Risk |
|---|---|---|---|
| 11 | `match_same_arms` **on the wildcard arm** | this is AUDIT-1's A15/A3/B37 class: a `_ =>` that today matches exactly one variant. When a new AST variant lands it silently takes the wrong arm. `spin-sym/src/lib.rs:434` (`Unit::Trace` never gets `collect_locals`) is a live instance. | INTERNAL |
| 8 | `or_fun_call` ("function call inside of `unwrap_or`") | the fallback is evaluated unconditionally — wasted work and it hides *when* the fallback fires (AUDIT-1 A12) | INTERNAL |
| 12 | `assigning_clone` | avoidable allocation in flow-builder inner loops (A11) | INTERNAL |
| 31 | `format_push_string` (`format!` appended to an existing `String`) | AUDIT-1's A5: 31 avoidable `String` allocations per generated file; `write!` into the existing buffer is already used elsewhere in the same crates | INTERNAL, byte-identical by construction |
| 42+17+11+7+6 (83) | `map_unwrap_or` / `option_if_let_else` | readability only, but they cluster in `spin-ast/src/{query,parsewarn}.rs` where the walkers are already the subtlest code | INTERNAL |
| 25 | `needless_for_each` | readability | INTERNAL |
| 8 | `struct_excessive_bools` | `f(x, true, false, true)` call sites are transposition bugs waiting to happen (A14) | INTERNAL |
| 11 | `unnested_or_patterns` | readability | INTERNAL |
| 15 | `single_match_else` | readability | INTERNAL |
| 10 | `items_after_statements` | readability | INTERNAL |

## 5.2 Structural items that cost more than clippy can see

| ID | Item | Cost | Recommendation |
|---|---|---|---|
| **I1** | `spin_ast::Program` is an **8-field positional tuple** (`.0`–`.7`) with **106** call-site accesses (re-measured: `.0`=71, `.1`=7, `.2`=6, `.3`=11, `.4`=6, `.5`=2, `.6`=1, `.7`=2). | Every reader must consult a 40-line doc comment to decode `program.4`. New fields are appended positionally, so the doc is the only schema. | AUDIT-1 A4's three-step accessor migration is the right shape. **Do it after the §8 phase-1/2 correctness work**, so a bisect over a correctness fix is not tangled with a 106-site rename. |
| **I2** | `Result<_, String>` in `spin-parser` (26 sites) whose payload is `format!("… found {other:?}")` — a Rust `Debug` of `Tok` leaked to the user. | Blocks C-shaped error text (B6) **and** is the reason those errors go to stderr (N1). | Introduce `ParseError { file, line, kind }`. **But do N1 (stream) first and separately** — it is a 1-line change and fixes the more damaging half. |
| **I3** | Four independent ports of `huntele` (`spin-flow/build.rs:667`, `spin-pangen/fsm.rs:205`, `spin-sim` ×2) with **divergent** fatal handling: `fsm.rs` carries C's `infinite goto loop`/`confusing control structure` fatals, `build.rs:667` silently exhausts its `for _ in 0..500`. | AUDIT-1 A2/B35/B28. A fix landing in one is invisible to the others. | Consolidate to one `huntele` behind a small trait/param for the `stopat`/`o` flags. **OUTPUT risk — needs an oracle re-gate.** |
| **I4** | `find_max` byte-identical in `pang.rs:2548` **and** `panh.rs:1130` (same crate); `type_code_of` duplicated `spin-sym`↔`spin-sim`; `mtype_list_of` duplicated with the **same name and opposite semantics**; `sputtype` ported twice with divergent behaviour and a `mesg.c:?` non-citation. | Same as I3, in miniature. | Pure deletions; the safest refactor in the document. |
| **I5** | `hidden_globals(...)` computed **twice with identical arguments** 15 lines apart in `spin-pangen/src/lib.rs`, each preceded by the same copy-pasted 5-line comment. | Duplicated work + duplicated rationale. | Hoist to one `let`. |
| **I6** | `nottop: u8` with a catch-all `_ =>` that renders C's cases **6–9** as case 5's text. | C's `switch (nottop)` (`Src/flow.c:166-207`) has cases 1–7 and **no default**; C also calls `close_seq(8)` (`flow.c:1057`) and `close_seq(9)` (`flow.c:1067`). | Exhaustive enum. Today no producer reaches 6–9 through this path, so it is latent — but it is a *plausible-but-wrong-bytes* generator by construction. |
| **I7** | `f.placed_incorrectly_text(model_path).unwrap_or_default()` at 4 call sites that have all already matched `Fatal::LabelPlaced`. | The `None` arm is dead; if it ever fired it would print an **empty** fatal and exit as if the model were fine. | Restructure so `Option` never enters. |
| **I8** | 5 crate-level `#![allow(dead_code)]` (`spin-ast`, `spin-flow`, `spin-sim`, `spin-parser`, `spin-msc`) + `spin-pangen/src/templates.rs`. | Blanket-suppresses the one lint that would tell you a ported-but-unused C mechanism exists (e.g. D3's possibly-dead `D_STEP` arm). | Replace with targeted `#[allow(dead_code)]` on the specific items, crate by crate. Cheap, INTERNAL, and it *finds* things. |
| **I9** | `#[allow(clippy::too_many_arguments)]` ×20 (7 `pang.rs`, 5 `fsm.rs`, 3 `build.rs`, 2 `sim.rs`, 2 `dstep.rs`, 1 `panh.rs`) — all **unjustified** (no comment). | Mostly faithful mirrors of wide C functions, which is fine — but nothing says so. | Add a one-line justification citing the C signature; that turns 20 suppressions into 20 citations. |

---

# §6 Test hygiene

32 integration-test files across 11 crates; `tests/corpus/MANIFEST.txt` = 78 models,
`tests/synthetic/MANIFEST.txt` = 9 golden models. The canonical gate is
`CLI_DIFF=1 SIM_SEEDS=1,2,3,17,99 ./run-tests.sh`.

## 6.1 Assertions that cannot fail

| ID | Location | Problem |
|----|----------|---------|
| **T1** | `crates/spin-sym/tests/corpus_sym.rs:44` — `assert_eq!(built, parsed, "build() panicked or skipped a parsed model")` | **Structurally tautological.** `parsed += 1` and `built += 1` are consecutive statements with only an infallible `spin_sym::build(&prog)` between them and no `continue`/`?` in the gap. The only way this test can fail is an actual panic — which is what the message says, but the *assertion* contributes nothing. Either drop it to `let _ = ...` with a comment, or make it assert a real number (`assert_eq!(parsed, 78)`). |
| **T2** | `crates/spin-flow/tests/corpus_flow.rs:45` | Same shape, but `catch_unwind` makes it genuinely load-bearing for panics. Still passes vacuously if `parsed == 0`. |

## 6.2 Lanes that pass vacuously when a fixture or tool is missing

| ID | Lane | Trigger | Consequence |
|----|------|---------|-------------|
| **T3** | `corpus_flow.rs:14`, `corpus_sym.rs:15` | `tests/corpus/MANIFEST.txt` unreadable → `return` | whole lane vanishes silently |
| **T4** | `corpus_flow.rs:31`, `corpus_sym.rs:33` | `spin_lexer::preprocess` fails (**gcc missing/broken**) → `continue`; `spin_parser::parse_program` fails → `continue` | **a parser regression makes these lanes quieter, not louder** — `parsed` drops toward 0 and `assert_eq!(built, parsed)` still passes. This is the exact failure mode the project already got bitten by ("a gate silently skipping 101 probes"). |
| **T5** | `corpus_lex.rs:41` | `gcc` not on PATH → `return` | the lexer corpus lane vanishes. (It does at least `assert!(!files.is_empty())` afterwards.) |
| **T6** | `corpus_gen.rs:247`, `compile_verifier.rs:194/287`, `panh_section.rs:92`, `ltl_claim_flow.rs:25`, `corpus_sim.rs:21`, `compile_verifier_variants.rs:205` | `tests/golden/` absent → `return` | **acceptable** (a source-only checkout genuinely has no goldens) *and* well-designed: `corpus_gen.rs:316` and `compile_verifier.rs:271` both `assert_eq!(total, 78)`, and `synthetic_corpus.rs:98` asserts `total > 0`. These are the pattern the others should copy. |
| **T7** | `templates_guard.rs:19/32/50/63` | `python3` or `tools/transcribe_templates.py` absent → `return` | mitigated: `run-tests.sh:38-41` warns loudly in the canonical lane. Good precedent — the same treatment should be given to T3/T4/T5. |

**Recommendation (cheap, high value).** Give every corpus lane the `corpus_gen` treatment:
count what it processed and assert the count against a floor constant, so *skipping* is a
failure rather than a pass. Five lanes need it: `corpus_flow`, `corpus_sym`, `corpus_lex`,
`corpus_parse`, `corpus_sim`.

## 6.3 `#[ignore]`d tests (16) — all justified, all opt-in from `run-tests.sh`

| File | Count | Gate that turns it on |
|---|---|---|
| `spin-cli/tests/differential.rs` | 5 | `CLI_DIFF=1` (needs `cargo build --release -p spin-cli` first) |
| `spin-pangen/tests/compile_verifier.rs` | 2 | `VERIFY_PAN=1` (compiles+runs 156 C programs) |
| `spin-pangen/tests/compile_verifier_variants.rs` | 1 | `VERIFY_PAN_VARIANTS=1` (explicitly non-gating) |
| `spin-sim/tests/trail_replay.rs` | 2 | `VERIFY_TRAIL=1` |
| `spin-sim/tests/multi_seed_sim.rs` | 1 | `SIM_SEEDS=…` |
| `spin-pangen/tests/stagek_oracle.rs:1092` | 1 | a probe whose milestone has not landed |

No `#[ignore]` is un-gated or undocumented. This is good practice — the only risk is that the
canonical incantation (`CLI_DIFF=1 SIM_SEEDS=… VERIFY_PAN=1 VERIFY_TRAIL=1 …`) is long enough
that someone will run a shorter one and believe it. Consider a `./run-tests.sh --full` alias.

## 6.4 The structural blind spots (unchanged from AUDIT-1, and this audit confirms them)

Every §1/§2 finding lives in one of four holes in the gate:

| Blind spot | Findings hidden | Lane to add |
|---|---|---|
| **valid input only** | B5, B18, B21a/b/c, N9, N10 (9 silent-accepts) | **reject-parity lane**: ~30 invalid models, assert `(exit code, artifacts written, first stdout line)` |
| **absolute paths only** | B3 | run one corpus lane with `cd $(dirname m) && spin -a $(basename m)` |
| **stdout only** | **N1** | capture stdout and stderr **separately** in the CLI differential |
| **byte-equality ≠ compilability, and only on the 78** | **N4** (a `pan.m` that gcc rejects) | extend `compile_verifier` to the probe/fuzz models, not just the corpus |
| **the generator never emits 8 constructs** | B1, B2, B4, B19, B20, B42, B43, B44, N4, N7, N8 | teach the model generator: `unless`, header-`priority`+`run`, `provided`, rendezvous+`enabled`, `timeout`-in-claim, `priority 0`, consecutive `skip` in an option, struct `eval` |

Plus one integrity hazard: **B25**, `claims.rs`'s `/tmp` Büchi cache keyed on a hand-bumped
`CLAIM_CACHE_VERSION`. A `spin-ltl` change without a manual bump leaves every LTL gate green on
stale output read from `/tmp`. Add `SPIN_LTL_NO_CACHE=1` and set it in `run-tests.sh`.

---

# §7 Measurements

## 7.1 Per-crate size (2026-08-04, `crates/**/*.rs`)

| Crate | src LOC | tests/ LOC | Role |
|---|---:|---:|---|
| spin-pangen | 37 721 | 7 578 | pan.[chtmbp] + gen.txt codegen — 51 % of the port |
| spin-sim | 5 429 | 2 279 | simulator (`-n`, `-p/-g/-s/-r`, `-t`) |
| spin-parser | 5 077 | 283 | |
| spin-ltl | 3 325 | 553 | LTL → Büchi (`tl_*.c`) |
| spin-flow | 2 784 | 245 | flow graph (`flow.c`) |
| spin-lexer | 2 276 | 304 | |
| spin-ast | 2 129 | 0 | |
| spin-sym | 1 045 | 220 | |
| spin-cli | 749 | 1 206 | |
| spin-pp | 471 | 99 | `-pp` (`reprosrc.c`) |
| spin-msc | 7 | 0 | `-c`/`-M` — honestly stubbed |
| **total** | **60 913** | **12 767** | 74 114 lines of Rust |

## 7.2 Longest functions (top 20, by span from one `fn` to the next; includes doc comments)

| Lines | Location | Note |
|---:|---|---|
| 363 | `spin-pangen/src/lib.rs:328 generate_inner` | the pipeline driver — **legitimately linear**, mirrors C's `main`→`gensrc` order |
| 284 | `spin-pangen/src/putstmnt.rs:1240 recv` | mirrors `pangen2.c`'s `case 'r'` |
| 282 | `spin-pangen/src/putstmnt.rs:442` | mirrors `putstmnt`'s expression switch |
| 268 | `spin-cli/src/main.rs:258 run` | mirrors C's `main` arg loop — **1:1, leave it** |
| 243 | `spin-pangen/src/dstep.rs:383 put_code` | mixes several C concerns; AUDIT-1 A10 flagged it |
| 228 | `spin-sim/src/trail.rs:48` | mirrors `guided.c match_trail` |
| 212 | `spin-pangen/src/facts.rs:183 analyze` | **this is the function B1 needs to become re-runnable** |
| 211 | `spin-sim/src/sim.rs:2163 run` | mirrors `sched.c`'s loop |
| 203 | `spin-pangen/src/dstep.rs:180` | |
| 202 | `spin-parser/src/lib.rs:76 parse_ltl_seeded` | |
| 202 | `spin-ast/src/unit.rs:160 global_scalar_init_const` | |
| 200 | `spin-flow/src/build.rs:1058 build_stmt` | the statement dispatcher — mixes concerns |
| 187 | `spin-parser/src/stmt.rs:208` | |
| 184 | `spin-pangen/src/pant.rs:1461 case_cache` | |
| 181 | `spin-pangen/src/pant.rs:2188` | |
| 173 | `spin-pangen/src/panh.rs:599 tail` | |
| 172 | `spin-pangen/src/pant.rs:125 emit_tables` | |
| 171 | `spin-sim/src/lib.rs:124 simulate_with_status` | |
| 166 | `spin-pangen/src/comment.rs:183 comwork_styled` | |
| 164 | `spin-pangen/src/panh.rs:37 preamble` | |

Most are 1:1 mirrors of a single large C function and should be **left alone** — say so in a doc
line rather than decomposing. The two genuinely mixed ones are `dstep.rs:383` and
`build.rs:1058`.

## 7.3 Panic-ish counts

See §4.1. Headline: **288 production `unwrap()`, of which 212 are infallible `write!` into
`Vec<u8>`; 0 `todo!`/`unimplemented!`; no panic reachable from valid Promela was found.**

## 7.4 Every `#[allow(...)]` and its justification

| Count | Attribute | Sites | Justified in code? |
|---:|---|---|---|
| 20 | `#[allow(clippy::too_many_arguments)]` | `pang.rs` ×7, `fsm.rs` ×5, `build.rs` ×3, `sim.rs` ×2, `dstep.rs` ×2, `panh.rs` ×1 | **No** — none carries a reason. Most mirror a wide C signature; a one-line citation would convert each into evidence. |
| 1 | `#![allow(clippy::too_many_arguments)]` | `spin-ltl/src/tl.rs` (crate-file-level) | No |
| 5 | `#![allow(dead_code)]` | `spin-ast/lib.rs`, `spin-flow/lib.rs`, `spin-sim/lib.rs`, `spin-parser/lib.rs`, `spin-msc/lib.rs` | No — and these suppress the lint most likely to surface a ported-but-unwired mechanism (see D3). |
| 1 | `#![allow(dead_code)]` | `spin-pangen/src/templates.rs` | Defensible (transcribed C templates, some unused per flag combination) — but say so. |
| 1 | `#[allow(dead_code)]` | `spin-pangen/src/structexp.rs` | No |
| 2 | `#[allow(clippy::type_complexity)]` | `spin-lexer/src/lib.rs`, `spin-flow/src/build.rs` | `spin-lexer/src/lib.rs:703` has a good adjacent doc comment; `build.rs` does not |

**Total: 30 suppressions, 1 of which is justified in place.** Cheap, INTERNAL fix.

## 7.5 Lint / format status

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **clean** |
| `cargo clippy --workspace --all-targets` | **0 warnings** |
| `… -- -W clippy::pedantic -W clippy::nursery` | **1472 warnings** (AUDIT-1: 1461) — triaged in §5.1: ≈1100 noise, ≈170 worth fixing, remainder borderline |

## 7.6 Citation census

| Metric | Value |
|---|---|
| `Src/<file>:<line>` citations in `crates/*/src` | **1828** |
| out-of-range line numbers | **0** |
| blind random sample read against the C | **22 / 22 accurate** |
| most-cited C files | `pangen2.c` 410, `spin.y` 229, `main.c` 204, `spinlex.c` 182, `pangen1.c` 159, `flow.c` 147 |
| comments using *"corpus"* as a justification | **117** — the population from which §3's findings were drawn |

---

# §8 SEQUENCED REMEDIATION PLAN

## 8.0 How to use this section

* **The gate for every step is** `CLI_DIFF=1 SIM_SEEDS=1,2,3,17,99 ./run-tests.sh`, which must
  end `ALL CHECKS PASSED`. Where a step needs *more* than that (a compile check, a relative-path
  run, a new probe), it is stated explicitly in the step's **Verify** row.
* **One finding per commit.** Several steps below change `pan.*` bytes; if two land together you
  cannot bisect a corpus regression to one of them.
* Steps are tagged **[MECH]** (mechanical, cannot change emitted bytes — a compile + the gate is
  sufficient) or **[ORACLE]** (needs fresh differential probing against
  `tools/oracle/spin-oracle` **from a scratch dir under `/tmp`, with absolute model paths**).
* Effort: **XS** < 1 h · **S** 1–3 h · **M** ½–1 day · **L** 2–4 days · **XL** its own milestone.
* Every step that ports a C mechanism must **cite the `Src/*.c` line in the code before the
  branch is written**. That is the project's standing rule and it is what kept the citation
  census at 22/22 (§7.6).

### Rebuild-and-re-verify precondition (do this first, once)

This audit's probes ran against a `target/release/spin` built at 02:30 on 2026-08-04, and the
tree moved underneath it (§0). Before starting:

```sh
cargo build --release -p spin-cli
mkdir -p /tmp/spinfix && cd /tmp/spinfix        # never run the oracle inside the repo
ORACLE=/home/dougct/Spin/tools/oracle/spin-oracle
PORT=/home/dougct/Spin/target/release/spin
```

and re-run the §1.1 table's repros. In particular **N5/N10 (for-in leaf resolution) may already
be fixed** by the in-flight G09 work; drop them from the plan if so.

---

## Phase 0 — make the findings visible to the gate  ·  effort **M**  ·  [MECH]

Nothing in Phase 0 changes emitted bytes. It exists so that Phases 1–6 are *verifiable* and can
never silently regress. Doing it first is the single highest-leverage decision in this document:
**every confirmed finding in §1/§2 sits in one of these four holes.**

| Step | Change | Files | Verify | Could break | Effort |
|---|---|---|---|---|---|
| **0a** | **Reject-parity lane.** New `crates/spin-cli/tests/reject_parity.rs` + `tests/reject/MANIFEST.txt` with ~30 invalid models. For each, assert parity of **(exit code, the set of files written, the first stdout line, the first stderr line)**. Seed from §1.1 (B5, B18, B21a, B21b), §2 (N9, N10) and AUDIT-1 Part B.5. Assert `total == <manifest length>` so a missing manifest fails. | new test + new fixture dir; `run-tests.sh` (new step) | the lane itself must FAIL on today's tree for the 9 known rows — commit it with those rows marked `EXPECT_DIVERGE` and flip them to `EXPECT_MATCH` as Phase 3 lands | nothing (new lane) | **M** |
| **0b** | **stdout/stderr separation** in the existing CLI differential: capture and diff the two streams independently. | `crates/spin-cli/tests/differential.rs` | must FAIL on N1 today | nothing | **S** |
| **0c** | **Relative-path lane.** Run one existing corpus lane as `cd $(dirname m) && spin -a $(basename m)`. | `crates/spin-pangen/tests/corpus_gen.rs` (a second `#[test]`) or a new lane | must FAIL on B3 today | nothing | **S** |
| **0d** | **Cold-cache switch.** Honour `SPIN_LTL_NO_CACHE=1` in `claims.rs`'s `/tmp` Büchi cache and set it in `run-tests.sh`. (B25.) | `crates/spin-pangen/src/claims.rs`, `run-tests.sh` | gate; also `SPIN_LTL_NO_CACHE=1 cargo test -p spin-pangen` | LTL lanes get slower (~55 s/claim on a cold run) — measure before making it the default | **S** |
| **0e** | **Un-vacuum the five weak corpus lanes** (T1–T5): give each a processed-count floor assertion like `corpus_gen.rs:316`. | `crates/spin-{flow,sym,lexer,parser,sim}/tests/corpus_*.rs` | gate | a lane that was silently skipping will now fail — **that is the point**; expect to fix one or two fixtures | **S** |
| **0f** | **Extend `compile_verifier` beyond the corpus**: compile the probe/fuzz models' `pan.c` too. | `crates/spin-pangen/tests/compile_verifier.rs` | `VERIFY_PAN=1` lane; must FAIL on N4 today | longer CI | **M** |

---

## Phase 1 — the drop-in killers  ·  effort **M–L**  ·  [ORACLE]

These are the three ways the port is *unusable* as a `spin` replacement: it rejects valid input,
or it emits C that does not compile. Nothing else should be worked on before these.

| Step | Finding | Change | Files | Verify | Could break | Effort |
|---|---|---|---|---|---|---|
| **1.1** | **B22 — implied-semicolon FALSE REJECT** | `follows_token` keys on the raw `Tok::Name(_)`. C's `specials[]` (`Src/spinlex.c:1348-1353`) lists **`NAME` only**; `check_name` (`spinlex.c:1898-1902`) returns `UNAME` for a typedef name, `PNAME` for a proctype, `INAME` for an inline, **none of which are in `specials[]`**. Thread the parser's existing `NameKind` classification into `Parser::ensure` so a Typedef/Proctype/Inline name is *not* a "special". | `crates/spin-parser/src/lib.rs:747-765` (`follows_token`) + its caller `Parser::ensure` | 3 new probes: newline after an **inline** name (`inline foo(){skip}` … `foo⏎();`), after a **typedef** name, after a **proctype** name in a remote ref (`y = Q⏎[0]@L;`). Each must go from `rc=1, no artifacts` to `rc=0` + six byte-identical `pan.*`. Then the full gate. | the ASI decision touches **every** model — a wrong `NameKind` lookup would insert/omit a semicolon anywhere. Re-gate `corpus_gen` 78/78 × 7 **and** `corpus_pp`. | **M** |
| **1.2** | **N4 — `q??eval(<struct>)` emits non-compiling `pan.m`** | Expand a struct-typed `eval` operand into one `, 1, <field>` pair per leaf field, mirroring `Src/pangen2.c:2822-2829`; pad to `Mpars` as today. **If the expansion cannot be done faithfully in this pass, make it an `Error::Unsupported` reject — never emit the current bytes.** | `crates/spin-pangen/src/putstmnt.rs:1341-1355` (and the sibling poll path at `:661`) | probe from §2 N4 + `gcc -c pan.c` must succeed; **step 0f** locks it in. Also `-n1 -p`: the port must stop taking `else` where the oracle matches. | narrow (struct-typed channel fields); `corpus_gen` has struct channels, so re-gate 78/78 | **M** |
| **1.3** | **N1 — parse errors on the wrong stream** | Route parse/semantic errors to **stdout**, matching C's `printf`-based `non_fatal`/`yyerror` (`Src/main.c:1256`). Keep `Src/spin.y:475-479`'s array-init warning and `Src/spinlex.c:1584`'s `value out of range` on **stderr** — those two really are `fprintf(stderr,…)`. | `crates/spin-cli/src/main.rs` (the error sink), `crates/spin-parser/src/lib.rs` if it prints directly | step **0b**; plus `spin -a bad.pml 2>/dev/null` must show the message | anything scraping the port's stderr | **XS** |

> **Why 1.1 first.** A false reject is the only failure mode where a user cannot work around the
> port at all. B22 makes every model with a newline after an inline/typedef/proctype name
> unusable, and `21d90ca`/`26a0cbd` have already closed three other false rejects — this is the
> last one this audit found.

---

## Phase 2 — cheap correctness, provably zero corpus surface  ·  effort **S**  ·  [ORACLE, low risk]

Each of these is 1–40 lines, has a one-line C citation, and was verified (by AUDIT-1, re-checked
here) to touch **no** corpus model. Land them as one small series.

| Step | Finding | Change | Files | Verify | Effort |
|---|---|---|---|---|---|
| **2.1** | **B2 — `NTIM` write-never** | add the missing `else` branch: a `timeout` inside a claim moves from `Etimeouts` to `Ntimeouts` (`Src/main.c:1382-1385`). | `crates/spin-pangen/src/facts.rs:883-885` | probe `never{do :: timeout -> break :: else od}` → `#define NTIM 1`. No corpus model has `timeout` in a claim (verified: the 4 corpus `timeout`s are all in proctype bodies). | **XS** |
| **2.2** | **B5 — `priority` range fatal** | port `mk_rdy`'s `if (weight < 1 \|\| weight > 255) fatal("bad process priority, valid range: 1..255")` (`Src/sched.c:70-72`) into the existing `Error::Fatal` (M7.5c) path. | wherever the port materialises a runnable proc — `crates/spin-flow/src/build.rs` (active-proctype) and the `run` path | probe `active proctype Q() priority 0 {skip}` (also `256`, `300`) → rc=1, no artifacts, exact text. Corpus priorities are 1..5 only. | **S** |
| **2.3** | **B4 — `priority 0` indistinguishable from "no clause"** | `priority: Option<i64>` on `Proctype`, `InitProc` and `Expr::Run`; count `has_priority` on `Some(_)`, per `Src/spin.y:875-876` (the counter is bumped by the *presence* of the clause). | `crates/spin-ast/src/{unit,expr}.rs`, `crates/spin-parser/src/unit.rs:667-675`, `crates/spin-pangen/src/facts.rs:776-786`, plus every reader | probe `proctype Q(){skip} init{run Q() priority 0}` → `HAS_PRIORITY 1` + `HAS_ENABLED 1` + `NOREDUCE 1` + the two `if (TstOnly) return (II+1 == now._nr_pr);` blocks in `pan.m`. | **M** (wide but mechanical) |
| **2.4** | **B3 — `#line` filename canonicalization** | delete the `std::fs::canonicalize` and store the raw `#line` text (`Src/spinlex.c:1145-1150` — there is no `realpath` anywhere in `Src/`). | `crates/spin-lexer/src/lib.rs:1017-1026` | step **0c**; the corpus is unaffected because every harness already canonicalizes the model path before handing it to *both* sides — but re-gate to prove it | **XS** |
| **2.5** | **B34 — dropped array-`= expr` warning** | push a `Diagnostic` (the machinery exists two match arms below for the `= {list}` case) for `Src/spin.y:475-479`'s `warning: %s:%d initialization of %s[] could fail if placed here` — **to stderr**. | `crates/spin-flow/src/build.rs:828-831` | probe `active proctype P(){byte y=2; y=3; byte a[3]=7; a[0]=a[1]}` → the stderr line appears; `pan.*` unchanged | **XS** |
| **2.6** | **N7 — uninitialized-channel messages** | port `Src/mesg.c:142` and `:222`. C prints and *continues*, so the surrounding trace is unchanged. | `crates/spin-sim/src/sim.rs` (send/recv paths) | probes `chan c; c!1` and `chan c; byte v; c?v` under `-n1` | **XS** |
| **2.7** | **N8 — poll never prints `[Recv]`** | call the existing `sr_talk` port on the **poll** path. C's gate is `(verbose&8) && !Rvous && depth >= jumpsteps` only — `full` merely selects the label (`Src/mesg.c:435-438`, `:456-459`). | `crates/spin-sim/src/sim.rs:1465-1500` and its poll caller | probes `q?[1,b]` and `q??[1,b]` under `-n1 -p -r -s` | **S** |

---

## Phase 3 — accept/reject parity (the silent-accept cluster)  ·  effort **M–XL**  ·  [ORACLE]

The port writes six `pan.*` and exits 0 where the oracle rejects with no artifacts. **Order
matters**: C's precedence is source/pipeline order, so land them in C's order and re-check the
earlier ones each time (the M7.5c work already established this discipline).

| Step | Finding | Change | Files | Verify | Effort |
|---|---|---|---|---|---|
| **3.1** | **B21b — duplicate `else`** | replace `opt_seqs.iter().position(\|s\| … Else …)` with C's full `z`/`prev_z`/`move_else` walk, fatal on the second (`Src/flow.c:403-405`). C's loop also `continue`s over options with `!z->this->frst` when computing `prev_z`/`ref_chans` — port that too. | `crates/spin-flow/src/build.rs:1194-1204` | 0a row; probe `if :: else->x=1 :: else->x=2 :: x>5->x=3 fi` | **S** |
| **3.2** | **B21a — `xr`/`xs` + `else` + i/o is a FATAL** | thread a program-level `has_xu` (set when any `StepKind::Xu` parses) into `check_else_io`; `Src/flow.c:424-437` fatals in that branch and only `non_fatal`s otherwise. | `crates/spin-parser/src/stmt.rs:551-589` (+ the `has_xu` plumbing) | 0a row; probe `xr q; if :: q?v :: else -> skip fi` | **S** |
| **3.3** | **B20 — `has_chanref` over-recursion** | restrict to the option's own first *element node*: C's `has_chanref` (`Src/flow.c:304-323`) walks one Lextok's `lft`/`rgt`, and `ATOMIC`/`D_STEP`/`IF`/`DO` children hang off `n->sl`, which C never enters. **Also add the missing direction**: C *does* return 1 for a `Label{body: Send}` option head. | `crates/spin-ast/src/query.rs:135` (`has_chanref`) + `stmt_scan_exprs:201` | probe `if :: atomic{full(q)->skip} :: else->skip fi` → no `dubious use of 'else'`, no `HAS_BADELSE`/`NOREDUCE`. **This one CAN move a corpus model's `pan.h`** — re-gate 78/78 × 7 carefully. | **M** |
| **3.4** | **N10 / N5 — for-in fatals** | port the STRUCT-index branch's three distinct fatals (`for ( %s in .channel_name )`, `bad channel type %s in for`, `type of %s does not match chan`, `Src/flow.c:981-993`) instead of collapsing to `bad arrayname`. **Check first — the in-flight G09 change may already cover part of this.** | `crates/spin-flow/src/build.rs` (`build_for_in`), `crates/spin-pangen/src/forsel.rs` | 0a rows | **S** |
| **3.5** | **N9 — `creates proc` printed before a flow fatal** | short-circuit the flow-build fatal before `emit_initial_creates`; C's `fatal()` exits via `alldone(1)` at parse/flow time, before `sched()` announces anything. | `crates/spin-sim/src/lib.rs` (the fatal return path), `sim.rs:2693` | 0a rows, under `-n1 -p` | **XS** |
| **3.6** | **B18 — non-struct `.field`** | make the `unwrap_or_default()` fallback an `Error::Fatal`: `Src/structs.c:376-388 validref` (`no field '%s' defined in structure '%s'`) then `Src/pangen1.c:1322` (`undeclared structure element %s`). | `crates/spin-pangen/src/putstmnt.rs:824`, `:869` | 0a row; probe `byte g; active proctype P(){g.f=1}` | **S** |
| **3.7** | **B21c — undeclared variable / unknown `run` target / send arity** | `run` of an undefined proctype and send-arity are small. **The undeclared-variable check is not** — it needs a real name-resolution pass over the AST. | new pass, probably `crates/spin-sym` | 0a rows | **XL** — split out as its own milestone; do the two small ones here and defer the third |

---

## Phase 4 — the two large unported mechanisms  ·  effort **L**  ·  [ORACLE, highest regression surface]

Each of these gets **its own commit and its own adversarial review**. Do not combine them, and do
not start them before Phase 0 is in place.

| Step | Finding | Change | Files | Verify | Could break | Effort |
|---|---|---|---|---|---|---|
| **4.1** | **B19 — `prune_opts`/`check_sequence` is not ported at all** (0 hits workspace-wide; the largest single unported C mechanism found) | port `check_sequence` (`Src/flow.c:108-136`) and call it from the `if`/`do` build path, exactly where C calls `prune_opts($$)` on **every** `IF`/`DO` reduction (`Src/spin.y:616`, `:623`). It unlinks the 2nd+ consecutive **unlabelled** `skip` from each option sequence (`e->status \|= DONE; le->nxt = e->nxt;`), guarded by `e != s->frst && e != s->last && e != s->extent` and `ntyp != PRINT/PRINTM`. It needs `is_skip` (= `PRINT \| PRINTM \| 'c'(CONST 1)`) and `has_lab(e,0)` — **both already exist in the port**. | `crates/spin-flow/src/build.rs` (`branch_options`, ~`:1142`) + a new `check_sequence` fn | probe `byte x; active proctype P(){ if :: skip; skip; x=1 :: x=2 fi; x=3 }` → `pan.c src_ln0` must become `0,4,0,4,5,3,7,7,8,0` (today `0,4,4,4,…`), `src_file0` 3 ranges (today 1), `pan.t` 751 lines (today 752). Then **full gate + `VERIFY_PAN=1`**. | it changes **state numbering** for any model with consecutive unlabelled `skip`s in an option — that is a `pan.m`/`pan.t`/`pan.c` change across the board. This is the one step where a corpus regression is plausible. | **L** |
| **4.2** | **B1 — `ModelFacts` computed on the pre-lowering program** | generalise the existing single-flag retro-patch at `lib.rs:423-425` into a full `facts.rescan_claims(&lowered)` run immediately after `lower_ltl`. C's counters (`Etimeouts`, `has_priority`, `has_np`, `has_pcvalue`, `has_enabled`, `has_last`) fire in `nn()`/the grammar at parse time, and C re-reads the generated claim from `_spin_nvr.tmp` **through the same lexer/parser** — so C's counters see the claim body; the port's post-parse walk never does. | `crates/spin-pangen/src/lib.rs:265/335/423-425`, `crates/spin-pangen/src/facts.rs:183` (`analyze` must become re-runnable over a lowered program), `crates/spin-pangen/src/walk.rs` (delete the stale promise at `:5-8` — D1) | 7 probes, one per flag: `ltl q { [] (timeout) }` → `NTIM 2` + `ETIM 1` + `q_cond` back to `(!(trpt->tau&1))`; `[] (_last==0)` → `HAS_LAST 3`; `[] (np_)` → `HAS_NP 3`; `[] (enabled(0))` → `HAS_ENABLED 1` + the `pan.m` `if (TstOnly) return 1;`; `[] (pc_value(0)==1)` → `HAS_PCVALUE 3`; `[] (_priority==1)` → `HAS_PRIORITY 3` + `HAS_ENABLED 1`; plus `REM_REFS` unchanged. Then **full gate**. | **double-counting**. The corpus *does* have `ltl` models (`pftp.pml` ×3, `ex_6.pml`); their formulas use only boolean atoms and channel polls, so no flag should move — but a naive re-run of `analyze` over the whole lowered program would count proctype bodies twice. **Scan only the claims**, not the whole program. | **L** |

---

## Phase 5 — simulator default-path divergences  ·  effort **M**  ·  [ORACLE]

All reachable with **no flags** (`spin -n1 model.pml`). B42 changes `Priority_Sum`, which feeds
`Rand()%Priority_Sum` in `pickproc` — i.e. it shifts the **whole random trace**. Do B42 and B43
in **separate commits** so a trace shift is attributable.

| Step | Finding | Change | Files | Verify | Effort |
|---|---|---|---|---|---|
| **5.1** | **B42** | `run` with no `priority` clause always weighs 1: `Src/spin.y:837` (`$$->val = ($7) ? $7->val : 0;`) → `Src/sched.c:233-235` (`if (m->val < 1) m->val = 1;`). Replace the `ProcEntry.priority` fallback with C's clamp. | `crates/spin-sim/src/sim.rs:2511` | probe `active proctype Q() priority 5 {printf("prio=%d\n",_priority)} init{run Q()}` → `prio=5` then `prio=1`. **Re-gate `multi_seed_sim` across all seeds** — the trace can legitimately move. | **S** |
| **5.2** | **B43** | evaluate `run` actuals **after** `nproc++`: `Src/sched.c:243-246` is `runnable(...)` → `announce()` → `setparams(...)`. | `crates/spin-sim/src/sim.rs:2518` vs `:2540` | probe `proctype P(byte k){printf("k=%d\n",k)} init{run P(_nr_pr)}` → `k=2` | **S** |
| **5.3** | **B44 + B47** | port `Enabled1`'s `TstOnly` rendezvous probe (`Src/run.c:608-618`; `Src/sched.c:812-815` is the `TstOnly` early-out), and add the `has_enabled && u_sync > 0` error (`Src/sched.c:641-645`). | `crates/spin-sim/src/sim.rs:2439-2441`, `crates/spin-sim/src/lib.rs:196-221` | probes from §1.1 (`en=0`, and the `cannot use 'enabled()' in models with synchronous channels.` line). **NB the exit code already matches** thanks to the `nr_errs` work — the assertion must check the *text*, not just rc. | **M** |
| **5.4** | **B48** | emit `\tEscape taken <file>:<line>` (`Src/run.c:276-282`). | `crates/spin-sim/src/sim.rs:1991` (`try_escapes`) | probe `{x=1;x=2} unless {x>0->x=9}` under `-n1 -p` | **XS** |
| **5.5** | **B45** | gate `try_escapes` on `!s_trail` — C's whole escape loop is inside `if (!s_trail)` (`Src/run.c:259`). `Sim::s_trail` exists (`trail.rs:49`) and is simply not consulted. | `crates/spin-sim/src/sim.rs:1968/1991` | `VERIFY_TRAIL=1` lane + a `timeout`-guarded-escape trail probe | **S** |
| **5.6** | **B49** | drop the spurious `depth >= jumpsteps` term at `sim.rs:2165` and `:1185`; `Src/sched.c:698` and `:816` have no such term (it is correct only on the normal step trace, `sched.c:701`). | `crates/spin-sim/src/sim.rs` | probe with `-j3`: the depth-1/2 `<<Not Enabled>>` lines must appear | **XS** |
| **5.7** | **B46** | add the `s_trail` term to `announce`'s early-return (`Src/sched.c:206-211`), then either wire `talk_step` into `replay_stmt`/`replay_dstep` (`Src/guided.c:358-377`) + the `terminates` line (`:254-265`), or reject `-t` + `verbose&(4\|32)` in `SimOpts::unsupported`. **Retire the stale `spin-tier5-cli-flags` note claiming `-t -p` needs `comment()`** — `Sim::talk_step` already uses `spin_pangen::render_comment`. | `crates/spin-sim/src/sim.rs:2693`, `crates/spin-sim/src/trail.rs:177/276/296` | `VERIFY_TRAIL=1` | **M** |
| **5.8** | **B55** | **Do not "fix".** Matching `Src/sched.c:769-775` exactly reproduces a **C hang** (with `-j2` on a model blocking at depth 1, C never sets `Tval`). Document it as a deliberate residual with the C line. | comment only | — | **XS** |

---

## Phase 6 — the CLI argument parser  ·  effort **S**  ·  one commit  ·  [ORACLE]

`crates/spin-cli/src/main.rs:14` promises *"never a silently-wrong run"*. These five break that
promise, and all five are in one function.

| Step | Finding | Change | Verify |
|---|---|---|---|
| **6.1** | **B53** | `tail.parse().unwrap_or(0)` → C's `atoi` **leading-integer-prefix** semantics (`Src/main.c` `case 'j'/'n'/'S'/'u'`). Sites: `main.rs:300` (`-j`), `:315` (`-n`), `:352` (`-S`), `:370` (`-u`). | probe `-n1 -u3x`: the port must stop at `depth-limit (-u3 steps) reached`; today it **silently discards the limit**. |
| **6.2** | **B52** | `verbose \|=` → `verbose +=` at `main.rs:295/308/330/350/362/371/376`; C uses `+=` at every one of `case 'g'/'l'/'p'/'r'/'s'/'v'/'w'`, so a repeated flag *carries into the adjacent bit*. | probe `-r -r` → oracle `verbose == 16` (behaves as `-s`, prints `Send` lines); port today `8`. Also `-p -p`. |
| **6.3** | **B50** | port `qhide(atoi(&argv[1][2]))` (`Src/main.c:943-945` → `Src/mesg.c:628`) **or** add `-q` to `Cli::unsupported`. | **N11: re-derive the repro first** — I could not reproduce AUDIT-1's. If no observable can be constructed, prefer `unsupported()`. |
| **6.4** | **B54** | port `strcpy(PreProc, &argv[1][2])` (`Src/main.c:936-938`) **or** add `-P` to `unsupported()`. | probe `-P/bin/true`: oracle rc=1 + `syntax error` (it really runs the given preprocessor); port today rc=0 + `1 process created`. |
| **6.5** | **N2** | decide `_spin_nvr.tmp`: write it for drop-in parity, or document the residual. Note the port's `pan.m` already emits `// STATE … _spin_nvr.tmp:N` comments referring to a file it never creates. | `ls` after `spin -a <ltl model>` |

---

## Phase 7 — de-duplication and API hardening  ·  effort **M**  ·  [MECH except where noted]

No output change intended. Land after Phases 1–6 so a bisect over a correctness fix is not
tangled with a rename.

| Step | Items | Change | Risk |
|---|---|---|---|
| **7.1** | **I4/A2a/A2d/A6** | delete the duplicate `find_max` (keep one, `pub(crate)`), make `spin_sym::type_code_of` `pub` and delete the `spin-sim` copy, hoist the doubled `hidden_globals` call. Pure deletions. | [MECH] |
| **7.2** | **A2e/B16** | rename the sim's `mtype_list_of` → `runtime_mtype_list_of` (it has the same name and the *opposite* answer for a bare `mtype`), and use the existing `spin_ast::MtypeTable::UNNAMED` instead of re-spelling `"_unnamed_"`. | [MECH] |
| **7.3** | **A2b** | unify `sputtype` into one function returning C's `(text, printable)` pair (`Src/sym.c:498`); fix the literal `mesg.c:?` non-citation. The two current copies **disagree**. | [ORACLE — verify `-d` + `pan.h` on the corpus] |
| **7.4** | **I6/A3/B7 + I7/A7/B8** | `nottop: u8` → an exhaustive `enum LabelCtx` covering C's cases 1–7 plus `close_seq(8)`/`(9)` (`Src/flow.c:1057`/`:1067`), with **no `_` arm**; make `placed_incorrectly_text` infallible so `unwrap_or_default()` disappears. Removes two plausible-but-wrong-output traps in one change. | [ORACLE — low; no current producer emits 6–9 through that path] |
| **7.5** | **A2c/D6** | move the shared `close_seq` first line into one function parameterised by the new enum; `spin-ast`'s `LabelOnOption` delegates. Fix the stale "not modelled here" comment. | [ORACLE — low] |
| **7.6** | **I3/B35/B28** | consolidate the four `huntele` ports; decide `stopat` explicitly; either add C's `infinite goto loop` / `confusing control structure` fatals (`Src/pangen1.c:1229-1275`) to all of them or point at `fsm.rs` as authoritative. Also fix the UNLESS arm: C returns the **UNLESS element** (not the recursion target) when the resolved target is non-atomic in an atomic context. | [ORACLE] |
| **7.7** | **D1/D2/D3/D4/D5/D6/D7/D8/D9 + A18/A19/A20/B31/B32** | the comment sweep — one commit, no code. Every item in §3 with the corrected C text. **Do D1 as part of step 4.2, not here** (deleting the promise without fixing the bug is worse than leaving it). | [MECH] |
| **7.8** | **I8/I9** | replace the 5 crate-level `#![allow(dead_code)]` with targeted per-item allows (expect to find dead code — D3's `D_STEP` arm is a candidate), and give each of the 20 `#[allow(clippy::too_many_arguments)]` a one-line justification citing the C signature. | [MECH] |
| **7.9** | **§4.2** | make the `putstmnt` ↔ `node_supported` two-list invariant enforceable: either a test that walks every `Expr`/`Stmt` variant through both, or turn the two `unreachable!`s into `Err(Unsupported)`. | [MECH] |

---

## Phase 8 — ergonomics  ·  effort **M–L**  ·  [MECH]

Strictly behaviour-preserving. Do **not** start before Phase 4 has landed and been gated.

| Step | Items | Change |
|---|---|---|
| **8.1** | **I1/A4** | `Program` tuple → named struct, via the three-step migration: (1) add `pub` accessor methods, (2) mechanically replace the 106 `.N` sites crate by crate, (3) flip to named fields and drop the accessors. Each step compiles independently, so byte-output is provably unchanged. |
| **8.2** | **§5.1 "worth fixing"** | one "no functional change" commit: `or_fun_call` (8), `assigning_clone` (12), `format_push_string` (31 → `write!` into the existing buffer), `map_unwrap_or`/`option_if_let_else` (83), `needless_for_each` (25), `unnested_or_patterns` (11). |
| **8.3** | **A15 + B37 + B38** | replace the single-variant `_ =>` wildcards with named variants; that immediately exposes `spin-sym/src/lib.rs:434` (`Unit::Trace` never gets `collect_locals`, so trace-body decls never enter the symbol table and a trace `chan` consumes no `Nid`) and `spin-ast/src/query.rs:272-295` (`expr_scan` drops `Expr::Run` args and every remote-ref index). Fix both. |
| **8.4** | **I2/A1/B6(a)** | the parser error **type**: `ParseError { file, line, kind }` rendered as C's `spin: <f>:<l>, Error: syntax error\tsaw '<explain>'`. The port already has `explain`/`nn_suffix` from M7.5d. **Its own milestone with its own adversarial review.** Do **not** attempt B6(b) (yacc `error`-production recovery) in the same change. |
| **8.5** | **A14/A10/A9/A8** | boolean-parameter newtypes; decompose only `dstep.rs:383` and `build.rs:1058` (the two genuinely mixed functions) and add a doc line to the rest saying they are 1:1 C mirrors; map-key allocation. **A8 (symbol-table linear lookup) should NOT be done** — measured at parity with the oracle (29.7 ms vs 30.2 ms on the largest corpus model). |

---

## 8.9 Explicitly DO NOT DO

These would violate byte-for-byte fidelity, the mirror-C-order constraint, or the project's own
pillars. Each has bitten someone before.

1. **Do not reorder emit statements in `spin-pangen`.** Byte identity depends on C's
   interleaving of `fd_tc`/`fd_th`/`fd_tt`/`fd_tm`/`fd_tb` writes. "Grouping related writes
   together" will silently reorder `pan.*` sections.
2. **Do not convert the `BIT`/`BYTE`/`SHORT`/`INT` type codes (`spin-sym/src/types.rs`) to an
   enum.** Their numeric values **are** the bit widths — C's deliberate trick — and the port
   relies on the arithmetic. The raw `i32` is the faithful choice.
3. **Do not "clean up" the doc comments to satisfy `clippy::doc_markdown` (327 warnings).** They
   quote C identifiers and `Src` paths by design; backticking them breaks the `grep`-ability that
   made §7.6's 22/22 audit possible.
4. **Do not "fix" the `cast_*` lints (≈256).** C's arithmetic is `int`; the truncation *is* the
   port. `spin-lexer/src/lib.rs:1172`'s `ValToken((int)nr, CONST)` wrap is a worked example.
5. **Do not "fix" B55 (`timeout` depth gate).** Matching `Src/sched.c:769-775` faithfully
   reproduces a C **hang**. Document it instead.
6. **Do not delete `walk.rs:5-8`'s stale comment (D1) without fixing B1.** Removing the note
   while the bug lives makes the bug invisible.
7. **Do not merge B42 and B43 (Phase 5.1/5.2) into one commit.** B42 shifts `Priority_Sum` and
   therefore every random trace; you must be able to attribute a `multi_seed_sim` move.
8. **Do not land B19 (4.1) or B1 (4.2) alongside anything else.** Highest regression surface in
   the document; each needs its own commit and its own adversarial review.
9. **Do not add a `bitflags` dependency for `ATOM`/`L_ATOM`/`D_ATOM`/`ENDSTATE`.** A plain
   newtype would be fine, but the churn/benefit ratio is poor next to Phases 1–5.
10. **Do not "optimise" `SymbolTable::lookup` (A8).** Measured at parity with the oracle; the
    `Vec` order is load-bearing for several ports.
11. **Do not attempt the yacc `error`-production recovery (B6b)** as part of the error-message
    work. It is a large, genuinely hard residual and deserves its own decision.
12. **Do not curve-fit to the 78 models.** If a branch exists because "the corpus has none",
    it is a hack by this project's own definition. §3 lists five comments that already read that
    way; do not add a sixth.
13. **Do not run the oracle from inside the repository.** `tools/oracle/spin-oracle` and
    `Src/spin` are tracked; run them from a scratch dir under `/tmp` with **absolute** model
    paths (which is also why B3 was invisible for so long).
14. **Do not run two `run-tests.sh` instances concurrently.** They compete for CPU *and* for the
    single oracle binary, and both results become meaningless.

## 8.10 Rollback story

* Every step is one commit with one finding, so `git revert <sha>` is the rollback, and the gate
  re-runs clean.
* The three risky steps (**1.1 B22**, **4.1 B19**, **4.2 B1**) each change output for a *class*
  of models. Before each, record the baseline: `cargo test -p spin-pangen --test corpus_gen`
  prints `gen corpus <artifact>: N/78 match` for all seven artifacts — paste those seven numbers
  into the commit message. A revert is correct iff those numbers return.
* For **4.1** and **4.2** specifically, also record `VERIFY_PAN=1`'s
  `verifier verdict-equivalence` count (78) and `SIM_SEEDS=…`'s per-seed totals. A byte change
  that keeps 78/78 × 7 but moves a verdict is a *worse* outcome than a visible byte diff.
* Phase 0 lanes are additive; if one proves too noisy, revert that lane alone — but do **not**
  revert 0a (reject-parity), which is the guard for all of Phase 3.

## 8.11 Suggested ordering at a glance

```
Phase 0  (M)   harness            ── do first, unblocks verification of everything else
Phase 1  (M-L) B22, N4, N1        ── the drop-in killers
Phase 2  (S)   B2 B5 B4 B3 B34 N7 N8   ── cheap, zero corpus surface, one series
Phase 3  (M)   B21b B21a B20 N10 N9 B18 ── reject parity (3.7 undeclared-var deferred → XL)
Phase 4  (L)   B19 then B1        ── separate commits, separate reviews
Phase 5  (M)   B42|B43|B44/B47|B48|B45|B49|B46  ── simulator default path
Phase 6  (S)   B53 B52 B50 B54 N2 ── one CLI commit
Phase 7  (M)   dedup + API + the §3 comment sweep
Phase 8  (M-L) Program struct, clippy sweep, parser error type (own milestone)
```

Deferred to their own milestones (do not inline them): **B21c undeclared-variable resolution**
(XL), **B6(a) parser error text** (L), **B6(b) yacc error recovery** (XL, may never be worth it).

---

# §9 NOT COVERED

Honest list of what this audit did **not** get to.

* **`spin-ltl` internals (3325 LOC).** Black-box tested only: 20 hand-written formulas through
  `spin -f`, all matching. The `tl_*.c` ports (`tl_trans.c` tableau, `tl_cache.c`, `tl_buchi.c`)
  were **not** read against the C. AUDIT-1's B58 (missing 2047-char bounds, `Src/tl_lex.c:76/129`)
  was not re-verified.
* **`spin-pp` (`-pp`, 471 LOC)** — not probed at all this round.
* **`spin-msc`** — 7 lines, `-c`/`-M` honestly rejected; nothing to audit.
* **`-S1`/`-S2` separate compilation** beyond re-reading B24's branch; no differential probing.
* **`-t` guided-trail replay** — B45/B46 were re-read but not re-probed (they need a real
  `pan` trail, which needs `VERIFY_TRAIL=1`).
* **`-i` interactive, `-J`, `-L`/`-e` product, `-O` old scope rules, `-o5/-o6/-o7`** — untouched.
* **Performance.** One measurement inherited from AUDIT-1 (29.7 ms vs 30.2 ms on `dtp.pml`); no
  new profiling.
* **Whether the `String::from_utf8(...).unwrap()` sites in the codegen can be reached** by a
  model with non-UTF-8 bytes in a `printf`/`c_code` string (§4.2). One probe would settle it.
* **A full clippy site-by-site triage.** §5.1 triages by *lint*, with counts; it does not list
  all 1472 sites.
* **The in-flight G09 work** (`for (i in struct.arrayfield)`) — uncommitted while this ran; N5
  and N10 must be re-checked against it.
* **Gate-level confirmation.** Per the coordinator's instruction I did **not** run
  `./run-tests.sh`; every number in §7.5 comes from `cargo fmt`/`cargo clippy` only, and no
  claim here is backed by a full-gate run.
