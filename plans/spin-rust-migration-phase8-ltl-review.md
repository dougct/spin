# Phase 8 LTL Claim Review

Scope: commits `8c325e5..HEAD`, focusing on inline `ltl name { f }` lowering, H5 state inventory, and the claim translation cache. I only modified this review file.

Verification run:

```text
cargo test -p spin-pangen panh_prefix_ratchet -- --nocapture
  pan.h H1-H4 prefix:    68/78 match
  pan.h H1-H4+H5 prefix: 62/78 match
  H5 misses: ["App.F.pftp.pml", "p123.pml", "p337.pftp.ses.pml", "ex_3a.pml", "for_select_example.pml", "leader_trace.pml", "bakery.pml", "mobile1.pml", "mobile2.pml", "patterns.pml", "petersonN.pml", "train.pml", "zune.pml", "priorities.pml", "rtos1.pml", "werkplaats.pml"]

cargo test -p spin-pangen generation_matches_oracle_ratchet -- --nocapture
  gen corpus pan.t: 35/78 match
  gen corpus gen.txt: 77/78 match
```

## Findings

### HIGH ACTIVE: Anonymous source `never {}` claims are named `:never:` instead of C's `never_N`

Rust leaves an anonymous `never` name as `None` in the parser (`crates/spin-parser/src/unit.rs:207-214`) and later prints/flows it as `:never:` (`crates/spin-flow/src/build.rs:66-76`). C assigns a real name before incrementing the claim count: `sprintf(tb, "never_%d", nclaims)` (`Src/spin.y:226-230`), then stores that symbol as the claim process (`Src/spin.y:211-221`).

Confirmed byte divergence:

```text
C golden p123.pml:
tests/golden/p123.pml/pan.h:143:#define _nstates3	18	/* never_0 */
tests/golden/p123.pml/pan.h:144:#define minseq3	46

Rust generated from panh::states (crates/spin-pangen/src/panh.rs:245-250):
#define _nstates3	18	/* :never: */
#define minseq3	47
```

The same naming divergence appears in `werkplaats.pml`: C has `/* never_0 */` (`tests/golden/werkplaats.pml/pan.h:141`), while Rust generated `/* :never: */`.

This is not an LTL lowering bug, but it is an H5 byte divergence today and it also feeds the default claim identity path (`facts.rs` counts `Unit::Never` at `crates/spin-pangen/src/facts.rs:89-92`). The simplest fix is to assign C's `never_N` name during parsing, not in H5 formatting, so every downstream consumer sees the same symbol C would have created.

### HIGH LATENT: The disk cache can silently return stale or corrupt claim text as truth

`cached_translate_claim` returns cached text before running the translator (`crates/spin-pangen/src/claims.rs:76-79`). The only invalidation is a manual `CLAIM_CACHE_VERSION` constant (`crates/spin-pangen/src/claims.rs:27-29`); there is no stored copy of `(name, neg)`, no source hash, and no output validation against the current translator. The module comment says I/O failures fall back and "the cache is a pure speedup, never a source of truth" (`crates/spin-pangen/src/claims.rs:19-21`), but a successful `read_to_string` is a source of truth.

Concrete failure mode:

1. A cached `v1_<hash>.nvr` was produced by an older `spin_ltl::translate_claim`.
2. `spin_ltl` output changes but `CLAIM_CACHE_VERSION` is not bumped.
3. `cached_translate_claim` returns the old `.nvr` at `claims.rs:76-77`.
4. `lower_ltl` parses that text and appends the resulting `Unit::Never` (`crates/spin-pangen/src/claims.rs:58-61`).

That can make the corpus gate pass against stale bytes while the real translator would now diverge. A truncated-but-valid UTF-8 file has the same problem if it happens to parse as a valid never claim; `read_to_string` only checks UTF-8, not semantic integrity (`claims.rs:76-77`).

For a byte-exact generator, the clean fix is to remove filesystem caching from `generate()` or make it opt-in outside the generator. If caching remains, store and verify the full input next to the output, and invalidate automatically with a translator/source hash rather than a manually bumped salt.

### MEDIUM LATENT: Cache writes are not atomic within one test process

The cache temp name is `{key}.{pid}.tmp` (`crates/spin-pangen/src/claims.rs:81-84`). That protects separate processes, but not two threads in the same process translating the same key. Cargo test functions run in threads inside one test binary.

Breaking interleaving:

```text
T1: write tmp for key K completes
T2: opens the same tmp path, truncating it, starts write
T1: rename(tmp, final) succeeds while T2 still has the truncated inode open
T3: read_to_string(final) sees empty or partial valid UTF-8
T2: finishes writing; final eventually becomes complete
```

The race window is short, but it violates the "atomic publish" claim in the module doc (`crates/spin-pangen/src/claims.rs:19-20`). Use a temp name with a per-write nonce/thread component, or avoid the cache in generator tests.

### MEDIUM LATENT: The cache key is a bare 64-bit FNV hash with no collision check

The key is `fnv1a(name + "\0" + neg)` (`crates/spin-pangen/src/claims.rs:70-73`), and the cached file stores only the never text (`crates/spin-pangen/src/claims.rs:75-77`). A collision between two different `(name, neg)` pairs silently returns the wrong claim. The local formula population is small, so the practical probability is low, but the principle is wrong for a byte-exact oracle port: a cache miss is cheap compared with silent wrong output.

If a cache is kept, the simplest robust shape is `hash -> file containing input header + output`; on read, reject unless the stored input exactly equals `(name, neg)`. A stronger hash alone helps probability but still does not prove identity.

### MEDIUM ACTIVE: `lower_ltl` silently drops claims, creating inconsistent facts-vs-flow output

`lower_ltl` skips an LTL formula on render failure, translation failure, or parse failure (`crates/spin-pangen/src/claims.rs:52-60`). Facts are computed on the original program and still count every `Unit::Ltl` as a claim (`crates/spin-pangen/src/lib.rs:85-94`, `crates/spin-pangen/src/facts.rs:94-98`), while flow is computed on the lowered program and only sees successfully appended `Unit::Never`s (`crates/spin-pangen/src/lib.rs:91-110`, `crates/spin-flow/src/build.rs:66-77`).

This is active on `patterns.pml`: the C golden has `NCLAIMS 50` and a highest claim proc `_nstates50` (`tests/golden/patterns.pml/pan.h:130-143`), while Rust generated H5 starts at `_nstates49` for `cc5`. The current comment in `corpus_gen.rs` explains the malformed `pc10` formula and the gen.txt mismatch (`crates/spin-pangen/tests/corpus_gen.rs:69-74`), but the generator should not silently produce a facts/flow mismatch.

This is a "no hacks" issue: skipping avoids a wrong claim body, but it can make `VERI`/`NCLAIMS` describe a claim process that H5 never emitted. Prefer returning an explicit lowering error/status from `lower_ltl` and letting the corpus gate count the model as unsupported, rather than silently continuing.

### MEDIUM ACTIVE: The pftp-family H5 misses are not a `find_min` bug; the gate comment points at the wrong layer

The H5 test comment says the pftp family misses are "find_min" (`crates/spin-pangen/tests/panh_section.rs:22-24`). The generated bytes show broader flow/global-numbering divergence: `_nstates`, `maxseq`, and `_endstate` differ, not just `minseq`. `find_min` only computes `minseq` (`crates/spin-pangen/src/panh.rs:241-247`, `crates/spin-pangen/src/panh.rs:275-306`), while `_nstates` comes from `g.seq(body).maxel` and `maxseq` from the sequence's last global number (`crates/spin-pangen/src/panh.rs:240-244`, `crates/spin-pangen/src/panh.rs:264-268`).

Confirmed byte divergence:

```text
C golden App.F.pftp.pml:
tests/golden/App.F.pftp.pml/pan.h:161:#define _nstates1	36	/* present */
tests/golden/App.F.pftp.pml/pan.h:162:#define minseq1	17
tests/golden/App.F.pftp.pml/pan.h:163:#define maxseq1	51
tests/golden/App.F.pftp.pml/pan.h:164:#define _endstate1	35

Rust generated from panh::states:
#define _nstates1	35	/* present */
#define minseq1	17
#define maxseq1	50
#define _endstate1	34
```

The later proctypes are then shifted by one:

```text
C golden App.F.pftp.pml:
tests/golden/App.F.pftp.pml/pan.h:136:#define _nstates6	14	/* :init: */
tests/golden/App.F.pftp.pml/pan.h:137:#define minseq6	285
tests/golden/App.F.pftp.pml/pan.h:138:#define maxseq6	297

Rust generated:
#define _nstates6	14	/* :init: */
#define minseq6	284
#define maxseq6	296
```

So `find_min`'s fresh `HashSet` is not the active pftp failure. The active bug is upstream in flow/global element construction or state counting for this family. I cannot identify the exact flow-builder line from this review alone, but changing `find_min` to mimic C's persistent `status & 512` would not fix `_nstates` or `maxseq`.

### LOW LATENT: The facts-on-original / flow-on-lowered invariant is correct today but unenforced

The current `generate()` pipeline is faithful: `facts::ModelFacts::analyze(program)` runs on the original AST (`crates/spin-pangen/src/lib.rs:85-89`), `lower_ltl(program)` appends generated never claims (`crates/spin-pangen/src/claims.rs:33-65`), and `spin_sym`/`spin_flow` run on that lowered AST (`crates/spin-pangen/src/lib.rs:91-110`). Because `spin_flow::build` ignores `Unit::Ltl` and only creates procs for `Unit::Proc`, `Unit::Init`, and `Unit::Never` (`crates/spin-flow/src/build.rs:35-77`), claims are not double-counted in the current path.

The invariant that must hold is: only original programs may be passed to `facts`/`gentxt`; only lowered programs may be passed to `spin_flow`/transition emission; and `lower_ltl` must be applied once. Nothing in the type system encodes that. If a future caller feeds a lowered program back into `facts`, each inline LTL would be counted once as `Unit::Ltl` and once as the appended `Unit::Never` (`crates/spin-pangen/src/facts.rs:89-98`).

This is not an active divergence in `generate()`, but a small wrapper type or a private `LoweredProgram` helper would make the invariant harder to violate without adding much abstraction.

## Faithful / Confirmed Areas

The inline LTL claim opener is byte-faithful. C emits `never %s {    /* ` with an empty string in `-f` mode or a claim name in `-c` mode (`Src/tl_buchi.c:653-655`, `Src/tl_main.c:147-150`). Rust stores `claim_name` and formats `never {claim} {    /* ` (`crates/spin-ltl/src/tl.rs:101-104`, `crates/spin-ltl/src/tl.rs:2145-2149`); `translate_claim` passes the name through (`crates/spin-ltl/src/tl.rs:2365-2375`). The claim-mode gate pins both `never c6 {` and `never p {` bytes (`crates/spin-ltl/tests/claim_mode.rs:11-45`) and keeps `spin -f`'s two-space `never  {` (`crates/spin-ltl/tests/claim_mode.rs:48-53`).

The LTL claim ordering is faithful for the intended path. C writes inline LTL never claims to `_spin_nvr.tmp` and parses that file after the main model (`Src/main.c:1164-1174`, `Src/main.c:1202-1228`). Rust's lexer defers `ltl` blocks to EOF (`crates/spin-lexer/src/lib.rs:243-290`), and `lower_ltl` appends generated claims in that order (`crates/spin-pangen/src/claims.rs:38-65`). The `ltl_example.pml` golden confirms the claim gets `tn=1` after `init`, with matching H5 bytes (`tests/golden/ltl_example.pml/pan.h:142-155`).

Unnamed inline `ltl {}` naming is faithful: C's `optname2` uses `ltl_0`, `ltl_1`, ... (`Src/spin.y:235-241`); Rust uses the same counter in both gen.txt and lowering (`crates/spin-pangen/src/gentxt.rs:20-30`, `crates/spin-pangen/src/claims.rs:36-47`). This is separate from the anonymous source `never {}` bug above.

The H5 byte framing is faithful for matching models. C emits the leading blank line and tab-separated `_nstates`, `minseq`, `maxseq`, `_endstate` defines (`Src/pangen2.c:996-1007`), then a blank line, reverse-ready `src_ln` externs, reverse-ready `src_file` externs, and a trailing blank line (`Src/pangen2.c:606-612`). Rust mirrors that structure (`crates/spin-pangen/src/panh.rs:236-261`). `ltl_example.pml` matches exactly through the externs (`tests/golden/ltl_example.pml/pan.h:142-155`).

`find_min`'s intentional semantics look right for the cases it can control: Rust uses global `Element::global` for `minseq` (`crates/spin-pangen/src/panh.rs:270-289`), counts branch/unless sub-sequences in addition to the current element (`crates/spin-pangen/src/panh.rs:291-301`), and skips the atomic/d_step wrapper's own Seqno by recursing into the body (`crates/spin-pangen/src/panh.rs:285-287`), matching C's `e->n->sl->this` and `e->sub` handling (`Src/guided.c:91-105`). The C persistent `status & 512`/`s->minel` cache (`Src/guided.c:83-110`) is not byte-distinguishable in the currently matching H5 corpus; the active pftp issue is upstream, as shown above.

`nstates_event` omission is a documented deferral, not an LTL regression. C emits it only when `Pid_nr == eventmapnr` (`Src/pangen2.c:1004-1005`). Rust explicitly defers event-trace support (`crates/spin-pangen/src/panh.rs:248-250`, `crates/spin-pangen/src/panh.rs:211-212`). The current H5 floor miss list includes `leader_trace.pml` (`crates/spin-pangen/tests/panh_section.rs:16-29`), so the omission is not silently passing.

The two-tier H5 gate is structurally sound. The H1-H4 tier truncates at the first `} S_F_MAP;\n` plus its length (`crates/spin-pangen/tests/panh_section.rs:31`, `crates/spin-pangen/tests/panh_section.rs:83-87`), and H5 is appended after the S_F_MAP typedef (`crates/spin-pangen/src/panh.rs:214-216`, `crates/spin-pangen/src/lib.rs:102-110`). An H5-only change cannot change bytes before that boundary unless it also changes earlier facts/preamble inputs, in which case the H1-H4 tier should fail.

No production crate currently depends on `spin-pangen`: the workspace lists it as a member (`Cargo.toml:3-8`), but `spin-cli` has no dependencies (`crates/spin-cli/Cargo.toml:11-15`) and `spin-sim` depends on AST/sym/flow/parser only (`crates/spin-sim/Cargo.toml:7-12`). That makes the cache impurity latent for production, but it is still in the public generator API today (`crates/spin-pangen/src/lib.rs:82-119`).

## Simplicity Notes

The duplicate unnamed-LTL counter in `gentxt` and `claims` is small and currently faithful (`crates/spin-pangen/src/gentxt.rs:20-30`, `crates/spin-pangen/src/claims.rs:36-47`). Sharing it would be a cleanup, not a correctness requirement.

The cache is the main elegance concern. It adds filesystem state, stale invalidation, collision handling, and concurrency behavior to an otherwise deterministic generator (`crates/spin-pangen/src/claims.rs:14-21`, `crates/spin-pangen/src/claims.rs:68-87`). Removing it, or moving it into an explicit test harness/performance layer, would be simpler and more aligned with the byte-exact generator contract.
