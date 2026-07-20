# Phase 8 remote-label refs (8.E13) review — adversarial correctness + faithfulness

Reviewer pass over the four commits on `spin-rs-migration`:

- `0212e63` 8.E13a: characterization tests for builtin expr renderers
  (timeout/np_/enabled/pc_value/get_priority) — tests only, no generation change.
- `772cd38` expose per-proctype label→ElId map in `spin-flow` `ProcEntry.labels`.
- `ef4acb5` 8.E13b: remote label refs `proc[i]@label` — the main change.
- `30444ad` floor raise pan.t 52→53, pan.b 56→60.

Method: read C's `rem_lab` (main.c:1420), `putremote` (pangen2.c:3461), the `'p'`/`'q'`
cases (pangen2.c:3238-3247), `has_global` (pangen2.c:2266-2325), `remotelab`
(sched.c:1119) + `find_lab` (flow.c:777), and the grammar (spin.y:866-871). Drove the
frozen C oracle (`Src/spin -a`, Spin 6.5.2) on hand-built adversarial models in a
`mktemp -d` scratch dir and byte-compared exec/terse/gen.txt against `spin_pangen::
generate` via throwaway harnesses (since deleted). Ran the full `spin-pangen`,
`spin-flow`, `spin-sim`, `spin-sym` suites (all green) and the corpus ratchet
(pan.t 53/78, pan.b 60/78 — matches the raised floors). Independent second opinion
from gpt-5.5 via `codex exec -m gpt-5.5` — REACHABLE, corroborated (verdict below).
`Src/` verified clean; working tree clean (only the pre-existing plan status update);
no stray `pan.*`/`.pml`/`zz_*.rs`.

The change: parse-time-style decomposition of `proc[i]@label` into
`Bin(Eq, RemotePc, RemoteLabelNum)` on the LOWERED program (a new `remote.rs` pass,
run post-`lower_ltl`, pre-flow-build), so `ElNode`s carry the decomposed expr the
settr/pan.m renderers need, while `gen.txt` echoes the ORIGINAL program (keeps `@`).
Two new `spin-ast` `Expr` variants (`RemotePc`, `RemoteLabelNum`); `ProcMeta::find_lab`
resolves `(proctype,label)→seqno` from `ProcEntry.labels`; the `Bin(Eq)` arms already
render the decomposed halves.

---

## Area 1 — Rendering faithfulness (exec / terse / gen.txt) — VERDICT: FAITHFUL (byte-exact)

All three render forms are byte-exact against the oracle, for both the pid-indexed and
no-pid forms, for shallow and deep labels, and for `ltl {}` vs guard contexts.

Oracle evidence (`Src/spin -a`):

| form | exec (pan.m guard) | terse (settr comment) |
|---|---|---|
| `p[0]@L` (pid, L=seqno 1)  | `(((int)((P0 *)Pptr(BASE+0))->_p)==1)` | `((p[0]._p==L))` |
| `p@L` (no pid, run)        | `(((int)((P0 *)Pptr(f_pid(0)))->_p)==1)` | `((p._p==L))` |
| `p[0]@DEEP` (seqno 3)      | `(((int)((P0 *)Pptr(BASE+0))->_p)==3)` | `((p[0]._p==DEEP))` |

The Rust harness produced **byte-identical** exec + terse lines for all three. Verified:
- The `((int)` cast is always present (`_p` is a `uchar`, `Sym_typ < SHORT` in `putremote`).
- `BASE+` literal for the pid case, `f_pid(<fp>)` for the no-pid case — matching `putremote`.
- Paren nesting matches: the `Bin(Eq)` arm wraps the whole predicate `(...==<seqno>)`.
- `<seqno>` is the label's **per-proctype element seqno** (DEEP=3 deep inside nested
  `if`/`do`, confirmed by `spin -p`), i.e. C's `l->e->seqno` via `remotelab`.
- **`gen.txt` keeps the source `@` form** (`p[0]@CS`), byte-verified against the LTL echo —
  the two-form separation is correct by construction (the pass only rewrites the `lowered`
  copy; `generate()` echoes the original `program`).

**`BASE` is not a Have_claim hazard.** `BASE` is a C-preprocessor macro (`#define BASE 1`
under `VERI` / never-claim present, else `0`; pangen3.h:12-16). Emitting the literal
`BASE+` text is exactly faithful — the never-claim pid offset is resolved by the C
preprocessor at pan.c compile time, so the Rust correctly does **not** add a `+1`/`Have_claim`
adjustment itself. codex corroborated (Q1: faithful).

Committed tests (`remote_pc_and_labelnum_render_executable`, `comwork_decomposed_remote_label`)
lock the pid/no-pid exec halves, the label-number, the full EQ, and the terse form —
all oracle-confirmed.

## Area 2 — Corpus behavior (winners byte-exact; bailers correctly bail) — VERDICT: SOUND

Corpus ratchet (real `corpus_gen` test): **pan.t 53/78, pan.b 60/78** — exactly the raised
floors. Per-model check against golden fixtures:

| model | pan.t | pan.m | pan.b | gen.txt | note |
|---|---|---|---|---|---|
| bakery    | **Y** | n | **Y** | Y | remote transition also has `mutex==1` (global) → its I_GLOB is 1 anyway |
| ex_3a     | n | n | **Y** | Y | pan.b counted; pan.t diverges (I_GLOB, see Area 4) |
| petersonN | n | n | **Y** | Y | pan.b counted |
| zune      | n | n | **Y** | Y | pan.b counted |
| train / mobile1 / mobile2 / p123 | n | n | n | Y | still bail on other features (correct) |

The floor accounting is honest: pan.t counts only bakery (whose remote transition already
carries another global, dodging the I_GLOB gap in Area 4); pan.b counts all four (the undo
file has no I_GLOB field). The four bailers remain fully divergent as claimed.

## Area 3 — Decomposition pass & two-form handling — VERDICT: CORRECT design, coverage gaps are SAFE-BAIL

The decompose-at-lowering choice is a faithful analogue of C's parse-time `rem_lab`, and
the two-form split (`@` in gen.txt, `._p==` in codegen) is clean — no position was found
where the wrong form leaks into a matching output. Confirmed:

- **Decomposing only Proc/Init/Never bodies (not Decl inits / `provided`) is correct.**
  Oracle-tested: a remote ref in a `provided` clause is **rejected by C** ("invalid PROVIDED
  clause"), and global Decl initializers run at startup before any label is reachable. So
  there is nothing to decompose there. (codex flagged `provided` as a risk — this review's
  oracle test shows C forbids it, so the concern is moot.)
- **Coverage gaps are safe-bail, not miscompiles.** `decompose_stmt`/`decompose_expr` use
  `_ => {}` catch-alls and do **not** recurse into varref index positions (`a[p[0]@L]`),
  assignment LHS indices, `++`/`--`, or send/recv channel indices. A `RemoteLabel` surviving
  in such a position is caught by `expr_supported(RemoteLabel) == false` → the walker **bails
  that node**. Empirically verified on `a[(p[0]@L)]==0`: the Rust omits the transition
  entirely (`_p)==1` appears nowhere in pan.m) — it does **not** crash and does **not** emit
  wrong bytes. The `unreachable!` in `putstmnt` is genuinely unreachable (the gate fires first).
  These positions are all semantically absurd for a remote *label* (it is a state number, not
  an index/lvalue), so the gap is theoretical; it is a coverage limitation, not a bug.

## Area 4 — has_global / I_GLOB NOT updated for the new variants — VERDICT: REAL FAITHFULNESS GAP (latent)

**This is the substantive finding.** C's `has_global` (pangen2.c:2320) has
`case 'p': case 'q': ... return 1;` — a remote reference is **unconditionally global**. The
Rust `has_global_expr` (globals.rs:344) reaches the catch-all `_ => false` for `RemotePc`
and `RemoteLabelNum`, so a decomposed remote ref reports **not global**. That feeds `settr`'s
7th field `(s->frst->status & I_GLOB) ? 1 : 0` (pangen2.c:1249).

Reproduced against the oracle on a minimal model whose only global content is the remote ref
(`(p[0]@L) -> x=2`):

```
RUST: trans[1][1] = settr(3,0,2,3,0,"((p[0]._p==L))", 0, 2, 0);
ORAC: trans[1][1] = settr(3,0,2,3,0,"((p[0]._p==L))", 1, 2, 0);
                                                        ^ I_GLOB
```

A plain `(x==9)` guard renders `I_GLOB=1` correctly in BOTH (control test: pan.t match=true),
so the divergence is specifically the remote ref failing to mark the transition global.

**Why not caught today:** the plan (line 143) itself notes *"I_GLOB reduces to has_global
(remote refs gated until 8.E13)"* — written before this step. Now that 8.E13 un-gated remote
refs, that arm is stale. It doesn't break the corpus floor because bakery's remote transition
also reads `mutex` (global anyway) and ex_3a/petersonN/zune only count pan.b (no I_GLOB field).
But it is a real, reproducible divergence from C: any model with a remote-only-global
transition gets `I_GLOB=0` instead of `1`. It fails safe (diverges, never false-matches — the
oracle byte is `1`, the Rust byte is `0`), but the bytes are wrong. codex independently ranked
this the **#1** gap and warned it can affect POR/merge classification, not just comments.

## Area 5 — find_lab / label-map correctness — VERDICT: MOSTLY CORRECT, one error-path gap

- **The map captures the right element.** `ProcEntry.labels` maps a user label to the element
  it marks (build.rs:581, `has_lab`+`ENDSTATE` set), and `find_lab` returns `g.el(elid).seqno`
  — matching C's `l->e->seqno`. Oracle-confirmed: DEEP→3, L→1. The `remote_labels` skip-state
  insertion (build.rs:562) keeps a label-on-goto observable, matching C's `fix_dest`.
- **Break-target `:bN` pollution is benign.** The same `HashMap` also receives synthetic
  `:b0`/`:b1` break labels (build.rs:706). These cannot collide with a real `@label` lookup:
  `:bN` starts with `:`, an illegal Promela identifier, so no `proc[i]@label` can name one.
  (C's `labtab` likewise contains break labels; harmless.)
- **`unwrap_or(0)` masks C's fatal (error-path gap).** C's `remotelab` **fatals** on an unknown
  label ("unknown labelname: NOSUCH") and on a label referenced **inside a d_step**. The Rust
  `find_lab` returns `0` silently. Reproduced: `(p[0]@NOSUCH)` compiles to `((...->_p)==0)` in
  the Rust (a plausible-but-wrong guard against state 0) while C rejects the model. The code
  comment acknowledges this ("0 if unknown; C fatals; every corpus remote ref resolves"), so
  it is not a corpus problem, but it drops a real C mechanism (an invalid model silently
  miscompiles instead of erroring). The d_step-remote-ref fatal is also not reproduced — moot
  today because the walker bails on d_step entirely, but it must return with 8.E14.
- **Block-scoped duplicate labels (theoretical).** C's `find_lab` keeps candidates and applies
  a block-scope tiebreak; the Rust `(proctype,label)→seqno` map is last-wins. Promela forbids
  duplicate labels in the same proctype scope, so this only bites block-scoped shadowing — no
  corpus model exercises it, and it is a rare construct. Flagged as a low-severity gap.

## Area 6 — Cross-crate match arms — VERDICT: CORRECT

- **spin-flow** (`collect_expr_remote_labels`, build.rs): both new variants handled —
  `RemoteLabelNum` inserts the label (keeps goto-fixup visibility), `RemotePc` recurses the
  index. Correct.
- **spin-pangen** `walk.rs` (`RemoteLabel|RemotePc` recurse index; `RemoteLabelNum` leaf),
  `globals.rs` `reads_expr` (index reads recursed; label-number reads nothing — correct, it's
  a compile-time constant), `comment.rs` terse (verified byte-exact), `pant.rs` gate
  (`RemotePc => index renderable`, `RemoteLabelNum => true`, undecomposed `RemoteLabel => false`)
  — all correct. Note: `globals.rs` `has_global_expr` is the ONE arm that is wrong (Area 4).
- **spin-sim** `render_expr` arms are total and their "unreachable in practice" claim holds —
  the decomposed variants exist only in `spin_pangen`'s `lowered` copy, never in the program
  `spin-sim` runs. `state.rs` `expr_has_priority` falls to `_ => false` for the new variants;
  harmless (never reached), though slightly asymmetric vs the `RemoteLabel` arm that recurses
  its index. codex's "sim arms unreachable" agreed.
- **spin-sym** does not pattern-match `Expr` internals at all, so nothing to update; the diff's
  "sym never sees them" claim is trivially true.

## Area 7 — Simplicity / hacks — VERDICT: CLEAN (no hacks)

The two-form handling is a faithful C-literal decomposition, not a corpus fit: the same
`EQ('p', 'q')` tree C builds in `rem_lab`, rendered by the pre-existing `Bin(Eq)` arms.
No dead code. The one blemish is `unwrap_or(0)` (Area 5) — it does mask a real C error, but
it is documented and does not affect any valid model. No corpus-only match was found: bakery's
pan.t win is genuine (its remote transition carries another global), and pan.b wins ride on
the I_GLOB-free undo file.

---

## Summary verdicts

| Area | Verdict | Note |
|---|---|---|
| 1. Render faithfulness (exec/terse/gen.txt) | FAITHFUL | byte-exact pid/no-pid/deep; `((int)`, `BASE+`, `f_pid`, seqno all correct; gen.txt keeps `@` |
| 2. Corpus behavior | SOUND | ratchet 53/78 pan.t, 60/78 pan.b; winners byte-exact, bailers correctly bail |
| 3. Decomposition pass + two-form | CORRECT (safe-bail gaps) | Proc/Init/Never-only is right; missed positions bail (no crash/miscompile); `unreachable!` truly unreachable |
| 4. has_global / I_GLOB | **REAL GAP (latent)** | C returns 1 for `'p'`/`'q'`; Rust `_ => false` → `I_GLOB=0` for remote-only-global transitions. Fails safe (diverges, never false-matches) but wrong bytes |
| 5. find_lab / label map | MOSTLY CORRECT | right element/seqno; `:bN` pollution benign; `unwrap_or(0)` masks C's fatal (unknown label + d_step); block-scope collapse theoretical |
| 6. Cross-crate match arms | CORRECT | flow/walk/reads/comment/pant/sim/sym all correct except the `has_global_expr` arm (Area 4) |
| 7. Simplicity / hacks | CLEAN | faithful C-literal decompose; no hacks; one documented `unwrap_or(0)` |

## Real bugs / gaps found (severity)

1. **(MEDIUM, latent) `has_global` not updated for `RemotePc`/`RemoteLabelNum`.** C: `'p'`/`'q'`
   → global; Rust: `_ => false` → `I_GLOB=0`. Reproducible pan.t divergence on any
   remote-only-global transition. Fails safe (never false-matches), so the corpus floor is not
   compromised, but it is a genuine faithfulness gap that will block those pan.t/pan.m from ever
   matching until fixed. Ranked #1 by both this review and codex.
2. **(LOW-MEDIUM) `find_lab` `unwrap_or(0)` drops C's fatals** — unknown label → silent
   `_p==0` (C: "unknown labelname"); d_step remote ref not rejected (C fatals). Invalid models
   miscompile instead of erroring. Documented, no valid-model impact today.
3. **(LOW) Block-scoped duplicate labels collapse** in `HashMap<(proctype,label),seqno>`
   (last-wins) vs C's scope tiebreak. No corpus exposure; rare construct.
4. **(INFO, pre-existing, NOT this step) Parser rejects bare `@` guards.** `p[0]@L` as the first
   token of a `do`/`if` option, a bare expression statement, or a bare `never` guard fails to
   parse ("expected 'od', found Char('@')"), though C accepts it; parenthesized/`assert`/
   assignment-RHS/`ltl` positions parse fine. None of the four reviewed commits touch
   `spin-parser` — this is a pre-existing limitation. It shrinks the reachable surface of the
   feature (all corpus winners use reachable positions), and fails safe (parse error), but it
   is a real divergence worth tracking.

## gpt-5.5 second opinion: REACHABLE (`codex exec -m gpt-5.5`) — CORROBORATED

Codex read the C source (`rem_lab`/`putremote`/`remotelab`/`find_lab`/`has_global`) and the
Rust change. Its verdict aligns with this review: (Q1) `BASE+` literal is faithful; (Q2) the
`has_global` remote-ref gap is a real divergence and its **#1** gap; (Q3) `unwrap_or(0)` is a
faithfulness bug and it independently flagged the missing d_step fatal; (Q4) the two-form
design is fine but decomposition traversal is incomplete for varref-index positions; (Q5) the
scoped-duplicate-label collapse is a real (if minor) risk; (Q6) `provided` should be handled —
this review's oracle test refines that to "C rejects remote refs in `provided`, so nothing to
decompose." The one place codex over-stated: it warned leaked `RemoteLabel` positions could
"crash or render differently" — this review empirically confirmed they **bail safely** (the
`expr_supported` gate fires before the `unreachable!`, the transition is omitted, no crash, no
wrong bytes). Otherwise no divergence found by codex that this review did not.

## Recommended follow-ups (no fix applied — review only)

1. **(8.E16 / correctness — REQUIRED before those pan.t/pan.m can match) Make `has_global_expr`
   return `true` for `RemotePc` and `RemoteLabelNum`** (C's `case 'p': case 'q': return 1`),
   replacing the `_ => false` fall-through for these two. Add a targeted test: a remote-only-
   global transition's settr I_GLOB field is `1` (oracle-confirmed here). This is the one item
   that keeps 8.E13's remote transitions from being byte-exact in pan.t/pan.m.
2. **(faithfulness) Propagate a fatal from `find_lab` on an unknown label** instead of
   `unwrap_or(0)` (C fatals). Optionally reproduce the d_step-remote-ref fatal when 8.E14 lands.
3. **(coverage / robustness) Decide the varref-index / lvalue-index positions**: either recurse
   `decompose` into them (faithful) or keep the safe-bail and add a test asserting such a model
   bails rather than miscompiles (locks the current safe behavior).
4. **(parser, pre-existing) Track the bare-`@`-guard parse gap** (`do :: p@L -> …`) as a
   separate parser follow-up — C accepts it; the Rust requires parentheses.
5. **(low, optional) Block-scoped duplicate labels**: if a scoped-shadowing model ever enters
   the corpus, replace the collapsing map with C's `find_lab` scope tiebreak.
