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
