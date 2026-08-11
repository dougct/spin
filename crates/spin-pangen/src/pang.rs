//! pan.c Stage G — the runtime-engine bulk (`gen*` sections, plan 8.G1-8.G13).
//!
//! This is everything `gensrc` writes to `fd_tc` **after** the transition walk
//! (`putproc`): the `genheader` tail (`spin_c_typ`), `genaddproc` (`addproc()` +
//! the `Addproc` init switch), `genother` (the DFS/BFS search engine templates +
//! `do_reach`/`iniglobals`), `genaddqueue`/`genunio`/`genconditionals`/`gensvmap`
//! (queue machinery), `active_procs`, the `Dfa`/`Xpt` templates, the `c_wrapper`/
//! `c_chandump` c_code dumps, and the `t_id_lkup` tail (`Src/pangen2.c:764-769`).
//!
//! Every emission mirrors C's exact `fd_tc` statement order (plan D3). The pan.h
//! (`fd_th`) and pan.t (`fd_tt`) content these same C functions interleave is owned
//! by [`crate::panh`] / [`crate::pant`]; this module writes **only** `fd_tc`. Runs
//! only when the walk completed (like [`crate::panh::tail`]); a bailed walk leaves
//! pan.c ending at the source-map tables, still a valid golden prefix.

use std::collections::{HashMap, HashSet};
use std::io::Write;

use spin_ast::{Init, Program, Unit};
use spin_flow::{ElNode, FlowGraph, ProcEntry, ProcKind, SeqId};
use spin_sym::{Symbol, SymbolTable, BIT, BYTE, CHAN, INT, MTYPE, SHORT, STRUCT, UNSIGNED};

use crate::emit::{ntimes, Buffers};
use crate::facts::{ChanFacts, ModelFacts};
use crate::globals::ProcMeta;
use crate::putstmnt::PutCtx;
use crate::templates::{
    ADDP0, ADDP1, ADDQ0, ADDQ1, ADDQ11, ADDQ2, ADDQ3, ADDQ4, ADDQ5, CODE0, CODE2A, CODE2C, CODE2D,
    CODE2E, DFA, R0, R00, R0A, R13_, R14_, R15_, R2, R3, R4, R5, R6, R7A, R7B, R8A, R8B, SVMAP,
    XPT,
};

/// `Types[]` (pangen1.c:41) — the type-group emission order shared by `dolocal`/
/// `doglobal` LOGV/PUTV and `c_splurge`.
const TYPES: [i32; 8] = [UNSIGNED, BIT, BYTE, CHAN, MTYPE, SHORT, INT, STRUCT];

/// Emit the pan.c runtime engine (everything after the walk's source-map tables).
/// `meta` supplies the per-proc metadata `PutCtx` needs to render var initializers;
/// `hidden` is the auto-hidden (dead) global set (drives the `now.` prefix).
#[allow(clippy::too_many_arguments)]
pub fn emit_engine(
    b: &mut Buffers,
    f: &ModelFacts,
    syms: &SymbolTable,
    g: &FlowGraph,
    prog: &Program,
    meta: &ProcMeta,
    hidden: &HashSet<String>,
    diags: &mut Vec<spin_ast::Diagnostic>,
) {
    let nr_rdy = g.procs.len() as i32;
    let npars = meta.npars();
    // Per-(context,name) variable initializers, gathered once from the AST (the
    // symbol table carries types but not the `= expr` a var was declared with).
    let inits = collect_inits(prog);
    // (proc, label) pairs referenced by a remote `proc@label` (post-decomposition,
    // `RemoteLabelNum` retains the names) — these labels get a `visstate` marker.
    let visible = collect_visible_labels(prog, f.separate);

    // genheader tail (pangen1.c:170-176): the `spin_c_typ` claim-type table. The
    // per-P-struct + `Air`/`NCLAIMS` parts of genheader are pan.h (owned by panh).
    genheader_tail(&mut b.tc, f.nclaims);

    genaddproc(b, f, syms, g, prog, meta, &inits, npars, nr_rdy);
    genother(
        &mut b.tc, f, syms, g, prog, meta, &inits, hidden, &visible, nr_rdy, diags,
    );
    genaddqueue(&mut b.tc, f, nr_rdy);
    genunio(&mut b.tc, f);
    genconditionals(&mut b.tc, f, syms, g);
    gensvmap(&mut b.tc);
    active_procs(&mut b.tc, g);

    ntimes(&mut b.tc, 0, 1, DFA);
    ntimes(&mut b.tc, 0, 1, XPT);

    // set_recvs (spit_recvs, pangen5.c) for a pure-rendezvous model. The pan.h
    // `Is_Recv[]` decl is owned by panh; this is the fd_tc `set_recvs` body.
    if f.u_sync > 0 && f.u_async == 0 {
        spit_recvs(&mut b.tc, g, f.rvopt);
    }

    c_wrapper(&mut b.tc, syms, g, prog, hidden);
    c_chandump(&mut b.tc, f);

    // t_id_lkup + the pan.p include guard + end marker (pangen2.c:764-769). `globmax`
    // is a side effect of `find_max`, called from putproc (pangen2.c:1000); under `-S1`
    // the claim's putproc returns early (before find_max), so it does not raise globmax.
    let globmax = g
        .procs
        .iter()
        .filter(|p| !(f.separate == 1 && matches!(p.kind, ProcKind::Never)))
        .map(|p| find_max(g, p.body))
        .max()
        .unwrap_or(0);
    writeln!(b.tc, "\nTrans *t_id_lkup[{}];\n", globmax + 1).unwrap();
    b.tc.extend_from_slice(b"\n#ifdef BFS_PAR\n\t#include \"pan.p\"\n#endif\n");
    b.tc.extend_from_slice(b"\n/* end of pan.c */\n");
}

/// pan_t.c (`-S2`, claim side): the `gensrc` `separate == 2` else-branch (pangen2.c:
/// 693-733) — everything the claim engine needs after the walk's source-map + `reached2`
/// (emitted by [`crate::pant::emit_tables`]): `genheader`'s `spin_c_typ`, the model-side
/// `extern` block, `ini_claim` (which calls `set_claim`, runs `genother`'s claim-only
/// R0/R00/end_labs/R0a, then the `switch (n)` `genaddproc` claim/np_ cases), `step_claim`
/// (its body `#include "pan_t.m"`), `rev_claim`, `#include TRANSITIONS`, `t_id_lkup`, and
/// the end marker. Replaces [`emit_engine`] for `-S2` (writes `fd_tc` only).
#[allow(clippy::too_many_arguments)]
pub fn emit_claim_side(
    b: &mut Buffers,
    f: &ModelFacts,
    syms: &SymbolTable,
    g: &FlowGraph,
    prog: &Program,
    meta: &ProcMeta,
    diags: &mut Vec<spin_ast::Diagnostic>,
) {
    let nr_rdy = g.procs.len() as i32;
    let inits = collect_inits(prog);
    let visible = collect_visible_labels(prog, f.separate);

    // genheader tail (pangen1.c:191): `spin_c_typ` — emitted to fd_tc right after
    // `gencodetable` (which `-S2` skips), before the `extern` block.
    genheader_tail(&mut b.tc, f.nclaims);

    // The model-side externs the claim engine references (pangen2.c:698-711).
    b.tc.extend_from_slice(
        b"extern int Maxbody;\n\
          #if VECTORSZ>32000\n\
          \textern int *proc_offset;\n\
          #else\n\
          \textern short *proc_offset;\n\
          #endif\n\
          extern uchar *proc_skip;\n\
          extern uchar *reached[];\n\
          extern uchar *accpstate[];\n\
          extern uchar *progstate[];\n\
          extern uchar *loopstate[];\n\
          extern uchar *stopstate[];\n\
          extern uchar *visstate[];\n\n\
          extern short *mapstate[];\n",
    );

    // ini_claim header (pangen2.c:713-719).
    b.tc.extend_from_slice(
        b"void\nini_claim(int n, int h)\n{\
          \textern State now;\n\
          \textern void set_claim(void);\n\n\
          #ifdef PROV\n\
          \t#include PROV\n\
          #endif\n\
          \tset_claim();\n",
    );

    // genother (pangen1.c:341-389, `case 2`): the claim's R0/R00 (property-grouped), a
    // blank line, its `end_labs` accept/end/progress/visstate markers, then R0a
    // (`retrans`). No `Code0`, no `do_reach`/`iniglobals` (the model side's).
    for (tn, p) in g.procs.iter().enumerate().rev() {
        if !matches!(p.kind, ProcKind::Never) {
            continue;
        }
        let tn = tn as i32;
        ntimes(&mut b.tc, tn, tn + 1, R0);
        b.tc.extend_from_slice(b"#ifdef HAS_CODE\n");
        ntimes(&mut b.tc, tn, tn + 1, R00);
        b.tc.extend_from_slice(b"#endif\n");
    }
    b.tc.extend_from_slice(b"\n");
    for (tn, p) in g.procs.iter().enumerate().rev() {
        if !matches!(p.kind, ProcKind::Never) {
            continue;
        }
        end_labs(&mut b.tc, g, prog, &visible, p, tn as i32, diags);
    }
    for (tn, p) in g.procs.iter().enumerate().rev() {
        if !matches!(p.kind, ProcKind::Never) {
            continue;
        }
        ntimes(&mut b.tc, tn as i32, tn as i32 + 1, R0A);
    }

    // switch (n) { … } — genaddproc's `shortcut` path (pangen1.c:294-303): multi_init
    // (nclaims>1), the np_ case (tc_predef_np), and each claim's `put_pinit` case (every
    // non-claim `put_pinit` returns early under `-S2`). Then close ini_claim.
    b.tc.extend_from_slice(b"\n\tswitch (n) {\n");
    if f.nclaims > 1 {
        multi_init(&mut b.tc, g, nr_rdy, f.nclaims);
    }
    tc_predef_np(&mut b.tc, nr_rdy, f.separate);
    for (tn, p) in g.procs.iter().enumerate().rev() {
        put_pinit(
            &mut b.tc, syms, g, prog, meta, &inits, &f.chans, tn as i32, p, f.separate,
        );
    }
    b.tc.extend_from_slice(b"\t}\n\n}\n");

    // step_claim / rev_claim wrappers (pangen2.c:725-732).
    b.tc.extend_from_slice(
        b"int\nstep_claim(int o_pm, int tau, int tt, int ot, Trans *t)\n\
          {\tint forw = t->forw; int _m = 0; extern char *noptr; int II=0;\n\
          \textern State now;\n\
          #define continue\treturn 0\n\
          #include \"pan_t.m\"\n\
          P999:\n\treturn _m;\n}\n\
          #undef continue\n\
          int\nrev_claim(int backw)\n{ return 0; }\n\
          #include TRANSITIONS\n",
    );

    // t_id_lkup + end marker (pangen2.c:764-769). `globmax` is find_max's side effect,
    // raised only by walked procs — under `-S2` that is the claim(s) only (non-claim
    // putproc returns before find_max, pangen2.c:987-1000). No BFS_PAR include (`-S2`
    // skips it, pangen2.c:766).
    let globmax = g
        .procs
        .iter()
        .filter(|p| matches!(p.kind, ProcKind::Never))
        .map(|p| find_max(g, p.body))
        .max()
        .unwrap_or(0);
    writeln!(b.tc, "\nTrans *t_id_lkup[{}];\n", globmax + 1).unwrap();
    b.tc.extend_from_slice(b"\n/* end of pan.c */\n");
}

/// `genheader` tail (pangen1.c:170-176): `uchar spin_c_typ[NCLAIMS];`, wrapped in
/// `#ifndef NOCLAIM` for the multi-claim aggregate case.
fn genheader_tail(b: &mut Vec<u8>, nclaims: i32) {
    if nclaims > 1 {
        b.extend_from_slice(
            b"#ifndef NOCLAIM\nuchar spin_c_typ[NCLAIMS]; /* claim-types */\n#endif\n",
        );
    } else {
        b.extend_from_slice(b"uchar spin_c_typ[NCLAIMS]; /* claim-types */\n");
    }
}

/// `genaddproc` (pangen1.c:253-336): the `addproc()` routine (`R2`/`R7b`/`Addp0`/
/// `R5`/`Addp1` templates) and the per-proctype `Addproc` init switch
/// (`tc_predef_np` np_ case + `put_pinit` per ready proc). `fd_tc` only.
#[allow(clippy::too_many_arguments)]
fn genaddproc(
    b: &mut Buffers,
    f: &ModelFacts,
    syms: &SymbolTable,
    g: &FlowGraph,
    prog: &Program,
    meta: &ProcMeta,
    inits: &Inits,
    npars: i32,
    nr_rdy: i32,
) {
    let tc = &mut b.tc;

    ntimes(tc, nr_rdy + 1, nr_rdy + 2, R2); // +1 for np_

    tc.extend_from_slice(b"#ifdef TRIX\nint what_p_size(int);\nint what_q_size(int);\n\n");
    ntimes(tc, 0, 1, R7A);
    tc.extend_from_slice(b"#endif\n\n");

    ntimes(tc, 0, 1, R7B);

    tc.extend_from_slice(b"int\naddproc(int calling_pid, int priority, int n");
    for i in 0..npars {
        write!(tc, ", int par{i}").unwrap();
    }
    ntimes(tc, 0, 1, ADDP0);
    ntimes(tc, 1, nr_rdy + 1, R5); // +1 for np_
    if f.nclaims > 1 {
        tc.extend_from_slice(b"#ifndef NOCLAIM\n");
        ntimes(tc, nr_rdy + 1, nr_rdy + 2, R5);
        tc.extend_from_slice(b"#endif\n");
    }
    ntimes(tc, 0, 1, ADDP1);

    // (has_provided emits a `provided()` header to fd_tt here — pathfinder only.)

    // multi_init (nclaims>1, pangen1.c:295-297): the aggregate "claim select" case,
    // emitted BEFORE np_ and the per-proc cases. The individual claims still get
    // their own put_pinit cases below.
    if f.nclaims > 1 {
        multi_init(tc, g, nr_rdy, f.nclaims);
    }

    // The init switch body: np_ (tc_predef_np) first, then each ready proc in
    // reverse-declaration order (`for p in ready`), then closed by `R6`.
    tc_predef_np(tc, nr_rdy, f.separate);
    for (tn, p) in g.procs.iter().enumerate().rev() {
        put_pinit(
            tc, syms, g, prog, meta, inits, &f.chans, tn as i32, p, f.separate,
        );
    }

    ntimes(tc, npars, npars + 1, R6); // i == Npars
                                      // The `collapse` sizeof(P%d) switch: `separate == 0` includes np_ (range
                                      // `[1, nrRdy+1)`); `-S1`/`-S2` drop it (`[1, nrRdy)`, pangen1.c:312-315).
    let r5_hi = if f.separate == 0 { nr_rdy + 1 } else { nr_rdy };
    ntimes(tc, 1, r5_hi, R5);
    ntimes(tc, 0, 1, R8A);
}

/// `multi_init` (pangen1.c:1075-1114) — the multi-claim (`nclaims>1`) aggregate
/// "claim select" case in the `Addproc` switch. It seeds the aggregate P-struct
/// (`P{nrRdy+1}`) `c_cur[]`/`spin_c_typ[]` arrays from every ready claim (in `ready`
/// order = descending `tn`), records the default initial claim (the FIRST claim in
/// the model = LAST in `ready`, when `--nrc==0`), and dispatches `select_claim`.
fn multi_init(b: &mut Vec<u8>, g: &FlowGraph, nr_rdy: i32, nclaims: i32) {
    let i = nr_rdy + 1; // the aggregate claim's tn
    b.extend_from_slice(b"#ifndef NOCLAIM\n");
    writeln!(b, "\tcase {i}:\t/* claim select */").unwrap();
    // `ready` = g.procs reversed; `j` is the ready-list index (C increments it for
    // EVERY ready proc, acting only on claims — claims sit at the front of `ready`).
    let mut nrc = nclaims;
    for (j, (tn, p)) in g.procs.iter().enumerate().rev().enumerate() {
        if p.kind != ProcKind::Never {
            continue;
        }
        let tn = tn as i32;
        let ini = proc_ini(g, p.body);
        let name = &p.name;
        writeln!(b, "\t\tspin_c_typ[{j}] = {tn}; /* {name} */").unwrap();
        writeln!(b, "\t\t((P{i} *)pptr(h))->c_cur[{j}] = {ini};").unwrap();
        writeln!(b, "\t\treached{tn}[{ini}]=1;").unwrap();
        nrc -= 1;
        if nrc == 0 {
            // the default initial claim = first in the model (last in `ready`)
            writeln!(b, "\t\t((P{i} *)pptr(h))->_t = {tn};").unwrap();
            writeln!(b, "\t\t((P{i} *)pptr(h))->_p = {ini};").unwrap();
            writeln!(b, "\t\t((P{i} *)pptr(h))->_n = {j}; /* {name} */").unwrap();
            writeln!(b, "\t\tsrc_claim = src_ln{tn};").unwrap();
            b.extend_from_slice(b"#ifndef BFS\n");
            b.extend_from_slice(b"\t\tif (whichclaim == -1 && claimname == NULL)\n");
            writeln!(b, "\t\t\tprintf(\"pan: ltl formula {name}\\n\");").unwrap();
            b.extend_from_slice(b"#endif\n");
        }
    }
    b.extend_from_slice(b"\t\tif (whichclaim != -1)\n");
    b.extend_from_slice(b"\t\t{\tselect_claim(whichclaim);\n");
    b.extend_from_slice(b"\t\t}\n");
    b.extend_from_slice(b"\t\tbreak;\n\n");
    b.extend_from_slice(b"#endif\n");
}

/// `tc_predef_np` (pangen1.c:1049-1073) — the `fd_tc` np_ init-switch case. The
/// `fd_th` `_NP_`/`_nstatesN`/`_startN` defines are owned by panh.
fn tc_predef_np(b: &mut Vec<u8>, nr_rdy: i32, separate: u8) {
    writeln!(b, "\tcase {nr_rdy}:\t/* np_ */").unwrap();
    // `-S1`: the np_ automaton is initialized on the claim side, so the model init
    // switch just defers to `ini_claim` (pangen1.c:1058).
    if separate == 1 {
        writeln!(b, "\t\tini_claim({nr_rdy}, h);").unwrap();
        b.extend_from_slice(b"\t\tbreak;\n");
        return;
    }
    writeln!(b, "\t\t((P{nr_rdy} *)pptr(h))->_t = {nr_rdy};").unwrap();
    writeln!(b, "\t\t((P{nr_rdy} *)pptr(h))->_p = 0;").unwrap();
    b.extend_from_slice(b"#ifdef HAS_PRIORITY\n");
    writeln!(b, "\t\t((P{nr_rdy} *)pptr(h))->_priority = priority;").unwrap();
    b.extend_from_slice(b"#endif\n");
    writeln!(b, "\t\treached{nr_rdy}[0] = 1;").unwrap();
    writeln!(b, "\t\taccpstate[{nr_rdy}][1] = 1;").unwrap();
    b.extend_from_slice(b"\t\tbreak;\n");
}

/// `put_pinit` (pangen1.c:1117-1204) — one proctype's `Addproc` init case (`fd_tc`
/// side): set `_t`/`_p`/`_priority`, mark the start state reached, assign formal
/// params from `par%d`, initialise locals (`dolocal` INIV + VAR_RANGES LOGV), and
/// call `locinit`. The `fd_th` `_startN` define is owned by panh.
#[allow(clippy::too_many_arguments)]
fn put_pinit(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    g: &FlowGraph,
    prog: &Program,
    meta: &ProcMeta,
    inits: &Inits,
    chans: &[ChanFacts],
    tn: i32,
    p: &ProcEntry,
    separate: u8,
) {
    let ini = proc_ini(g, p.body);
    let name = &p.name;
    // `-S2` (claim side): every NON-claim proc's init case lives on the model side; its
    // `put_pinit` returns BEFORE emitting anything (pangen1.c:1132-1134). Check before
    // the `case {tn}:` header so no stray case leaks into the claim's `ini_claim`.
    if separate == 2 && p.kind != ProcKind::Never {
        return;
    }
    writeln!(b, "\tcase {tn}:\t/* {name} */").unwrap();
    // `-S1`: the claim proctype is initialized on the claim side; the model init switch
    // defers to `ini_claim` and stops (put_pinit's separate==1 early return,
    // pangen1.c:1125-1130).
    if separate == 1 && p.kind == ProcKind::Never {
        writeln!(b, "\t\tini_claim({tn}, h);").unwrap();
        b.extend_from_slice(b"\t\tbreak;\n");
        return;
    }
    writeln!(b, "\t\t((P{tn} *)pptr(h))->_t = {tn};").unwrap();
    writeln!(b, "\t\t((P{tn} *)pptr(h))->_p = {ini};").unwrap();
    b.extend_from_slice(b"#ifdef HAS_PRIORITY\n");
    let prio = if p.priority < 1 { 1 } else { p.priority };
    writeln!(
        b,
        "\t\t((P{tn} *)pptr(h))->_priority = priority; /* was: {prio} */"
    )
    .unwrap();
    b.extend_from_slice(b"#endif\n");
    writeln!(b, "\t\treached{tn}[{ini}]=1;").unwrap();
    if p.kind == ProcKind::Never {
        writeln!(b, "\t\tsrc_claim = src_ln{tn};").unwrap();
    }

    // params: assign each formal from par%d, in declaration order. A struct formal
    // expands to its scalar leaves (`->x.a = par0; ->x.b = par1;`) — C's Expand_Ok
    // formal expansion (spin.y:135) rendered via `full_name` (pangen1.c:1180). (§3.7)
    b.extend_from_slice(b"\t\t/* params: */\n");
    let param_leaves = proc_param_leaves(prog, p, syms);
    for (j, pname) in param_leaves.iter().enumerate() {
        writeln!(b, "\t\t((P{tn} *)pptr(h))->{pname} = par{j};").unwrap();
    }

    // locals: INIV initialisers, then the VAR_RANGES logval block when k > 0. The INIV
    // skip is keyed on the BASE param name (a struct param is skipped whole — its leaves
    // are assigned above; its per-leaf logval comes from dolocal LOGV via walk_struct).
    b.extend_from_slice(b"\t\t/* locals: */\n");
    let param_bases = proc_param_bases(prog, p);
    let param_set: HashSet<&str> = param_bases.iter().map(|s| s.as_str()).collect();
    dolocal_iniv(b, syms, meta, inits, chans, name, tn, &param_set);
    // C's `k` counts every context-scoped symbol declared while parsing the proc
    // (sym.c `lookup` sets `context`): typed locals/params, plus symbols with no
    // C-type that emit nothing — interned printf format strings, each `do` loop's
    // `:b{n}` break label (`pushbreak`, flow.c:818), user labels, and forward
    // `run` targets (a `run Q` where proctype Q is declared LATER interns Q with
    // this proc's context at lex time — sym.c `symbol` — a type-0 symbol that
    // bumps `k` but emits nothing). Any of these gives `k > 0`, so a body with no
    // typed local still gets the (empty) VAR_RANGES block (pangen1.c:576 `k++`).
    let k = context_sym_count(syms, name) > 0
        || seq_bumps_k(g, p.body)
        || interns_forward_run(prog, name)
        || body_refs_remote(prog, name)
        // A return-inline (`x = f(...)`) in this body ran C's `lookup("rv_")`, a type-0
        // local that bumps `k` but emits nothing (spinlex.c:304 / A3).
        || prog.4.contains(name);
    if k {
        b.extend_from_slice(b"#ifdef VAR_RANGES\n");
        dolocal_logv(b, syms, name, tn);
        b.extend_from_slice(b"#endif\n");
    }

    b.extend_from_slice(b"#ifdef HAS_CODE\n");
    writeln!(b, "\t\tlocinit{tn}(h);").unwrap();
    b.extend_from_slice(b"#endif\n");

    dumpclaims(b, syms, meta, prog, name, tn, p);

    // C's `"\t\tbreak;\n"` is an escaped tab + a literal tab (pangen1.c:1203).
    b.extend_from_slice(b"\t\tbreak;\n");
}

/// `dumpclaims` (vars.c:? — `setq_claim` for `xr`/`xs` exclusive-access assertions).
/// For each `xr`/`xs` channel this proctype declares (in `Xu_List` order = reverse
/// source), emit `setq_claim(<chan>, val, "<terse>", h, "<proc>");` inside
/// `#ifndef XUSAFE`. `val` is 1 (`xr`, receive-exclusive) / 2 (`xs`, send-exclusive).
fn dumpclaims(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    meta: &ProcMeta,
    prog: &Program,
    name: &str,
    tn: i32,
    p: &ProcEntry,
) {
    let xus = proc_xu_list(prog, p);
    if xus.is_empty() {
        return;
    }
    let mut ctx = PutCtx::new(syms, tn, Some(name), false, false, meta);
    b.extend_from_slice(b"#ifndef XUSAFE\n");
    for (is_send, chan) in xus {
        let val = if is_send { 2 } else { 1 };
        b.extend_from_slice(b"\t\tsetq_claim(");
        ctx.expr(b, &spin_ast::Expr::Var(chan.clone()));
        write!(b, ", {val}, \"").unwrap();
        ctx.terse_name(b, &chan);
        writeln!(b, "\", h, \"{name}\");").unwrap();
    }
    b.extend_from_slice(b"#endif\n");
}

/// A proctype's `xr`/`xs` channel assertions in `Xu_List` order — C's `setxus`
/// prepends each channel of each `xr`/`xs` statement (anywhere in any sequence), so
/// the flattened depth-first source list is reversed. Recurses into nested
/// if/do/atomic/d_step/{}/unless/for/label bodies (not just the top level).
fn proc_xu_list(prog: &Program, p: &ProcEntry) -> Vec<(bool, spin_ast::VarRef)> {
    let body = match proc_body_ast(prog, p) {
        Some(b) => b,
        None => return Vec::new(),
    };
    let mut out = Vec::new();
    collect_xu(body, &mut out);
    out.reverse();
    out
}

fn collect_xu(seq: &spin_ast::Sequence, out: &mut Vec<(bool, spin_ast::VarRef)>) {
    use spin_ast::{StepKind, Stmt};
    fn stmt(s: &Stmt, out: &mut Vec<(bool, spin_ast::VarRef)>) {
        match s {
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts.iter().for_each(|o| collect_xu(o, out)),
            Stmt::Atomic(sq, ..) | Stmt::DStep(sq, ..) | Stmt::Block(sq, ..) => collect_xu(sq, out),
            Stmt::Unless { body, escape } => {
                stmt(body, out);
                stmt(escape, out);
            }
            Stmt::For { body, .. } => collect_xu(body, out),
            Stmt::Label { body: Some(i), .. } => stmt(i, out),
            _ => {}
        }
    }
    for step in &seq.0 {
        match &step.kind {
            StepKind::Xu { is_send, chans } => {
                for c in chans {
                    out.push((*is_send, c.clone()));
                }
            }
            StepKind::Stmt(s) => stmt(s, out),
            StepKind::Decl(_) => {}
        }
    }
}

/// `genother` (pangen1.c:337-427): the DFS/BFS runtime search engine — `Code0` +
/// per-proctype `R0`/`R00` (in `run()`), `R3` per-queue `Maxbody`, the `Maxbody`
/// alignment, per-proctype `end_labs` label markers + `R0a` `retrans`, the big
/// `Code2*` engine templates, `do_reach` (`R4`), and `iniglobals` (`doglobal`).
#[allow(clippy::too_many_arguments)]
fn genother(
    b: &mut Vec<u8>,
    f: &ModelFacts,
    syms: &SymbolTable,
    g: &FlowGraph,
    prog: &Program,
    meta: &ProcMeta,
    inits: &Inits,
    hidden: &HashSet<String>,
    visible: &HashSet<(String, String)>,
    nr_rdy: i32,
    diags: &mut Vec<spin_ast::Diagnostic>,
) {
    ntimes(b, 0, 1, CODE0);
    if f.separate == 1 {
        // `-S1`: R0/R00 per NON-claim ready proc (reverse decl order), each with its own
        // `#ifdef HAS_CODE` wrapper (pangen1.c:351-359). np_ (not in `ready`) is omitted.
        for (tn, p) in g.procs.iter().enumerate().rev() {
            if matches!(p.kind, ProcKind::Never) {
                continue;
            }
            let tn = tn as i32;
            ntimes(b, tn, tn + 1, R0);
            b.extend_from_slice(b"#ifdef HAS_CODE\n");
            ntimes(b, tn, tn + 1, R00);
            b.extend_from_slice(b"#endif\n");
        }
    } else {
        ntimes(b, 0, nr_rdy + 1, R0); // +1 for np_
        b.extend_from_slice(b"#ifdef HAS_CODE\n");
        ntimes(b, 0, nr_rdy + 1, R00); // +1 for np_
        b.extend_from_slice(b"#endif\n");
    }
    b.extend_from_slice(b"\n");

    ntimes(b, 1, f.u_sync + f.u_async + 1, R3); // per-queue Maxbody (nrqs still 0)
    b.extend_from_slice(b"\tMaxbody = max(Maxbody, sizeof(State)-VECTORSZ);\n");
    b.extend_from_slice(b"\tif ((Maxbody % WS) != 0)\n");
    b.extend_from_slice(b"\t\tMaxbody += WS - (Maxbody % WS);\n\n");

    for (tn, p) in g.procs.iter().enumerate().rev() {
        // `-S1`: end_labs returns early for the claim (pangen1.c:449-451), so the model
        // side omits the claim's accept/end/progress/visstate markers.
        if f.separate == 1 && matches!(p.kind, ProcKind::Never) {
            continue;
        }
        end_labs(b, g, prog, visible, p, tn as i32, diags);
    }
    if f.separate == 1 {
        // `-S1`: retrans per NON-claim ready proc, then defer the claim's transition
        // matrix to the separately compiled `ini_claim` (pangen1.c:390-399).
        for (tn, p) in g.procs.iter().enumerate().rev() {
            if matches!(p.kind, ProcKind::Never) {
                continue;
            }
            let tn = tn as i32;
            ntimes(b, tn, tn + 1, R0A);
        }
        writeln!(b, "\tif (state_tables)\n\t\tini_claim({}, 0);", f.claimnr).unwrap();
    } else {
        ntimes(b, 0, nr_rdy, R0A); // all real procs (not np_)
    }

    // Code1/Code3 (ACCEPT_LAB/PROG_LAB) are fd_th, owned by panh.

    ntimes(b, 0, 1, CODE2A); // dfs, bfs
    ntimes(b, 0, 1, CODE2E); // multicore
    ntimes(b, 0, 1, CODE2C); // multicore
    ntimes(b, 0, 1, CODE2D);

    b.extend_from_slice(b"void\ndo_reach(void)\n{\n");
    ntimes(b, 0, nr_rdy, R4);
    b.extend_from_slice(b"}\n\n");

    b.extend_from_slice(b"void\niniglobals(int calling_pid)\n{\n");
    if doglobal_iniv(b, syms, meta, inits, &f.chans, hidden) > 0 {
        b.extend_from_slice(b"#ifdef VAR_RANGES\n");
        doglobal_logv(b, syms, hidden);
        b.extend_from_slice(b"#endif\n");
    }
    b.extend_from_slice(b"}\n\n");

    let _ = f;
}

/// `genaddqueue` (pangen1.c:1365-1604) — the `fd_tc` queue machinery: `Addq0`, the
/// per-queue `q_flds`/`q_max` cases, `Addq1`, the TRIX `what_p_size`/`what_q_size`
/// helpers, the (has_random) `Q_has`, and the `qsend` body (`Addq11`..`Addq5`,
/// `R8b`). All per-queue detail is empty for a channel-free model. The pan.h
/// `Q{n}` structs / `NQS` / `Proto` / `Addproc` macro are owned by panh.
fn genaddqueue(b: &mut Vec<u8>, f: &ModelFacts, nr_rdy: i32) {
    ntimes(b, 0, 1, ADDQ0);
    // Per-queue `q_flds`/`q_max` case, in `qtab` order (reverse of `f.chans`).
    for (qid, q) in qtab(f) {
        writeln!(
            b,
            "\tcase {qid}: j = sizeof(Q{qid}); q_flds[{qid}] = {}; q_max[{qid}] = {}; break;",
            q.fields.len(),
            q.nslots.max(1)
        )
        .unwrap();
    }
    ntimes(b, 0, 1, ADDQ1);

    b.extend_from_slice(b"#ifdef TRIX\nint\nwhat_p_size(int t)\n{\tint j;\n\tswitch (t) {\n");
    ntimes(b, 0, nr_rdy + 1, R5); // +1 for np_
    b.extend_from_slice(b"\tdefault: Uerror(\"bad proctype\");\n\t}\n\treturn j;\n}\n\n");
    b.extend_from_slice(b"int\nwhat_q_size(int t)\n{\tint j;\n\tswitch (t) {\n");
    for j in 0..f.chans.len() + 1 {
        writeln!(b, "\tcase {j}: j = sizeof(Q{j}); break;").unwrap();
    }
    b.extend_from_slice(b"\tdefault: Uerror(\"bad qtype\");\n\t}\n\treturn j;\n}\n#endif\n\n");

    if f.has_random > 0 {
        q_has(b, f.mpars);
    }

    b.extend_from_slice(b"#if NQS>0\nvoid\nqsend(int into, int sorted");
    for j in 0..f.mpars {
        write!(b, ", int fld{j}").unwrap();
    }
    b.extend_from_slice(b", int args_given)\n");
    ntimes(b, 0, 1, ADDQ11);
    for (qid, q) in qtab(f) {
        qsend_case(b, f, qid, q);
    }
    ntimes(b, 0, 1, ADDQ2);
    for (qid, q) in qtab(f) {
        writeln!(b, "\tcase {qid}: return {};", (q.nslots == 0) as i32).unwrap();
    }
    ntimes(b, 0, 1, ADDQ3);
    for (qid, q) in qtab(f) {
        writeln!(
            b,
            "\tcase {qid}: return (q_sz(from) == {});",
            q.nslots.max(1)
        )
        .unwrap();
    }
    ntimes(b, 0, 1, ADDQ4);
    for (qid, q) in qtab(f) {
        qrecv_case(b, qid, q);
    }
    ntimes(b, 0, 1, ADDQ5);
    for (qid, _q) in qtab(f) {
        writeln!(b, "\tcase {qid}: j = sizeof(Q{qid}); break;").unwrap();
    }
    ntimes(b, 0, 1, R8B);
    // Proto + qsend proto + Addproc macro are fd_th (owned by panh).
}

/// The channels in `qtab` order — C prepends each queue as it is made, so `qtab`
/// is the reverse of `f.chans` (`qmake` order). Yields `(qid, chan)` with the
/// original 1-based `qid` (index into `f.chans` + 1).
fn qtab(f: &ModelFacts) -> impl Iterator<Item = (usize, &ChanFacts)> {
    f.chans.iter().enumerate().rev().map(|(i, q)| (i + 1, q))
}

/// One channel's `qsend` case (pangen1.c:1476-1523): reset a rendezvous handshake
/// slot, the (gated) sorted-insertion block, bump `Qlen`, store each field (with an
/// mtype comment), and the parameter-count check.
fn qsend_case(b: &mut Vec<u8>, f: &ModelFacts, qid: usize, q: &ChanFacts) {
    let z = format!("((Q{qid} *)z)->");
    writeln!(
        b,
        "\tcase {qid}:{}",
        if q.nslots != 0 { "" } else { " /* =rv= */" }
    )
    .unwrap();
    if q.nslots == 0 {
        b.extend_from_slice(b"\t\t(trpt+2)->o_m = 0;\n");
    }
    if f.has_sorted > 0 {
        sorted_insert(b, qid, q);
    }
    b.extend_from_slice(b"#ifdef HAS_SORTED\n\t\t(trpt+1)->ipt = j;\n#endif\n");
    writeln!(b, "\t\t{z}Qlen = {z}Qlen + 1;").unwrap();
    for (j, &w) in q.fields.iter().enumerate() {
        write!(b, "\t\t{z}contents[j].fld{j} = fld{j};").unwrap();
        if w == MTYPE {
            let m = q
                .mtp
                .get(j)
                .and_then(|o| o.as_deref())
                .unwrap_or("_unnamed_");
            write!(b, "\t/* mtype {m} */").unwrap();
        }
        b.extend_from_slice(b"\n");
    }
    let n = q.fields.len();
    writeln!(b, "\t\tif (args_given != {n})").unwrap();
    writeln!(b, "\t\t{{\tif (args_given > {n})").unwrap();
    b.extend_from_slice(b"\t\t\t\tuerror(\"too many parameters in send stmnt\");\n");
    b.extend_from_slice(b"\t\t\telse\n");
    b.extend_from_slice(b"\t\t\t\tuerror(\"too few parameters in send stmnt\");\n");
    b.extend_from_slice(b"\t\t}\n\t\tbreak;\n");
}

/// The `has_sorted` insertion-point search (pangen1.c:1489-1512) — find slot `j`,
/// shift the tail up. Only emitted when the model has a sorted (`!!`) send.
fn sorted_insert(b: &mut Vec<u8>, qid: usize, q: &ChanFacts) {
    let z = format!("((Q{qid} *)z)->");
    writeln!(b, "\t\tif (!sorted) goto append{qid};").unwrap();
    writeln!(b, "\t\tfor (j = 0; j < {z}Qlen; j++)").unwrap();
    b.extend_from_slice(b"\t\t{\t/* find insertion point */\n");
    let cf = format!("((Q{qid} *)z)->contents[j].fld");
    for j in 0..q.fields.len() {
        writeln!(b, "\t\t\tif (fld{j} > {cf}{j}) continue;").unwrap();
        writeln!(b, "\t\t\tif (fld{j} < {cf}{j}) goto found{qid};\n").unwrap();
    }
    b.extend_from_slice(b"\t\t}\n");
    writeln!(b, "\tfound{qid}:").unwrap();
    writeln!(b, "\t\tfor (k = {z}Qlen - 1; k >= j; k--)").unwrap();
    b.extend_from_slice(b"\t\t{\t/* shift up */\n");
    for j in 0..q.fields.len() {
        writeln!(b, "\t\t\t{z}contents[k+1].fld{j} = {z}contents[k].fld{j};").unwrap();
    }
    b.extend_from_slice(b"\t\t}\n");
    writeln!(b, "\tappend{qid}:\t/* insert in slot j */").unwrap();
}

/// One channel's `qrecv` field-read case (pangen1.c:1533-1560): read field `fld`
/// into `r`, and (when `done`) pop/compact the queue and clear the freed slot.
fn qrecv_case(b: &mut Vec<u8>, qid: usize, q: &ChanFacts) {
    let z = format!("((Q{qid} *)z)->");
    let n = q.fields.len();
    write!(
        b,
        "\tcase {qid}:{}\n\t\t",
        if q.nslots != 0 { "" } else { " /* =rv= */" }
    )
    .unwrap();
    if n == 1 {
        writeln!(b, "if (fld == 0) r = {z}contents[slot].fld0;").unwrap();
    } else {
        b.extend_from_slice(b"switch (fld) {\n");
        for i in 0..n {
            writeln!(b, "\t\tcase {i}: r = {z}contents[slot].fld{i}; break;").unwrap();
        }
        b.extend_from_slice(b"\t\tdefault: Uerror(\"too many fields in recv\");\n\t\t}\n");
    }
    b.extend_from_slice(b"\t\tif (done)\n");
    // `cz` prefixes the freed-slot clear + (buffered) shift, indented one level deeper.
    let cz = if q.nslots == 0 {
        writeln!(b, "\t\t{{\tj = {z}Qlen - 1;").unwrap();
        writeln!(b, "\t\t\t{z}Qlen = 0;").unwrap();
        format!("\t\t\t((Q{qid} *)z)->contents")
    } else {
        writeln!(b, "\t\t{{\tj = {z}Qlen;").unwrap();
        writeln!(b, "\t\t\t{z}Qlen = --j;").unwrap();
        b.extend_from_slice(b"\t\t\tfor (k=slot; k<j; k++)\n\t\t\t{\n");
        let cz = format!("\t\t\t((Q{qid} *)z)->contents");
        for j in 0..n {
            writeln!(b, "\t{cz}[k].fld{j} = ").unwrap();
            writeln!(b, "\t\t{cz}[k+1].fld{j};").unwrap();
        }
        b.extend_from_slice(b"\t\t\t}\n");
        cz
    };
    for j in 0..n {
        writeln!(b, "{cz}[j].fld{j} = 0;").unwrap();
    }
    writeln!(
        b,
        "\t\t\tif (fld+1 != {n})\n\t\t\t\tuerror(\"missing pars in receive\");"
    )
    .unwrap();
    b.extend_from_slice(b"\t\t}\n\t\tbreak;\n");
}

/// `Q_has` (pangen1.c:1445-1470) — the random-receive membership test `body`,
/// emitted (to fd_tc) only for a `has_random` (`??`) model. `mpars` is the max field
/// count. The matching `int Q_has(int, …);` prototype is fd_th (owned by panh).
fn q_has(b: &mut Vec<u8>, mpars: i32) {
    b.extend_from_slice(b"int\nQ_has(int into");
    for j in 0..mpars {
        write!(b, ", int want{j}, int fld{j}").unwrap();
    }
    b.extend_from_slice(b")\n{\tint i;\n\n");
    b.extend_from_slice(b"\tif (!into--)\n\tuerror(\"ref to unknown chan (recv-poll)\");\n\n");
    b.extend_from_slice(
        b"\tif (into >= now._nr_qs || into < 0)\n\t\tUerror(\"qrecv bad queue#\");\n\n",
    );
    b.extend_from_slice(b"\tfor (i = 0; i < ((Q0 *)qptr(into))->Qlen; i++)\n\t{\n");
    for j in 0..mpars {
        writeln!(b, "\t\tif (want{j} && qrecv(into+1, i, {j}, 0) != fld{j})").unwrap();
        b.extend_from_slice(b"\t\t\tcontinue;\n");
    }
    b.extend_from_slice(b"\t\treturn i+1;\n\t}\n\treturn 0;\n}\n");
}

/// `genunio` (pangen4.c:248-321) — the `unsend`/`unrecv` channel-undo dispatch
/// (`R13_`/`R14_`/`R15_` templates with per-queue cases). Empty per-queue detail
/// for a channel-free model.
fn genunio(b: &mut Vec<u8>, f: &ModelFacts) {
    ntimes(b, 0, 1, R13_);
    for (qid, q) in qtab(f) {
        unsend_case(b, f, qid, q);
    }
    ntimes(b, 0, 1, R14_);
    for (qid, q) in qtab(f) {
        unrecv_case(b, qid, q);
    }
    ntimes(b, 0, 1, R15_);
}

/// One channel's `unsend` undo case (pangen4.c:253-280): clear the popped slot's
/// fields, restore the handshake move `_m`, unblock a rendezvous.
fn unsend_case(b: &mut Vec<u8>, f: &ModelFacts, qid: usize, q: &ChanFacts) {
    writeln!(b, "\tcase {qid}:").unwrap();
    if f.has_sorted > 0 {
        let c = format!("((Q{qid} *)z)->contents");
        b.extend_from_slice(b"#ifdef HAS_SORTED\n\t\tj = trpt->ipt;\n#endif\n");
        writeln!(b, "\t\tfor (k = j; k < ((Q{qid} *)z)->Qlen; k++)").unwrap();
        b.extend_from_slice(b"\t\t{\n");
        for i in 0..q.fields.len() {
            writeln!(b, "\t\t\t{c}[k].fld{i} = {c}[k+1].fld{i};").unwrap();
        }
        b.extend_from_slice(b"\t\t}\n");
        b.extend_from_slice(b"\t\tj = ((Q0 *)z)->Qlen;\n");
    }
    let cf = format!("((Q{qid} *)z)->contents[j].fld");
    for i in 0..q.fields.len() {
        writeln!(b, "\t\t{cf}{i} = 0;").unwrap();
    }
    if q.nslots == 0 {
        b.extend_from_slice(b"\t\t_m = (trpt+1)->o_m;\n");
        b.extend_from_slice(b"\t\tif (_m) (trpt-1)->o_pm |= 1;\n");
        b.extend_from_slice(b"\t\tUnBlock;\n");
    } else {
        b.extend_from_slice(b"\t\t_m = trpt->o_m;\n");
    }
    b.extend_from_slice(b"\t\tbreak;\n");
}

/// One channel's `unrecv` undo case (pangen4.c:284-320): restore the received
/// value into its slot (shifting a buffered queue's tail back down).
fn unrecv_case(b: &mut Vec<u8>, qid: usize, q: &ChanFacts) {
    let c = format!("((Q{qid} *)z)->contents");
    let n = q.fields.len();
    writeln!(b, "\tcase {qid}:").unwrap();
    if q.nslots == 0 {
        b.extend_from_slice(b"\t\tif (strt) boq = from+1;\n");
    } else if q.nslots > 1 {
        writeln!(b, "\t\tif (strt && slot<{})", q.nslots - 1).unwrap();
        b.extend_from_slice(b"\t\t{\tfor (j--; j>=slot; j--)\n\t\t\t{");
        for i in 0..n {
            write!(b, "\t{c}[j+1].fld{i} =\n\t\t\t").unwrap();
            write!(b, "\t{c}[j].fld{i};\n\t\t\t").unwrap();
        }
        b.extend_from_slice(b"}\n\t\t}\n");
    }
    let cf = format!("{c}[slot].fld");
    b.extend_from_slice(b"\t\tif (strt) {\n");
    for i in 0..n {
        writeln!(b, "\t\t\t{cf}{i} = 0;").unwrap();
    }
    b.extend_from_slice(b"\t\t}\n");
    if n == 1 {
        writeln!(b, "\t\tif (fld == 0) {cf}0 = fldvar;").unwrap();
    } else {
        b.extend_from_slice(b"\t\tswitch (fld) {\n");
        for i in 0..n {
            writeln!(b, "\t\tcase {i}:\t{cf}{i} = fldvar; break;").unwrap();
        }
        b.extend_from_slice(b"\t\t}\n");
    }
    b.extend_from_slice(b"\t\tbreak;\n");
}

/// `genconditionals` (pangen2.c:897-964) — the `q_cond` PO-reduction helper. The
/// pan.h `LOCAL`..`ALPHA_F` defines are owned by panh. Per-channel `Docase` arms
/// (top-level chans) and `walk2_struct` `done_case` arms (struct chan fields) ARE
/// emitted below, iterating `all_names` in declaration order (channel models 78/78).
fn genconditionals(b: &mut Vec<u8>, f: &ModelFacts, syms: &SymbolTable, g: &FlowGraph) {
    b.extend_from_slice(b"int\nq_cond(short II, Trans *t)\n{\tint i = 0;\n");
    b.extend_from_slice(b"\tfor (i = 0; i < 6; i++)\n\t{\tif (t->ty[i] == TIMEOUT_F) return ");
    b.extend_from_slice(if f.e_timeouts > 0 {
        b"(!(trpt->tau&1));\n"
    } else {
        b"1;\n"
    });
    b.extend_from_slice(
        b"\t\tif (t->ty[i] == ALPHA_F)\n#ifdef GLOB_ALPHA\n\t\t\treturn 0;\n#else\n\t\t\treturn ",
    );
    b.extend_from_slice(b"(II+1 == (short) now._nr_pr && II+1 < MAXPROC);\n#endif\n");
    b.extend_from_slice(b"\t\tswitch (t->qu[i]) {\n\t\tcase 0: break;\n");
    // Per-channel `Docase` arms, iterating `all_names` in declaration order (pangen2.c:937):
    // a top-level CHAN → `docase` (deduped by `Nid`, since a chan array shares one Nid); a
    // struct VARIABLE → `walk2_struct` (a `done_case` per chan field, using its per-instance
    // Nid). Typedef definitions and struct field members are skipped (`s->owner`, and the
    // typedef name is not a `now.`-dumped variable).
    let field_nids = struct_field_chan_nids(syms, g);
    let mut last = -1;
    for s in &syms.syms {
        if s.type_code == CHAN {
            if s.nid == last {
                continue; // chan array shares one Nid
            }
            last = s.nid;
            docase(b, s, find_id(g, s.context.as_deref()), f.has_unless > 0);
        } else if s.type_code == STRUCT && syms.struct_def(&s.name).is_none() {
            // A struct variable (not a typedef definition) may hold chan fields.
            if let Some(ut) = s.user_type.clone() {
                let pref = match &s.context {
                    Some(_) => format!("((P{} *)_this)->", find_id(g, s.context.as_deref())),
                    None => "now.".to_string(),
                };
                // A struct-array variable emits a `done_case` per element (`foo[0].c`,
                // `foo[1].c`, …), matching its per-instance Nids and queues (§3.13).
                let paths: Vec<String> = if s.nel > 1 || s.is_array {
                    (0..s.nel).map(|ix| format!("{}[{ix}]", s.name)).collect()
                } else {
                    vec![s.name.clone()]
                };
                for path in &paths {
                    walk2_struct(
                        b,
                        syms,
                        &field_nids,
                        &pref,
                        path,
                        &ut,
                        s.context.as_deref(),
                        f.has_unless > 0,
                    );
                }
            }
        }
    }
    b.extend_from_slice(b"\t\tdefault: Uerror(\"unknown qid - q_cond\");\n");
    b.extend_from_slice(b"\t\t\t\treturn 0;\n\t\t}\n\t}\n\treturn 1;\n}\n");
}

/// Per-instance Nids for struct-*variable* channel fields (C's `ini_struct`/`cpnn`,
/// structs.c:342): when a struct variable is first materialized during state-vector
/// generation, `cpnn` copies its template and assigns each chan field a FRESH Nid,
/// continuing past the `setptype` Nids of top-level channels + typedef fields. So
/// `getNid(foo.c)` resolves to the variable's own field Nid, distinct per variable
/// (`foo.c`, `bar.c`, `goo.c` → 4, 5, 6). Key: `(context, "var.field[.field…]")`.
/// First-touch order = P-struct generation: globals, then each proctype's locals in
/// declaration order (matches the corpus; documented assumption for cross-proc mixes).
fn struct_field_chan_nids(
    syms: &SymbolTable,
    g: &FlowGraph,
) -> HashMap<(Option<String>, String), i32> {
    // base = highest Nid the `setptype` pass assigned (top-level chans + typedef fields).
    let mut base = 0;
    for s in &syms.syms {
        base = base.max(s.nid);
    }
    for sd in &syms.structs {
        for f in &sd.fields {
            base = base.max(f.nid);
        }
    }
    fn assign(
        syms: &SymbolTable,
        path: &str,
        struct_type: &str,
        ctx: Option<&str>,
        nid: &mut i32,
        map: &mut HashMap<(Option<String>, String), i32>,
    ) {
        let Some(sd) = syms.struct_def(struct_type).cloned() else {
            return;
        };
        // C's `ini_struct`/`cpnn` is TWO-PHASE per struct instance (structs.c:313-318):
        // `cpnn(s->Slst)` first walks the field list assigning a fresh Nid to every
        // DIRECT chan field, THEN the for-loop recurses `ini_struct` into each field —
        // so a nested struct's chan Nids come AFTER all of the enclosing struct's own
        // chan fields, even a direct chan declared *after* the nested struct. (The qid
        // order is different — plain walk order — see `push_struct_chan_queues`.)
        //
        // Phase 1: this struct's direct chan fields. `cpnn` assigns Nids in POST-order
        // (it recurses `->rgt` before assigning the current node's Nid, structs.c:336
        // before 341-342), which REVERSES the fields within ONE comma-separated
        // declaration (a `var_list` `->rgt` chain, e.g. `chan a, b`) while keeping
        // separate declarations forward. So iterate comma-groups (`Field::group`) in
        // forward order, but the chan fields WITHIN each group in reverse. A group is
        // same-type, so reversing the whole group and filtering chans == reversing the
        // chans (a comma-grouped chan can't carry a queue init — that's a C syntax
        // error — so this only affects the poll-referenced `q_cond` `Done_case` Nid).
        let mut i = 0;
        while i < sd.fields.len() {
            let g = sd.fields[i].group;
            let start = i;
            while i < sd.fields.len() && sd.fields[i].group == g {
                i += 1;
            }
            for f in sd.fields[start..i].iter().rev() {
                if f.type_code == CHAN {
                    *nid += 1;
                    map.insert(
                        (ctx.map(str::to_string), format!("{path}.{}", f.name)),
                        *nid,
                    );
                }
            }
        }
        // Phase 2: recurse into struct fields. A struct-ARRAY field materializes one
        // instance per element (`ini_struct` for-i, structs.c:313), each running its own
        // two-phase pass in element order.
        for f in &sd.fields {
            if f.type_code == STRUCT {
                if let Some(ut) = &f.user_type {
                    if f.nel > 1 || f.is_array {
                        for ix in 0..f.nel {
                            assign(syms, &format!("{path}.{}[{ix}]", f.name), ut, ctx, nid, map);
                        }
                    } else {
                        assign(syms, &format!("{path}.{}", f.name), ut, ctx, nid, map);
                    }
                }
            }
        }
    }
    let mut map = HashMap::new();
    let mut nid = base;
    // C's `ini_struct` first-touch order (genheader): `put_ptype` (P-structs, one per proc in
    // `ready` = reverse-declaration order) runs BEFORE `doglobal` (the global State struct). So
    // struct LOCALS are numbered first (per proc, ready order), THEN globals.
    let contexts = g
        .procs
        .iter()
        .rev()
        .map(|p| Some(p.name.clone()))
        .chain(std::iter::once(None));
    for ctx in contexts {
        for s in syms.syms.iter().filter(|s| {
            s.context == ctx && s.type_code == STRUCT && syms.struct_def(&s.name).is_none()
        }) {
            if let Some(ut) = &s.user_type {
                // A struct ARRAY variable materializes one instance per element (C's
                // `ini_struct` `for i`, structs.c:313), each with fresh field Nids in
                // element order (`foo[0].c`, `foo[1].c`, …).
                if s.nel > 1 || s.is_array {
                    for ix in 0..s.nel {
                        let p = format!("{}[{ix}]", s.name);
                        assign(syms, &p, ut, ctx.as_deref(), &mut nid, &mut map);
                    }
                } else {
                    assign(syms, &s.name, ut, ctx.as_deref(), &mut nid, &mut map);
                }
            }
        }
    }
    map
}

/// `walk2_struct` (structs.c:413): emit a `q_cond` arm ([`done_case`]) for each channel
/// field of struct variable `s` at access prefix `pref` (`((Pn*)_this)->`/`now.`),
/// recursing nested struct fields. Uses the per-instance field Nids from
/// [`struct_field_chan_nids`].
#[allow(clippy::too_many_arguments)]
fn walk2_struct(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    nids: &HashMap<(Option<String>, String), i32>,
    pref: &str,
    path: &str,
    struct_type: &str,
    ctx: Option<&str>,
    has_unless: bool,
) {
    let Some(sd) = syms.struct_def(struct_type).cloned() else {
        return;
    };
    for f in &sd.fields {
        let full = format!("{path}.{}", f.name);
        if f.type_code == STRUCT {
            if let Some(ut) = &f.user_type {
                // A nested struct-ARRAY field emits one arm set per element, in element
                // order (C's `walk2_struct` `for ix` over `z->nel`, structs.c:422); each
                // element's arm uses its own two-phase Nid from [`struct_field_chan_nids`].
                if f.nel > 1 || f.is_array {
                    for ix in 0..f.nel {
                        walk2_struct(
                            b,
                            syms,
                            nids,
                            pref,
                            &format!("{full}[{ix}]"),
                            ut,
                            ctx,
                            has_unless,
                        );
                    }
                } else {
                    walk2_struct(b, syms, nids, pref, &full, ut, ctx, has_unless);
                }
            }
        } else if f.type_code == CHAN {
            if let Some(&nid) = nids.get(&(ctx.map(str::to_string), full.clone())) {
                done_case(b, nid, &format!("{pref}{full}"), f.nel.max(1), has_unless);
            }
        }
    }
}

/// `Done_case` (pangen2.c:843): the `q_cond` arm for a struct chan field — like [`docase`]
/// but the access is a plain member reference (`{pref}foo.c`, no `(int) (…)` cast).
fn done_case(b: &mut Vec<u8>, nid: i32, access: &str, nel: i32, has_unless: bool) {
    let tbl = if has_unless { &DD } else { &BB };
    write!(b, "\t\tcase {nid}: if (").unwrap();
    for (j, (tt, cc)) in tbl.iter().enumerate() {
        write!(b, "\t(t->ty[i] == {tt} && (").unwrap();
        for k in 0..nel {
            if k > 0 {
                b.extend_from_slice(b"\n\t\t\t ||    ");
            }
            write!(b, "{cc}({access}").unwrap();
            if nel > 1 {
                write!(b, "[{k}]").unwrap();
            }
            b.push(b')');
        }
        b.extend_from_slice(b"))\n\t\t\t ");
        b.extend_from_slice(if j < 3 { b"|| " } else { b"   " });
    }
    b.extend_from_slice(b") return 0; break;\n");
}

/// The `BB[]` table (pangen2.c:803) used by `Docase`: the ty tag and the
/// `q_full`/`q_len` test spelling.
const BB: [(&str, &str); 4] = [
    ("Q_FULL_F", " q_full"),
    ("Q_FULL_T", "!q_full"),
    ("Q_EMPT_F", " !q_len"),
    ("Q_EMPT_T", "  q_len"),
];

/// The `DD[]` table (pangen2.c:810): the `has_unless` variant — `q_e_f`
/// (empty-or-full) collapses the full/empty cases to weaken PO reduction. Only the
/// `CC` test spellings differ from `BB[]`; the `TT` tags are identical.
const DD: [(&str, &str); 4] = [
    ("Q_FULL_F", " q_e_f"),
    ("Q_FULL_T", "!q_full"),
    ("Q_EMPT_F", " q_e_f"),
    ("Q_EMPT_T", " q_len"),
];

/// `Docase` (pangen2.c:847 via `bb_or_dd`/`dolen`): one channel's `q_cond` arm,
/// keyed by its `Nid`, testing each of the four conditions over the chan's
/// element(s). `has_unless` selects the `DD[]` (weaker-reduction) table.
fn docase(b: &mut Vec<u8>, s: &Symbol, pid: i32, has_unless: bool) {
    let tbl = if has_unless { &DD } else { &BB };
    write!(b, "\t\tcase {}: if (", s.nid).unwrap();
    for (j, (tt, cc)) in tbl.iter().enumerate() {
        write!(b, "\t(t->ty[i] == {tt} && (").unwrap();
        for ai in 0..s.nel {
            dolen(b, s, cc, pid, ai);
        }
        b.extend_from_slice(b"))\n\t\t\t ");
        b.extend_from_slice(if j < 3 { b"|| " } else { b"   " });
    }
    b.extend_from_slice(b") return 0; break;\n");
}

/// `dolen` (pangen2.c:785): one `q_full`/`q_len(...)` term for element `ai` of a
/// channel, with the `now.`/`((P{pid}*)_this)->` access.
fn dolen(b: &mut Vec<u8>, s: &Symbol, pre: &str, pid: i32, ai: i32) {
    if ai > 0 {
        b.extend_from_slice(b"\n\t\t\t ||    ");
    }
    write!(b, "{pre}(").unwrap();
    // (No hidden-channel model in the corpus; C skips the access for hidden&1.)
    if s.context.is_some() {
        write!(b, "(int) ( ((P{pid} *)_this)->").unwrap();
    } else {
        b.extend_from_slice(b"(int) ( now.");
    }
    b.extend_from_slice(s.name.as_bytes());
    if s.nel > 1 || s.is_array {
        write!(b, "[{ai}]").unwrap();
    }
    b.extend_from_slice(b") )");
}

/// `find_id` (pangen2.c:772): the proctype number (`tn`) of a symbol's context, or
/// 0 for a global.
fn find_id(g: &FlowGraph, context: Option<&str>) -> i32 {
    match context {
        Some(c) => g
            .procs
            .iter()
            .position(|p| p.name == c)
            .map(|i| i as i32)
            .unwrap_or(0),
        None => 0,
    }
}

/// `gensvmap` (pangen1.c:428-430) — the state-vector map printer, a pure template.
fn gensvmap(b: &mut Vec<u8>) {
    ntimes(b, 0, 1, SVMAP);
}

/// `active_procs` (pangen2.c:675-685): the startup `Addproc` calls, in
/// declaration order (`reverse_procs`) then reverse-declaration order
/// (`forward_procs`). `run_lst` is the initially-running set: `active [n]`
/// proctypes (n entries) and `init` (1), in declaration order; never/ltl claims
/// and passive proctypes are excluded.
fn active_procs(b: &mut Vec<u8>, g: &FlowGraph) {
    let run: Vec<(i32, i64)> = run_lst(g);
    b.extend_from_slice(b"void\nactive_procs(void)\n{\n");
    b.extend_from_slice(b"\tif (reversing == 0) {\n");
    for &(tn, prio) in &run {
        writeln!(b, "\t\tAddproc({tn}, {});", if prio < 1 { 1 } else { prio }).unwrap();
    }
    b.extend_from_slice(b"\t} else {\n");
    for &(tn, prio) in run.iter().rev() {
        writeln!(b, "\t\tAddproc({tn}, {});", if prio < 1 { 1 } else { prio }).unwrap();
    }
    b.extend_from_slice(b"\t}\n}\n");
}

/// The initially-running processes in declaration order: `active [n]` proctypes
/// contribute `n` copies, `init` one; claims and passive proctypes are excluded.
fn run_lst(g: &FlowGraph) -> Vec<(i32, i64)> {
    let mut out = Vec::new();
    for (tn, p) in g.procs.iter().enumerate() {
        match p.kind {
            ProcKind::Init => out.push((tn as i32, p.priority)),
            ProcKind::Proctype if p.active > 0 => {
                for _ in 0..p.active {
                    out.push((tn as i32, p.priority));
                }
            }
            _ => {}
        }
    }
    out
}

/// `c_wrapper` (pangen1.c:779-828): `c_globals` (print global sv entries),
/// `c_locals` (per-proctype), and `printm` (per-mtype-list value tables). For the
/// no-`c_code`/no-`c_track` corpus, `c_globals`/`c_locals` bodies are empty stubs.
fn c_wrapper(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    g: &FlowGraph,
    prog: &Program,
    hidden: &HashSet<String>,
) {
    b.extend_from_slice(b"void\nc_globals(void)\n{\t/* int i; */\n");
    b.extend_from_slice(b"\tprintf(\"global vars:\\n\");\n");
    // Dump every non-hidden global (`c_var`, in declaration order). NOTE (§3.12,
    // classified 2026-07-09): C's `c_globals` skips only `hidden&1` (pangen1.c:792),
    // NOT the deadvar auto-hide bit `hidden&128` (sym.c:679). So an *unread* mtype
    // constant is NEVER hidden here — C dumps mtype consts unconditionally, and so do
    // we. Verified via synthetic probes: an mtype const used only as a send field /
    // rvalue / never at all is dumped identically by both. (The &128 auto-hide only
    // affects the state vector's `doglobal`, which already excludes mtype consts.)
    for s in syms.syms.iter().filter(|s| is_global(syms, s, hidden)) {
        c_var(b, syms, "now.", s);
    }
    b.extend_from_slice(b"}\n");

    b.extend_from_slice(b"void\nc_locals(int pid, int tp)\n{\t/* int i; */\n\tswitch(tp) {\n");
    // `for p in ready` — reverse declaration order (like every other ready walk).
    for (tn, p) in g.procs.iter().enumerate().rev() {
        writeln!(b, "\tcase {tn}:").unwrap();
        if c_splurge_any(syms, prog, p) {
            writeln!(
                b,
                "\t\tprintf(\"local vars proc %d ({}):\\n\", pid);",
                p.name
            )
            .unwrap();
            c_splurge(b, syms, p, tn as i32);
        } else {
            b.extend_from_slice(b"\t\t/* none */\n");
        }
        b.extend_from_slice(b"\t\tbreak;\n");
    }
    b.extend_from_slice(b"\t}\n}\n");

    b.extend_from_slice(b"void\nprintm(int x, char *s)\n{\n\tif (!s) { s = \"_unnamed_\"; }\n");
    // C's `Mtypes` list is head-prepended (`setmtype`, sym.c:388), so iterate the
    // source-order lists newest-first.
    //
    // `Mtypes` may hold one list the DECLARATIONS never created: rendering a bare mtype
    // constant into a comment goes through `find_mtype_list("_unnamed_")`, which creates
    // an EMPTY `_unnamed_` list when none was declared (sym.c:397-401). It is prepended,
    // and `c_wrapper` runs at the end of `gensrc` (pangen2.c:737) — long after every
    // comment — so the entry is always at the head and its block is emitted FIRST, with
    // only the `default:` arm. `spin_ast::MtypeTable` is built from declarations alone,
    // so the flag the comment renderer set is what stands in for the mutation. (PD-F)
    if crate::comment::unnamed_list_touched()
        && !syms
            .mtypes
            .lists
            .iter()
            .any(|l| l.name == spin_ast::MtypeTable::UNNAMED)
    {
        writeln!(
            b,
            "\tif (strcmp(s, \"{}\") == 0)",
            spin_ast::MtypeTable::UNNAMED
        )
        .unwrap();
        b.extend_from_slice(b"\tswitch (x) {\n");
        b.extend_from_slice(b"\tdefault: Printf(\"%d\", x); return;\n\t}\n");
    }
    for lst in syms.mtypes.lists.iter().rev() {
        writeln!(b, "\tif (strcmp(s, \"{}\") == 0)", lst.name).unwrap();
        b.extend_from_slice(b"\tswitch (x) {\n");
        for (j, nm) in lst.members.iter().enumerate() {
            writeln!(b, "\tcase {}: Printf(\"{nm}\"); return;", j + 1).unwrap();
        }
        b.extend_from_slice(b"\tdefault: Printf(\"%d\", x); return;\n\t}\n");
    }
    b.extend_from_slice(b"}\n");
}

/// `c_chandump` (pangen1.c:620-670): dump channel contents. Empty stub when the
/// model has no channels (`!qtab`); otherwise a `switch` over the queue type that
/// prints each slot's fields (mtype fields via `printm`).
fn c_chandump(b: &mut Vec<u8>, f: &ModelFacts) {
    if f.chans.is_empty() {
        b.extend_from_slice(
            b"void\nc_chandump(int unused)\n{\tunused++; /* avoid complaints */\n}\n",
        );
        return;
    }
    b.extend_from_slice(b"void\nc_chandump(int from)\n{\tuchar *z; int slot;\n");
    b.extend_from_slice(b"\tfrom--;\n");
    b.extend_from_slice(b"\tif (from >= (int) now._nr_qs || from < 0)\n");
    b.extend_from_slice(b"\t{\tprintf(\"pan: bad qid %d\\n\", from+1);\n\t\treturn;\n\t}\n");
    b.extend_from_slice(b"\tz = qptr(from);\n\tswitch (((Q0 *)z)->_t) {\n");
    for (qid, q) in qtab(f) {
        let z = format!("((Q{qid} *)z)->");
        write!(b, "\tcase {qid}:\n\t\t").unwrap();
        write!(b, "for (slot = 0; slot < {z}Qlen; slot++)\n\t\t").unwrap();
        b.extend_from_slice(b"{\tprintf(\" [\");\n\t\t");
        for (i, &w) in q.fields.iter().enumerate() {
            if w == MTYPE {
                write!(b, "\tprintm({z}contents[slot].fld{i}").unwrap();
                match q.mtp.get(i).and_then(|o| o.as_deref()) {
                    Some(m) => write!(b, ", \"{m}\"").unwrap(),
                    None => b.extend_from_slice(b", 0"),
                }
            } else {
                write!(b, "\tprintf(\"%d,\", {z}contents[slot].fld{i}").unwrap();
            }
            b.extend_from_slice(b");\n\t\t");
        }
        b.extend_from_slice(b"\tprintf(\"],\");\n\t\t}\n\t\tbreak;\n");
    }
    b.extend_from_slice(b"\t}\n\tprintf(\"\\n\");\n}\n");
}

/// `spit_recvs` (pangen5.c) fd_tc body — `set_recvs()` marks each destructive
/// receive element's `Is_Recv[Seqno]`. C walks `Al_El` (reverse element-creation
/// order = descending global `Seqno`); a `d_step` that starts with a receive/if is
/// marked at the d_step's own state. Emitted only for a pure-rendezvous model.
fn spit_recvs(b: &mut Vec<u8>, g: &FlowGraph, rvopt: bool) {
    b.extend_from_slice(b"void\nset_recvs(void)\n{\n");
    let mut recvs: Vec<i32> = g
        .els
        .iter()
        .filter(|e| is_recv_el(g, &e.node))
        .map(|e| e.global)
        .collect();
    recvs.sort_unstable_by(|a, c| c.cmp(a)); // descending (Al_El order)
    for seqno in recvs {
        writeln!(b, "\tIs_Recv[{seqno}] = 1;").unwrap();
    }
    b.extend_from_slice(b"}\n");
    // `-o4` rendezvous optimization (pangen5.c:792-806): a helper the send codegen
    // calls to skip a rendezvous send when no OTHER process has an enabled receive.
    // Byte-for-byte the oracle's `fprintf` block. Off by default.
    if rvopt {
        b.extend_from_slice(
            b"int\nno_recvs(int me)\n{\n\
              \tint h; uchar ot; short tt;\n\
              \tTrans *t;\n\
              \tfor (h = BASE; h < (int) now._nr_pr; h++)\n\
              \t{\tif (h == me) continue;\n\
              \t\ttt = (short) ((P0 *)pptr(h))->_p;\n\
              \t\tot = (uchar) ((P0 *)pptr(h))->_t;\n\
              \t\tfor (t = trans[ot][tt]; t; t = t->nxt)\n\
              \t\t\tif (Is_Recv[t->t_id]) return 0;\n\
              \t}\n\
              \treturn 1;\n\
              }\n",
        );
    }
}

/// Whether an element is a receive STATEMENT (`'r'`) for `Is_Recv` — a `ch?args`
/// receive OR the non-destructive poll statement `ch?<args>` (both are ntyp `'r'`; the
/// `'R'` poll EXPRESSION `ch?[args]` is an `Expr::Recv`, never a statement, so it never
/// reaches here) — or a `d_step` whose first element is a receive/if (C's conservative
/// `spit_recvs` d_step case, pangen5.c:775-787).
fn is_recv_el(g: &FlowGraph, node: &ElNode) -> bool {
    match node {
        ElNode::Stmt(spin_ast::Stmt::Recv { .. }) => true,
        ElNode::Seq {
            kind: spin_flow::SeqKind::DStep,
            body,
        } => matches!(
            g.seq(*body).frst.map(|f| &g.el(f).node),
            Some(ElNode::Stmt(spin_ast::Stmt::Recv { .. }))
                | Some(ElNode::Branch {
                    kind: spin_flow::BranchKind::If,
                    ..
                })
        ),
        _ => false,
    }
}

/// The label prefixes `end_labs` tracks (pangen1.c:433-438): a prefix, the state
/// array it marks, and whether a match increments `acceptors`/`progressors`.
const LABEL_KINDS: [(&str, &str); 3] = [
    ("end", "stopstate"),
    ("progress", "progstate"),
    ("accept", "accpstate"),
];

/// `end_labs` (pangen1.c:443-484) — the `fd_tc` `stopstate`/`progstate`/`accpstate`
/// markers for one proctype's end/progress/accept labels, then `visstate` markers
/// for its remote-referenced (visible) labels. Both loops iterate `labtab` order
/// (reverse source declaration — C head-prepends), matching the C accounting order.
///
/// Visibility is keyed by `(proc, label)` name rather than the exact `Label` object
/// C's `find_lab` selects with block-scope matching. This is exact when a label name
/// is unique within a proctype (true for the whole corpus and normal ProMeLa, where
/// a redeclared label is a parse error); a genuinely duplicated/shadowed label could
/// mark the wrong `visstate` entry — a bounded gap, not a corpus fit.
fn end_labs(
    b: &mut Vec<u8>,
    g: &FlowGraph,
    prog: &Program,
    visible: &HashSet<(String, String)>,
    p: &ProcEntry,
    tn: i32,
    diags: &mut Vec<spin_ast::Diagnostic>,
) {
    let labels = proc_labels_labtab_order(prog, p);
    for name in &labels {
        for (i, (prefix, arr)) in LABEL_KINDS.iter().enumerate() {
            if name.starts_with(prefix) {
                if let Some(&eid) = p.labels.get(name) {
                    let el = g.el(eid);
                    writeln!(b, "\t{arr}[{tn}][{}] = 1;", el.seqno).unwrap();
                    // pangen1.c:466-472: the marked state is unobservable if it sits
                    // inside a `d_step` (always), or inside an `atomic` for a
                    // `progress`/`accept` label (`j > 0`) — `end` is exempt there because
                    // `make_atomic` clears `ATOM` on the step's LAST element, which is the
                    // only place an `end` label can usefully sit.
                    let what = if el.status & spin_flow::D_ATOM != 0 {
                        Some(format!("{prefix} label inside d_step"))
                    } else if i > 0 && el.status & spin_flow::ATOM != 0 {
                        Some(format!("{prefix} label inside atomic"))
                    } else {
                        None
                    };
                    if let Some(what) = what {
                        diags.push(spin_ast::Diagnostic::LabelInvisible {
                            line: el.line,
                            file: el.file.clone(),
                            what,
                        });
                    }
                }
                break; // a name matches at most one prefix (checked end->accept)
            }
        }
    }
    // Visible states: labels referenced by a remote `proc@label` (pangen1.c:479-483).
    for name in &labels {
        if visible.contains(&(p.name.clone(), name.clone())) {
            if let Some(&eid) = p.labels.get(name) {
                writeln!(b, "\tvisstate[{tn}][{}] = 1;", g.el(eid).seqno).unwrap();
            }
        }
    }
}

/// `dolocal` INIV path (pangen1.c:568-580): emit each non-parameter local's
/// initializer, in declaration order (`all_names`), as
/// `((P{tn} *)pptr(h))->name = <init>;`. Params (assigned from `par%d`) are skipped.
#[allow(clippy::too_many_arguments)]
fn dolocal_iniv(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    meta: &ProcMeta,
    inits: &Inits,
    chans: &[ChanFacts],
    context: &str,
    tn: i32,
    params: &HashSet<&str>,
) {
    let mut ctx = PutCtx::new(syms, tn, Some(context), false, false, meta);
    let pref = format!("((P{tn} *)pptr(h))->");
    for s in syms
        .syms
        .iter()
        .filter(|s| s.context.as_deref() == Some(context) && !params.contains(s.name.as_str()))
    {
        // A scalar init nulled by C (declared at a non-init_ok point) emits nothing
        // in put_pinit — its init is a runtime assignment in the body instead.
        if inits.is_nulled(Some(context), &s.name) {
            continue;
        }
        let init = inits.get(Some(context), &s.name);
        do_var_iniv(b, &mut ctx, chans, Some(context), s, init, &pref);
    }
}

/// `dolocal` LOGV path (pangen1.c:598-604): `logval("ctx:name", ((P{tn}*)pptr(h))->
/// name);` per typed param/local, in `Types[]`×scalar/array order. Channels are
/// skipped (C's `verbose == 0` guard).
fn dolocal_logv(b: &mut Vec<u8>, syms: &SymbolTable, context: &str, tn: i32) {
    let pre = format!("logval(\"{context}:");
    let sep = format!("\", ((P{tn} *)pptr(h))->");
    for &tc in &TYPES {
        for want_array in [false, true] {
            for s in syms.syms.iter().filter(|s| {
                s.context.as_deref() == Some(context)
                    && s.type_code == tc
                    && (s.nel > 1 || s.is_array) == want_array
            }) {
                if s.type_code == CHAN {
                    continue;
                }
                do_var_logv(b, syms, s, &pre, &sep);
            }
        }
    }
}

/// `doglobal` INIV path (pangen1.c:828-861): emit each global's initializer
/// (`now.name = <init>;`, or bare `name` for a hidden global) in `Types[]` order,
/// skipping mtype constants; returns the total global count (drives the
/// VAR_RANGES block). Mirrors C: `cnt++` for every global, but only globals with
/// an initializer emit.
fn doglobal_iniv(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    meta: &ProcMeta,
    inits: &Inits,
    chans: &[ChanFacts],
    hidden: &HashSet<String>,
) -> i32 {
    // Globals reference only other globals/constants, so a null-context PutCtx.
    let mut ctx = PutCtx::new(syms, 0, None, false, false, meta);
    let mut cnt = 0;
    for &tc in &TYPES {
        for s in syms.syms.iter().filter(|s| is_global_typed(syms, s, tc)) {
            cnt += 1; // C counts every global (even nulled/uninitialized)
            if inits.is_nulled(None, &s.name) {
                continue; // nulled scalar: no static init (runtime assignment)
            }
            let pref = if hidden.contains(&s.name) { "" } else { "now." };
            let init = inits.get(None, &s.name);
            do_var_iniv(b, &mut ctx, chans, None, s, init, pref);
        }
    }
    cnt
}

/// The 1-based `qid` of the first queue declared by channel `(context, name)` —
/// C's `qmake(sp)` compile-time queue id (the `Q{qid}` struct number). `chans` is
/// in `qmake` order (index + 1 = qid); a `chan c[N]` occupies N consecutive qids.
fn qid_of(chans: &[ChanFacts], context: Option<&str>, name: &str) -> i32 {
    chans
        .iter()
        .position(|c| c.name == name && c.context.as_deref() == context)
        .map(|i| i as i32 + 1)
        .unwrap_or(0)
}

/// `doglobal` LOGV path: `logval("name", now.name);` per typed global, in
/// `Types[]` order; channels and hidden globals are skipped.
fn doglobal_logv(b: &mut Vec<u8>, syms: &SymbolTable, hidden: &HashSet<String>) {
    for &tc in &TYPES {
        for s in syms.syms.iter().filter(|s| {
            is_global_typed(syms, s, tc) && s.type_code != CHAN && !hidden.contains(&s.name)
        }) {
            do_var_logv(b, syms, s, "logval(\"", "\", now.");
        }
    }
}

/// One INIV `do_var` emit (pangen1.c:695-757): `pre s name = <init>;` for a scalar,
/// or a per-element loop / comma-list for an array. `pref` is the LHS access prefix
/// (`((Pn*)pptr(h))->` for a local, `now.`/`""` for a global). A queued channel
/// initializes via `addqueue` (`do_init`); a STRUCT delegates per-field init to
/// [`walk_struct_iniv`] (which handles its chan-field queues, §3.6).
fn do_var_iniv(
    b: &mut Vec<u8>,
    ctx: &mut PutCtx,
    chans: &[ChanFacts],
    dcx: Option<&str>,
    s: &Symbol,
    init: Option<&Init>,
    pref: &str,
) {
    // C: `if (!sp->ini && dowhat != LOGV) break` — a symbol with no initializer at all (the
    // synthetic `for` counter) emits nothing in `put_pinit`.
    if s.no_init {
        return;
    }
    if s.type_code == STRUCT {
        // C's `walk_struct` (pangen1.c:905 / structs.c:435): recurse the struct's fields,
        // initializing each scalar leaf (`foo.b = 0`) and channel field (`foo.c = 0` — a
        // struct chan FIELD has no `= [N] of {}` init, so it defaults to 0), descending
        // into nested struct fields. `s.user_type` is the typedef name. For a struct ARRAY
        // (`m foo[n]`) `walk_struct` loops `ix = 0..nel`, using the `foo[ix].` element
        // prefix (structs.c:442-446); a scalar struct uses the bare `foo.` prefix.
        if let Some(ut) = s.user_type.clone() {
            if s.nel == 1 && !s.is_array {
                walk_struct_iniv(b, ctx, chans, dcx, &s.name, &ut, pref);
            } else {
                for ix in 0..s.nel {
                    walk_struct_iniv(b, ctx, chans, dcx, &format!("{}[{ix}]", s.name), &ut, pref);
                }
            }
        }
        return;
    }
    // A queued chan (`= [N] of {…}`) initializes each element to its queue id via
    // `addqueue` (`do_init`, pangen1.c:661): `addqueue(calling_pid, qid, is_rv)`.
    // The N queues of a `chan c[N]` are consecutive `qid`s from the symbol's base.
    // A bare `chan c` (no queue) has `qmake == 0`, so C's `do_init` falls through to
    // the default `= 0` — the general scalar/array path below (fall through here).
    if s.type_code == CHAN && matches!(init, Some(Init::Chan(_))) {
        let base = qid_of(chans, dcx, &s.name);
        let is_rv = chans
            .get((base - 1) as usize)
            .map(|c| (c.nslots == 0) as i32)
            .unwrap_or(0);
        if s.nel == 1 && !s.is_array {
            writeln!(
                b,
                "\t\t{pref}{} = addqueue(calling_pid, {base}, {is_rv});",
                s.name
            )
            .unwrap();
        } else {
            for i in 0..s.nel {
                writeln!(
                    b,
                    "\t\t{pref}{}[{i}] = addqueue(calling_pid, {}, {is_rv});",
                    s.name,
                    base + i
                )
                .unwrap();
            }
        }
        return;
    }
    if s.nel == 1 && !s.is_array {
        write!(b, "\t\t{pref}{} = ", s.name).unwrap();
        do_scalar_init(b, ctx, init);
        b.extend_from_slice(b";\n");
    } else if let Some(Init::Array(vals)) =
        init.filter(|i| matches!(i, Init::Array(v) if v.len() >= 2))
    {
        // `= { c0, c1, ... }` MULTI-element list — C takes the element-wise path only
        // when `sp->ini->ntyp == ','` (pangen1.c:936). Once the `,`-chain is exhausted
        // the trailing slots REUSE the LAST value (C keeps `y = z` when `z` is no longer
        // a `,`-node, pangen1.c:942-947), NOT 0.
        let last = *vals.last().expect("len >= 2");
        for i in 0..s.nel {
            let v = vals.get(i as usize).copied().unwrap_or(last);
            writeln!(b, "\t\t{pref}{}[{i}] = {v};", s.name).unwrap();
        }
    } else {
        // Scalar-broadcast: `for (l_in ...) name[l_in] = <init>;`. C's non-`,` `else`
        // branch (pangen1.c:952) — a scalar `= expr`, an unspecified init (→ 0), OR a
        // SINGLE-element array list `{c}` (a bare CONST, not a `,`-node): every element
        // gets the same value.
        b.extend_from_slice(b"\t{\tint l_in; /* 2 */\n");
        writeln!(b, "\t\tfor (l_in = 0; l_in < {}; l_in++)", s.nel).unwrap();
        b.extend_from_slice(b"\t\t{\n");
        write!(b, "\t\t\t{pref}{}[l_in] = ", s.name).unwrap();
        do_scalar_init(b, ctx, init);
        b.extend_from_slice(b";\n\t\t}\n\t}\n");
    }
}

/// `do_init` (pangen1.c:659-673) for a non-channel scalar: the declared init
/// expression via `putstmnt`, or `0` when unspecified (C defaults `sp->ini` to 0).
fn do_scalar_init(b: &mut Vec<u8>, ctx: &mut PutCtx, init: Option<&Init>) {
    match init {
        Some(Init::Scalar(e)) => ctx.expr(b, e),
        // A SINGLE-element array list `{c}` is a bare `CONST` in C (not a `,`-node), so
        // it broadcasts its lone value like a scalar (pangen1.c:952). (A 2+ list is
        // handled element-wise upstream and never reaches here.)
        Some(Init::Array(vals)) => ctx.expr(
            b,
            &spin_ast::Expr::Const(vals.first().copied().unwrap_or(0)),
        ),
        _ => b.extend_from_slice(b"0"),
    }
}

/// One LOGV `do_var` emit (pangen1.c:718-750): `logval("ctx:name", <access>name);`
/// for a scalar (display name strips a leading `_`/digit run — C's
/// non-`old_scope_rules` path), or a per-element `l_in` loop for an array (C writes
/// the literal `[l_in]` index into both the label string and the access).
fn do_var_logv(b: &mut Vec<u8>, syms: &SymbolTable, s: &Symbol, pre: &str, sep: &str) {
    if s.type_code == STRUCT {
        // C's `walk_struct` (structs.c:435) LOGV: one `logval` per field (a struct chan
        // FIELD is logged too — the `verbose==0` CHAN skip is in `dolocal`, not `do_var`).
        // A struct ARRAY loops `ix = 0..nel` with the `foo[ix].` element prefix.
        if let Some(ut) = s.user_type.clone() {
            if s.nel == 1 && !s.is_array {
                walk_struct_logv(b, syms, &s.name, &ut, pre, sep);
            } else {
                for ix in 0..s.nel {
                    walk_struct_logv(b, syms, &format!("{}[{ix}]", s.name), &ut, pre, sep);
                }
            }
        }
        return;
    }
    if s.nel == 1 && !s.is_array {
        // Display name strips a leading `_`/digit run from the field LEAF only
        // (C `do_var` LOGV, pangen1.c:900-916); the C reference keeps `sp->name`.
        // The array branch below uses the unstripped name in both, matching C
        // (pangen1.c:956-959 uses `sp->name`, not the stripped `ptr`).
        let disp = strip_ptr_leaf(&s.name);
        writeln!(b, "\t\t{pre}{disp}{sep}{});", s.name).unwrap();
    } else {
        b.extend_from_slice(b"\t{\tint l_in; /* 2 */\n");
        writeln!(b, "\t\tfor (l_in = 0; l_in < {}; l_in++)", s.nel).unwrap();
        b.extend_from_slice(b"\t\t{\n");
        writeln!(b, "\t\t\t{pre}{}[l_in]{sep}{}[l_in]);", s.name, s.name).unwrap();
        b.extend_from_slice(b"\t\t}\n\t}\n");
    }
}

/// A synthetic [`Symbol`] for a struct field at dotted path `full` (e.g. `foo.b`), so the
/// existing `do_var_*` emitters render its member access `pref foo.b` directly. `context`
/// is the enclosing variable's (for the `((Pn*)…)` vs `now.` prefix decision upstream).
fn field_symbol(field: &spin_sym::Field, full: String, context: Option<&str>) -> Symbol {
    let mut sym = Symbol::new(full, field.type_code);
    sym.nbits = field.nbits;
    sym.nel = field.nel;
    sym.is_array = field.is_array;
    sym.user_type = field.user_type.clone();
    sym.mtype_name = field.mtype_name.clone();
    sym.context = context.map(str::to_string);
    sym
}

/// `walk_struct` INIV (structs.c:435): initialize each field of struct `path` (typedef
/// `struct_type`), recursing into nested struct fields.
///
/// A `chan` field with a *queue* initializer (`chan c = [N] of {…}`) is a real per-instance
/// queue (`ini_struct`/`cpnn` clone it, `do_init` emits `addqueue(...)`, §3.6): its
/// `chan_init` is threaded to [`do_var_iniv`]'s CHAN branch, which looks the field's qid up
/// by full path and emits `addqueue(...)`. A bare `chan c;` field carries no init and keeps
/// the scalar `= 0` default. A nested struct-*array* field whose element type has a chan
/// field (`typedef T { chan c }; typedef U { T arr[2] }`) is fully handled (§3.13, M7.5b):
/// the `for ix in 0..nel` loop below recurses per element, and each element's per-instance
/// Nid/queue comes from [`struct_field_chan_nids`]/`push_struct_chan_queues`, which loop the
/// field's own `nel`. (There is no `has_struct_array` bail — it was removed at M7.5b.)
fn walk_struct_iniv(
    b: &mut Vec<u8>,
    ctx: &mut PutCtx,
    chans: &[ChanFacts],
    dcx: Option<&str>,
    path: &str,
    struct_type: &str,
    pref: &str,
) {
    let Some(sd) = ctx.syms().struct_def(struct_type).cloned() else {
        return;
    };
    for field in &sd.fields {
        let full = format!("{path}.{}", field.name);
        if field.type_code == STRUCT {
            if let Some(ut) = &field.user_type {
                // A nested struct-ARRAY field initializes each element (C's `walk_struct`
                // `for ix` over `z->nel` with the `foo.inr[ix].` prefix, structs.c:444);
                // a scalar nested struct keeps the bare `foo.inr.` prefix.
                if field.nel > 1 || field.is_array {
                    for ix in 0..field.nel {
                        walk_struct_iniv(b, ctx, chans, dcx, &format!("{full}[{ix}]"), ut, pref);
                    }
                } else {
                    walk_struct_iniv(b, ctx, chans, dcx, &full, ut, pref);
                }
            }
        } else {
            let synth = field_symbol(field, full, dcx);
            // An INITIALIZED chan field (`chan c = [N] of {…}`) is a real per-instance
            // queue: `do_var_iniv`'s CHAN branch looks its qid up by full path and emits
            // `addqueue(...)`. An uninitialized field (`chan c;`) keeps `= 0` (§3.6). A
            // non-chan field's scalar/array default (`byte x = 3`) is copied per instance
            // (finding 019): `foo.x = 3` for a scalar, a broadcast/list loop for an array.
            let init = if field.type_code == CHAN {
                field.chan_init.clone().map(spin_ast::Init::Chan)
            } else {
                field.scalar_init.clone()
            };
            do_var_iniv(b, ctx, chans, dcx, &synth, init.as_ref(), pref);
        }
    }
}

/// `walk_struct` LOGV (structs.c:435): one `logval` per field of struct `path`, recursing
/// into nested struct fields.
fn walk_struct_logv(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    path: &str,
    struct_type: &str,
    pre: &str,
    sep: &str,
) {
    let Some(sd) = syms.struct_def(struct_type).cloned() else {
        return;
    };
    for field in &sd.fields {
        let full = format!("{path}.{}", field.name);
        if field.type_code == STRUCT {
            if let Some(ut) = &field.user_type {
                // A nested struct-ARRAY field logs each element (C's `walk_struct` LOGV
                // `for ix`, structs.c:444, with the `foo.inr[ix].` prefix).
                if field.nel > 1 || field.is_array {
                    for ix in 0..field.nel {
                        walk_struct_logv(b, syms, &format!("{full}[{ix}]"), ut, pre, sep);
                    }
                } else {
                    walk_struct_logv(b, syms, &full, ut, pre, sep);
                }
            }
        } else if field.chan_init.is_some() && (field.nel > 1 || field.is_array) {
            // A queued chan-ARRAY field logs per element (`sp->ini->ntyp == CHAN`,
            // pangen1.c:924-930), not via the generic `for l_in` loop that other arrays
            // use. Emit one scalar `logval("foo.c[i]", now.foo.c[i])` per element.
            for ix in 0..field.nel {
                let mut elt = field.clone();
                elt.nel = 1;
                elt.is_array = false;
                let synth = field_symbol(&elt, format!("{full}[{ix}]"), None);
                do_var_logv(b, syms, &synth, pre, sep);
            }
        } else {
            let synth = field_symbol(field, full, None);
            do_var_logv(b, syms, &synth, pre, sep);
        }
    }
}

/// Number of context-scoped variable symbols (params + locals) declared in
/// `context` — C's `dolocal` INIV `k` over declared vars (interned printf strings
/// are counted separately by the caller).
fn context_sym_count(syms: &SymbolTable, context: &str) -> usize {
    syms.syms
        .iter()
        .filter(|s| s.context.as_deref() == Some(context))
        .count()
}

/// Whether any element reachable from `seq` interns a context-scoped, C-typeless
/// symbol that bumps `dolocal`'s `k` without emitting anything: a `printf` (format
/// string), a `do` loop (its `:b{n}` break label), or a user-labelled element.
fn seq_bumps_k(g: &FlowGraph, seq: SeqId) -> bool {
    use spin_flow::BranchKind;
    fn walk(g: &FlowGraph, seq: SeqId, seen: &mut std::collections::HashSet<usize>) -> bool {
        if !seen.insert(seq) {
            return false;
        }
        let mut cur = g.seq(seq).frst;
        while let Some(eid) = cur {
            let el = g.el(eid);
            if el.has_lab {
                return true; // user label -> context symbol
            }
            let hit = match &el.node {
                ElNode::Stmt(spin_ast::Stmt::Print { .. }) => true,
                ElNode::Branch { kind, options } => {
                    matches!(kind, BranchKind::Do) || options.iter().any(|o| walk(g, *o, seen))
                }
                ElNode::Seq { body, .. } => walk(g, *body, seen),
                ElNode::Unless { normal, escape } => {
                    walk(g, *normal, seen) || walk(g, *escape, seen)
                }
                _ => false,
            };
            if hit {
                return true;
            }
            cur = el.nxt;
        }
        false
    }
    walk(g, seq, &mut std::collections::HashSet::new())
}

/// Whether proc `ctx` interns a forward-referenced `run` target — a `run Q(...)`
/// where proctype `Q` is declared AFTER `ctx` in source order (so at the run's lex
/// point `Q` is unknown and `symbol()` interns it with the current context, a
/// type-0 symbol that `dolocal` counts in `k` but never emits). C's interning is
/// program-wide first-reference-wins, so a name already interned by an earlier proc
/// is not re-attributed. Replays that source-order scan and reports whether `ctx`
/// is the proc that first interns any such name. (Corpus hit: dtp's `:init:` runs
/// sender/channel/receiver, all declared below it.)
fn interns_forward_run(prog: &Program, ctx: &str) -> bool {
    let mut declared: HashSet<&str> = HashSet::new();
    let mut interned: HashSet<String> = HashSet::new();
    for unit in &prog.0 {
        let (cname, body): (&str, &spin_ast::Sequence) = match unit {
            Unit::Proc(p) => {
                // A proctype's own name is known before its body (it can `run`
                // itself without a forward intern), so record it up front.
                declared.insert(&p.name);
                (&p.name, &p.body)
            }
            Unit::Init(i) => (":init:", &i.body),
            Unit::Never(n) => (&n.name, &n.body),
            _ => continue,
        };
        let mut targets = Vec::new();
        collect_run_targets(body, &mut targets);
        for q in targets {
            if declared.contains(q.as_str()) || interned.contains(&q) {
                continue; // known proctype, or already interned elsewhere
            }
            interned.insert(q);
            if cname == ctx {
                return true;
            }
        }
    }
    false
}

/// Whether proctype `ctx`'s body references a remote label (`proc@label`) OR a remote
/// variable (`proc:var`). Both C paths fire when the reference PARSES in the referring
/// proctype and intern a type-0 context symbol in the REFERRER's scope (`sym.c` `lookup`
/// sets `context`) that bumps `dolocal`'s `k` (so the proc gets the empty `#ifdef
/// VAR_RANGES` block) but emits nothing in `dolocal_logv`. `rem_lab` (main.c:1420)
/// does `lookup("_p")` — interning `_p`; `rem_var` (main.c:1444, `pfld` NAME lookup,
/// spin.y:868/871) interns the referenced VARIABLE name (pangen1.c:580).
/// Same context symbol §3.8's `c_splurge` counts for the `local vars proc N` header;
/// here it gates the VAR_RANGES block. The lowered program carries the refs as
/// `Expr::RemoteLabelNum`/`RemoteLabel` (labels) and `Expr::RemoteVar` (variables).
fn body_refs_remote(prog: &Program, ctx: &str) -> bool {
    let body = prog.0.iter().find_map(|u| match u {
        Unit::Proc(p) if p.name == ctx => Some(&p.body),
        Unit::Init(_) if ctx == ":init:" => match u {
            Unit::Init(i) => Some(&i.body),
            _ => None,
        },
        Unit::Never(n) if n.name == ctx => Some(&n.body),
        Unit::Trace(t) if ctx == ":trace:" || ctx == ":notrace:" => Some(&t.body),
        _ => None,
    });
    let mut found = false;
    if let Some(body) = body {
        crate::walk::seq_visit(body, &mut |e| {
            if matches!(
                e,
                spin_ast::Expr::RemoteLabelNum { .. }
                    | spin_ast::Expr::RemoteLabel { .. }
                    | spin_ast::Expr::RemoteVar { .. }
            ) {
                found = true;
            }
        });
    }
    // W20 (M6): a remote ref in an inline ACTUAL from this context (even to an unused
    // formal) interns a symbol in the caller at parse time — `rem_lab` `lookup("_p")`
    // (main.c:1420) for `@label`, or `rem_var` via `pfld`'s NAME lookup (spin.y:541/868)
    // for `:var` — so the caller gets the (empty) VAR_RANGES block. Both kinds count here.
    found || ctx_actual_refs_remote(prog, ctx, true)
}

/// Does any inline call in body-context `ctx` pass an actual with a remote ref
/// (`Program.3`, W20/M6)? `vars_too` = count `:var` refs (VAR_RANGES cares — the pfld
/// NAME is interned in the caller as a type-0 symbol, bumping `k`); `false` = `@label`
/// only (the `c_splurge` header fires for a remote-LABEL ref but NOT a remote-var one —
/// the interned pfld name has no type, so nothing is dumpable). Actuals are un-decomposed.
fn ctx_actual_refs_remote(prog: &Program, ctx: &str, vars_too: bool) -> bool {
    prog.3.iter().filter(|(c, _)| c == ctx).any(|(_, actuals)| {
        actuals.iter().any(|a| {
            let mut hit = false;
            crate::walk::expr_visit(a, &mut |e| match e {
                spin_ast::Expr::RemoteLabel { .. } => hit = true,
                spin_ast::Expr::RemoteVar { .. } if vars_too => hit = true,
                _ => {}
            });
            hit
        })
    })
}

/// Collect `run Q(...)` target names in source order from a sequence (recursing
/// into nested constructs). Used by `interns_forward_run`.
fn collect_run_targets(seq: &spin_ast::Sequence, out: &mut Vec<String>) {
    use spin_ast::{Expr, StepKind, Stmt};
    fn expr(e: &Expr, out: &mut Vec<String>) {
        if let Expr::Run { name, args, .. } = e {
            out.push(name.clone());
            for a in args {
                expr(a, out);
            }
        }
    }
    fn stmt(s: &Stmt, out: &mut Vec<String>) {
        match s {
            Stmt::Expr(e) | Stmt::Assert(e) => expr(e, out),
            Stmt::Assign(_, e) => expr(e, out),
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                opts.iter().for_each(|o| collect_run_targets(o, out))
            }
            Stmt::Atomic(sq, ..) | Stmt::DStep(sq, ..) | Stmt::Block(sq, ..) => {
                collect_run_targets(sq, out)
            }
            Stmt::Label { body: Some(b), .. } => stmt(b, out),
            Stmt::Unless { body, escape } => {
                stmt(body, out);
                stmt(escape, out);
            }
            Stmt::For { body, .. } => collect_run_targets(body, out),
            _ => {}
        }
    }
    for step in &seq.0 {
        if let StepKind::Stmt(s) = &step.kind {
            stmt(s, out);
        }
    }
}

/// The formal-parameter names of a proctype, in declaration order (empty for
/// `init`/`never`, which take no parameters).
/// The `(name, struct-type)` of each declared formal parameter, in order. `struct-type`
/// is `Some(typedef)` for a struct-typed param (`TypeSpec::User`), else `None`.
fn proc_param_decls(prog: &Program, p: &ProcEntry) -> Vec<(String, Option<String>)> {
    if p.kind != ProcKind::Proctype {
        return Vec::new();
    }
    for u in &prog.0 {
        if let Unit::Proc(pt) = u {
            if pt.name == p.name {
                return pt
                    .params
                    .iter()
                    .flat_map(|d| {
                        let ut = match &d.typ {
                            spin_ast::TypeSpec::User(t) => Some(t.clone()),
                            _ => None,
                        };
                        d.vars.iter().map(move |v| (v.name.clone(), ut.clone()))
                    })
                    .collect();
            }
        }
    }
    Vec::new()
}

/// Base parameter names (one per declared var) — the set `dolocal` INIV skips: a struct
/// param is assigned per-leaf in the `/* params: */` block, never initialised (C's
/// `hidden&16` skip, pangen1.c:576).
fn proc_param_bases(prog: &Program, p: &ProcEntry) -> Vec<String> {
    proc_param_decls(prog, p)
        .into_iter()
        .map(|(n, _)| n)
        .collect()
}

/// Expanded parameter leaves for the genaddproc `= par%d` assignment loop — a struct
/// param expands to its scalar leaf fields (C's Expand_Ok formal expansion, spin.y:135,
/// rendered by `full_name`, pangen1.c:1180); a scalar param stays itself. A struct with
/// an array field yields `None` from [`struct_leaf_names`] (C fatals on an array param),
/// so the model has already bailed at the walker — falling back to the base name is
/// harmless there. (§3.7)
fn proc_param_leaves(prog: &Program, p: &ProcEntry, syms: &SymbolTable) -> Vec<String> {
    proc_param_decls(prog, p)
        .into_iter()
        .flat_map(
            |(name, ut)| match ut.and_then(|t| struct_leaf_names(syms, &name, &t)) {
                Some(leaves) => leaves,
                None => vec![name],
            },
        )
        .collect()
}

/// The dotted scalar leaf-field names of a struct-typed variable `base` of type
/// `struct_type`, in declaration order (`foo` : `T{byte a; short b}` → `["foo.a",
/// "foo.b"]`; nested structs recurse). `None` if any field (at any nesting) is an
/// array — C fatals on an array in a parameter list (pangen1.c:1172), so such a struct
/// cannot be a `run`/formal argument. Shared by [`proc_param_leaves`] and `Npars`.
pub(crate) fn struct_leaf_names(
    syms: &SymbolTable,
    base: &str,
    struct_type: &str,
) -> Option<Vec<String>> {
    let sd = syms.struct_def(struct_type)?;
    let mut out = Vec::new();
    for f in &sd.fields {
        if f.is_array || f.nel > 1 {
            return None; // array in parameter list — C fatals
        }
        let full = format!("{base}.{}", f.name);
        match &f.user_type {
            Some(ut) => out.extend(struct_leaf_names(syms, &full, ut)?),
            None => out.push(full),
        }
    }
    Some(out)
}

/// M7.5c — reject the codegen-time invalid-input corners the oracle `fatal()`s on
/// (`dohidden` + the `genaddproc` param loop), so the port emits NO artifacts
/// instead of a plausible-but-wrong pan.c. The undefined-label `goto` (shared flow)
/// and the empty-block syntax error (shared parser) are rejected upstream; this
/// covers the two `spin -a`-only fatals. No valid model (corpus/fuzzer) trips these.
pub(crate) fn check_fatals(
    prog: &Program,
    syms: &SymbolTable,
    model_path: &str,
) -> Result<(), crate::Error> {
    // Roughly C's pipeline order: `gensrc`/`putproc` fatals (filterbad remote-in-
    // d_step W7, recv double-store W4) precede the `genheader` fatals (dohidden,
    // put_pinit, and the no-runable tail). Each probe exercises one in isolation, so
    // cross-fatal precedence is not gated; this order just mirrors C.
    //
    // B6 file:line prefix: only `recv_dup_fatal` threads a clean AST line (the recv
    // statement's `Step.line`). The others report C's global `lineno` at CODEGEN time —
    // a first-proctype line (`dohidden`), a proctype-closing/EOF line (`filterbad`
    // remote-in-d_step, "no runable process"), or a proctype-declaration line the AST
    // does not carry (`put_pinit` array param) — documented B1-class residuals, left as
    // a bare `spin: Error: <msg>` rather than a corpus-fit line (no hacks).
    remote_in_dstep_fatal(prog, syms)?;
    recv_dup_fatal(prog, syms, model_path)?;
    run_priority_fatal(prog, model_path)?;
    hidden_fatal(syms)?;
    param_fatal(prog, syms)?;
    no_runable_fatal(prog)?;
    Ok(())
}

/// C's `filterbad` (dstep.c:110-130) + `remotelab`'s in-d_step check: a remote
/// reference (the `_p`/'p' operator) inside a `d_step` cannot be interpreted
/// consistently by the simulator and verifier, so `spin -a` rejects it. The exact
/// coverage (verified vs the oracle) is per-statement-type:
///  - a remote LABEL (`proc@label`) is rejected in ANY statement — assert/print/guard
///    (filterbad) AND assignment/send (remotelab). Matched by [`spin_ast::has_remote_label`].
///  - a remote VAR (`proc:var`) is rejected only in a CONDITION context — assert /
///    print / a bare guard / an if-do option guard / a for-select loop BOUND — but is
///    ALLOWED in an assignment rhs (`x = Q[0]:foo`) or a send arg (`c!Q[0]:foo`), which
///    `filterbad`'s ntyp switch does not cover. Matched by `cond_has_remotevar`.
///
/// Closes the §3.9 residual (a remote label in a `for`/`select` bound in a d_step) and
/// the whole family. No valid/corpus model has either shape, so this never false-rejects. W7.
fn remote_in_dstep_fatal(prog: &Program, syms: &SymbolTable) -> Result<(), crate::Error> {
    use spin_ast::{ForRange, StepKind, Stmt};
    // C `filterbad` (dstep.c:110-140) rejects, in the CONDITION contexts of a d_step
    // (ASSERT/PRINT/'c' — a bare expression, guard, or bound; NOT an assignment rhs /
    // send / recv arg), a `run` operator ("run operator in d_step", dstep.c:118) and a
    // remote reference ("remote reference in d_step", dstep.c:129). Both use a
    // per-condition predicate; `run` is checked FIRST. `matcher` selects which.
    fn cond_matches(s: &Stmt, m: &dyn Fn(&spin_ast::Expr) -> bool) -> bool {
        match s {
            Stmt::Assert(e) | Stmt::Expr(e) => m(e),
            Stmt::Print { args, .. } => args.iter().any(m),
            Stmt::For { range, body, .. } => {
                matches!(range, ForRange::Range(lo, hi) if m(lo) || m(hi))
                    || body.0.iter().any(|st| step_cond(st, m))
            }
            Stmt::Select { from, to, .. } => m(from) || m(to),
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                opts.iter().any(|o| o.0.iter().any(|st| step_cond(st, m)))
            }
            Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
                seq.0.iter().any(|st| step_cond(st, m))
            }
            Stmt::Unless { body, escape } => cond_matches(body, m) || cond_matches(escape, m),
            Stmt::Label { body: Some(b), .. } => cond_matches(b, m),
            _ => false, // Assign / Send / Recv / Incr / Decr / …: not a condition context.
        }
    }
    fn step_cond(st: &spin_ast::Step, m: &dyn Fn(&spin_ast::Expr) -> bool) -> bool {
        matches!(&st.kind, StepKind::Stmt(s) if cond_matches(s, m))
    }
    // A `run` operator ANYWHERE in a d_step (any context, incl. an assignment rhs /
    // send arg), reached during d_step codegen: C's `GenCode` fatal `'run' in d_step
    // sequence (use atomic)` (pangen2.c:2443). Broader than the `filterbad` condition
    // check; a d_step can never legally contain a `run`, so this never false-rejects.
    fn deep_has_run(s: &Stmt) -> bool {
        use spin_ast::expr_has_run as run;
        match s {
            Stmt::Assign(_, e) | Stmt::Assert(e) | Stmt::Expr(e) => run(e),
            Stmt::Print { args, .. } | Stmt::Send { args, .. } => args.iter().any(run),
            Stmt::For { range, body, .. } => {
                matches!(range, ForRange::Range(lo, hi) if run(lo) || run(hi))
                    || body.0.iter().any(step_deep_run)
            }
            Stmt::Select { from, to, .. } => run(from) || run(to),
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                opts.iter().any(|o| o.0.iter().any(step_deep_run))
            }
            Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
                seq.0.iter().any(step_deep_run)
            }
            Stmt::Unless { body, escape } => deep_has_run(body) || deep_has_run(escape),
            Stmt::Label { body: Some(b), .. } => deep_has_run(b),
            _ => false,
        }
    }
    fn step_deep_run(st: &spin_ast::Step) -> bool {
        matches!(&st.kind, StepKind::Stmt(s) if deep_has_run(s))
    }
    // The FIRST line C prints before an `illegal()` fatal (dstep.c:102-107):
    //
    //     printf("illegal operator in 'd_step:' '");
    //     comment(stdout, e->n, 0);
    //     printf("'\n");
    //     fatal("'%s'", str);
    //
    // `e->n` is the offending ELEMENT's node, rendered by the ordinary terse comment
    // renderer with `in_settr` clear — the same text pan.t's `settr "txt"` field would
    // carry, i.e. the DECOMPOSED remote form (`(Q[1]._p==L)`), since `check_fatals` runs
    // on the lowered program. `Violation` therefore carries the statement alongside the
    // message so the caller can render it. (PD-T)
    //
    // Only the two `illegal()` messages get this line: the third arm below
    // (`'run' in d_step sequence (use atomic)`) is a bare `fatal()` inside `putstmnt`
    // (pangen2.c:2443) and prints nothing before it — measured, both sides agree today.
    // C's other three `illegal()` call sites (`process termination`, `nested d_step`,
    // `nested atomic`) are unreachable from source: the parser flattens a nested
    // atomic/d_step, and both shapes exit 0 on the oracle too (measured).
    struct Violation<'a> {
        msg: &'static str,
        /// The offending statement, for the `illegal operator` line; `None` for the
        /// codegen `run` fatal, which C prints on its own.
        illegal_of: Option<&'a Stmt>,
    }
    /// The ELEMENT `filterbad` would report: the first LEAF statement matching `m`
    /// whose node type is one of `filterbad`'s three (`ASSERT`, `PRINT`, `'c'` — a bare
    /// condition; dstep.c:114-116). `filterbad` runs per-element over the FLATTENED
    /// d_step, so it never sees a container; walking to the leaf here reproduces that.
    ///
    /// `None` when the reference sits somewhere the port cannot name the same element —
    /// notably a `for` whose BOUND carries it, where C's element is the loop condition
    /// `(i<=<bound>)` synthesized by the `for` lowering. Then no `illegal operator` line
    /// is emitted at all, rather than one built from the wrong node: an empty or
    /// invented rendering would be worse than the (already tracked) missing line.
    fn first_illegal_leaf<'a>(
        seq: &'a spin_ast::Sequence,
        m: &dyn Fn(&spin_ast::Expr) -> bool,
    ) -> Option<&'a Stmt> {
        for st in &seq.0 {
            let Some(s) = stmt_of(st) else { continue };
            if let Some(hit) = leaf(s, m) {
                return Some(hit);
            }
        }
        None
    }
    /// The expression-level half of [`spin_ast::has_remote_label`] — C's
    /// `any_oper(e->n->lft, 'p')` (dstep.c:129) covers a remote LABEL and a remote VAR
    /// alike (both are `'p'` nodes), so the leaf search must match both.
    fn expr_has_remote_label(e: &spin_ast::Expr) -> bool {
        let mut found = false;
        crate::walk::expr_visit(e, &mut |x| {
            if matches!(
                x,
                spin_ast::Expr::RemoteLabel { .. }
                    | spin_ast::Expr::RemotePc { .. }
                    | spin_ast::Expr::RemoteLabelNum { .. }
            ) {
                found = true;
            }
        });
        found
    }
    fn leaf<'a>(s: &'a Stmt, m: &dyn Fn(&spin_ast::Expr) -> bool) -> Option<&'a Stmt> {
        match s {
            // `filterbad`'s three reported node types.
            Stmt::Assert(e) | Stmt::Expr(e) => m(e).then_some(s),
            Stmt::Print { args, .. } => args.iter().any(m).then_some(s),
            // Containers: `filterbad` sees their flattened contents, not them.
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                opts.iter().find_map(|o| first_illegal_leaf(o, m))
            }
            Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
                first_illegal_leaf(seq, m)
            }
            Stmt::For { body, .. } => first_illegal_leaf(body, m),
            Stmt::Unless { body, escape } => leaf(body, m).or_else(|| leaf(escape, m)),
            Stmt::Label { body: Some(b), .. } => leaf(b, m),
            _ => None,
        }
    }
    fn violation(s: &Stmt) -> Option<Violation<'_>> {
        match s {
            Stmt::DStep(seq, ..) => {
                if seq
                    .0
                    .iter()
                    .any(|st| step_cond(st, &spin_ast::expr_has_run))
                {
                    Some(Violation {
                        msg: "'run operator in d_step'",
                        illegal_of: first_illegal_leaf(seq, &spin_ast::expr_has_run),
                    })
                } else if spin_ast::has_remote_label(s)
                    || seq
                        .0
                        .iter()
                        .any(|st| step_cond(st, &spin_ast::expr_has_remote_var))
                {
                    Some(Violation {
                        msg: "'remote reference in d_step'",
                        illegal_of: first_illegal_leaf(seq, &|e| {
                            spin_ast::expr_has_remote_var(e) || expr_has_remote_label(e)
                        }),
                    })
                } else if seq.0.iter().any(step_deep_run) {
                    // A `run` outside a condition context (e.g. an assignment rhs) is
                    // caught at codegen, not by `filterbad` (pangen2.c:2443).
                    Some(Violation {
                        msg: "'run' in d_step sequence (use atomic)",
                        illegal_of: None,
                    })
                } else {
                    None
                }
            }
            Stmt::Atomic(seq, ..) | Stmt::Block(seq, ..) => seq.0.iter().find_map(step_violation),
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts
                .iter()
                .find_map(|o| o.0.iter().find_map(step_violation)),
            Stmt::For { body, .. } => body.0.iter().find_map(step_violation),
            Stmt::Unless { body, escape } => violation(body).or_else(|| violation(escape)),
            Stmt::Label { body: Some(b), .. } => violation(b),
            _ => None,
        }
    }
    fn stmt_of(st: &spin_ast::Step) -> Option<&Stmt> {
        match &st.kind {
            StepKind::Stmt(s) => Some(s),
            _ => None,
        }
    }
    fn step_violation(st: &spin_ast::Step) -> Option<Violation<'_>> {
        stmt_of(st).and_then(violation)
    }
    for u in &prog.0 {
        let (body, ctx) = match u {
            Unit::Proc(p) => (&p.body, Some(p.name.as_str())),
            Unit::Init(i) => (&i.body, Some(":init:")),
            Unit::Never(n) => (&n.body, Some(n.name.as_str())),
            Unit::Trace(t) => (
                &t.body,
                Some(if t.notrace { ":notrace:" } else { ":trace:" }),
            ),
            _ => continue,
        };
        if let Some(v) = body.0.iter().find_map(step_violation) {
            let e = crate::Error::fatal(v.msg.to_string());
            let Some(bad) = v.illegal_of else {
                return Err(e);
            };
            // `illegal()`'s two `printf`s around `comment(stdout, e->n, 0)`
            // (dstep.c:104-106). C has already flushed them when `fatal` runs, so they
            // go through the same "already printed, now prepend" path the parse-time
            // diagnostics use.
            //
            // RESIDUAL: C's second line carries a `<file>:<line>` prefix — `remotelab`/
            // `remotevar` set `lineno = n->ln` from the REMOTE REFERENCE node itself
            // (sched.c:1122/1140), measured on a guard split across lines to be the
            // ref's line and not the statement's. `Expr::RemoteLabel`/`RemoteVar` carry
            // no line, so the port keeps the bare `spin: Error: <msg>` form here (the
            // documented B6 policy). For the `run operator` arm C's `lineno` is not even
            // the offending statement's — it is whatever the PREVIOUS element's
            // `putstmnt` left behind (measured), a codegen-walk artifact.
            let mut first = Vec::from(&b"illegal operator in 'd_step:' '"[..]);
            crate::pant::comment_node(
                &mut first,
                &spin_flow::ElNode::Stmt(bad.clone()),
                syms,
                ctx,
                false,
            );
            first.extend_from_slice(b"'\n");
            return Err(crate::with_parse_prefix(
                &String::from_utf8_lossy(&first),
                e,
            ));
        }
    }
    Ok(())
}

/// C's receive double-store check (pangen2.c:2917-2927): a receive that stores into
/// the SAME scalar variable in two message fields (`c?v,v`, even non-adjacent
/// `c?v,w,v`) is fatal. C excludes `CONST`/`EVAL` match args, `STRUCT` vars, array
/// elements (`sym->nel==1 && !isarray`), and `_`. A *send* (`c!v,v`) is allowed, as
/// is a bare array recv (`c?arr,arr`, a different "missing array index" corner). W4.
fn recv_dup_fatal(
    prog: &Program,
    syms: &SymbolTable,
    model_path: &str,
) -> Result<(), crate::Error> {
    use spin_ast::{RecvArg, StepKind, Stmt};
    fn check_recv(
        args: &[RecvArg],
        ctx: Option<&str>,
        syms: &SymbolTable,
        model_path: &str,
        line: u32,
    ) -> Result<(), crate::Error> {
        let mut seen: Vec<&str> = Vec::new();
        for a in args {
            // Skip const/eval MATCH args; only stores (`Var`) can collide.
            let RecvArg::Var(vr) = a else { continue };
            // A store into a plain scalar: no index (not an array element), no field
            // (not a struct member — C keys off the top `sym`, a STRUCT), not `_`.
            if vr.index.is_some() || vr.field.is_some() || vr.name == "_" {
                continue;
            }
            // Exclude a bare ARRAY name (C's `nel==1 && !isarray`); `syms.lookup`
            // carries `is_array`/`nel` that `resolve`'s `RefInfo` does not.
            let is_scalar = syms
                .lookup(ctx, &vr.name)
                .is_some_and(|s| s.type_code != STRUCT && s.nel == 1 && !s.is_array);
            if !is_scalar {
                continue;
            }
            if seen.contains(&vr.name.as_str()) {
                // The recv statement's line is a clean AST line (C's node `->ln`, the
                // `lineno` at the pangen2.c:2923 fatal), so render C's full prefix (B6).
                return Err(crate::Error::fatal_at(
                    format!("cannot use var ('{}') in multiple msg fields", vr.name),
                    model_path,
                    line,
                ));
            }
            seen.push(&vr.name);
        }
        Ok(())
    }
    fn walk(
        s: &Stmt,
        ctx: Option<&str>,
        syms: &SymbolTable,
        model_path: &str,
        line: u32,
    ) -> Result<(), crate::Error> {
        match s {
            Stmt::Recv { args, .. } => check_recv(args, ctx, syms, model_path, line)?,
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                for o in opts {
                    walk_seq(&o.0, ctx, syms, model_path)?;
                }
            }
            Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
                walk_seq(&seq.0, ctx, syms, model_path)?
            }
            Stmt::For { body, .. } => walk_seq(&body.0, ctx, syms, model_path)?,
            Stmt::Unless { body, escape } => {
                walk(body, ctx, syms, model_path, line)?;
                walk(escape, ctx, syms, model_path, line)?;
            }
            Stmt::Label { body: Some(b), .. } => walk(b, ctx, syms, model_path, line)?,
            _ => {}
        }
        Ok(())
    }
    fn walk_seq(
        steps: &[spin_ast::Step],
        ctx: Option<&str>,
        syms: &SymbolTable,
        model_path: &str,
    ) -> Result<(), crate::Error> {
        for st in steps {
            if let StepKind::Stmt(s) = &st.kind {
                walk(s, ctx, syms, model_path, st.line)?;
            }
        }
        Ok(())
    }
    for u in &prog.0 {
        // Trace/notrace bodies register no locals in `syms` (and hold no scalar
        // recv-dup shape), so they are skipped — resolution would fail anyway.
        let (body, ctx) = match u {
            Unit::Proc(p) => (&p.body, p.name.as_str()),
            Unit::Init(i) => (&i.body, ":init:"),
            Unit::Never(n) => (&n.body, n.name.as_str()),
            _ => continue,
        };
        walk_seq(&body.0, Some(ctx), syms, model_path)?;
    }
    Ok(())
}

/// C's SECOND priority-range check — the one on a `run`, which is a different site, a
/// different message and a different range from `runnable`'s (see [`priority_fatal`]).
/// `putstmnt`'s RUN arm writes the `addproc(...)` call and then, at pangen2.c:2468-2470:
///
/// ```text
///     if (now->val < 0 || now->val > 255)   /* 0 itself is allowed */
///     {   fatal("bad process in run %s, valid range: 1..255", now->sym->name);
///     }
/// ```
///
/// `now->val` is `($7) ? $7->val : 0` (spin.y:837), so an absent clause and `priority 0`
/// are both 0 and both allowed — the comment says so outright — and a negative literal
/// cannot be written (`priority -1` is a syntax error in C, measured). Only `> 255` is
/// reachable. Note the message still SAYS `1..255`.
///
/// This is a codegen-time fatal like the rest of [`check_fatals`], so `-a` only, matching
/// C. C reports `now->ln`, the RUN node's OWN line (`lineno = now->ln` at the head of
/// `putstmnt`, pangen2.c:2394), which `nn($2, RUN, $5, ZN)` stamped from the proctype-name
/// token — so [`spin_ast::Expr::Run`]'s `line` is read here, not the enclosing step's.
/// The two differ whenever the `run` does not begin its statement: `g =` / `run Q()
/// priority 300` on consecutive lines is oracle 5, and was port 4 before this.
///
/// The step walk below therefore no longer decides the LINE — only the ORDER, i.e. which
/// `run` C's element-by-element `putstmnt` walk reaches first.
///
/// **Residual (measured, not closed here):** when the `run` has ACTUAL PARAMETERS, C's
/// `lineno` at the fatal is no longer `now->ln`. The arg loop `cat2(", ", v->lft)`
/// (pangen2.c:2450) re-enters `putstmnt` per argument, and `check_param_count` then does
/// `lineno = m->lft->ln` (sched.c:264) — the `,`-list head, which `nn(ZN, ',', $1, $3)`
/// inherits from its TAIL, i.e. the LAST argument. `run Q(` / `1,` / `2) priority 300` on
/// lines 3-5 is oracle 5, port 3. Reproducing that needs an `ln` on every argument
/// expression — the full `nn()` widening — not a line on the RUN node.
///
/// NOT in ROADMAP Stage P: step 2.2/B5 cites only `runnable`'s check.
fn run_priority_fatal(prog: &Program, model_path: &str) -> Result<(), crate::Error> {
    use spin_ast::{Expr, StepKind, Stmt};
    /// The `run`s belonging to THIS statement — not to any nested sequence, which is
    /// visited by `scan` in its own turn. This is deliberately not `walk::stmt_visit`:
    /// that one descends into `if`/`do` options, `atomic`/`d_step`/block bodies and
    /// `for` bodies, so a nested `run` would be reached out of C's element order.
    fn own_runs(s: &Stmt, f: &mut impl FnMut(&Expr)) {
        let mut e = |x: &Expr| crate::walk::expr_visit(x, f);
        match s {
            Stmt::Assign(_, x) | Stmt::Assert(x) | Stmt::Printm(x) | Stmt::Expr(x) => e(x),
            Stmt::Send { args, .. } | Stmt::Print { args, .. } => args.iter().for_each(&mut e),
            Stmt::SetPriority(a, b) => {
                e(a);
                e(b);
            }
            Stmt::Select { from, to, .. } => {
                e(from);
                e(to);
            }
            // Only the BOUND is this step's; the body has its own steps.
            Stmt::For {
                range: spin_ast::ForRange::Range(lo, hi),
                ..
            } => {
                e(lo);
                e(hi);
            }
            // These wrap a STATEMENT rather than a sequence, so they are part of this
            // element — exactly as C's single element is.
            Stmt::Label { body: Some(b), .. } => own_runs(b, f),
            Stmt::Unless { body, escape } => {
                own_runs(body, f);
                own_runs(escape, f);
            }
            _ => {}
        }
    }
    fn scan(steps: &[spin_ast::Step], out: &mut Option<(String, u32)>) {
        for st in steps {
            let StepKind::Stmt(s) = &st.kind else {
                continue;
            };
            own_runs(s, &mut |e| {
                if let Expr::Run {
                    name,
                    priority: Some(v),
                    line,
                    ..
                } = e
                {
                    if !(0..=255).contains(v) && out.is_none() {
                        // C's `lineno = now->ln` (pangen2.c:2394) — the RUN node's own
                        // stamp, not the step's.
                        *out = Some((name.clone(), *line));
                    }
                }
            });
            if out.is_some() {
                return;
            }
            // Descend ONCE, into the sub-SEQUENCES, so each nested step supplies its own
            // line. (`Label`/`Unless` are handled inside `own_runs` — they hold a
            // statement, not a sequence.)
            match s {
                Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                    opts.iter().for_each(|o| scan(&o.0, out));
                }
                Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
                    scan(&seq.0, out);
                }
                Stmt::For { body, .. } => scan(&body.0, out),
                Stmt::Label { body: Some(b), .. } => {
                    if let Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) =
                        b.as_ref()
                    {
                        scan(&seq.0, out);
                    } else if let Stmt::If(opts, ..) | Stmt::Do(opts, ..) = b.as_ref() {
                        opts.iter().for_each(|o| scan(&o.0, out));
                    }
                }
                _ => {}
            }
            if out.is_some() {
                return;
            }
        }
    }
    for u in &prog.0 {
        let body = match u {
            Unit::Proc(p) => &p.body,
            Unit::Init(i) => &i.body,
            Unit::Never(n) => &n.body,
            Unit::Trace(t) => &t.body,
            _ => continue,
        };
        let mut bad = None;
        scan(&body.0, &mut bad);
        if let Some((name, line)) = bad {
            return Err(crate::Error::fatal_at(
                format!("bad process in run {name}, valid range: 1..255"),
                model_path,
                line,
            ));
        }
    }
    Ok(())
}

/// C's `setmtype` duplicate-name check (sym.c:430-444): a name appearing more than once
/// within ONE `mtype = {...}` list is `non_fatal("name %s appears twice in mtype
/// declaration")` — and, no artifacts being emitted, that is a reject. (A name repeated
/// across SEPARATE mtype decls is a different error: its second occurrence already lexes
/// as an mtype CONSTANT, so `{ constant }` is a syntax error — the parser handles that.)
/// The port's `MtypeTable` silently drops dups; reject here (parse-time precedence) so
/// `spin -a` emits no artifacts like the oracle. The line is the list's first name (C's
/// `m->ln`, sym.c:412), reported for the SECOND occurrence in source (cnt) order. B12.
pub(crate) fn mtype_dup_fatal(prog: &Program, model_path: &str) -> Result<(), crate::Error> {
    for u in &prog.0 {
        let Unit::Mtype(m) = u else { continue };
        let mut seen: Vec<&str> = Vec::new();
        for name in &m.names {
            if seen.contains(&name.as_str()) {
                return Err(crate::Error::fatal_at(
                    format!("name {name} appears twice in mtype declaration"),
                    model_path,
                    m.line,
                ));
            }
            seen.push(name);
        }
    }
    Ok(())
}

/// C's `active [NAME]` parse-time fatals (spin.y:177-188): a NAME count index that is not
/// a usable constant. `active [NAME]` where NAME is undeclared → `undeclared variable %s`;
/// where NAME is a declared global with a non-`CONST` initializer → `need constant
/// initializer for %s\n`. A bare `active`, a folded const expression, or a NAME with a
/// const initializer (`byte Z = 5; active [Z]`, W3) all pass. C fatals mid-parse; the port
/// rejects at generate time (its established fatal policy) at the `active` clause's line
/// (`Proctype::active_line`), so `spin -a` emits no artifacts for the invalid input (C5).
pub(crate) fn active_fatal(prog: &Program, model_path: &str) -> Result<(), crate::Error> {
    use spin_ast::ActiveCountFatal;
    for (i, u) in prog.0.iter().enumerate() {
        let Unit::Proc(p) = u else { continue };
        let Some(e) = p.active.as_deref() else {
            continue;
        };
        // C resolves `active [NAME]` at the header's parse reduction, so only globals
        // DECLARED BEFORE this proctype are visible (a forward reference is undeclared).
        match spin_ast::active_count_fatal(e, &prog.0[..i]) {
            None => {}
            Some(ActiveCountFatal::Undeclared(name)) => {
                return Err(crate::Error::fatal_at(
                    format!("undeclared variable {name}"),
                    model_path,
                    p.active_line,
                ));
            }
            Some(ActiveCountFatal::NeedConst(name)) => {
                // C's format string carries a trailing newline (`\n`).
                return Err(crate::Error::fatal_at(
                    format!("need constant initializer for {name}\n"),
                    model_path,
                    p.active_line,
                ));
            }
        }
    }
    Ok(())
}

/// C's `if (!run_lst) fatal("no runable process")` (pangen2.c:675): `spin -a`
/// rejects a model with no startup process — no `active` proctype with a POSITIVE
/// instance count AND no `init`. `active [0]` adds nothing to `run_lst` (so it is NOT
/// runnable), a `run` inside a non-startup proctype does NOT help (it is never
/// reached), and a `never`/`ltl`/`trace` claim is not runnable. (The simulator, by
/// contrast, just reports `0 processes created`, so this is a `-a`-only reject.) W3.
fn no_runable_fatal(prog: &Program) -> Result<(), crate::Error> {
    // The active-instance count via the shared `spin_ast::active_count` (C `inst`,
    // spin.y:171-188): a bare `active`, a folded const expression (`active [0+0]`),
    // or a NAME's global const initializer (`active [Z]`). A count of 0 is not
    // runnable. Shared with `spin-flow`'s Addproc count so the two never disagree.
    let runnable = prog.0.iter().any(|u| match u {
        Unit::Proc(p) => p
            .active
            .as_deref()
            .is_some_and(|e| spin_ast::active_count(e, prog) > 0),
        Unit::Init(_) => true,
        _ => false,
    });
    if !runnable {
        return Err(crate::Error::fatal("no runable process".to_string()));
    }
    Ok(())
}

/// `dohidden` (pangen1.c:864-878): each `hidden` variable is validated at codegen
/// time, iterated by C's `Types[]` (major) then `all_names` declaration order. A
/// hidden NON-global (a local — `sp->context`/`owner` set) is fatal `cannot hide
/// non-globals`; a hidden CHANNEL is fatal `cannot hide channels`. The non-global
/// rule is checked FIRST, so a hidden LOCAL channel reports the non-global message.
/// A `hidden` typedef FIELD is a non-global too — C registers every field in
/// `all_names` with `owner` set (sym.c:128), so it always hits the non-global rule.
/// Every other hidden global type is a supported feature (§3.14).
fn hidden_fatal(syms: &SymbolTable) -> Result<(), crate::Error> {
    for &ty in &TYPES {
        // Globals + locals, in declaration order (C's `all_names` for this type).
        for s in &syms.syms {
            if s.vis != spin_ast::Vis::Hidden || s.type_code != ty {
                continue;
            }
            if s.context.is_some() {
                return Err(crate::Error::fatal(format!(
                    "cannot hide non-globals ({})",
                    s.name
                )));
            }
            if s.type_code == CHAN {
                return Err(crate::Error::fatal(format!(
                    "cannot hide channels ({})",
                    s.name
                )));
            }
        }
        // Typedef fields (registered in `all_names` with `owner`) — a `hidden` field
        // always hits the non-global rule, whatever its type.
        for sd in &syms.structs {
            for f in &sd.fields {
                if f.vis == spin_ast::Vis::Hidden && f.type_code == ty {
                    return Err(crate::Error::fatal(format!(
                        "cannot hide non-globals ({})",
                        f.name
                    )));
                }
            }
        }
    }
    Ok(())
}

/// The `put_pinit` parameter loop (pangen1.c:1170-1185), called by `genaddproc`:
/// validated when each proctype's P-struct is generated (so it fires at proctype-
/// declaration time, no `run` required). An ARRAY parameter (`byte a[2]`) is fatal
/// `array in parameter
/// list`; a STRUCT parameter whose (nested) layout contains an array field is fatal
/// `hidden array in parameter` (C's `full_name` returns nonzero — equivalently our
/// [`struct_leaf_names`] returns `None`). Within a proctype the formals are checked
/// left-to-right; ACROSS proctypes, C walks the `ready` list, which `mk_rdy` builds
/// LIFO (`r->nxt = ready`, sched.c:98), so the LAST-declared proctype is validated
/// first — hence the reverse iteration here. `init`/`never`/`trace` carry no formals.
fn param_fatal(prog: &Program, syms: &SymbolTable) -> Result<(), crate::Error> {
    for u in prog.0.iter().rev() {
        let Unit::Proc(pt) = u else { continue };
        for d in &pt.params {
            let ut = match &d.typ {
                spin_ast::TypeSpec::User(t) => Some(t.as_str()),
                _ => None,
            };
            for v in &d.vars {
                if v.array.is_some() {
                    return Err(crate::Error::fatal(format!(
                        "array in parameter list, {}",
                        v.name
                    )));
                }
                if let Some(t) = ut {
                    if struct_leaf_names(syms, &v.name, t).is_none() {
                        return Err(crate::Error::fatal(format!(
                            "hidden array in parameter {}",
                            v.name
                        )));
                    }
                }
            }
        }
    }
    Ok(())
}

/// `ini = huntele(P->s->frst, ...)->seqno` (put_pinit): the proctype's start
/// state — the same value panh emits as `_start{tn}`.
fn proc_ini(g: &FlowGraph, body: SeqId) -> i32 {
    match g.seq(body).frst {
        Some(f) => g.el(crate::fsm::huntele(g, f, g.el(f).status, -1)).seqno,
        None => 0,
    }
}

/// `find_max` (guided.c:113-120): the last element's global `Seqno`. `globmax` is
/// the max over all ready procs (drives `t_id_lkup[globmax+1]`).
fn find_max(g: &FlowGraph, seq: SeqId) -> i32 {
    g.seq(seq).last.map(|l| g.el(l).global).unwrap_or(0)
}

/// Variable initializers keyed by `(context, name)` — `None` context = a global.
/// The symbol table records types but not the `= expr` a var was declared with, so
/// `do_var` INIV reads the declared initializer from here (default 0 when absent).
type InitMap = HashMap<(Option<String>, String), Init>;

/// Declared-variable initializers gathered from the AST, plus the set of scalar
/// initializers C **nulls** (`sp->ini = 0`, spin.y:484) because the declaration is
/// not `initialization_ok` — declared after a statement in the top body, or inside a
/// nested block (flow.c:46/158). For those, `put_pinit`/`iniglobals` emit nothing
/// (the init becomes a runtime assignment in the body); an uninitialized var keeps
/// its default `= 0` (spin.y:435), and array/chan inits are never nulled.
#[derive(Default)]
struct Inits {
    map: InitMap,
    nulled: HashSet<(Option<String>, String)>,
}

impl Inits {
    /// The static initializer for `(context, name)`, or `None` if uninitialized or
    /// nulled (a nulled scalar is reported separately via [`Inits::is_nulled`]).
    fn get(&self, ctx: Option<&str>, name: &str) -> Option<&Init> {
        self.map.get(&(ctx.map(String::from), name.to_string()))
    }
    /// Whether this scalar's init was nulled (declared at a non-`initialization_ok`
    /// point) — `put_pinit` must emit nothing for it.
    fn is_nulled(&self, ctx: Option<&str>, name: &str) -> bool {
        self.nulled
            .contains(&(ctx.map(String::from), name.to_string()))
    }
}

/// Gather every declared variable's initializer from the AST (globals + per-proc
/// locals), tracking C's `initialization_ok` so mid-body/nested scalar inits are
/// recorded as nulled. Globals (and a proctype's leading declarations) are
/// `initialization_ok`; the first statement flips it off for the rest of that proc.
fn collect_inits(prog: &Program) -> Inits {
    let mut it = Inits::default();
    for u in &prog.0 {
        match u {
            Unit::Decl(d) => add_decl_inits(&mut it, None, &d.vars, true),
            Unit::Proc(p) => collect_body_inits(&mut it, Some(&p.name), &p.body),
            Unit::Init(i) => collect_body_inits(&mut it, Some(":init:"), &i.body),
            Unit::Never(n) => collect_body_inits(&mut it, Some(&n.name), &n.body),
            _ => {}
        }
    }
    it
}

fn add_decl_inits(it: &mut Inits, ctx: Option<&str>, vars: &[spin_ast::VarDecl], ok: bool) {
    for v in vars {
        if let Some(init) = &v.init {
            let key = (ctx.map(String::from), v.name.clone());
            // C nulls `ini` only for a non-init_ok NON-array scalar (spin.y:483-484,
            // the `else` of `if ($1->sym->isarray)`). An ARRAY `= expr` keeps its
            // startup broadcast (spin.y:474-479 only warns), so it must NOT be nulled.
            if !ok && matches!(init, Init::Scalar(_)) && v.array.is_none() {
                it.nulled.insert(key);
            } else {
                it.map.entry(key).or_insert_with(|| init.clone());
            }
        }
    }
}

/// A proctype's TOP body: `initialization_ok` starts true and flips off at the first
/// statement; every nested sequence is non-`initialization_ok`.
fn collect_body_inits(it: &mut Inits, ctx: Option<&str>, top: &spin_ast::Sequence) {
    use spin_ast::StepKind;
    let mut ok = true;
    for step in &top.0 {
        match &step.kind {
            StepKind::Decl(d) => add_decl_inits(it, ctx, &d.vars, ok),
            StepKind::Stmt(s) => {
                ok = false;
                collect_stmt_inits(it, ctx, s);
            }
            StepKind::Xu { .. } => {}
        }
    }
}

/// A nested sequence: every declaration here is non-`initialization_ok`.
fn collect_nested_inits(it: &mut Inits, ctx: Option<&str>, seq: &spin_ast::Sequence) {
    use spin_ast::StepKind;
    for step in &seq.0 {
        match &step.kind {
            StepKind::Decl(d) => add_decl_inits(it, ctx, &d.vars, false),
            StepKind::Stmt(s) => collect_stmt_inits(it, ctx, s),
            StepKind::Xu { .. } => {}
        }
    }
}

fn collect_stmt_inits(it: &mut Inits, ctx: Option<&str>, s: &spin_ast::Stmt) {
    use spin_ast::Stmt;
    match s {
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
            opts.iter().for_each(|o| collect_nested_inits(it, ctx, o))
        }
        Stmt::Atomic(sq, ..) | Stmt::DStep(sq, ..) | Stmt::Block(sq, ..) => {
            collect_nested_inits(it, ctx, sq)
        }
        Stmt::Unless { body, escape } => {
            collect_stmt_inits(it, ctx, body);
            collect_stmt_inits(it, ctx, escape);
        }
        Stmt::For { body, .. } => collect_nested_inits(it, ctx, body),
        Stmt::Label {
            body: Some(inner), ..
        } => collect_stmt_inits(it, ctx, inner),
        _ => {}
    }
}

/// A proctype's end/progress/accept label names in `labtab` order (reverse source
/// declaration — C head-prepends via `set_lab`). Names come from the AST body
/// (source order), reversed.
fn proc_labels_labtab_order(prog: &Program, p: &ProcEntry) -> Vec<String> {
    let body = match proc_body_ast(prog, p) {
        Some(b) => b,
        None => return Vec::new(),
    };
    let mut names = Vec::new();
    collect_label_names(body, &mut names);
    names.reverse();
    names
}

fn proc_body_ast<'a>(prog: &'a Program, p: &ProcEntry) -> Option<&'a spin_ast::Sequence> {
    for u in &prog.0 {
        match (u, p.kind) {
            (Unit::Proc(pt), ProcKind::Proctype) if pt.name == p.name => return Some(&pt.body),
            (Unit::Init(i), ProcKind::Init) => return Some(&i.body),
            (Unit::Never(n), ProcKind::Never) if n.name == p.name => return Some(&n.body),
            _ => {}
        }
    }
    None
}

fn collect_label_names(seq: &spin_ast::Sequence, out: &mut Vec<String>) {
    use spin_ast::{StepKind, Stmt};
    fn stmt(s: &Stmt, out: &mut Vec<String>) {
        match s {
            Stmt::Label { name, body, .. } => {
                // Post-order: C `set_lab`s a label ON a compound (`L: if…fi`) only
                // AFTER the compound's inner sequences are flow-built (their own
                // `set_lab`s already done). So a label enclosed by this one is
                // interned first (flow.c colons/add_seq). labtab is the reverse of
                // this order, so the enclosing label ends up ahead of its inner
                // labels — which `proc_labels_labtab_order` needs for visstate /
                // accept/progress/end emission order.
                if let Some(inner) = body {
                    stmt(inner, out);
                }
                out.push(name.clone());
            }
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                opts.iter().for_each(|o| collect_label_names(o, out))
            }
            Stmt::Atomic(sq, ..) | Stmt::DStep(sq, ..) | Stmt::Block(sq, ..) => {
                collect_label_names(sq, out)
            }
            Stmt::Unless { body, escape } => {
                stmt(body, out);
                stmt(escape, out);
            }
            Stmt::For { body, .. } => collect_label_names(body, out),
            _ => {}
        }
    }
    for step in &seq.0 {
        if let StepKind::Stmt(s) = &step.kind {
            stmt(s, out);
        }
    }
}

/// A top-level (global) *variable* of type `tc` — not a proc local and not an
/// mtype constant (`mtype = {…}` names, which share the `MTYPE` type code but are
/// values, not storage — C's `Types[j] != MTYPE || !ismtype(name)` guard).
fn is_global_typed(syms: &SymbolTable, s: &Symbol, tc: i32) -> bool {
    // A `typedef` registers a STRUCT symbol whose name is the *type* name — a type, not a
    // variable instance (`struct_def(name)` exists) — so `doglobal` must skip it
    // (`dumpglobals` filters it too, sym `globals()`). Without this the typedef name leaks
    // as a bogus `logval("m", now.m)` / `now.m = …`.
    s.context.is_none()
        && s.type_code == tc
        && !is_mtype_const(syms, s)
        && syms.struct_def(&s.name).is_none()
}

/// A non-hidden global for `c_globals` — this includes mtype **constants** (which
/// `c_var` prints with their fixed value), unlike `doglobal`, which excludes them.
fn is_global(syms: &SymbolTable, s: &Symbol, hidden: &HashSet<String>) -> bool {
    // Exclude `typedef` definitions (a STRUCT symbol whose name is the type name) — they
    // are types, not variable instances, so `c_globals` must not dump them.
    s.context.is_none()
        && TYPES.contains(&s.type_code)
        && !hidden.contains(&s.name)
        && syms.struct_def(&s.name).is_none()
}

/// An mtype **constant** (an `mtype = {…}` value) — distinct from an mtype-typed
/// variable, which `value_of` does not resolve.
fn is_mtype_const(syms: &SymbolTable, s: &Symbol) -> bool {
    s.type_code == MTYPE && syms.mtypes.value_of(&s.name).is_some()
}

/// `c_splurge_any` (pangen1.c:743-760): does proctype `p` have any context-scoped
/// symbol with a non-zero C type — a typed var/param **or** a *user* label (type
/// `LABEL`)? A label emits nothing in `c_var`, but it still forces the
/// `printf("local vars …")` header. `:b{n}` break labels and printf strings are
/// type 0 and don't count, so this reads user labels from the AST (not the flow's
/// `has_lab`, which also marks synthetic break targets). Claims/traces are excluded.
fn c_splurge_any(syms: &SymbolTable, prog: &Program, p: &ProcEntry) -> bool {
    if p.kind == ProcKind::Never {
        return false;
    }
    let has_typed = syms
        .syms
        .iter()
        .any(|s| s.context.as_deref() == Some(&p.name) && TYPES.contains(&s.type_code));
    has_typed
        || !proc_labels_labtab_order(prog, p).is_empty()
        || proc_makes_remote_label_ref(prog, p)
}

/// Does proctype `p` make a remote-*label* reference `Q[i]@label` (§3.8)? C's
/// `rem_lab` (main.c:1424) looks the referenced label name up in the *referring*
/// proctype's scope and sets that symbol's `type = LABEL`, so it becomes a
/// context-`p` typed symbol that `c_splurge_any` counts — forcing the `local vars
/// proc N (p):` header even though `c_var` emits nothing for a LABEL (so `c_splurge`
/// needs no change). Scanned in the *decomposed* body: `remote::decompose` rewrites
/// `RemoteLabel` into `EQ(RemotePc, RemoteLabelNum)`, and the `RemoteLabelNum` node
/// carries the label name — the exact analog of `rem_lab`'s symbol `c`. Claims are
/// excluded by the `Never` early-return above; traces have no `proc_body_ast` match
/// (so return false), matching C's `E_TRACE`/`N_TRACE` exclusion.
fn proc_makes_remote_label_ref(prog: &Program, p: &ProcEntry) -> bool {
    use spin_ast::Expr;
    let mut found = false;
    if let Some(body) = proc_body_ast(prog, p) {
        crate::walk::seq_visit(body, &mut |e| {
            if matches!(e, Expr::RemoteLabelNum { .. }) {
                found = true;
            }
        });
    }
    // W20 (M6): a remote-LABEL ref in an inline actual from this proctype makes the
    // `c_splurge` header fire even for an unused formal (matching a body ref). A remote-VAR
    // actual does NOT (its interned pfld name is type-0 — dumpable-empty), so `vars_too`
    // is false here (unlike the VAR_RANGES gate in `body_refs_remote`).
    found || ctx_actual_refs_remote(prog, &p.name, false)
}

/// `c_splurge` (pangen1.c:762-778): dump proctype `p`'s locals via `c_var`, in
/// declaration order, with the `((P{tn}*)pptr(pid))->` access prefix.
fn c_splurge(b: &mut Vec<u8>, syms: &SymbolTable, p: &ProcEntry, tn: i32) {
    if p.kind == ProcKind::Never {
        return;
    }
    let pref = format!("((P{tn} *)pptr(pid))->");
    for s in syms
        .syms
        .iter()
        .filter(|s| s.context.as_deref() == Some(&p.name) && TYPES.contains(&s.type_code))
    {
        c_var(b, syms, &pref, s);
    }
}

/// `c_var` (pangen1.c:672-741): print one variable's runtime value. Scalars and
/// scalar arrays render via `sputtype`; an mtype **constant** prints its fixed
/// value; a `chan` prints its length + `c_chandump`. Struct dumps are deferred.
fn c_var(b: &mut Vec<u8>, syms: &SymbolTable, pref: &str, s: &Symbol) {
    let ty = sputtype(s.type_code);
    let ptr = strip_ptr(&s.name);
    let name = &s.name;
    // An mtype constant has a fixed value, printed directly (no sv access).
    if s.type_code == MTYPE && s.nel == 1 && !s.is_array {
        if let Some(v) = syms.mtypes.value_of(name) {
            writeln!(b, "\tprintf(\"\t{ty} {ptr}:\t{v}\\n\");").unwrap();
            return;
        }
    }
    match s.type_code {
        CHAN => {
            if s.nel == 1 && !s.is_array {
                writeln!(
                    b,
                    "\tprintf(\"\tchan {ptr} (=%d):\tlen %d:\\t\", {pref}{name}, q_len({pref}{name}));"
                )
                .unwrap();
                writeln!(b, "\tc_chandump({pref}{name});").unwrap();
            } else {
                for i in 0..s.nel {
                    writeln!(
                        b,
                        "\tprintf(\"\tchan {ptr}[{i}] (=%d):\tlen %d:\\t\", {pref}{name}[{i}], q_len({pref}{name}[{i}]));"
                    )
                    .unwrap();
                    writeln!(b, "\tc_chandump({pref}{name}[{i}]);").unwrap();
                }
            }
        }
        STRUCT => {
            // c_var STRUCT (pangen1.c:687): a `(struct <var>)` header (2 tabs, C uses
            // `sp->name` verbatim — not the stripped `ptr`), then each field via `c_struct`
            // (structs.c:456) with prefix `pref<var>.`.
            writeln!(b, "\t\tprintf(\"\t(struct {name})\\n\");").unwrap();
            if let Some(ut) = s.user_type.clone() {
                // A struct ARRAY dumps every element (structs.c:464-472): C's `c_struct`
                // inserts `[ ix ]` (note the spaces) before the trailing `.` of the
                // element prefix — `now.foo[ 0 ].b`. One `(struct foo)` header precedes all.
                if s.nel == 1 && !s.is_array {
                    c_struct(b, syms, &format!("{pref}{name}."), &ut);
                } else {
                    for ix in 0..s.nel {
                        c_struct(b, syms, &format!("{pref}{name}[ {ix} ]."), &ut);
                    }
                }
            }
        }
        _ => {
            if s.nel == 1 && !s.is_array {
                writeln!(b, "\tprintf(\"\t{ty} {ptr}:\t%d\\n\", {pref}{name});").unwrap();
            } else {
                b.extend_from_slice(b"\t{\tint l_in; /* 1 */\n");
                writeln!(b, "\t\tfor (l_in = 0; l_in < {}; l_in++)", s.nel).unwrap();
                b.extend_from_slice(b"\t\t{\n");
                writeln!(
                    b,
                    "\t\t\tprintf(\"\t{ty} {ptr}[%d]:\t%d\\n\", l_in, {pref}{name}[l_in]);"
                )
                .unwrap();
                b.extend_from_slice(b"\t\t}\n\t}\n");
            }
        }
    }
}

/// `c_struct` (structs.c:456): dump each field of struct `struct_type` at access prefix
/// `pref` (`…->foo.`). A nested struct field recurses (no `(struct …)` header — only the
/// top-level `c_var` STRUCT case prints one); a scalar/chan field goes through [`c_var`].
fn c_struct(b: &mut Vec<u8>, syms: &SymbolTable, pref: &str, struct_type: &str) {
    let Some(sd) = syms.struct_def(struct_type).cloned() else {
        return;
    };
    for field in &sd.fields {
        if field.type_code == STRUCT {
            if let Some(ut) = &field.user_type {
                // A nested struct-ARRAY field dumps each element (C's `c_struct` `for ix`,
                // structs.c:464), inserting `[ ix ]` (note the spaces) before the trailing
                // `.` of the element prefix — `now.foo.inr[ 0 ].p`.
                if field.nel > 1 || field.is_array {
                    for ix in 0..field.nel {
                        c_struct(b, syms, &format!("{pref}{}[ {ix} ].", field.name), ut);
                    }
                } else {
                    c_struct(b, syms, &format!("{pref}{}.", field.name), ut);
                }
            }
        } else {
            let synth = field_symbol(field, field.name.clone(), None);
            c_var(b, syms, pref, &synth);
        }
    }
}

/// `sputtype` (the padded C type name used by `c_var`, mesg.c:? / pangen).
fn sputtype(tc: i32) -> &'static str {
    match tc {
        UNSIGNED => "unsigned ",
        BIT => "bit   ",
        BYTE => "byte  ",
        CHAN => "chan  ",
        SHORT => "short ",
        INT => "int   ",
        MTYPE => "mtype ",
        STRUCT => "struct",
        _ => "value ",
    }
}

/// C's non-`old_scope_rules` display-name strip: drop a leading run of `_` and
/// digits (`do_var`/`c_var`, pangen1.c).
fn strip_ptr(name: &str) -> &str {
    name.trim_start_matches(|c: char| c == '_' || c.is_ascii_digit())
}

/// The LOGV display-name strip applied to a struct-field access path. C's `do_var`
/// strips `ptr = sp->name`, which in `walk_struct`'s per-field recursion is only the
/// FIELD LEAF (`_id`), while the accumulated prefix (`UserToSwitch_msg.`, built from
/// unstripped names) is untouched. The Rust synthetic field symbol carries the FULL
/// dotted path, so strip only the last dotted component; a non-dotted (top-level)
/// name is stripped whole, exactly as before.
fn strip_ptr_leaf(name: &str) -> String {
    match name.rfind('.') {
        Some(i) => format!("{}{}", &name[..=i], strip_ptr(&name[i + 1..])),
        None => strip_ptr(name).to_string(),
    }
}

/// The `(proc, label)` pairs referenced by a remote `proc@label` anywhere in the
/// (already-decomposed) program — `Expr::RemoteLabelNum` retains the names. These
/// labels are "visible" (`l->visible`, sched.c `remotelab`) and get a `visstate`
/// marker in `end_labs`.
fn collect_visible_labels(prog: &Program, separate: u8) -> HashSet<(String, String)> {
    use spin_ast::{StepKind, Stmt};
    let mut out = HashSet::new();
    fn expr(e: &spin_ast::Expr, out: &mut HashSet<(String, String)>) {
        use spin_ast::Expr::*;
        match e {
            RemoteLabelNum { proc, label, .. } => {
                out.insert((proc.clone(), label.clone()));
            }
            Bin(_, l, r) => {
                expr(l, out);
                expr(r, out);
            }
            Un(_, x) | Enabled(x) | PcValue(x) | GetPriority(x) => expr(x, out),
            Cond(c, t, f) => {
                expr(c, out);
                expr(t, out);
                expr(f, out);
            }
            Run { args, .. } => args.iter().for_each(|a| expr(a, out)),
            Recv { args, .. } => args.iter().for_each(|a| rarg(a, out)),
            RemotePc { index: Some(i), .. } => expr(i, out),
            _ => {}
        }
    }
    fn rarg(a: &spin_ast::RecvArg, out: &mut HashSet<(String, String)>) {
        if let spin_ast::RecvArg::Eval(e) | spin_ast::RecvArg::Const(e) = a {
            expr(e, out);
        }
    }
    fn stmt(s: &Stmt, out: &mut HashSet<(String, String)>) {
        match s {
            Stmt::Assign(_, e) | Stmt::Assert(e) | Stmt::Expr(e) | Stmt::Printm(e) => expr(e, out),
            Stmt::SetPriority(a, bx) => {
                expr(a, out);
                expr(bx, out);
            }
            Stmt::Send { args, .. } | Stmt::Print { args, .. } => {
                args.iter().for_each(|a| expr(a, out))
            }
            Stmt::Recv { args, .. } => args.iter().for_each(|a| rarg(a, out)),
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts.iter().for_each(|o| seq(o, out)),
            Stmt::Atomic(sq, ..) | Stmt::DStep(sq, ..) | Stmt::Block(sq, ..) => seq(sq, out),
            Stmt::Unless { body, escape } => {
                stmt(body, out);
                stmt(escape, out);
            }
            Stmt::For { range, body, .. } => {
                // A remote label in a `1 .. (Q[i]@L)` bound marks Q's L visible too
                // (§3.9, M7.5e), like the `Select` bounds below.
                if let spin_ast::ForRange::Range(lo, hi) = range {
                    expr(lo, out);
                    expr(hi, out);
                }
                seq(body, out);
            }
            Stmt::Select { from, to, .. } => {
                expr(from, out);
                expr(to, out);
            }
            Stmt::Label { body: Some(i), .. } => stmt(i, out),
            _ => {}
        }
    }
    fn seq(s: &spin_ast::Sequence, out: &mut HashSet<(String, String)>) {
        for step in &s.0 {
            if let StepKind::Stmt(st) = &step.kind {
                stmt(st, out);
            }
        }
    }
    for u in &prog.0 {
        match u {
            // `-S1`: the claim's `putproc` returns before its body walk (pangen2.c:971-986),
            // so a `proc@label` ref that appears ONLY in the claim never runs `remotelab`
            // (sched.c:1132 → `find_lab` sets `visible`, flow.c:803) on the model side, and
            // `end_labs` emits no `visstate` for it. Skip the claim so the model side does
            // not mark visible states it never walks. (A trace IS walked under `-S1`, so it
            // still contributes — keep `Unit::Trace`.) Opus S1 review finding.
            // `-S2` (claim side): the MIRROR — ONLY the claim's `putproc` runs, so ONLY refs
            // in the claim body populate `visible`; skip proc/init/trace (not walked here).
            Unit::Proc(p) if separate != 2 => seq(&p.body, &mut out),
            Unit::Init(i) if separate != 2 => seq(&i.body, &mut out),
            Unit::Never(n) if separate != 1 => seq(&n.body, &mut out),
            Unit::Trace(t) if separate != 2 => seq(&t.body, &mut out),
            _ => {}
        }
    }
    out
}
