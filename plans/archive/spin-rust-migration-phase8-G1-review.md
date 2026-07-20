# Phase 8 G.1 Review - MergeChain Refactor

## Verdict

PROVABLY faithful for the mechanics changed by commit `588849f`. I do not see a G.1-introduced byte divergence or hack.

The new `MergeChain` in `crates/spin-pangen/src/pant.rs:967-1017` preserves the processed-step set for all three original consumers:

- `case_cache` C oracle: `Src/pangen2.c:1793-1824`
- `nrhops` C oracle: `Src/pangen2.c:1475-1514`
- `lastfirst` C oracle: `Src/pangen2.c:1618-1646`

The corpus floor should not rise for this refactor; byte identity staying at pan.t/m/b = 32/28/29 is the correct gate.

## Ranked Findings

No CRITICAL, MAJOR, MINOR, or NIT findings against Batch G.1.

I found two pre-existing C-oracle gaps adjacent to this code, but neither was introduced by this refactor:

- `Src/pangen2.c:1817` calls `lab_transfer(e, f)` inside the `case_cache` merge loop. The Rust loop at `crates/spin-pangen/src/pant.rs:739-755` does not transfer labels. This was already absent before G.1; the diff only replaced the walker with `MergeChain` and kept the loop body semantics otherwise unchanged. Classification: LATENT gap, pre-existing, not a G.1 regression.
- `Src/pangen2.c:1503-1509` emits a `// bad hop ...` diagnostic from `nrhops` on a bad hop. Rust `nrhops` at `crates/spin-pangen/src/pant.rs:1021-1033` does not emit that diagnostic; the previous Rust `nrhops` also did not. Classification: LATENT gap, pre-existing, not a G.1 regression.

## Correctness Proof

### Stop-Check Order Fidelity

C `case_cache` advances, then checks stopat first via the outer `if (f && f->seqno != ntarget)`, and only then tests bad-hop inside that block:

```c
Src/pangen2.c:1806-1811
if (f && f->seqno != ntarget)
{       if (!f->merge && !f->merge_single)
        {       fprintf(fd_tm, "/* stop at bad hop %d, %d */\n\t\t",
                        f->seqno, ntarget);
                goto out;
        }
```

C `nrhops` uses an explicit guard on the bad-hop test:

```c
Src/pangen2.c:1503-1511
if (f && !f->merge && !f->merge_single && f->seqno != stopat)
        break;
} while (f && f->seqno != stopat);
```

C `lastfirst` combines the stop checks:

```c
Src/pangen2.c:1631-1633
if (!f || f->seqno == stopat
|| (!f->merge && !f->merge_single))
        return;
```

Rust `MergeChain` checks stopat before bad-hop:

```rust
crates/spin-pangen/src/pant.rs:1000-1012
if self.g.el(f).seqno == self.stopat {
    self.done = true;
    return None;
}
let fm = self.merge.get(f);
if fm.merge == 0 && fm.merge_single == 0 {
    self.bad_hop = Some(self.g.el(f).seqno);
    self.done = true;
    return None;
}
```

For the edge case where a candidate step has both `seqno == stopat` and `merge == 0 && merge_single == 0`:

- `case_cache`: does not enter the outer `seqno != ntarget` block, so no bad-hop comment and no processing.
- `nrhops`: the bad-hop condition is false because of `seqno != stopat`; the while condition then stops. No processing of stopat after the advance.
- `lastfirst`: returns immediately because `seqno == stopat` is the first true disjunct. No `dobackward`.
- `MergeChain`: returns `None` before reading merge facts for bad-hop, leaves `bad_hop = None`, and yields no item.

So the BOTH case is treated as a stopat-stop, not a bad hop, in all implementations.

### nrhops Counting

C `nrhops` initializes `f = e` and counts at the top of the `do` body before advancing:

```c
Src/pangen2.c:1489-1491
do {
        cnt += nr_bup(f);
```

Then it advances at `Src/pangen2.c:1492-1501`, breaks on a guarded bad hop at `1503-1509`, and loops only while `f && f->seqno != stopat` at `1511`.

Therefore C counts:

1. The start element `e`, exactly once.
2. Each yielded good merged step, counted at the top of that step's next loop iteration.
3. Not the stopat element, because the loop exits after advancing to stopat and before the next top-of-loop count.
4. Not the bad-hop element, because the break happens immediately after advancing to it and before the next top-of-loop count.

Rust now spells the same set directly:

```rust
crates/spin-pangen/src/pant.rs:1028-1031
let mut cnt = nr_bup(&g.el(eid).node, &merge.get(eid).dead);
for f in MergeChain::new(g, merge, eid, stopat) {
    cnt += nr_bup(&g.el(f).node, &merge.get(f).dead);
}
```

`MergeChain` never yields start, stopat, bad-hop, or chain exhaustion. So Rust counts start exactly once plus each good merged step, and excludes the bad-hop and stopat elements.

### lastfirst Order

C `lastfirst` advances from `fin` to `f`, recursively walks deeper, then calls `dobackward(f, casenr)` on unwind:

```c
Src/pangen2.c:1634-1645
lastfirst(stopat, f, casenr);
dobackward(f, casenr);
```

For a chain `start -> A -> B -> C -> stopat`, C calls:

1. `lastfirst(start)` advances to `A`, recurses.
2. `lastfirst(A)` advances to `B`, recurses.
3. `lastfirst(B)` advances to `C`, recurses.
4. `lastfirst(C)` advances to `stopat`, returns.
5. Unwind emits `dobackward(C)`, then `dobackward(B)`, then `dobackward(A)`.

Rust collects the forward chain and reverses it:

```rust
crates/spin-pangen/src/pant.rs:877-880
let chain: Vec<ElId> = MergeChain::new(self.g, self.merge, fin, stopat).collect();
for &f in chain.iter().rev() {
    self.dobackward(tb, ctx, bup, f, casenr);
}
```

The collected vector is `[A, B, C]`; `.rev()` emits `C, B, A`, identical to C recursion unwind.

### Bad-Hop Comment Byte Position

C `case_cache` emits the bad-hop comment from inside the loop and immediately jumps to `out`, where `_m = ...` follows:

```c
Src/pangen2.c:1807-1810
if (!f->merge && !f->merge_single)
{       fprintf(fd_tm, "/* stop at bad hop %d, %d */\n\t\t",
                f->seqno, ntarget);
        goto out;
}

Src/pangen2.c:1824-1827
out:
fprintf(fd_tm, "_m = %d", getweight(e->n));
...
fprintf(fd_tm, "; goto P999; /* %d */\n", YZcnt);
```

Rust emits all yielded good steps, then checks `chain.bad_hop` before `_m = ...`:

```rust
crates/spin-pangen/src/pant.rs:739-760
for f in chain.by_ref() { ... }
if let Some(badseq) = chain.bad_hop {
    b.tm.extend_from_slice(
        format!("/* stop at bad hop {badseq}, {ntarget} */\n\t\t").as_bytes(),
    );
}

crates/spin-pangen/src/pant.rs:764-770
"_m = {}; goto P999; /* {} */\n"
```

Because `MergeChain::next` sets `bad_hop` and `done` before yielding the bad-hop element (`pant.rs:1008-1012`), a bad hop is necessarily the terminal non-yielded candidate. The post-loop emission lands after the last processed merge step and before `_m = ...`, byte-equivalent to C's `goto out` path.

### Eager Collection / Borrow Lifetime

The walk reads only immutable `FlowGraph` and `MergeFacts` data:

- `MergeChain` stores `g: &'a FlowGraph` and `merge: &'a MergeFacts` at `crates/spin-pangen/src/pant.rs:967-974`.
- `next_el` reads `g.el(eid).node`, `target`, `seqno`, `status`, and `nxt` at `pant.rs:940-953`.
- `MergeChain::next` reads `seqno`, `merge`, and `merge_single` at `pant.rs:1000-1012`.

The loop bodies mutate output buffers, `CaseBackup`, and `self.marks`, but not the graph or merge facts:

- `case_cache` body mutates `b.tm`, `bup.yzcnt`, and `self.marks` at `pant.rs:739-755`.
- `doforward` mutates output and backup bookkeeping at `pant.rs:821-862`.
- `dobackward` mutates output and backup bookkeeping at `pant.rs:886-918`.

`self.marks` mirrors C `merge_mark` state and is read by later `case_cache` calls, not by `MergeChain`. The iterator's copied `&FlowGraph` / `&MergeFacts` references allow `&mut self` loop bodies without changing the data the walker consults. Therefore interleaved C recursion/lazy walking and Rust eager collection are sequence-equivalent.

### bad_hop Field Semantics

`bad_hop` is set only on the genuine bad-hop path:

```rust
crates/spin-pangen/src/pant.rs:1008-1012
let fm = self.merge.get(f);
if fm.merge == 0 && fm.merge_single == 0 {
    self.bad_hop = Some(self.g.el(f).seqno);
    self.done = true;
    return None;
}
```

It is not set on chain exhaustion:

```rust
crates/spin-pangen/src/pant.rs:996-999
let Some(f) = next_el(...) else {
    self.done = true;
    return None;
};
```

It is not set on stopat:

```rust
crates/spin-pangen/src/pant.rs:1002-1005
if self.g.el(f).seqno == self.stopat {
    self.done = true;
    return None;
}
```

So `case_cache`'s post-loop `chain.bad_hop` diagnostic cannot fire for stopat or exhaustion.

## Simplicity / Elegance

The iterator is the right shape for this refactor. The three old consumers shared the same advance/stop rule but differed in what they did with yielded good steps; `Iterator<Item = ElId>` captures that boundary cleanly.

`for f in chain.by_ref()` plus a post-loop `chain.bad_hop` check is idiomatic enough and keeps `case_cache` byte-position control obvious. A stop-reason enum would make the termination state more explicit, but it would add ceremony without improving the three call sites much. Returning `(Vec<ElId>, Option<i32>)` would be worse for `nrhops` and `case_cache` because they do not need allocation.

The borrow split is idiomatic Rust for this file: `MergeChain` holds immutable references to the graph/facts while `case_cache` keeps mutating buffers, backup bookkeeping, and `self.marks`. That avoids cloning element data and keeps the walker read-only.

The only mild simplification to consider later is replacing the `done: bool` with `cur: Option<ElId>` or a private `Stop` state if more stop reasons are added. As written, `done` is straightforward and not over-abstracted.
