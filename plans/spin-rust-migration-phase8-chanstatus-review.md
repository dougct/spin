# Phase 8 channel-status ops (8.E12) review — adversarial correctness + faithfulness

Reviewer pass over the last two commits on `spin-rs-migration`:

- `421fc3c` [spin-rs] Phase 8 (Stage E): channel-status ops len/full/empty/nfull/nempty (8.E12) — the logic.
- `040b779` [spin-rs] Phase 8: raise pan.m 38->39, pan.b 53->56 (channel-status ops) — floor only.

Method: read C's `putstmnt` cases LEN/FULL/EMPTY/NFULL/NEMPTY (`Src/pangen2.c:2508-2565`)
and `putname` (`3331-3458`), then drove the frozen C oracle (`Src/spin -a`, Spin 6.5.2)
on four hand-built adversarial models and byte-compared the `q_len`/`q_full` renders and
the XUSAFE prefix behavior in pan.t/pan.m/pan.b against `spin_pangen::generate` (via a
throwaway harness, since deleted). Ran the full `spin-pangen` suite (77 unit + corpus
ratchet, all green). Independent second opinion from gpt-5.5 via `codex exec -m gpt-5.5`
— REACHABLE, verdict recorded below. `Src/` verified clean; working tree clean; no stray
`pan.*`, `.pml`, or throwaway files.

The change: `putstmnt.rs` `expr()` gets `Expr::Len`/`Expr::Probe` arms rendering C's
`q_len`/`q_full` executable predicates; `pant.rs` `expr_supported` un-gates `Len`/`Probe`
to `varref_supported(v)`. A render unit test + an updated gate test were added.

---

## Area 1 — Faithfulness of the five renders (global / local / array) — VERDICT: FAITHFUL

The five render forms are byte-exact against the oracle for all three channel-ref
spellings. The `q_len(`/`q_full(` prefix + `)` suffix go through `self.name()` (the
faithful `putname` port), so the channel ref is spelled exactly as C's
`putname(fd, "q_len(", now->lft, m, ")")`.

Oracle evidence (`Src/spin -a`, pan.m `if (!(...))` guard lines):

| op | global chan `q` | local param `c` (proctype) | array elem `a[i]` |
|---|---|---|---|
| `len`    | `q_len(now.q)` | `q_len(((P0 *)_this)->c)` | `q_len(now.a[1])` |
| `full`   | `q_full(now.q)` | `q_full(((P0 *)_this)->c)` | `q_full(now.a[0])` |
| `empty`  | `(q_len(now.q)==0)` | `(q_len(((P0 *)_this)->c)==0)` | — |
| `nfull`  | `(!q_full(now.q))` | `(!q_full(((P0 *)_this)->c))` | — |
| `nempty` | `(q_len(now.q)>0)` | `(q_len(((P0 *)_this)->c)>0)` | `(q_len(now.a[1])>0)` |

The Rust generator (throwaway harness) produced **byte-identical** `q_len`/`q_full`
lines for the global (`now.q`), local (`((P0 *)_this)->c`), and array (`now.a[1]` /
`now.a[0]`) models. The parenthesization matches C exactly: LEN and FULL have **no**
surrounding parens (`q_len(...)`, `q_full(...)`), while EMPTY/NFULL/NEMPTY are wrapped
(`(q_len(...)==0)`, `(!q_full(...))`, `(q_len(...)>0)`). The committed unit test
`channel_status_ops_render_executable` locks the global form; local/array are oracle-
verified here but NOT covered by a committed test (see follow-up 1).

## Area 2 — The gate change `Len(v) | Probe(_, v) => varref_supported(v)` — VERDICT: CORRECT

Gating on the channel varref is the right choice. `varref_supported` recurses into the
varref's array index (`expr_supported`) and struct field (`varref_supported`), so a
channel-status op is admitted only when its channel ref — including any index/field
sub-expression — is itself renderable. The C6 concern (an index that is an unrenderable
channel op reaching `expr()`'s `unreachable!`) is handled: `Expr::Recv`/`RemoteLabel`
still return `false` in `expr_supported`, so a poll-indexed channel bails.

Exhaustiveness of the new arm: all four `ProbeKind` variants (Full/Nfull/Empty/Nempty)
are matched, and `Len` is handled separately. The remaining `unreachable!` covers only
`Expr::Recv { .. }` (the poll expression) and `Expr::RemoteLabel { .. }`, both still
gated `false` — so no channel-status op can reach the panic. The updated gate test
`gate_rejects_printm_and_unsupported_index` correctly swaps the old `len`-as-index
rejection for a poll (`q?[..]`) rejection and adds a positive case for a `len`-index
now being supported. codex independently confirmed "I do not see a new unrenderable
expression position opened by this change."

## Area 3 — The emit-but-diverge / defer-XUSAFE decision — VERDICT: SOUND (with one comment-scope nit)

This is the crux of the step. The C oracle prefixes each of the five cases with an XUSAFE
partial-order guard when `!terse && !TestOnly && has_xu` (`pangen2.c:2509-2564`). The
implementer deferred this prefix to 8.E12b and chose emit-but-diverge instead of gating
has_xu models out. Three sub-claims were verified against the oracle:

**(3a) The prefix is `!terse`-only — pan.t/pan.b are genuinely correct, not accidentally
matching.** Built a has_xu channel-status model
(`chan q=[2] of {byte}; init { xr q; do :: len(q)<2 -> skip; :: full(q) -> ... od }`)
and ran the oracle:
- pan.m: contains the full XUSAFE prefix. LEN/FULL/EMPTY emit BOTH `q_R_check` (`&1`) and
  `q_S_check` (`&2`); NFULL emits ONLY `q_S_check` (`&2`); NEMPTY emits ONLY `q_R_check`
  (`&1`) — the exact asymmetry in `pangen2.c:2547-2564`.
- pan.t: contains **zero** `XUSAFE`/`q_R_check`/`q_S_check`. The settr comments render the
  terse **source text** (`"((len(q)<2))"`, `"(full(q))"`, `"(empty(q))"`, …) via
  `comment.rs` (which already handled `Len`/`Probe` before this step), a code path
  entirely independent of `putstmnt`'s `!terse` executable arm.
- pan.b: contains **zero** XUSAFE prefix AND zero channel-status refs — a pure guard like
  `len(q)<2 -> skip` backs up nothing, so the undo file is unaffected.

So the emitted pan.t/pan.b bytes for a has_xu channel-status model are correct by
construction, not by corpus coincidence.

**(3b) The emit-but-diverge pan.m cannot FALSELY match.** For `has_xu && !terse &&
!TestOnly`, the oracle always emits the mandatory `#ifndef XUSAFE` block; the Rust omits
it. Those bytes are always present in the oracle and always absent in the Rust, so the
Rust pan.m always differs — no false match is possible. The throwaway harness confirmed
the has_xu model's Rust pan.m has no `q_R_check` and `pan.m match=false` (while
`pan.b match=true`).

**(3c) Corpus soundness — cambridge / hajek.** Verified against the golden fixtures:
- **cambridge.pml** (has_xu, uses `empty(sender)`/`empty(recv)` via `#define`): golden
  pan.m HAS `q_R_check`, Rust pan.m HAS `q_R_check` (from the already-landed send/recv XU
  handshake, not from the status op), and cambridge pan.m still diverges (`match=false`).
  Crucially its **pan.b matches** (`match=true`). This is precisely why gating on has_xu
  was rejected: gating cambridge out would lose its correct pan.b — the floor-raise
  (53→56) depends on it.
- **hajek.pml** (no xu): pan.m matches AND pan.b matches — the channel-status op closes
  its pan.m (38→39) with no prefix needed.

**Comment-scope nit (codex finding, corroborated).** `TestOnly` (set in `dstep.c` during
d_step evaluation) also suppresses the XUSAFE prefix, so a has_xu channel-status op INSIDE
a d_step renders WITHOUT the prefix even in the oracle — meaning the Rust would
legitimately match there. The code comments ("a has_xu model with a channel-status op
emits-but-diverges on pan.m") are therefore slightly overbroad: divergence is guaranteed
only for the `!TestOnly` (non-d_step) case. This is NOT a bug today — the walker still
bails on d_step entirely (`pant.rs:26`), so the `TestOnly` case is unreachable — but 8.E12b
MUST reproduce the `!terse && !TestOnly && has_xu` guard faithfully (not just `has_xu`),
or it will wrongly emit the prefix inside d_steps. Flagged as a follow-up.

**Precedent:** the decision mirrors the already-accepted rendezvous-recv boq-handshake
emit-but-diverge (`pant.rs:195-201`) and the ltl_gen/patterns cases. It is a legitimate
scoped step, not a corpus hack: the divergence is deterministic (missing bytes → always
differs), the floor accounting is honest (has_xu status models' pan.m does not count),
and the reachable-today pan.t/pan.b gains are real and faithful.

## Area 4 — Bugs / hacks / simplicity / tests — VERDICT: CLEAN

No bugs, no hacks. The `expr()` arms are a direct, minimal transcription of the C cases
minus the deferred prefix; the gate change is a two-line un-gate with a recursive varref
check that reuses existing infrastructure. The removal of the combined
`Len(_) | Probe(..) | Recv | RemoteLabel => unreachable!` arm into a `Recv | RemoteLabel`
arm is a clean narrowing. The new render test uses a real symbol table + `ProcMeta`
(genuine `now.q` resolution, not stubbed). Full suite green (77 unit + corpus ratchet).

Minor coverage gaps (not correctness issues): the committed render test covers only the
GLOBAL form; the LOCAL (`((Pn *)_this)->c`) and ARRAY (`now.a[k]`) forms are oracle-
verified in this review but not locked by a committed test. And the has_xu emit-but-diverge
behavior is asserted only implicitly via the corpus floor (cambridge), not by a targeted
test.

---

## Summary verdicts

| Area | Verdict | Note |
|---|---|---|
| 1. Five renders (global/local/array) | FAITHFUL | all byte-exact vs oracle; LEN/FULL unparenthesized, EMPTY/NFULL/NEMPTY wrapped — matches C |
| 2. Gate `Len/Probe => varref_supported` | CORRECT | recurses index/field; poll/remote still bail; all ProbeKind matched; no reachable `unreachable!` |
| 3. Emit-but-diverge / defer-XUSAFE | SOUND | prefix is `!terse`-only (pan.t/pan.b genuinely correct); pan.m cannot false-match; comment slightly overbroad re `TestOnly`/d_step |
| 4. Bugs/hacks/tests | CLEAN | faithful minimal transcription; two minor test-coverage gaps (local/array render, has_xu behavior) |

## No real bugs, hacks, or corpus-only matches found.

The renders are a faithful transcription of C's `q_len`/`q_full` predicates; the gate is
a correct recursive varref check; the emit-but-diverge decision is sound and deterministic
(not a corpus coincidence), and its floor-raise rests on genuinely-correct pan.t/pan.b
bytes plus one no-prefix-needed pan.m (hajek). The only substantive item is a scoping nit
in the deferral: 8.E12b must honor `!terse && !TestOnly`, not just `has_xu`.

## gpt-5.5 second opinion: REACHABLE (codex, `-m gpt-5.5`) — CORROBORATED

Codex read the actual C source and the repo's `pant.rs`/`putstmnt.rs`. Its verdict aligns
with this review on all four points: (1) the five renders are byte-faithful for
global/local/array; (2) the `varref_supported` gate is correct with no new unrenderable
position; (3) the defer-XUSAFE decision cannot false-match for `has_xu && !terse &&
!TestOnly` because the bytes are absent, and is a reasonable scoped step; (4) it
independently raised the same `TestOnly`/d_step scoping nit — that the "emits-but-diverges"
claim is overbroad because C suppresses the prefix under `TestOnly` too, and that 8.E12b
must be tracked as a required follow-up. No divergence found by codex that this review did
not also find.

## Recommended follow-ups (no fix applied — review only)

1. (coverage) Add committed render tests for the LOCAL (`((Pn *)_this)->c`) and ARRAY
   (`now.a[k]`) channel-ref forms — this review oracle-verified them, but only the global
   form is locked. A `nempty(a[i])` case would also lock the array + wrapped-form combo.
2. (8.E12b correctness — REQUIRED) When the XUSAFE prefix lands, gate it on the full
   `!terse && !TestOnly && has_xu`, not just `has_xu`, and reproduce the per-op asymmetry
   (LEN/FULL/EMPTY: both `q_R_check`+`q_S_check`; NFULL: `q_S_check` only; NEMPTY:
   `q_R_check` only). Otherwise a has_xu channel-status op inside a d_step will wrongly
   emit the prefix once d_step un-bails.
3. (doc) Tighten the code comments in `expr()`/`expr_supported` to say the has_xu pan.m
   divergence is for the `!terse && !TestOnly` case — the current phrasing is slightly
   overbroad (a d_step `TestOnly` has_xu render would legitimately match).
4. (coverage, optional) A targeted test asserting a has_xu channel-status model's pan.m
   omits `q_R_check`/`q_S_check` (emit-but-diverge) while its pan.b matches — currently
   this is only implicitly covered by cambridge's corpus floor.
