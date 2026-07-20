# Phase 7 Sub-Plan — Simulator (`spin-sim`)

> Generated per the main plan's instruction ("Generate a sub-plan first … from
> `sched.c`, `run.c`, `mesg.c`, `dstep.c`, `guided.c`"). Differential target:
> `spin -n1 -u200 model.pml` stdout, **byte-for-byte**, over all 78 corpus
> models (goldens already captured in `tests/golden/<m>/sim.txt`).

## 0. Scope reality (read first)

The C simulator is a tree-walking interpreter, but it does **not** walk the raw
parse tree. It walks a flattened **control-flow graph** of `Element`/`Sequence`
nodes built by `flow.c`, and it stores variable values in the **symbol table**
(`sym.c`/`vars.c`). Two consequences:

1. **`(state N)` is `e->seqno`** (`flow.c:297` `m->seqno = Elcnt++;`, printed at
   `sched.c:1109`). `seqno` is a per-proctype element counter. 55/78 sim goldens
   print these (24 timeout, 28 depth-limit, 3 assertion). Matching them
   byte-for-byte is impossible without reproducing `flow.c`'s element creation
   order and merging exactly.
2. Variable reads/writes, channel typing, array sizing, and **mtype numbering**
   all come from the symbol table.

Therefore Phase 7 has two prerequisite subsystems that are currently stubs:
`spin-sym` (= the deferred **Phase 5**) and `spin-flow` (`flow.c`). Both are
**also** required by Phase 8 (pangen), so building them now is shared
infrastructure, not throwaway. This sub-plan folds them in as Stages A and B.

### Outcome distribution of the 78 sim goldens (scoping the output surface)
| Outcome | Count | Terminal output |
|---|---|---|
| Plain finish | 23 | printf output + `N process(es) created` |
| `timeout` | 24 | `timeout` + `#processes:` block + summary |
| depth-limit (`-u200`) | 28 | `-------------` / `depth-limit (-u200 steps) reached` + `#processes:` block |
| assertion violated | 3 | `spin: …Error: assertion violated` + failed-assert text + `#processes:` block |

The `#processes:` block (`wrapup`) is shared by 55/78: it forces `verbose|=32`,
prints `#processes: %d`, dumps globals (`\t\t<name> = <val>`) and queue contents
(`\t\tqueue %d (%s): [..]`), then one `p_talk` state line per live process, then
`%d process%s created`.

### Default-run invariants (`-n1 -u200`, everything else default)
- `verbose == 0` ⇒ **no per-step trace lines** during the run. Per-step trace is
  gated on `(verbose&4)||(verbose&32)`. The state lines we *do* see come only
  from `wrapup`'s forced `verbose|=32`.
- `-n1` ⇒ `Srand(1)`; the Park–Miller `Rand()` sequence is fully deterministic.
- `-u200` ⇒ `cutoff = 200`.
- printf/timeout/terminates output is routed through `dotag`, which prepends
  `"  "` + `(pid+1)×"    "` (4 spaces) unless `-T`. State/trace lines (`p_talk`)
  are **not** routed through `dotag` — they begin with `"%3d:\t"`.

## Decisions

- **D7.1 — Interpret a flow graph, not the AST directly.** Build `spin-flow`
  (`Element`/`Sequence`) from `spin-ast`, mirroring `flow.c` element ordering and
  `seqno`/`Seqno` assignment. The simulator's PC is an `Element` cursor. This is
  the only way to reproduce `(state N)`.
- **D7.2 — Symbol table is a real runtime store.** `spin-sym` holds typed,
  sized, scoped variables with `val[]` arrays (matching `sym.c`'s `Symbol.val`),
  so reads/writes and the globals dump match the oracle.
- **D7.3 — RNG ported bit-exactly and unit-tested in isolation first** (Stage D
  before any scheduling), since any divergence in the `Rand()` stream cascades
  into a totally different execution path.
- **D7.4 — Ratcheting corpus gate**, as in every prior phase: a
  `tests/corpus_sim.rs` test compares `spin_sim` output to `sim.txt` with a
  FLOOR that we raise as coverage grows; never let it regress.
- **D7.5 — Guided replay (`guided.c`, Step 7.6) is deferred.** It replays a
  `.trail` produced by the verifier (Phase 8); no trail goldens exist yet
  (Phase 0 captured only `-pp`, `-n1 -u200`, `-a`). Stage K is a placeholder to
  be filled once Phase 8 can emit trails. This does not block the Step 7.7 gate
  (which is random simulation only).

---

## Stage A — Symbol table & types (`spin-sym`, = Phase 5)

Ports `sym.c`, `vars.c`, `structs.c`. The runtime variable store.

### A.1 Symbol-table data model (Step 5.1)
`Scope` stack, `Symbol { name, type/width, nel (array len), val: Vec<i64>,
owner-proctype, init, mtype_name, ... }`. Nested-scope insert/lookup/shadowing
matching `sym.c`. Unit-test insert/lookup/shadow.

### A.2 mtype numbering (Step 5.2)
Port mtype declaration + numbering **exactly** (it appears in output via `%e`
and in globals/queue dumps). First mtype value = highest number counting down
(C convention). Unit-test multi-`mtype` models (`Examples/test_mtype.pml`).

### A.3 typedef / user structs (Step 5.3)
Field layout, nested refs (`a.b.c`), arrays of structs. TDD against
`grep -l typedef Examples/*.pml` (e.g. `for_example.pml`).

### A.4 Channel + variable typing (Step 5.4)
Channel message-field types, widths (`bit`/`byte`/`short`/`int`/`unsigned`/
`chan`/`mtype`), array bounds, masking of values to width on store. Unit-test
declarations.

### A.5 Name resolution over the AST (Step 5.5)
Resolve identifiers to symbols; emit the same "undeclared variable"/scope
diagnostics as the oracle (strings must match). Annotate the AST/flow graph.

**Gate A:** `cargo test -p spin-sym` green; mtype numbering verified against a
golden `spin -a` snippet (mtype appears in `pan.c`).

---

## Stage B — Flow graph (`spin-flow`, from `flow.c`)

Build `Element`/`Sequence` from the parsed body. The layer that yields
`(state N)`.

### B.1 Element/Sequence model
`Element { n: ast-stmt ref, seqno, Seqno, status: bitset (ATOM/L_ATOM/D_ATOM/
ENDSTATE/…), sub: Vec<Sequence> (if/do options), esc: Vec<Sequence> (unless),
nxt: next-in-order }`, `Sequence { frst, last, extent, minel, maxel }`. Mirror
`spin.h` `Element`/`Sequence`.

### B.2 Linear sequences + `seqno`/`Seqno` assignment
Walk a `Sequence` of steps; assign `seqno = Elcnt++` per proctype, `Seqno =
Unique++` globally, in `flow.c`'s order (`flow.c:295-298`). Unit-test the state
numbers for a simple proctype against the oracle (read `(state N)` out of a
golden sim or `spin -d`).

### B.3 Control flow: if / do / break / goto / label
`sub` option lists for `if`/`do`; `goto`/label fixups; `break` target; the
`silent_moves` no-op/`.`/GOTO skipping (`sched.c:387`). Unit-test branch
structure + state numbers.

### B.4 atomic / d_step / unless status bits
Set `ATOM`/`L_ATOM`/`D_ATOM` on elements inside `atomic{}`/`d_step{}`; build
`esc` escape sequences for `unless`; `huntstart`/`huntele` semantics. Mark
`ENDSTATE` on valid end states (terminal `}` / explicit `end` labels).

### B.5 Whole-corpus flow construction (no crash)
Build the flow graph for all 78 models without panicking; ratchet test.

**Gate B:** flow graph builds for 78/78; `seqno` for a hand-checked model
matches the oracle's `(state N)`.

---

## Stage C — Runtime state model (`spin-sim`, Step 7.1)

Process table (`RunList`: name, tn, pid, priority, pc: Element cursor, body
Sequence, provided clause, local symtab), global+local variable stores, channel
queues, `depth`, `nproc`, `nstop`, `Tval`, `Priority_Sum`. Unit-test state init
for a 2-proctype model (e.g. pids assigned, init proc created).

---

## Stage D — RNG (`run.c:32-43`, part of Step 7.3)

Park–Miller "minimal standard":
```
Seed = 16807*(Seed%127773) - 2836*(Seed/127773); if (Seed<=0) Seed += 2147483647;
```
`Srand(s) { Seed = s }`; `Rand()` returns the updated `Seed`. **Unit-test the
exact sequence for seed 1** (capture the first ~20 values from a tiny C harness
or by reasoning) before wiring anything. This is D7.3.

---

## Stage E — Expression & statement evaluation (`run.c`, Step 7.2)

`eval(Lextok)` big switch + `eval_sub(Element)`. TDD per kind.

### E.1 Expressions (`eval`)
Arithmetic/logical/bitwise/relational/ternary operators (run.c:374-405),
`CONST`, `NAME` (`getval`), `LEN`/`FULL`/`EMPTY`/`NFULL`/`NEMPTY`, `TIMEOUT`
(returns `Tval`), `ENABLED`, `PC_VAL`, `NONPROGRESS`, `EVAL`, remote var/label
(`'p'`/`'q'`). Division/modulo-by-zero → `fatal`. Unit-test each.

### E.2 Statements (effects)
`ASGN` (with width masking), `'c'` condition guard, `PRINT` (`interprint`),
`PRINTM`, `ASSERT` (failure path: `non_fatal("assertion violated")` + failed
assert text + `wrapup(1)`), `RUN` (`enable` — instantiate process), `'@'` stop,
`ELSE`, incr/decr. Unit-test each effect on the state model.

### E.3 `interprint` (printf) — byte-exact
Format walk: `\t`,`\n`,`%%`,`%c`,`%d`,`%e`(mtype name),`%o`,`%u`,`%x`; output via
`dotag` (so the `"  "`+indent prefix). Too-few-args / bad-cmd diagnostics. This
is the dominant output of the 23 plain-finish models. Unit-test against
`hello.pml`/`calculator.pml`/`for_example.pml`.

### E.4 `eval_sub` compound resolution
GOTO/UNLESS/atomic-open/`'.'` handling; if/do option selection with `k =
Rand()%j` (run.c:176); `LastStep` set for top-level statements; escape handling.

---

## Stage F — Channels (`mesg.c`, Step 7.4)

### F.1 Buffered send/recv (`a_snd`/`a_rcv`)
FIFO send/recv, poll (`n->val==2`), field copy, queue shift, width masking.
Param-count handling. Unit-test.

### F.2 Sorted send + random recv
`sa_snd` (sorted insert when `n->val`), random recv `try_slot` loop. Unit-test.

### F.3 Rendezvous (`s_snd` + `complete_rendez`)
`nslots==0` handshake: `s_snd` sets `qlen=1`, `complete_rendez` (sched.c:786)
finds a matching receiver (`Rand()%Priority_Sum` partner start, sched.c:800).
Unit-test a rendezvous pair (e.g. `calculator.pml` uses `[0]` chans).

### F.4 Predicates + errors
`qlen`/`qfull`/`q_is_sync`; uninitialized-chan errors
(`"Error: sending to an uninitialized chan\n"`, `"Error: receiving from an
uninitialized chan %s\n"`). Queue-dump format for `wrapup`
(`\t\tqueue %d (%s): [v1,v2]`).

---

## Stage G — Scheduler loop (`sched.c`, Step 7.3)

### G.1 `enable` (run) + `runnable` + process creation
`run proctype(args)` → new `RunList`; pid assignment; `nproc++`; "too many
processes (%d max)" at MAXP=255; init/active-proctype startup. Process-creation
lines are gated on `verbose&4` (suppressed at default), so default output shows
none — but the count feeds the final summary.

### G.2 `pickproc` — process selection
Default (new priority rules): `j = Rand()%(nproc-nstop)` (sched.c:441) then scan
forward for `x_can_run`. Classic weighted path (sched.c:461) behind
`old_priority_rules`. Single-proc shortcut (`nproc <= nstop+1`). Unit-test the
selection sequence for a known seed + 2 procs.

### G.3 `sched` main loop
`while (X_lst)`: lineno/context update; `-u` cutoff → `-------------` /
`depth-limit (-u%d steps) reached` + `break`; `depth++`; provided/priority
check; `eval_sub`; on success advance `pc`, atomic-continue logic
(sched.c:733-738); on block: d_step-blocks error / process termination (`'@'`,
`nstop++`) / `p_blocked` → timeout vs deadlock (`dotag "timeout\n"; Tval=1` vs
`break`). `pickproc` for next. Then `wrapup(0)`.

### G.4 Timeout vs deadlock distinction
All live procs blocked: if `Tval` already set & no stdin → break (deadlock);
else print `timeout` and set `Tval` (re-enables `timeout` guards next round).
This drives the 24 timeout goldens.

---

## Stage H — atomic / d_step (`dstep.c` semantics in sched/run, Step 7.5)

Atomicity is enforced in `sched`/`run` via `ATOM`/`L_ATOM`/`D_ATOM` status
bits, not by `dstep.c` (whose `putcode` is verifier-gen only). After a
successful step inside `ATOM|L_ATOM` and not crossing a process boundary,
`continue` without switching process (sched.c:733-738). Trace suppression inside
d_step (sched.c:708). Blocking in d_step → `non_fatal("stmnt in d_step blocks")`
(sched.c:742); rendezvous in d_step → `fatal("rv-attempt in d_step sequence")`.
TDD the atomicity boundary.

---

## Stage I — End-of-run output (`wrapup`/`dumpglobals`/`talk`/`p_talk`)

The shared terminal block for 55/78 models. Reproduce exactly:
- `wrapup` (sched.c:340): if `nproc != nstop` → `#processes: %d\n`
  (`nproc-nstop-Have_claim+Skip_claim`), then `dumpglobals()`, then `talk()` per
  remaining proc (forces `verbose|=32` so each prints its `p_talk` state line),
  then `%d process%s created\n` (`%s` = `"es"` if `nproc!=1`).
- `dumpglobals`: `\t\t<name> = <val>` per global scalar; queue contents
  `\t\tqueue %d (%s): [..]` per channel.
- `p_talk` state line: `%3d:\tproc %2d (%s:%d) %s:%d (state %d)` +
  ` <valid end state>` when `ENDSTATE`/`has_lab(e,2)`. Filename is the absolute
  model path (matches goldens, which embed `/home/dougct/Spin/...`).
- assertion path: `spin: %s:%d, Error: assertion violated` then
  `spin: text of failed assertion: assert(<expr>)` then the `#processes:` block.

⚠️ **Absolute-path note:** goldens embed `/home/dougct/Spin/Examples/...`. The
simulator must print the path it was invoked with (as the oracle does). The
`diff_all.sh sim` harness invokes with the same absolute path, so this matches
naturally; document it so a relocated repo regenerates goldens.

---

## Stage J — Differential gate (Step 7.7)

1. Wire `spin-cli`: bare `spin model.pml` and `spin -n<seed> -u<bound> model.pml`
   route to `spin-sim`.
2. `tests/corpus_sim.rs`: ratchet `spin_sim` output vs `sim.txt`, FLOOR raised as
   coverage grows (start at the count that passes after Stage I, target 78).
3. `bash tools/oracle/diff_all.sh target/release/spin sim` → drive toward
   ALL MATCH.
4. Commit: `[spin-rs] Step 7.7: simulator reaches oracle equivalence`.

Suggested ratchet milestones: plain-finish (23) → +timeout (47) →
+depth-limit (75) → +assertion (78).

---

## Stage K — Guided replay (`guided.c`, Step 7.6) — DEFERRED

`match_trail` replays `depth:proc:seqno` trail lines; control depths
`-1`(cycle)/`-2`(claim)/`-4`(merge)/`-5..-8`(permutation). Requires a `.trail`
from the verifier (Phase 8). Revisit after Phase 8 can emit one. Not on the
Step 7.7 random-sim gate.

---

## Batching (executing-plans skill)

Bite-sized TDD throughout; report between batches. Proposed batches:
1. **Stage A** (symbol table) — A.1–A.5, Gate A.
2. **Stage B** (flow graph) — B.1–B.5, Gate B.
3. **Stages C+D** (runtime model + RNG).
4. **Stage E** (eval/eval_sub + printf).
5. **Stage F** (channels).
6. **Stage G+H** (scheduler + atomic).
7. **Stage I+J** (output + corpus gate to 78/78).
8. **Stage K** deferred to post-Phase-8.
