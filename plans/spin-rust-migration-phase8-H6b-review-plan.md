# pan.h H6b-1 review — action plan

Source commit: `9892e5c` ("pan.h H6b-1: per-proctype P-struct skeleton"), branch
`spin-rs-migration`.

## Accepted findings: 0 — the batch is CLEAN.

No source, golden, or floor change is required. The per-proctype P-struct skeleton
(`structs`/`put_ptype`/`blog`/`PDefine` in `crates/spin-pangen/src/panh.rs`, wired in
`lib.rs::generate`, gated by the new 4th tier in `tests/panh_section.rs`) is a faithful,
byte-exact, mechanism-level port of C's `genheader`/`put_ptype` for the local-free case.

Verified: `blog` boundaries; `_t=blog(nrRdy+1)` / `_p=blog(mstp)` widths shared file-globally;
`tn`=decl-index with reverse (`ready`) emission (proved on the p96.1 / App.F.pftp multi-proctype
goldens); self-pointer macros by btype; the `Air` k==0 form incl. integer rounding; the
`Pclaim P0` / `NCLAIMS 1` tail; H6a insulation via the `NCORE_END` truncation; floors
68/63/36/17 with none lowered. `cargo build`/`cargo test -p spin-pangen` green; the
`panh_prefix_ratchet` run reports exactly 68/63/36/17.

## Non-blocking notes for FUTURE staging (no action this batch)

These are informational. Both are correctly excluded from the current floor (the affected
models are H6b misses), so they are not defects of this commit. Capture them so they are not
forgotten when later batches land.

1. **Trace/notrace must occupy a `tn` (H6b-2+ / whenever traces are staged).**
   - Where: `crates/spin-flow/src/build.rs:34-81` — `Unit::Trace` currently hits `_ => {}` and
     is dropped, so it is absent from `g.procs`.
   - C behavior: `spin.y:252-254` registers E_TRACE/N_TRACE via `mk_rdy`, so a trace consumes a
     `tn` and gets a P-struct with no self-pointer macro (golden `leader_trace.pml` →
     `:notrace:` = P0). Dropping it shifts every other proc's `tn` and omits one P-struct.
   - Change (later): add a proc-list entry for trace/notrace blocks so they occupy the correct
     `tn`; in `panh::structs` map that kind to `PDefine::None` (no macro), matching C.
   - Verification (later): `leader_trace.pml` moves from the H6b miss list into matchers (full
     pan.h prefix match), and its P-struct numbering matches the golden (`:notrace:`=P0,
     node=P1, init=P2, np_=P3).

2. **`has_state` (c_state / embedded C) forces `Air = 0` in C — handle when locals/c_state land.**
   - Where: `crates/spin-pangen/src/panh.rs:367-374` always emits the `(sizeof - (nBits+7)/8)`
     form.
   - C behavior: `pangen1.c:1012` — `if ((!LstSet && k>0) || has_state) Air%d 0`. A local-free
     model with `c_state` would get `Air = 0` in C but the sizeof form here.
   - Safe today: prefix-match floor → such a model just fails the tier (none of the 17 matchers
     use `c_state`; the `HAS_CODE` corpus models are misses for other reasons). No false match.
   - Change (later, when `has_state`/locals are modeled): branch the `Air` emission on
     `has_state` (→ `#define AirN 0`) and on the `LstSet`/`k>0` Offsetof forms, mirroring
     pangen1.c:1012-1044 exactly.
   - Verification (later): any `c_state` corpus model's `Air` lines match the golden.

## Outstanding process item

- **Re-run the codex/gpt-5.5 second opinion when the AI gateway recovers.** It returned
  `401 Unauthorized (invalid subscription key)` for gpt-5.5 and `421 (no upstream)` for the
  fallbacks on every attempt this session — an infra outage, not a prompt/code issue. Re-run
  verbatim: `timeout 580 codex exec -m gpt-5.5 -C /home/dougct/Spin -s workspace-write
  --skip-git-repo-check - < /tmp/h6b_review_prompt.txt`. Not a blocker for accepting the batch.
