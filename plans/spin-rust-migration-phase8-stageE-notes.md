# Stage E execution notes (reverse-engineered, ready to implement)

Captured while scoping Stage E. The transition tables (pan.t/pan.m/pan.b) plus the
pan.c **src tables (C9)** are one interlocked unit — they share counters and are
emitted interleaved, so they must be built **together**, per element. This is the
largest, most intricate part of Phase 8; there is **no shortcut** (the comment()
renderer, already built for gen.txt, is the only reusable piece).

## Emission order (the interleaving — `Src/pangen2.c` `gensrc`)

1. **gensrc prologue** (after the `Index` macro, already emitted by 8.6):
   - pan.t (`fd_tt`): `#ifdef PEG …` T_SRC/tr_2_src/putpeg block (517-535) →
     `void settable(void){ Trans *T; … trans = emalloc((nrRdy+1)*…);` (536-540).
   - pan.m (`fd_tm`): `#define rand pan_rand` … `switch (t->forw) {` + generic
     `case 0/1/2` (if-empty / goto-skip / else) (551-592).
   - pan.b (`fd_tb`): `switch (t->back) {` + `default` + `case 0` (598-600).
   - **`uniq = 3`** — the per-element forward/backward case counter (593).
2. **`for (p = ready; p; p = p->nxt) putproc(p)`** (602-604) — per proctype:
   - pan.h: `_nstates`/min/max/`_endstate` (already 8.4-pending) + extern decls.
   - pan.t: `trans[tn] = emalloc(maxel*…)` + per-element
     `trans[tn][seqno] = settr(Seqno, atom, st, forw, back, "txt", glob, tpe0, tpe1)`.
   - pan.m: per-element `case forw: // STATE … \n IfNotBlocked \n reached[tn][seqno]=1; \n <putstmnt> \n _m=3; goto P999;`.
   - pan.b: per-element `case back: // STATE … \n <undostmnt>`.
   - pan.c: `dumpsrc(maxel, tn)` → `src_lnN`/`src_fileN`/`reachedN`/`loopstateN`
     (C9 — algorithm already worked out; `reached` needs `putskip` from the walk).
3. **post-loop** (606+): pan.h extern src decls; pan.c `reached{nrRdy}[3] /*np_*/`,
   `src_all[]`, `flref[]`, `gencodetable` (`code_lookup`, invariant); pan.t np_
   demon (`tt_predef_np`) + closing `}` + the **`Tail`** template (settr/cpytr/
   retrans/imed/tagtable/dfs_table/crack/dot_crack/logval/dumpval/dumpranges,
   pangen2.h:512); pan.m np_ cases (`tm_predef_np`) + `#undef rand` + `}`; pan.b
   closing `}`.

## Key interdependency (D3): the `uniq` counter

`uniq` (starts at 3) is the forward/backward **case number**, shared across
pan.m (`case <forw>:`), pan.b (`case <back>:`), and the settr `forw`/`back` args in
pan.t. `doforward` (pangen2.c:1528) assigns `forw = uniq++` and emits the pan.m
case via `putstmnt`; `dobackward` (1581) assigns `back` (or 0 if `!any_undo`) and
emits the pan.b case via `undostmnt`. So the three files **cannot** be generated
independently — one walk emits all three (and the `Seqno`/`Elcnt` globals feed
settr's `t_id` and the dumpsrc seqno→line). `case_cache`/`put_el` (1680-1873) drive
merge-chain bodies.

## Component checklist (C anchors)

| Piece | C anchor | Notes |
|---|---|---|
| `putproc` frame | pangen2.c:967-1035 | per-proctype open: `/* PROC name */`, trans alloc, calls put_seq + dumpsrc |
| `put_seq`/`put_el`/`case_cache` | 1994-2089 / 1680-1873 | the element walker; `putsrc(e)` (2012) feeds C9 |
| `doforward` → `putstmnt` | 1528 / 2389-3315 | pan.m executable C — the giant `ntyp` switch (start: PRINT, `@`, ASGN, 'c', send/recv …) |
| `dobackward` → `undostmnt` | 1581 / pangen4.c:21-207 | pan.b undo (`p_restor`, bup restores) |
| `settr` text + `comment` | settr fmt 2021-2068; comment **done** (`comment.rs`) | the `"txt"` field reuses comwork (in_settr mode tweaks string escaping) |
| `tpe0`/`tpe1` (the settr type tags) | `typ_seq`/`Tpe`/`cnt_seq` 1033-1164 | e.g. hello: printf→2, `@`→3500 (=7·DELTA, ALPHA_F) |
| `I_GLOB` (settr `glob`) | CHECK2/I_GLOB classification | 0 for local-only transitions |
| np_ demon | `tt_predef_np` (pan.t), `tm_predef_np` (pan.m) | fixed modulo nrRdy: t_id 9997/9998/9999, `_NP_`/`_T5`/`_T2` |
| `Tail` template | pangen2.h:512 (register via the template tool) | ~700 lines, fixed; the bulk of pan.t |
| `dumpsrc` (C9) | pangen3.c:163-257 | algorithm worked out; `reached`←`putskip` (1193,1904,1910,1926,2034,3293) |

## Recommended sub-batch order

1. **8.F0** minimal merge-annotation side-table (no-op on hello/p95.1; D7b
   pathfinder short-circuit). Land *with* its first consumer (the walker) to avoid
   dead code.
2. **8.E0 + hello**: walker scaffold + `putstmnt`(PRINT, `@`/Stop) +
   `undostmnt`(`@`) + settr + `typ_seq`(the few classes hello needs) + np_ demon +
   `Tail` + `dumpsrc`(C9) → **hello pan.t/pan.m/pan.b/pan.c all byte-exact**. This is
   the first real milestone (one model, all files).
3. **8.E1-E7** on ex_1a/ex_4 (CONST/NAME/arith/ASGN/'c'/ELSE/assert/goto/do), each
   adding one `putstmnt`/`undostmnt`/`typ_seq` kind, diffing pan.t/m/b.
4. then send/recv (E10-E12, calculator), atomic/d_step (E14), settr tpe/glob
   (E16), event-trace (E17), and the full merger (8.F1/F2).

## Gating

A new `pant_section.rs` (mirroring panh_section/panc_section): once the walker
emits a full pan.t/pan.m/pan.b for a model, compare byte-exact (these files are
*not* prefixes — they're whole-file). Ratchet `corpus_gen.rs` `FLOOR_PAN_T/M/B`
from 0 as models pass, starting with hello.

---

## hello walker — exact byte spec (fully derived; ready to code)

Verified by reading every renderer. `putproc(p)` for `:init:` (tn=0, maxel=3,
nr_rdy=1) emits, in order:

**pan.t** (fd_tt), prologue already known (PEG block + `void settable(void){…` +
`trans = emalloc((nr_rdy+1)*sizeof(Trans **))`):
- `\n\t/* proctype 0: :init: */\n\n\ttrans[0] = (Trans **) emalloc(3*sizeof(Trans *));\n\n`
- per element via `put_el`→`case_cache` (non-merge, non-cache path):
  - printf: `\ttrans[0][1]\t= settr(0,0,2,3,0,"printf('passed first test!\\n')", 0, 2, 0);\n`
  - end @: `\ttrans[0][2]\t= settr(1,0,0,4,4,"-end-", 0, 3500, 0);\n`
- np_ demon (`tt_predef_np`): the fixed `/* np_ demon: */ … settr(9997…)/9998/9999`
  block (uses `_NP_`/`_T5`/`_T2` symbols — no fd_th `#define` needed for pan.t).
- `}\n\n` then `ntimes(fd_tt,0,1,TAIL)`.

settr args = `settr(Seqno, atom&ATOM, st(=next seqno or 0), forw(=uniq), back, "comment", glob, tpe0, tpe1)`:
- `Seqno` = `Element.global`; `st` = `nxt? flow.el(nxt).seqno : 0`.
- `forw` = `uniq` (starts 3; `case_cache` does `uniq++` when emitting the pan.m case).
- `back` = `bupcase` (0 if `!any_undo` and no dead-bups, else = forw).
- `comment` = `comment_node(node, in_settr=1)` (printf→`printf('…\\n')`, @→`-end-`).
- `glob` = `(status&I_GLOB)?1:has_global(node)` (0 for hello).
- `tpe0,tpe1` = `Tpe(node)` since put_seq Tt0=2: `valTpe` → default 2, `@`→7·DELTA=3500.

**pan.m** (fd_tm): prologue (`#define rand…switch(t->forw){` + generic case 0/1/2,
`uniq=3`) already known; then `\n\t\t /* PROC :init: */\n`; per element
(`case_cache`): `\tcase <forw>: // STATE <seqno> - <file>:<ln> - [<comment_node(0)>] (0:0:<nr_bup> - 1)\n\t\t` + (not 'r'/claim) `IfNotBlocked\n\t\t` + `reached[0][<seqno>] = 1;\n\t\t` + `<putstmnt(node)>;\n\t\t` + `_m = <getweight>; goto P999; /* <YZcnt> */\n`. Then `tm_predef_np` (`case _T5/_T2`) + `#undef rand\n\t}\n\n`.
- `putstmnt(PRINT)` = `Printf(<raw quoted fmt>)`; `putstmnt(@)` = `if (!delproc(1, II)) continue` (Bailout, GenCode off). `getweight` = 3 for both (default).

**pan.b** (fd_tb): prologue (`switch(t->back){…case 0: goto R999;`); then
`\n\t\t /* PROC :init: */\n`; per element `case_cache` tail:
- printf (no undo, `dobackward` returns 0): `;\n\t\t` + `;` + `\n\t\t`.
- end @ (`dobackward` emits): `\n\tcase 4: // STATE 2\n\t\t` + `;\n\t\t` + `undostmnt(@)`=`p_restor(II);\n\t\t` + then `;\n\t\t` + `;` + `\n\t\t` + `goto R999;\n`.
- close: `\t}\n\n`.

**8.F0 merge side-table:** a `MergeFacts` keyed by `ElId` with `merge_in`/
`merge_start`/`merge`/`merge_mark`. No-op for hello: `merge_in=1` (reachable),
others 0. The walker reads it; `case_cache` line 1690 treats `merge_in==0` (with
merger on) as unreachable. Honor D7b (pathfinder `has_provided`→merger=0).

**Helpers to port (hello subset; grow later):** `valTpe` (@→3500/default 2),
`getweight` (default 3), `nr_bup` (→0), `has_global` (→0), `any_undo`(@→true),
`Bailout` (GenCode off → `continue`). `comment_node` extends `comment.rs::comwork`
to statement/element nodes (PRINT, `@`, `.`/GOTO/BREAK, ASGN, send/recv…).
`putstmnt` is the NEW pan.m executable-C renderer (separate from comment).

**Safety for non-hello models:** the walker must **bail to empty** pan.t/m/b on any
unsupported element kind (never panic — `corpus_gen` unwraps `generate` over all 78);
`FLOOR_PAN_T/M/B` stay 0 until each model passes. Register `TAIL` only together with
this consumer (else dead-code fails clippy).

---

## Stage E reach WITHOUT the merger (finding, 2026-06-24)

~15 corpus models have **contiguous** pan.m STATE numbering (no merge renumbering),
so the no-op 8.F0 merge pass suffices to byte-match them — Stage E can reach all of
these before 8.F1/8.F2 are needed (correcting the earlier "only hello/p95.1"):
`hello, p94, p95.1, p95.2, p96.1, p96.2, p97.1, p97.2, p99, p101, p116, p117, p320,
peterson, rtos1` (heuristic: unique STATE set == 1..max; multi-proctype ones need
spot-checking). So 8.E1+ statement kinds **do** grow coverage now.

## 8.E1 — the non-terse `putstmnt` expr renderer (the next foundation)

The next models need `ASGN`, `'c'` guards, and `RUN`. Their pan.m `putstmnt` output
is **executable C with runtime refs** — `now.<g>` / `((Pn *)_this)-><l>` — i.e. the
NON-terse branch of `putname` (`pangen2.c:3331`, the `if (!terse …)` block I skipped
for `comment()`). That renderer (`putstmnt`, `pangen2.c:2389-3315`) is the 8.E1
foundation; `comment_node` already covers the human-readable side.

Concrete next targets (simplest contiguous, from their goldens):
- **p96.1 / p94**: `'c'` guard `(state == 1)` → comment `((state==1))`, putstmnt
  `if (!((now.state==1))) continue`; `ASGN` `state = state+1` → bup +
  `now.state = (now.state+1)` + `undostmnt` restore from `trpt->bup.oval`; `RUN`
  `run A()` → comment `(run A())`, putstmnt `addproc(...)`.
- ASGN needs `nr_bup`=1 + the `(trpt+1)->bup.oval = now.x;` doforward backup
  (pangen2.c:1537-1577 / 3139-3189) and the `undostmnt` ASGN restore (pangen4.c).
- `'c'` guard: `IfNotBlocked` is suppressed for some; check `if (!(cond)) continue`
  shape per put_el's generic vs non-generic routing (`'c'` with const 1 → generic
  case 1; otherwise non_generic).

Order: 8.E1 (CONST/NAME/`now.`-refs + `'c'`), 8.E3 (ASGN+bup+undo), then RUN
(needs genaddproc/addproc, larger). Target p96.1/p94/p95.2 first.

---

## CORRECTION (2026-06-24): the "15 contiguous" finding was wrong

The heuristic counted the unique STATE set *across* proctypes, so it missed
per-proctype gaps caused by merging. Re-checked against the actual pan.m bodies:

- **p95.2/p94/p96.1 ARE merged.** A `(cond) -> stmt` proctype merges the `'c'`
  guard with the following ASGN into ONE case (`p95.2` case 5: `[((state==1))]
  (3:0:3 - 1)` then inline `/* merge: state = set(0, 2, 3) */`), with data-flow
  `dead 1/2: state` + `grab_ints(3)`/`bup.ovals[]`. STATE 2 is merged away.
- **Only `hello` and `p95.1` are truly no-merge** (single real statement per
  proctype) — the plan was right; `corpus_gen` confirms pan.t/m/b = 2/78.

**Implication:** 8.E1/8.E3 are necessary RENDERERS but **cannot grow the corpus
count without 8.F1/8.F2** (the FSM merger + `ana_src` data-flow). Any model using
`(cond) -> stmt` (almost all of them) merges. So coverage growth past 2 is gated on
the merger, the highest-risk component.

Additionally, the non-terse `putstmnt` (8.E1) needs **spin-sym integration**: it
classifies each var ref as global (`now.x`) vs local (`((Pn *)_this)->x`) and emits
the `(int)`/width casts + `Index(...)` bound checks (`putname` non-terse branch,
pangen2.c:3331-3460). So 8.E1 pulls in the symbol table.

**Revised next batch (one focused effort, fresh context):** 8.E1 putstmnt
expr-renderer (+ spin-sym var classification) → 8.E3 ASGN bup/undo + 8.F1 data-flow
(`dead`/`use`) → 8.F2 merger, validated together on p95.2/p94/p96.1 (the smallest
merged models). Until then, 8.E1/E3 renderers can only be unit-tested against
golden fragments, not whole models.

## DONE (2026-06-24): 8.E1 + 8.E3 renderers — standalone, unit-tested (option 2)

`crates/spin-pangen/src/putstmnt.rs` — the executable-C renderer (`PutCtx`),
distinct from terse `comwork`. Implemented, wired into the `pant.rs` walker
(delegation), unit-tested against p95.2 golden *fragments*. **Corpus unchanged at
pan.t/m/b = 2/78** (node_supported left at printf-no-arg | `@`, so the new arms are
exercised only by the unit tests — they are statically reachable from the walker's
`stmt`/`undostmnt` calls, so no dead-code).

Covered (C anchors in `Src/pangen2.c` / `pangen4.c`):
- `putname` (3331) non-terse: `now.x` (global) vs `((Pn *)_this)->x` (local, via
  `spin_sym::lookup`), `((int)…)` read cast iff `Sym_typ < SHORT` & `!nocast`,
  const-index `[k]` vs `[ Index(idx, nel) ]`, `.field` recursion, `hidden`/`_`.
- `putstmnt` expr switch: CONST (`%d` as i32), mtype const → number, NAME, `cat1`
  binary `(L op R)` (shares `comment::binop`), `cat3` unary ` !(x)`/` -(x)`/` ~(x)`,
  `?:`, `timeout`→`((trpt->tau)&1)`, `np_`, `enabled`/`pc_value`/`get_priority`.
  Channel ops / `run` / remote → `unreachable!` (walker bails; land with E10+/RUN).
- `'c'` guard → `if (!(<expr>))\n\t\t\tcontinue`; `else`; simple (multi_oval==0)
  `ASGN` = `bup.oval` backup + `lvalue = rvalue` + `VAR_RANGES logval("ctx:name", …)`;
  `printf` (now via the renderer).
- `undostmnt` ASGN → `<lvalue> = trpt->bup.oval`; `comment_node` extended with the
  `'c'` double-paren (`((state==1))`), ASGN (`state = set`), run-guard
  (`(run A(1,3))`) forms; `any_undo` extended for ASGN.

Pinned fragments (from `tests/golden/p95.2.pml/`): guard
`if (!((((int)((P0 *)_this)->state)==1)))`, asgn core
`((P0 *)_this)->state = ((P0 *)_this)->set`, read-cast `((int)((P0 *)_this)->state)`,
logval `logval("A:state", …)`, settr txts `((state==1))`/`state = set`/`(run A(1,3))`.

## DONE (2026-06-24): 8.G1 — non-merger Stage E completion (corpus 2 → 5)

**KEY FINDING (corrects the earlier note again):** `(cond) -> stmt` chains over
**global** variables do **NOT** merge — `eligible`/`canfill_in` reject statements
where `has_global` is true, and `FSM_ANA` skips globals (`!u->var->context`). So
**p94 / p96.1 / p96.2** (global `state`/`bool`s) emit as **separate** cases (verified
in their goldens: `(0:0:0 - 1)` / `(0:0:1 - 1)`, `merge_start = merge = 0`, no `dead`
lines). Only chains over **local** vars/params merge — so far just **p95.2** (params
`state`/`set`). The merger is therefore NOT the gate to the next coverage; finishing
Stage E's non-merger machinery is, and it is the merger's shared prerequisite.

Landed (`crates/spin-pangen/src/globals.rs` + walker wiring):
- `has_global` (pangen2.c:2267) → the `settr` `g` flag (was hardcoded 0). NAME
  global iff resolved `context==None`; binary/asgn/'c'→recurse; enabled/timeout/
  pc_value/get_priority/np_→1; `@`/const→0; RUN→`proc_is_safe`==0 (vestigial
  `unsafe`, only set for global-referencing local inits — unexercised).
- `ProcMeta`: `fproc(name)` (decl index) + `Npars` (max param count) for `run`.
- `putstmnt` RUN → `addproc(II, prio, fproc, args…, 0-pad to Npars)`; `undostmnt`
  `'c'`→`check_proc` (`;\n\t\tdelproc(0, now._nr_pr-1)` per `run`).
- `nr_bup(ASGN)=1`; `any_undo` += `'c'`-with-run; `node_supported` widened to
  leaf statements whose sub-exprs the renderer handles (branches/atomic/goto/chan
  still bail).

**FLOOR_PAN_T/M/B raised 2 → 5** (hello, p94, p95.1, p96.1, p96.2). pan.p 78,
gen.txt 77, all green; clippy/fmt clean.

## DONE (2026-06-24): 8.F1 — the merge/dead analysis (`fsm.rs`, pangen5.c port)

`crates/spin-pangen/src/fsm.rs` ports `ana_src`: `ana_seq`/`FSM_EDGE`/`ana_stmnt`/
`ana_var` build a per-proctype FSM over state numbers with per-edge read/write
`Val[]`; `FSM_ANA` is the dead-var dataflow (`FSM_DFS` + `good_dead`) → per-element
`dead` (special 1/2); `FSM_MERGER` (+ `eligible`/`canfill_in`/`build_step`) →
`merge`/`merge_start`/`merge_single`/`merge_in`. `ana_src` forces the start state's
`merge_in = 1`. Runs dataflow always + merger iff `merger` (off with `provided`, D7b).

Replaced the no-op `merge.rs`; the walker now consumes the **real** facts. The 5
passing non-merged models are unchanged (their `merge`/`merge_start` are 0, `dead`
empty, `merge_in`=1 — identical to the no-op), so **corpus stays 5/78** (no
regression). `merge_single`/`dead` are computed but not yet consumed by the walker
(`#[allow(dead_code)]` until 8.F2). 3 unit tests pin: p95.2 (guard
`merge_start=3`,`dead=[state:1]`; asgn `merge_single=3`,`dead=[state:2]`; `set`
dropped), p94 (global → no merge, no dead), provided → merger off.

Scope/limitations (unexercised by in-scope merge models): multi-edge states
(branches), escapes, `has_lab`/`CHECK2` (labels/remote refs), struct-field symbol
identity in `ana_var` — all noted in the module docs.

## DONE (2026-06-24): 8.F2 — merge-chain emission (walker). **pan.t/m/b 5 → 6**

`pant.rs` `case_cache` rewritten to consume the `fsm.rs` facts:
- merged backup state (`multi_oval`/`multi_needed`/`multi_undo`) moved into `PutCtx`
  (shared by the ASGN renderer and the walker's dead loop): `begin_case`,
  `check_needed` (`grab_ints(nrhops)`), `bup_target` (`bup.ovals[i]`/`bup.oval`),
  `bup_restore_suffix` (` = trpt->bup.ovals[i]`), `name_ref`.
- `doforward` = `putstmnt` + the dead-var loop (`/* dead N: var */`, special-1 backup
  + zero, special-2 zero), tracking `YZ`/`CnT` in a per-case `Bup`.
- merge loop: walk `merge_start`/`merge` via `nxt`/`goto`, `/* merge: … (m,seq,tgt) */`
  + `reached[][]` + `doforward(f)`, bump `merge_mark` (a `HashMap<ElId,i32>` so the
  merged-away step becomes a `settr(0,0,0,0,0,…)` stub when its own `put_el` runs).
- `lastfirst` + `dobackward` emit the chain's undo (reversed), `CnT` LIFO restores
  from `YZ`, `ungrab_ints`, the merged pan.b `case`.
- `nrhops`/`nr_bup(dead)` → merged header `(start:merge:nrbup - in)`; `put_el` settr
  `j` = `merge_start`/`merge`/`a` + the `/* m: a -> start,merge */ reached%d[]` tail.

**p95.2 byte-exact** end-to-end (the local-var merge: guard dead-1 `state`, merged
asgn dead-2 `state`, `grab_ints(3)`, header `(3:0:3 - 1)`, `bup.ovals[0/1]`,
reversed restores). The 5 non-merged models unchanged. `FLOOR_PAN_T/M/B` 5 → 6.
23 lib tests + corpus/section/template gates green; clippy/fmt clean.

## NEXT (Stage E remainder, toward more models)

Branch routing (`if`/`do` → multi-edge `put_seq`, the generic `case 0/1/2` paths,
`putskip`), `goto`/`.`/`break` generic routing, `atomic`/`d_step` (`put_sub`),
channel send/recv (E10-E12), then `ccache` (duplicate-case sharing) and the pan.c
C9 src tables (8.8/8.7) which the walker's `putsrc`/`reached` feed.
