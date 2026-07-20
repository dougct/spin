# pan.h H6b-1 review — per-proctype P-struct skeleton (commit `9892e5c`)

Branch `spin-rs-migration`. Reviewer: Opus-4.8. Second opinion: codex/gpt-5.5 **unavailable
(infra outage)** — see "Second opinion" below.

## Verdict

**ACCEPT — the batch is clean.** Zero defects, zero hacks. Every byte of the emitted
P-struct section is a faithful, mechanism-level port of C's `put_ptype`/`genheader`, verified
both against the C oracle spans and byte-exactly against the goldens (including 6 four-proctype
models that exercise the multi-proctype `tn`-numbering and reverse-emission path). The
skeleton-first staging is honest: the deferred local/typedef rendering causes affected models
to *fail* the new tier rather than be miscounted, and the H6a tier is genuinely insulated.

**Accepted findings: 0.** Two LOW informational notes (pre-existing, correctly excluded from
the floor; for future staging awareness only) are recorded below as REJECT-for-this-batch.

## What was verified against the C oracle

| Aspect | C oracle | Rust | Result |
|---|---|---|---|
| `blog` | pangen1.c:68-74 | panh.rs:379-386 | Literal port; boundary values n=1,2,3,4,8,9 → 2,2,3,3,4,5 confirmed in unit test and by hand |
| `_t` width | `blog(m1)`, call passes `m1=nrRdy+1` | `blog(m1)`, `m1 = nr_rdy+1` | Match (params reordered in Rust sig but semantics preserved — see Q1) |
| `_p` width | `blog(m0)`, call passes `m0=mstp` | `blog(m0)`, `m0 = mstp` | Match |
| `mstp` | `max(p->s->maxel)` over `ready` (pangen2.c:514-515) | `max maxel over g.procs` (panh.rs:317-322) | Match (claims/init included; np_ excluded) |
| Shared widths | file-global `mstp`/`nrRdy+1` passed to every `put_ptype` incl. np_ | same `m1`/`mstp` passed to every call incl. np_ | Match |
| `tn` numbering | `tn = nrRdy++` declaration order (sched.c:91) | `enumerate()` index over decl-ordered `g.procs` | Match |
| Emission order | `for p=ready` = reverse-decl (sched.c:98-99) | `.iter().enumerate().rev()` | Match |
| Self-pointer macro | I_PROC→Pinit, P_PROC/A_PROC→P{name}, else none (pangen1.c:993-997) | Init→Pinit, Proctype→P{name}, Never/np_→none | Match |
| Header fields | pangen1.c:999-1005 (note `_pid : 8;` has **two** spaces before comment) | panh.rs:361-366 | Byte-exact incl. two-space `_pid` |
| `Air` k==0 | `(sizeof(Pi) - (nBits+7)/8)`, `nBits=8+blog(m1)+blog(m0)` (pangen1.c:1014-1018) | panh.rs:369-374 | Match incl. integer-division rounding |
| Pclaim/NCLAIMS tail | `nclaims<=1` else (pangen1.c:187-190) | panh.rs:338 | Byte-exact |

### Golden cross-checks (byte-exact, full P-struct section)
- **hello.pml** — 1 proctype (`:init:`→P0), np_→P1. Matches unit test and golden exactly.
- **peterson.pml** — `active [2] proctype user`→P0, np_→P1, `_t:2 _p:5`, Air `(sizeof-2)`.
- **p96.1.pml** (4 P-structs) — decl order A(0) B(1) init(2); golden emits **P2(init), P1(B),
  P0(A), P3(np_)** with `#define PA`/`#define PB`/`#define Pinit` and no macro for np_. This is
  the decisive proof that `enumerate().rev()` with the enumerate index as `tn` reproduces C's
  "tn = decl index, emit in reverse" mechanism.
- **App.F.pftp.pml** (8 P-structs; deferred/miss due to locals) — emission P6…P0 then P7
  confirms the same ordering even at scale.
- **salesman1.pml** — `_t:3 _p:7`, nBits=18→`(18+7)/8=3`, Air `(sizeof-3)`: confirms the
  integer-division rounding is correct on a non-trivial case.

All 17 H6b-matching models byte-match their goldens (the tier requires a full-prefix match).

## Specific questions

**Q1 — `_t`/`_p` widths & param reordering. ACCEPT (correct).**
C `put_ptype(char *s, int i, int m0, int m1, b)` with call `put_ptype(name, tn, mstp, nrRdy+1,
b)`, so inside C `_t = blog(m1) = blog(nrRdy+1)` and `_p = blog(m0) = blog(mstp)`. The Rust
renames the params to `(m1, m0)` and the caller passes `put_ptype(b, name, tn, def,
m1=nr_rdy+1, mstp)`; inside, `_t = blog(m1) = blog(nr_rdy+1)`, `_p = blog(m0) = blog(mstp)`.
Semantics identical despite the cosmetic reorder. `blog` boundaries confirmed. Every struct
(incl. np_) gets the same file-global `m1`/`mstp` — confirmed in p96.1 (all `_t:3 _p:3`).

**Q2 — Emission order & tn. ACCEPT (correct).**
`mk_rdy` (sched.c:91,98-99): `tn` is the declaration counter, `ready` is built by prepending
(reverse). `g.procs` is pushed in source order (build.rs:34-81), so `enumerate()` yields the
decl index = C's `tn`, and `.rev()` yields ready order. Empirically confirmed by p96.1 /
App.F.pftp where init (last-declared, highest tn) is emitted first.

**Q3 — Self-pointer macro by btype. ACCEPT (correct), one LOW note.**
Init→Pinit (I_PROC), Proctype→P{name} (covers both A_PROC and P_PROC — the `active` flag is
stored separately and not used for the macro, matching C), Never→None (N_CLAIM falls through
both C branches → no macro), np_→None. All correct.
LOW NOTE (REJECT for this batch, pre-existing): `trace`/`notrace` (C btype E_TRACE/N_TRACE) are
registered as `ProcList` entries via `mk_rdy` (spin.y:252-254) and thus consume a `tn` and get
a P-struct with **no** self-pointer macro (golden `leader_trace.pml` shows `:notrace:`→P0). The
Rust `build.rs` match has no arm for `Unit::Trace` (falls into `_ => {}`), so trace blocks are
**not** added to `g.procs`. For a model with a trace this shifts every other proc's `tn` and
omits a P-struct → wrong bytes. This is **not a regression of this batch** (the `_ => {}` arm
predates it) and is correctly excluded: `leader_trace.pml` is in the H6b miss list, so the
floor never depends on it. Must be addressed when trace handling is staged (the trace must
become a ProcList-equivalent so it occupies the right `tn`).

**Q4 — `Air` k==0 form. ACCEPT (correct), one LOW note.**
The k==0 form `(sizeof(Pi) - (nBits+7)/8)` is exactly C's path at pangen1.c:1014-1018 when
`k==0` (local-free) and the prior `has_state`/`!LstSet&&k>0` branch (line 1012) is not taken.
LOW NOTE (REJECT, theoretical): C's line-1012 branch emits `Air = 0` instead when `has_state`
(a `c_state`/embedded-C model). For such a model the Rust would emit the sizeof form → a
mismatch. This is **safe under the prefix-match floor**: the model simply fails the tier and is
not counted (verified: none of the 17 matchers use `c_state`/`has_state`; the only `HAS_CODE`
models are misses for other reasons). No false match possible. The doc comment's phrase "only
local-free models match" is very slightly imprecise (it is local-free **and** not-`has_state`),
but the behavior is correct and the floor is sound — not worth a code change.

**Q5 — Deferral/staging & insulation. ACCEPT (correct).**
- H6b tier requires `golden.starts_with(&pan.pan_h)` (full emitted buffer) for walked models,
  so a model whose locals/typedefs are omitted fails the prefix and is **not** counted
  (pushed to `h6b_misses`). Confirmed: 17/78 match, the deferred-local models (abp, pftp,
  calculator, …) are all misses.
- H6a insulation: the H6a tier now truncates at `NCORE_END` (the exact bytes
  `header_defs` ends with — verified byte-for-byte vs panh.rs:291-301), so appending H6b
  cannot regress it. For the *pre-H6b* output (which ended at NCORE) the truncation is a no-op,
  preserving the old count → H6a stays 36. Confirmed by the live run.
- Floors: 68/63/36/17. `FLOOR_H6=36` renamed `FLOOR_H6A=36` (unchanged value), `FLOOR_H6B=17`
  added. None lowered. Live run: 68/63/36/17 exactly.

**Q6 — `Pclaim P0` / NCLAIMS tail. ACCEPT (correct).**
Byte-exact port of the `nclaims<=1` else-branch (pangen1.c:187-190): `#define Pclaim\tP0\n` +
`#ifndef NCLAIMS\n\t#define NCLAIMS 1\n#endif\n`. C hardcodes `P0` literally here regardless of
claim count; the Rust matches. (The `fd_tc` `spin_c_typ` line at C:191 belongs to pan.c, not
pan.h, so it is correctly absent here.)

**Q7 — Edge/empty cases. ACCEPT (no panic, faithful).**
Empty program: `nr_rdy=0`, `m1=1`, `mstp = max().unwrap_or(0) = 0`. The decl loop runs zero
times; only np_ is emitted with `blog(1)=2` (`_t`) and `blog(0)=2` (`_p`, since the `while r<0`
never iterates → returns `1+1`). No panic. Real `spin -a` rejects an empty model, so there is
no golden to contradict; the smoke test (Rust-only) just asserts the buffer ends at the NCLAIMS
tail, which it does. Harmless and internally consistent.

**Q8 — No-hacks / simplicity / elegance. ACCEPT (clean).**
The skeleton-first staging is the *more* faithful choice, not a shortcut: `dolocal`/`typ2c`
(pangen1.c:562-617, 1278-1338) are substantial subsystems (8×2 type-ordered walks, Offsetof
forms, BIT/UNSIGNED special cases, user typedef structs). Landing them in the same batch would
have coupled unrelated mechanisms; deferring them while the gate *excludes* the affected models
(rather than fudging output) keeps each step independently verifiable. The `PDefine` enum is a
clean, explicit encoding of C's btype→macro dispatch. `put_ptype`/`structs` mirror the C
function decomposition. Raw `writeln!`/`extend_from_slice` (vs the `define`/`emit_lines`
helpers) matches C's `fprintf` style and keeps byte-control obvious. No coincidental matches
found — the multi-proctype goldens prove the mechanism, not just the output shape.

## Build / test status (read-only confirmation)
- `cargo build -p spin-pangen`: clean.
- `cargo test -p spin-pangen`: 62 unit + all integration tests pass.
- `panh_prefix_ratchet`: 68/63/36/17 — matches the claimed floors exactly.

## Second opinion (codex / gpt-5.5)

**Could not be obtained — infrastructure outage.** The exact prescribed invocation
(`timeout 580 codex exec -m gpt-5.5 -C /home/dougct/Spin -s workspace-write
--skip-git-repo-check - < /tmp/h6b_review_prompt.txt`) was run **four times** (full prompt
twice, trivial auth probes twice) and every attempt failed at the AI gateway:
- gpt-5.5 endpoint: `401 Unauthorized — invalid subscription key`
  (`azure-codex-gpt-5-5.ai-gateway.fbinfra.net`).
- gpt-5 / gpt-5.1 / o3 fallbacks: `421 Misdirected Request — no upstream configured`
  (`azure-codex.ai-gateway.fbinfra.net`).

This is a transient environment/auth failure unrelated to the prompt or the code. The prompt is
saved at `/tmp/h6b_review_prompt.txt` and can be re-run verbatim once the gateway recovers. My
review above stands on its own (C-oracle + byte-exact golden cross-checks, including 6
multi-proctype models). I'd recommend a re-run of the codex pass when infra is back, but I do
not consider the batch blocked: the findings are zero and each was verified against the
authority (C) and the goldens, not inferred.

## Cross-check of the two reviewers
N/A this round — only one reviewer (Opus-4.8) completed; the second (gpt-5.5) was blocked by
infra. No disagreements to reconcile.
