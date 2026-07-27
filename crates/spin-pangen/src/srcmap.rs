//! pan.c **C7** — the per-proctype source-map arrays (`Src/pangen3.c` `dumpsrc`/
//! `dumpskip`), which `putproc` emits to pan.c right after each proctype's transition
//! walk:
//!
//! * `src_ln{tn}[]` — the source line of each state `0..=maxel` (`0` for gap states).
//! * `src_file{tn}[]` — `S_F_MAP` ranges coalescing consecutive same-file states.
//! * `reached{tn}[]` — `1` for each state that "need not be reached" (the generic
//!   goto/skip/else/join states + branch-option/atomic-sub firsts), else `0`.
//! * `loopstate{tn};`
//!
//! The per-state data is collected during the walk, exactly as C does: [`SrcMap::putsrc`]
//! (C `putsrc`, every emitted state with a nonzero line) and [`SrcMap::putskip`] (C
//! `putskip`, the generic-case states). After the proctype loop, [`post_loop`] emits the
//! np_ `reached`/`loopstate`, then `src_all[]` and `flref[]` (`gensrc`, pangen2.c:614-630).

use std::collections::{BTreeSet, HashMap};
use std::io::Write;

/// One proctype's source-map accumulator — C's per-proc `frst` (src) and `skip`
/// (reached) lists, both reset by [`SrcMap::dump`] for the next proctype.
#[derive(Default)]
pub struct SrcMap {
    /// `putsrc`: state seqno → (source line, file). Only states with a nonzero line
    /// (C guards the call with `if (e->n->ln)`), so the rest render as gaps.
    src: HashMap<i32, (u32, Option<String>)>,
    /// `putskip`/`unskip`: the states that "need not be reached".
    skip: BTreeSet<i32>,
    /// `did_claim` (pangen3.c:204, a file-static): `short *src_claim;` is emitted once,
    /// after the first claim proctype's src arrays. Persists across proctypes (NOT
    /// cleared by [`SrcMap::dump`]); a fresh `SrcMap` per model resets it.
    did_claim: bool,
}

impl SrcMap {
    /// `putsrc` (pangen3.c:121): record state `seqno`'s source line and file. C keeps
    /// the FIRST record for a seqno (it returns on a match); each element has a unique
    /// seqno and is visited once, so this is inert, but `or_insert` keeps that
    /// keep-first invariant exact.
    pub fn putsrc(&mut self, seqno: i32, line: u32, file: Option<String>) {
        self.src.entry(seqno).or_insert((line, file));
    }

    /// `putskip` (pangen3.c:77): mark state `seqno` as one that need not be reached.
    pub fn putskip(&mut self, seqno: i32) {
        self.skip.insert(seqno);
    }

    /// `unskip` (pangen3.c:105): a state that needs to be reached after all — undo a
    /// prior `putskip`. Used for a d_step's first state (dstep.c:310): the body walk
    /// putskips it as a leaf, but the block's entry IS reached. No-op if not present
    /// (C searches the ordered list and stops), so it never removes a live state.
    pub fn unskip(&mut self, seqno: i32) {
        self.skip.remove(&seqno);
    }

    /// `dumpsrc` + `dumpskip` (pangen3.c:199/162): emit this proctype's `src_ln`,
    /// `src_file`, `reached`, and `loopstate` arrays, then clear for the next proctype.
    /// `maxel` is the proctype's state count (`p->s->maxel`); states run `0..=maxel`.
    /// `is_claim` (`pid_is_claim`) adds the one-time `short *src_claim;` after `src_file`.
    pub fn dump(&mut self, b: &mut Vec<u8>, tn: i32, maxel: i32, is_claim: bool) {
        // src_ln{tn}[]: one line number per state (0 for gaps).
        write!(b, "\nshort src_ln{tn} [] = {{\n\t").unwrap();
        let mut col = 0;
        for j in 0..=maxel {
            let ln = self.src.get(&j).map_or(0, |(l, _)| *l as i32);
            putnr(b, &mut col, ln);
        }
        b.extend_from_slice(b"};\n");

        // src_file{tn}[]: S_F_MAP ranges; gap states (no src entry) use the "-" default.
        write!(b, "S_F_MAP src_file{tn} [] = {{\n\t").unwrap();
        let mut run = FileRun::default();
        for j in 0..=maxel {
            let file = self
                .src
                .get(&j)
                .and_then(|(_, f)| f.as_deref())
                .unwrap_or("-");
            run.put(b, j, file);
        }
        run.flush(b, maxel + 1);
        b.extend_from_slice(b"};\n");

        // `short *src_claim;` once, after the first claim proctype's src_file
        // (pangen3.c:246-249); `did_claim` persists across the remaining proctypes.
        if is_claim && !self.did_claim {
            b.extend_from_slice(b"short *src_claim;\n");
            self.did_claim = true;
        }

        // reached{tn}[]: 1 for each state in the skip set.
        write!(b, "uchar reached{tn} [] = {{\n\t").unwrap();
        let mut col = 0;
        for j in 0..=maxel {
            putnr(b, &mut col, i32::from(self.skip.contains(&j)));
        }
        b.extend_from_slice(b"};\n");
        writeln!(b, "uchar *loopstate{tn};").unwrap();

        self.src.clear();
        self.skip.clear();
    }
}

/// `gensrc`'s post-`putproc` pan.c emission (pangen2.c:614-630): the np_ `reached`/
/// `loopstate`, then `src_all[]` (per-proctype state→line tables) and `flref[]` (the
/// file maps), both in `ready` (reverse-declaration) order. `ready_tns` is that order;
/// `nr_rdy` is the np_ index (`g.procs.len()`).
pub fn post_loop(b: &mut Vec<u8>, ready_tns: &[i32], nr_rdy: i32, separate: u8) {
    // `-S2` (claim side): the np_ `reached`/`loopstate` and the `src_all[]`/`flref[]`
    // model-side tables all live on the S1 model side; the claim side only forward-
    // declares the np_ `reached` (gensrc's `separate == 2` branch, pangen2.c:631-633).
    if separate == 2 {
        writeln!(b, "extern uchar reached{nr_rdy}[3];  /* np_ */").unwrap();
        return;
    }
    writeln!(b, "uchar reached{nr_rdy}[3];  /* np_ */").unwrap();
    writeln!(b, "uchar *loopstate{nr_rdy};  /* np_ */").unwrap();

    b.extend_from_slice(b"struct {\n\tint tp; short *src;\n} src_all[] = {\n");
    for &tn in ready_tns {
        writeln!(b, "\t{{ {tn}, &src_ln{tn}[0] }},").unwrap();
    }
    b.extend_from_slice(b"\t{ 0, (short *) 0 }\n};\n");

    b.extend_from_slice(b"S_F_MAP *flref[] = {\n");
    for (i, &tn) in ready_tns.iter().enumerate() {
        // `p->nxt ? ',' : ' '`: a comma for every entry but the last.
        let sep = if i + 1 < ready_tns.len() { ',' } else { ' ' };
        writeln!(b, "\tsrc_file{tn}{sep}").unwrap();
    }
    b.extend_from_slice(b"};\n\n");
}

/// `putnr` (pangen3.c:34): a `%3d, ` field, wrapping to a fresh `\t`-indented line
/// after every 8 numbers (C's `if (col++ == 8) { "\n\t"; col = 1; }`).
fn putnr(b: &mut Vec<u8>, col: &mut i32, n: i32) {
    if *col == 8 {
        b.extend_from_slice(b"\n\t");
        *col = 1;
    } else {
        *col += 1;
    }
    write!(b, "{n:3}, ").unwrap();
}

/// `putfnm`/`putfnm_flush` (pangen3.c:44-66): coalesce consecutive states sharing a
/// file into one `{ "file", from, upto }` range.
#[derive(Default)]
struct FileRun {
    last: Option<String>,
    from: i32,
}

impl FileRun {
    /// `putfnm(j, s)`: extend the open range if `s` matches; otherwise flush it as
    /// `{ "last", from, j-1 }` and open a new one at `j`.
    fn put(&mut self, b: &mut Vec<u8>, j: i32, file: &str) {
        if self.last.as_deref() == Some(file) {
            return;
        }
        if let Some(last) = &self.last {
            write!(b, "{{ \"{last}\", {}, {} }},\n\t", self.from, j - 1).unwrap();
        }
        self.last = Some(file.to_string());
        self.from = j;
    }

    /// `putfnm_flush(j)`: close the final range as `{ "last", from, j }` (no comma).
    fn flush(&mut self, b: &mut Vec<u8>, j: i32) {
        if let Some(last) = &self.last {
            writeln!(b, "{{ \"{last}\", {}, {} }}", self.from, j).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// hello.pml golden: `src_ln0 = {0,2,3,0}` (states 1,2 are lines 2,3; 0,3 are gaps),
    /// `src_file0` = "-" range, the hello.pml range, "-" range; `reached0` all zero.
    #[test]
    fn dump_matches_hello_golden() {
        let mut m = SrcMap::default();
        let hello = Some("/home/dougct/Spin/Examples/hello.pml".to_string());
        m.putsrc(1, 2, hello.clone());
        m.putsrc(2, 3, hello);
        let mut b = Vec::new();
        m.dump(&mut b, 0, 3, false);
        assert_eq!(
            String::from_utf8(b).unwrap(),
            "\nshort src_ln0 [] = {\n\
             \t  0,   2,   3,   0, };\n\
             S_F_MAP src_file0 [] = {\n\
             \t{ \"-\", 0, 0 },\n\
             \t{ \"/home/dougct/Spin/Examples/hello.pml\", 1, 2 },\n\
             \t{ \"-\", 3, 4 }\n\
             };\n\
             uchar reached0 [] = {\n\
             \t  0,   0,   0,   0, };\n\
             uchar *loopstate0;\n"
        );
    }

    /// A reached state (in the skip set) renders `1`.
    #[test]
    fn dump_marks_reached_states() {
        let mut m = SrcMap::default();
        m.putskip(2);
        let mut b = Vec::new();
        m.dump(&mut b, 0, 3, false);
        let s = String::from_utf8(b).unwrap();
        assert!(s.contains("uchar reached0 [] = {\n\t  0,   0,   1,   0, };\n"));
    }

    /// `unskip` removes a state from the skip set (a d_step's first state, which was
    /// putskip'd as a leaf but IS reached). A no-op for a state not in the set.
    #[test]
    fn unskip_removes_a_skipped_state() {
        let mut m = SrcMap::default();
        m.putskip(2);
        m.putskip(3);
        m.unskip(2);
        m.unskip(9); // not present: no-op
        let mut b = Vec::new();
        m.dump(&mut b, 0, 3, false);
        let s = String::from_utf8(b).unwrap();
        // state 2 unskipped -> 0, state 3 still skipped -> 1.
        assert!(s.contains("uchar reached0 [] = {\n\t  0,   0,   0,   1, };\n"));
    }

    /// A claim proctype (`is_claim`) emits `short *src_claim;` once — after its
    /// `src_file`, before `reached` — and not again for later proctypes.
    #[test]
    fn dump_emits_src_claim_once_for_claims() {
        let mut m = SrcMap::default();
        let mut b = Vec::new();
        m.dump(&mut b, 1, 3, true); // the claim proctype
        let s = String::from_utf8(b).unwrap();
        assert!(s.contains("};\nshort *src_claim;\nuchar reached1 [] = {"));
        // A following proctype does not repeat it.
        let mut b2 = Vec::new();
        m.dump(&mut b2, 0, 3, false);
        assert!(!String::from_utf8(b2).unwrap().contains("src_claim"));
    }

    /// hello.pml post-loop: np_ reached/loopstate (index 1), then src_all/flref for the
    /// single proctype 0.
    #[test]
    fn post_loop_matches_hello_golden() {
        let mut b = Vec::new();
        post_loop(&mut b, &[0], 1, 0);
        assert_eq!(
            String::from_utf8(b).unwrap(),
            "uchar reached1[3];  /* np_ */\n\
             uchar *loopstate1;  /* np_ */\n\
             struct {\n\
             \tint tp; short *src;\n\
             } src_all[] = {\n\
             \t{ 0, &src_ln0[0] },\n\
             \t{ 0, (short *) 0 }\n\
             };\n\
             S_F_MAP *flref[] = {\n\
             \tsrc_file0 \n\
             };\n\n"
        );
    }

    /// putnr wraps to a fresh tab-indented line after every 8 numbers.
    #[test]
    fn putnr_wraps_after_eight() {
        let mut b = Vec::new();
        let mut col = 0;
        for n in 0..10 {
            putnr(&mut b, &mut col, n);
        }
        let s = String::from_utf8(b).unwrap();
        // 8 numbers, then "\n\t", then the 9th/10th.
        assert_eq!(s, "  0,   1,   2,   3,   4,   5,   6,   7, \n\t  8,   9, ");
    }
}
