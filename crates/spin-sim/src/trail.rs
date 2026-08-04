//! Guided-trail replay (`spin -t`) — a port of `Src/guided.c`'s `match_trail`
//! (guided.c:122-406).
//!
//! Instead of the random scheduler ([`Sim::run`]), `-t` drives step selection from a
//! `.trail` file the compiled verifier (`pan`) wrote when it found an error. Each
//! `depth:prno:nst` record names a global element number (`nst` = C's `e->Seqno`, the
//! port's [`spin_flow::Element::global`]) and the process (`prno`) that executes it.
//! The replay reuses the *same* statement engine the random simulator uses
//! ([`Sim::eval_sub`], `exec_leaf`, `dumpglobals`, `wrapup`) — only the *selection* of
//! what runs next is deterministic. Statement merging is honored via the per-element
//! `merge`/`merge_start` linkage from [`spin_pangen::trail_info`] (C's `ana_src(0,1)`,
//! guided.c:212), which drives the `keepgoing` loop (guided.c:348-388).
//!
//! Scope (this increment): the default (non-verbose) `-t` for models WITHOUT a never
//! claim — straight-line, `if`/`do`, `atomic`, `d_step`, statement merging, channels,
//! multiple processes; the assertion / invalid-end-state / timeout / process-end
//! outcomes. The verbose (`-v`) per-step trace, never-claim trails (`start_claim`,
//! guided.c:200-206 / the `-2`/`-1` records), and the interactive path are documented
//! scoped sub-cases (see [`replay_trail`]).

use std::collections::{HashMap, HashSet};

use spin_flow::{ElNode, SeqId, SeqKind};

use crate::sim::Sim;

/// Per-element statement-merge linkage + `has_code`, from [`spin_pangen::trail_info`].
pub(crate) use spin_pangen::TrailInfo;

/// How the trail file is located (`SimOpts` → C's `trailfilename`/`ntrail`).
pub(crate) struct TrailLoc<'a> {
    /// `-k file`: an explicit trail filename (`*trailfilename`, main.c:925).
    pub trailfile: Option<&'a str>,
    /// `-tN`: the trail number (`ntrail`, main.c:1013-1015); 0 = the base `.trail`.
    pub ntrail: i32,
}

impl<'a> Sim<'a> {
    /// Replay a `.trail` file (`match_trail`, guided.c:122). `cutoff` is the `-u` depth
    /// bound (0 = none, the default). `info` carries the merge linkage + `has_code`.
    /// `loc` selects the trail file relative to [`Sim::fname`] (the model path the
    /// oracle was invoked with).
    ///
    /// Never-claim trails (a `-2` `start_claim` record) and acceptance-cycle trails
    /// (a `-1` record) are SCOPED: this increment targets safety properties (no claim),
    /// which never emit those control records. If one is encountered the replay
    /// documents the gap rather than mis-scheduling (see the `-2`/`-1` arms).
    pub(crate) fn replay_trail(&mut self, cutoff: i32, info: &TrailInfo, loc: &TrailLoc) {
        self.s_trail = true;
        // guided.c:128-137 — embedded C statements are only printed on a `-t` replay,
        // not executed; warn before anything else.
        if info.has_code {
            self.out.extend_from_slice(HAS_CODE_WARNING);
        }

        // Locate + read the trail file (guided.c:148-183). On failure C prints
        // "cannot find trail file" and `alldone(1)` (exit, no wrapup).
        let contents = match self.locate_trail(loc) {
            Some((path, bytes)) => {
                // guided.c:185-188 — warn if the model is newer than the trail.
                if newer(&self.fname, &path) {
                    self.out.extend_from_slice(
                        format!("spin: warning, \"{}\" is newer than {}\n", self.fname, path)
                            .as_bytes(),
                    );
                }
                bytes
            }
            None => {
                self.out
                    .extend_from_slice(b"spin: cannot find trail file\n");
                // guided.c:181 `printf(...); alldone(1)` — a plain printf, NOT a
                // `non_fatal`, so `nr_errs` is untouched and the 1 comes from `alldone`'s
                // argument. `hard_exit` models exactly that.
                self.hard_exit = true;
                return;
            }
        };

        // `hookup()` (guided.c:57-67) pre-scans atomic/d_step starts via `huntstart`,
        // whose result is discarded (`(void) huntstart(e)`) — it is side-effect-free on
        // valid input, so there is nothing to replay here.

        // Process startup (`runnable` for each active proc — same as the random path).
        // C runs `runnable`/`setlocals` during PARSE (spin.y:149/195), BEFORE `sched()`
        // reaches `match_trail`, so local/global initializers evaluate with `Tval == 0`.
        let _ = self.startup();

        // `Tval = 1` (guided.c:189): set only AFTER startup, so `timeout` evaluates TRUE
        // during the replay itself but NOT in the initializers (the verifier takes a
        // timeout transition only when no other move is enabled, and the trail records
        // exactly that move). Placing it before `startup` would make a `byte y = timeout`
        // initializer read 1 instead of 0.
        self.rt.tval = 1;

        // No-claim path: `Have_claim`/`Skip_claim` are 0 (never-claim trails scoped).
        let have_claim = 0i32;
        let skip_claim = 0i32;

        // find_min memoization (C's `Sequence.minel`, seeded < 0) + the `512`
        // ("RATHERSMALL") visited bit (`e->status |= 512`, guided.c:89) — kept in the
        // sim, NOT baked into the shared [`spin_flow::FlowGraph`].
        let mut minel: HashMap<SeqId, i32> = HashMap::new();
        let mut visited: HashSet<usize> = HashSet::new();

        let mut merger_active = false; // set by a `-4` record (guided.c:211)
        let mut lines = TrailReader::new(&contents);

        'records: while let Some(rec) = lines.next_triple() {
            let (d, prno, nst) = rec;
            // C's `depth` is the global set by `fscanf` at the top of each iteration
            // (guided.c:199); every downstream printf (`lost_trail`, `trail ends`, the
            // wrapup state lines) reads it, so set it up front — not just before a step.
            self.rt.depth = d;

            // ---- control records (guided.c:200-234) --------------------------
            if d == -2 {
                // `start_claim(prno)` — a never claim participates. SCOPED: emit the
                // faithful "couldn't find claim" note is wrong here; instead stop with
                // the honest scope note (no-claim increment). No safety trail hits this.
                self.out.extend_from_slice(
                    b"spin: -t replay of never-claim trails is not yet supported\n",
                );
                return;
            }
            if d == -4 {
                // statement merging was used by the verifier: recompute the merge
                // linkage (already in `info`) and enable the keepgoing loop.
                merger_active = true;
                continue;
            }
            if d == -1 {
                // acceptance-cycle start — only in liveness trails (with a claim). SCOPED.
                self.out.extend_from_slice(
                    b"spin: -t replay of acceptance-cycle trails is not yet supported\n",
                );
                return;
            }
            if (-8..=-5).contains(&d) {
                // The verifier used a search permutation; the trail cannot be replayed
                // directly (guided.c:224-228).
                self.out
                    .extend_from_slice(b"spin: used search permutation, replay with ./pan -r\n");
                return;
            }

            // ---- cutoff (`-u`, guided.c:230-234) ------------------------------
            if cutoff > 0 && d >= cutoff {
                self.out.extend_from_slice(b"-------------\n");
                self.out.extend_from_slice(
                    format!("depth-limit (-u{cutoff} steps) reached\n").as_bytes(),
                );
                break;
            }

            if skip_claim != 0 && prno == 0 {
                continue;
            }

            // ---- resolve the element (`dothis->Seqno == nst`, guided.c:238-246) --
            let dothis = match self.flow.els.iter().position(|e| e.global == nst) {
                Some(e) => e,
                None => {
                    self.out.extend_from_slice(
                        format!(
                            "{:3}: proc {}, no matching stmnt {}\n",
                            d,
                            prno - have_claim,
                            nst
                        )
                        .as_bytes(),
                    );
                    self.lost_trail(&mut lines);
                    return;
                }
            };

            let mut i = self.rt.nproc - self.rt.nstop + skip_claim;

            // ---- an `@` end-state record: a process terminates (guided.c:250-273) --
            if matches!(self.flow.els[dothis].node, ElNode::Stop) {
                if prno == i - 1 {
                    // The highest live proc terminates (C `run_lst = run_lst->nxt;
                    // nstop++`). Processes die strictly LIFO, so the terminating pid is the
                    // top of `rt.procs`; mirror the random scheduler's termination exactly
                    // — unlink it from the run list, bump `nstop`, drop its priority, and
                    // POP `rt.procs` so pids stay dense (the next `run` reuses this slot).
                    let pnum = prno as usize;
                    if let Some(pos) = self.rt.run_lst.iter().position(|&p| p == pnum) {
                        self.rt.run_lst.remove(pos);
                    }
                    self.rt.nstop += 1;
                    if let Some(q) = self.rt.procs.get(pnum) {
                        self.rt.priority_sum -= q.priority;
                    }
                    self.rt.procs.pop();
                    continue;
                }
                if prno <= 1 {
                    continue; // init dies before never
                }
                self.out.extend_from_slice(
                    format!(
                        "{:3}: stop error, proc {} (i={}) trans {}, @\n",
                        d,
                        prno - have_claim,
                        i,
                        nst
                    )
                    .as_bytes(),
                );
                self.lost_trail(&mut lines);
                return;
            }

            // ---- map `prno` to a live process (guided.c:279-282) --------------
            let mut x_lst: Option<usize> = None;
            for &pid in &self.rt.run_lst {
                i -= 1;
                if i == prno {
                    x_lst = Some(pid);
                    break;
                }
            }

            let pidx = match x_lst {
                None => {
                    // guided.c:296-299 (non-verbose): unknown process — lost trail.
                    self.out
                        .extend_from_slice(format!("{:3}:\tproc  {} (?) ", d, prno).as_bytes());
                    self.lost_trail(&mut lines);
                    return;
                }
                Some(p) => {
                    // range validation (guided.c:301-314): `nst` must be within the
                    // proc's reachable [find_min .. find_max] Seqno span.
                    let body = self.rt.procs[p].body;
                    let min_seq = self.find_min(body, &mut minel, &mut visited);
                    let max_seq = self.find_max(body);
                    if nst < min_seq || nst > max_seq {
                        self.out.extend_from_slice(
                            format!("{:3}: error: invalid statement\n", d).as_bytes(),
                        );
                        continue 'records;
                    }
                    self.rt.procs[p].pc = Some(dothis);
                    p
                }
            };

            // ---- execute the step (`self.rt.depth` was set at the loop top) --------
            if matches!(
                self.flow.els[dothis].node,
                ElNode::Seq {
                    kind: SeqKind::DStep,
                    ..
                }
            ) {
                self.replay_dstep(pidx, dothis);
            } else {
                self.replay_stmt(pidx, dothis, info, merger_active);
            }
            // A C `fatal()` mid-step (div/mod-by-zero, `enabled(_pid==thisproc)`) is
            // `alldone(1)` — an immediate exit. Mirror it: stop the replay with no
            // further output (`wrapup` is already a no-op via `suppress_wrapup`, and the
            // "trail ends" line below is guarded), so we never print past C's exit point.
            if self.fatal {
                return;
            }
        }

        let ends = self.rt.depth;
        self.out
            .extend_from_slice(format!("spin: trail ends after {ends} steps\n").as_bytes());
        self.wrapup();
    }

    /// A `d_step` step (guided.c:321-345): run `eval_sub` from the wrapper across the
    /// whole body until the pc reaches the wrapper's successor, then huntele.
    fn replay_dstep(&mut self, pidx: usize, dothis: usize) {
        let after = self.flow.els[dothis].nxt;
        let mut og = Some(dothis);
        let mut g: Option<usize> = None;
        // `do { g = eval_sub(og); og = g; } while (g && g != dothis->nxt)`.
        while let Some(cur) = og {
            g = self.eval_sub(pidx, cur);
            // C prints the assertion (etc.) inline during `eval_sub`; emit + clear.
            self.flush_error();
            og = g;
            if g == after {
                break;
            }
        }
        self.rt.procs[pidx].pc = g.map(|e| self.huntele_stopat(e, 0, -1));
    }

    /// A normal step with the `keepgoing` merge loop (guided.c:348-388): execute
    /// `dothis`, huntele to the merge boundary `a`, and while the chain has not reached
    /// `a` continue with the new pc.
    fn replay_stmt(
        &mut self,
        pidx: usize,
        mut dothis: usize,
        info: &TrailInfo,
        merger_active: bool,
    ) {
        // A merge chain is bounded by the proctype's element count; this cap is a pure
        // backstop against a linkage bug looping forever. If it ever trips, trace it (like
        // the scheduler's `SPIN_TRACE` backstop) so a real bug can't hide behind a silent
        // truncation.
        const MERGE_CAP: usize = 100_000;
        for iter in 0..MERGE_CAP {
            if iter == MERGE_CAP - 1 && self.trace {
                eprintln!(
                    "spin-rs: trail merge chain exceeded {MERGE_CAP} steps at depth {} \
                     — possible merge-linkage bug (output may be truncated)",
                    self.rt.depth
                );
            }
            // `a = merge_start ? merge_start : merge` (guided.c:349-351), gated on the
            // `-4`-driven merger (merge fields are 0 before `ana_src` in C).
            let a = if merger_active {
                let (merge, merge_start) = info.merge[dothis];
                if merge_start != 0 {
                    merge_start
                } else {
                    merge
                }
            } else {
                0
            };
            let pc = self.eval_sub(pidx, dothis);
            self.flush_error();
            let pc = pc.map(|e| self.huntele_stopat(e, 0, a));
            self.rt.procs[pidx].pc = pc;
            // continue the merge chain while pc->seqno != a (guided.c:385-388).
            match pc {
                Some(p) if a != 0 && self.flow.els[p].seqno != a => {
                    dothis = p;
                }
                _ => break,
            }
        }
    }

    /// Emit a deferred error (`err`) inline, as C's `non_fatal` prints it during the
    /// statement (guided.c executes the step, the assert prints, then continues).
    fn flush_error(&mut self) {
        if let Some(msg) = self.err.take() {
            self.out.extend_from_slice(msg.as_bytes());
        }
    }

    /// `find_min` (guided.c:78-111): the minimum reachable global `Seqno` from sequence
    /// `s`, memoized in `minel` and using the `512` visited bit to avoid re-descending
    /// shared sub-sequences.
    fn find_min(
        &self,
        s: SeqId,
        minel: &mut HashMap<SeqId, i32>,
        visited: &mut HashSet<usize>,
    ) -> i32 {
        if let Some(&m) = minel.get(&s) {
            return m;
        }
        let mut m = i32::MAX;
        let mut cur = self.flow.seqs[s].frst;
        while let Some(e) = cur {
            if visited.contains(&e) {
                cur = self.flow.els[e].nxt;
                continue;
            }
            visited.insert(e);
            match &self.flow.els[e].node {
                // atomic / d_step / {} — recurse the body (C's `e->n->sl->this`).
                ElNode::Seq { body, .. } => {
                    let n = self.find_min(*body, minel, visited);
                    m = m.min(n);
                }
                // `e->sub` — if/do option branches (guided.c:101-105).
                ElNode::Branch { options, .. } => {
                    m = m.min(self.flow.els[e].global);
                    for &os in options.clone().iter() {
                        let n = self.find_min(os, minel, visited);
                        m = m.min(n);
                    }
                }
                // C distributes `unless` inline (the normal is in the frst/nxt chain, the
                // escapes live in `e->esc`, which `find_min` never walks). The port keeps
                // the normal as a sub-sequence on the node, so recurse it to reach the same
                // elements C does — and, like C, do NOT descend into the escape.
                ElNode::Unless { normal, .. } => {
                    m = m.min(self.flow.els[e].global);
                    let n = self.find_min(*normal, minel, visited);
                    m = m.min(n);
                }
                _ => {
                    m = m.min(self.flow.els[e].global);
                }
            }
            cur = self.flow.els[e].nxt;
        }
        minel.insert(s, m);
        m
    }

    /// `find_max` (guided.c:113-120): `s->last->Seqno`.
    fn find_max(&self, s: SeqId) -> i32 {
        self.flow.seqs[s]
            .last
            .map(|e| self.flow.els[e].global)
            .unwrap_or(0)
    }

    /// `lost_trail` (guided.c:408-417): drain the remaining `%d:%d:%d:%d` records,
    /// printing each (with `whichproc` — the live process's name for pid `p`, if any),
    /// then `wrapup(1)`. Only reached on a malformed / spec-mismatched trail.
    fn lost_trail(&mut self, lines: &mut TrailReader) {
        while let Some((d, p, n, l)) = lines.next_quad() {
            // `whichproc(p)` (guided.c:30-39): `(name) ` for the run-list entry whose pid
            // is `p`, else nothing.
            let who = self
                .rt
                .run_lst
                .iter()
                .find(|&&pid| self.rt.procs.get(pid).map(|q| q.pid) == Some(p))
                .and_then(|&pid| self.rt.procs.get(pid))
                .map(|q| format!("({}) ", q.name))
                .unwrap_or_default();
            self.out.extend_from_slice(
                format!("step {d}: proc  {p} {who}(state {n}) - d {l}\n").as_bytes(),
            );
        }
        self.wrapup();
    }

    /// Locate the trail file (guided.c:148-183). The primary name is `-k`'s explicit
    /// filename, else `<model>[N].trail`; C then applies the SAME fallback chain — the
    /// `.tra` truncation, then model-derived names (stripping the model's FIRST-dot
    /// extension). Crucially the model-derived fallback fires even for a `-k` path whose
    /// file is missing (C keys the fallback off `oFname`, not `snap`). Returns the
    /// resolved path (for the `newer` warning) and its bytes, or `None`.
    fn locate_trail(&self, loc: &TrailLoc) -> Option<(String, Vec<u8>)> {
        let read = |p: &str| std::fs::read(p).ok().map(|b| (p.to_string(), b));
        let named = |base: &str| -> String {
            if loc.ntrail != 0 {
                format!("{base}{}.trail", loc.ntrail)
            } else {
                format!("{base}.trail")
            }
        };
        // 1. the primary name (guided.c:148-159): `-k` verbatim, else `<model>[N].trail`.
        let primary = match loc.trailfile {
            Some(tf) => tf.to_string(),
            None => named(&self.fname),
        };
        if let Some(r) = read(&primary) {
            return Some(r);
        }
        // 2. `.tra` — strip the last two chars of the primary (guided.c:162).
        if primary.len() >= 2 {
            if let Some(r) = read(&primary[..primary.len() - 2]) {
                return Some(r);
            }
        }
        // 3-4. model-derived (guided.c:164-179): strip the model's FIRST-dot extension
        // (C's `strchr(oFname->name, '.')`), then `<stem>[N].trail` and its `.tra` — this
        // fires even for a `-k` path whose file is missing.
        if let Some(dot) = self.fname.find('.') {
            let alt = named(&self.fname[..dot]);
            if let Some(r) = read(&alt) {
                return Some(r);
            }
            if alt.len() >= 2 {
                if let Some(r) = read(&alt[..alt.len() - 2]) {
                    return Some(r);
                }
            }
        }
        None
    }
}

/// The embedded-C replay warning (guided.c:129-136), verbatim. Every line after the
/// first is indented two spaces; a Rust `\`-line-continuation would strip that leading
/// whitespace, so the lines are joined with explicit `\n  `.
const HAS_CODE_WARNING: &[u8] = concat!(
    "spin: important:\n",
    "  =======================================warning====\n",
    "  this model contains embedded c code statements\n",
    "  these statements will not be executed when the trail\n",
    "  is replayed in this way -- they are just printed,\n",
    "  which will likely lead to inaccurate variable values.\n",
    "  for an accurate replay use: ./pan -r\n",
    "  =======================================warning====\n\n",
)
.as_bytes();

/// A line-based reader over the trail file, yielding `depth:prno:nst` triples (and, for
/// `lost_trail`, `d:p:n:l` quads) — a port of C's `fscanf("%d:%d:%d\n", …)` loop. A line
/// whose three (four) colon-separated fields do not all parse as `i32` ends the iteration,
/// as `fscanf`'s match-count `< 3` (`< 4`) would. This is faithful for every real `pan`
/// trail (`%d:%d:%d` per line). It is NOT a bit-exact `fscanf` emulator on MALFORMED input
/// — `fscanf` would skip a blank line and read the next record, wrap an out-of-`i32`-range
/// integer to 32 bits, and partially assign a truncated record; here those all terminate
/// the read instead. None occurs in verifier-written trails, and neither path panics
/// (Rust `parse` degrades gracefully). Malformed-trail byte-fidelity is a documented
/// non-goal (T5.6 review).
pub(crate) struct TrailReader<'a> {
    lines: std::str::Lines<'a>,
}

impl<'a> TrailReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        // Trail files are ASCII; a non-UTF-8 byte would not parse as an int anyway.
        let s = std::str::from_utf8(bytes).unwrap_or("");
        TrailReader { lines: s.lines() }
    }

    /// `fscanf(fd, "%d:%d:%d\n", ...)`.
    fn next_triple(&mut self) -> Option<(i32, i32, i32)> {
        let line = self.lines.next()?;
        let mut it = line.split(':');
        let a = it.next()?.trim().parse().ok()?;
        let b = it.next()?.trim().parse().ok()?;
        let c = it.next()?.trim().parse().ok()?;
        Some((a, b, c))
    }

    /// `fscanf(fd, "%d:%d:%d:%d\n", ...)` (lost_trail).
    fn next_quad(&mut self) -> Option<(i32, i32, i32, i32)> {
        let line = self.lines.next()?;
        let mut it = line.split(':');
        let a = it.next()?.trim().parse().ok()?;
        let b = it.next()?.trim().parse().ok()?;
        let c = it.next()?.trim().parse().ok()?;
        let d = it.next()?.trim().parse().ok()?;
        Some((a, b, c, d))
    }
}

/// `newer(f1, f2)` (guided.c:41-55): true if `f1` (the model) is at least as new as
/// `f2` (the trail). `stat` failure on `f1` → false; on `f2` → true. C compares
/// `struct stat`'s `st_mtime`, which is whole-SECOND granularity, so two files written
/// in the same second are "equal" and the model counts as newer (C returns 1 when
/// `!(x.st_mtime < y.st_mtime)`). Truncating [`SystemTime`] to seconds reproduces that
/// exactly — a nanosecond comparison would disagree with the oracle for a
/// same-second model/trail (as a freshly generated corpus trail routinely is).
fn newer(f1: &str, f2: &str) -> bool {
    use std::fs;
    use std::time::UNIX_EPOCH;
    let secs = |p: &str| -> Option<u64> {
        fs::metadata(p)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
    };
    let Some(m1) = secs(f1) else { return false };
    let Some(m2) = secs(f2) else { return true };
    // C: `if (x.st_mtime < y.st_mtime) return 0; return 1;`
    m1 >= m2
}
