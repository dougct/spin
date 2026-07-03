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

use std::io::Write;

use spin_ast::{Program, Unit};
use spin_flow::{ElNode, FlowGraph, ProcEntry, ProcKind, SeqId};
use spin_sym::SymbolTable;

use crate::emit::{ntimes, Buffers};
use crate::facts::ModelFacts;
use crate::templates::{
    ADDP0, ADDP1, ADDQ0, ADDQ1, ADDQ11, ADDQ2, ADDQ3, ADDQ4, ADDQ5, CODE0, CODE2A, CODE2C, CODE2D,
    CODE2E, DFA, R0, R00, R0A, R13_, R14_, R15_, R2, R3, R4, R5, R6, R7A, R7B, R8A, R8B, SVMAP,
    XPT,
};

/// Emit the pan.c runtime engine (everything after the walk's source-map tables).
/// `npars` is `Npars` (max formal-parameter count over all proctypes).
pub fn emit_engine(
    b: &mut Buffers,
    f: &ModelFacts,
    syms: &SymbolTable,
    g: &FlowGraph,
    prog: &Program,
    npars: i32,
) {
    let nr_rdy = g.procs.len() as i32;

    // genheader tail (pangen1.c:170-176): the `spin_c_typ` claim-type table. The
    // per-P-struct + `Air`/`NCLAIMS` parts of genheader are pan.h (owned by panh).
    genheader_tail(&mut b.tc, f.nclaims);

    genaddproc(b, f, syms, g, prog, npars, nr_rdy);
    genother(&mut b.tc, f, syms, g, nr_rdy);
    genaddqueue(&mut b.tc, f, nr_rdy);
    genunio(&mut b.tc, f);
    genconditionals(&mut b.tc, f);
    gensvmap(&mut b.tc);
    active_procs(&mut b.tc, g);

    ntimes(&mut b.tc, 0, 1, DFA);
    ntimes(&mut b.tc, 0, 1, XPT);

    c_wrapper(&mut b.tc, syms, g);
    c_chandump(&mut b.tc, f);

    // t_id_lkup + the pan.p include guard + end marker (pangen2.c:764-769).
    let globmax = g
        .procs
        .iter()
        .map(|p| find_max(g, p.body))
        .max()
        .unwrap_or(0);
    writeln!(b.tc, "\nTrans *t_id_lkup[{}];\n", globmax + 1).unwrap();
    b.tc.extend_from_slice(b"\n#ifdef BFS_PAR\n\t#include \"pan.p\"\n#endif\n");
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
fn genaddproc(
    b: &mut Buffers,
    f: &ModelFacts,
    syms: &SymbolTable,
    g: &FlowGraph,
    prog: &Program,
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

    // multi_init (nclaims>1) emits the "claim select" case — deferred (multi-claim).

    // The init switch body: np_ (tc_predef_np) first, then each ready proc in
    // reverse-declaration order (`for p in ready`), then closed by `R6`.
    tc_predef_np(tc, nr_rdy);
    for (tn, p) in g.procs.iter().enumerate().rev() {
        put_pinit(tc, syms, g, prog, tn as i32, p);
    }

    ntimes(tc, npars, npars + 1, R6); // i == Npars
    ntimes(tc, 1, nr_rdy + 1, R5); // +1 for np_ (separate == 0)
    ntimes(tc, 0, 1, R8A);
}

/// `tc_predef_np` (pangen1.c:1049-1073) — the `fd_tc` np_ init-switch case. The
/// `fd_th` `_NP_`/`_nstatesN`/`_startN` defines are owned by panh.
fn tc_predef_np(b: &mut Vec<u8>, nr_rdy: i32) {
    writeln!(b, "\tcase {nr_rdy}:\t/* np_ */").unwrap();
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
fn put_pinit(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    g: &FlowGraph,
    prog: &Program,
    tn: i32,
    p: &ProcEntry,
) {
    let ini = proc_ini(g, p.body);
    let name = &p.name;
    writeln!(b, "\tcase {tn}:\t/* {name} */").unwrap();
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

    // params: assign each formal from par%d, in declaration order.
    b.extend_from_slice(b"\t\t/* params: */\n");
    let params = proc_params(prog, p);
    for (j, pname) in params.iter().enumerate() {
        writeln!(b, "\t\t((P{tn} *)pptr(h))->{pname} = par{j};").unwrap();
    }

    // locals: INIV initialisers, then the VAR_RANGES logval block when k > 0.
    b.extend_from_slice(b"\t\t/* locals: */\n");
    let param_set: std::collections::HashSet<&str> = params.iter().map(|s| s.as_str()).collect();
    dolocal_iniv(b, syms, name, tn, &param_set);
    // C's `k` counts every context-scoped symbol declared while parsing the proc
    // (sym.c `lookup` sets `context`): typed locals/params, plus symbols with no
    // C-type that emit nothing — interned printf format strings, each `do` loop's
    // `:b{n}` break label (`pushbreak`, flow.c:818), and user labels. Any of these
    // gives `k > 0`, so a channel/loop body with no typed local still gets the
    // (empty) VAR_RANGES block (pangen1.c:576 `k++`).
    let k = context_sym_count(syms, name) > 0 || seq_bumps_k(g, p.body);
    if k {
        b.extend_from_slice(b"#ifdef VAR_RANGES\n");
        dolocal_logv(b, syms, name, tn);
        b.extend_from_slice(b"#endif\n");
    }

    b.extend_from_slice(b"#ifdef HAS_CODE\n");
    writeln!(b, "\t\tlocinit{tn}(h);").unwrap();
    b.extend_from_slice(b"#endif\n");
    // C's `"\t\tbreak;\n"` is an escaped tab + a literal tab (pangen1.c:1203).
    b.extend_from_slice(b"\t\tbreak;\n");
}

/// `genother` (pangen1.c:337-427): the DFS/BFS runtime search engine — `Code0` +
/// per-proctype `R0`/`R00` (in `run()`), `R3` per-queue `Maxbody`, the `Maxbody`
/// alignment, per-proctype `end_labs` label markers + `R0a` `retrans`, the big
/// `Code2*` engine templates, `do_reach` (`R4`), and `iniglobals` (`doglobal`).
fn genother(b: &mut Vec<u8>, f: &ModelFacts, syms: &SymbolTable, g: &FlowGraph, nr_rdy: i32) {
    ntimes(b, 0, 1, CODE0);
    ntimes(b, 0, nr_rdy + 1, R0); // +1 for np_
    b.extend_from_slice(b"#ifdef HAS_CODE\n");
    ntimes(b, 0, nr_rdy + 1, R00); // +1 for np_
    b.extend_from_slice(b"#endif\n");
    b.extend_from_slice(b"\n");

    ntimes(b, 1, f.u_sync + f.u_async + 1, R3); // per-queue Maxbody (nrqs still 0)
    b.extend_from_slice(b"\tMaxbody = max(Maxbody, sizeof(State)-VECTORSZ);\n");
    b.extend_from_slice(b"\tif ((Maxbody % WS) != 0)\n");
    b.extend_from_slice(b"\t\tMaxbody += WS - (Maxbody % WS);\n\n");

    for (tn, p) in g.procs.iter().enumerate().rev() {
        end_labs(b, g, p, tn as i32);
    }
    ntimes(b, 0, nr_rdy, R0A); // all real procs (not np_)

    // Code1/Code3 (ACCEPT_LAB/PROG_LAB) are fd_th, owned by panh.

    ntimes(b, 0, 1, CODE2A); // dfs, bfs
    ntimes(b, 0, 1, CODE2E); // multicore
    ntimes(b, 0, 1, CODE2C); // multicore
    ntimes(b, 0, 1, CODE2D);

    b.extend_from_slice(b"void\ndo_reach(void)\n{\n");
    ntimes(b, 0, nr_rdy, R4);
    b.extend_from_slice(b"}\n\n");

    b.extend_from_slice(b"void\niniglobals(int calling_pid)\n{\n");
    if doglobal_iniv(b, syms) > 0 {
        b.extend_from_slice(b"#ifdef VAR_RANGES\n");
        doglobal_logv(b, syms);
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
    // per-queue `case j: j = sizeof(Qj); q_flds[j]=..; q_max[j]=..;` — none yet.
    ntimes(b, 0, 1, ADDQ1);

    b.extend_from_slice(b"#ifdef TRIX\nint\nwhat_p_size(int t)\n{\tint j;\n\tswitch (t) {\n");
    ntimes(b, 0, nr_rdy + 1, R5); // +1 for np_
    b.extend_from_slice(b"\tdefault: Uerror(\"bad proctype\");\n\t}\n\treturn j;\n}\n\n");
    b.extend_from_slice(b"int\nwhat_q_size(int t)\n{\tint j;\n\tswitch (t) {\n");
    for j in 0..f.chans.len() + 1 {
        writeln!(b, "\tcase {j}: j = sizeof(Q{j}); break;").unwrap();
    }
    b.extend_from_slice(b"\tdefault: Uerror(\"bad qtype\");\n\t}\n\treturn j;\n}\n#endif\n\n");

    // (has_random `Q_has` deferred — needs Mpars > 0 channel models.)

    b.extend_from_slice(b"#if NQS>0\nvoid\nqsend(int into, int sorted");
    for j in 0..f.mpars {
        write!(b, ", int fld{j}").unwrap();
    }
    b.extend_from_slice(b", int args_given)\n");
    ntimes(b, 0, 1, ADDQ11);
    // per-queue send cases — none yet.
    ntimes(b, 0, 1, ADDQ2);
    // per-queue `case j: return (!nslots);` — none yet.
    ntimes(b, 0, 1, ADDQ3);
    // per-queue `case j: return (q_sz(from) == max(1,nslots));` — none yet.
    ntimes(b, 0, 1, ADDQ4);
    // per-queue recv cases — none yet.
    ntimes(b, 0, 1, ADDQ5);
    // per-queue `case j: j = sizeof(Qj); break;` — none yet.
    ntimes(b, 0, 1, R8B);
    // Proto + qsend proto + Addproc macro are fd_th (owned by panh).
}

/// `genunio` (pangen4.c:248-321) — the `unsend`/`unrecv` channel-undo dispatch
/// (`R13_`/`R14_`/`R15_` templates with per-queue cases). Empty per-queue detail
/// for a channel-free model.
fn genunio(b: &mut Vec<u8>, f: &ModelFacts) {
    ntimes(b, 0, 1, R13_);
    // per-queue unsend cases — none yet.
    ntimes(b, 0, 1, R14_);
    // per-queue unrecv cases — none yet.
    ntimes(b, 0, 1, R15_);
    let _ = f;
}

/// `genconditionals` (pangen2.c:897-964) — the `q_cond` PO-reduction helper. The
/// pan.h `LOCAL`..`ALPHA_F` defines are owned by panh. Per-channel `Docase`
/// switch arms are deferred (channel models).
fn genconditionals(b: &mut Vec<u8>, f: &ModelFacts) {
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
    // per-channel Docase arms — deferred (channel models).
    b.extend_from_slice(b"\t\tdefault: Uerror(\"unknown qid - q_cond\");\n");
    b.extend_from_slice(b"\t\t\t\treturn 0;\n\t\t}\n\t}\n\treturn 1;\n}\n");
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
fn c_wrapper(b: &mut Vec<u8>, syms: &SymbolTable, g: &FlowGraph) {
    b.extend_from_slice(b"void\nc_globals(void)\n{\t/* int i; */\n");
    b.extend_from_slice(b"\tprintf(\"global vars:\\n\");\n");
    // c_var per global — only for c_track vars (none in the corpus).
    b.extend_from_slice(b"}\n");

    b.extend_from_slice(b"void\nc_locals(int pid, int tp)\n{\t/* int i; */\n\tswitch(tp) {\n");
    for (tn, _p) in g.procs.iter().enumerate() {
        writeln!(b, "\tcase {tn}:").unwrap();
        // c_splurge per proc — only for c_track locals (none in the corpus).
        b.extend_from_slice(b"\t\t/* none */\n\t\tbreak;\n");
    }
    b.extend_from_slice(b"\t}\n}\n");

    b.extend_from_slice(b"void\nprintm(int x, char *s)\n{\n\tif (!s) { s = \"_unnamed_\"; }\n");
    // C's `Mtypes` list is head-prepended (`setmtype`, sym.c:388), so iterate the
    // source-order lists newest-first.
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
/// model has no channels (`!qtab`).
fn c_chandump(b: &mut Vec<u8>, f: &ModelFacts) {
    if f.chans.is_empty() {
        b.extend_from_slice(
            b"void\nc_chandump(int unused)\n{\tunused++; /* avoid complaints */\n}\n",
        );
        return;
    }
    // Channel dump body — deferred (channel models).
    b.extend_from_slice(b"void\nc_chandump(int from)\n{\n}\n");
}

/// `end_labs` (pangen1.c:443-484) — the `fd_tc` accept/progress/end/visible label
/// state markers for one proctype. Deferred (no-label models emit nothing).
fn end_labs(b: &mut Vec<u8>, g: &FlowGraph, p: &ProcEntry, tn: i32) {
    let _ = (b, g, p, tn);
    // TODO: emit stopstate/progstate/accpstate/visstate[tn][seqno] = 1 per label.
}

/// `dolocal` INIV path (pangen1.c:568-580): emit each non-parameter local's
/// initializer in declaration order. Deferred (no-local models emit nothing).
fn dolocal_iniv(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    context: &str,
    tn: i32,
    params: &std::collections::HashSet<&str>,
) {
    let _ = (b, syms, context, tn, params);
    // TODO: `((P{tn} *)pptr(h))->name = <init>;` per typed local.
}

/// `dolocal` LOGV path (pangen1.c:598-604): `logval("ctx:name", ...)` per typed
/// param/local, in `Types[]`×scalar/array order. Deferred.
fn dolocal_logv(b: &mut Vec<u8>, syms: &SymbolTable, context: &str, tn: i32) {
    let _ = (b, syms, context, tn);
}

/// `doglobal` INIV path (pangen1.c:828-861): emit each global's initializer;
/// returns the count. Deferred (no-global models emit nothing, return 0).
fn doglobal_iniv(b: &mut Vec<u8>, syms: &SymbolTable) -> i32 {
    let _ = (b, syms);
    0
}

/// `doglobal` LOGV path: `logval("name", now.name)` per typed global. Deferred.
fn doglobal_logv(b: &mut Vec<u8>, syms: &SymbolTable) {
    let _ = (b, syms);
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

/// The formal-parameter names of a proctype, in declaration order (empty for
/// `init`/`never`, which take no parameters).
fn proc_params(prog: &Program, p: &ProcEntry) -> Vec<String> {
    if p.kind != ProcKind::Proctype {
        return Vec::new();
    }
    for u in &prog.0 {
        if let Unit::Proc(pt) = u {
            if pt.name == p.name {
                return pt
                    .params
                    .iter()
                    .flat_map(|d| d.vars.iter().map(|v| v.name.clone()))
                    .collect();
            }
        }
    }
    Vec::new()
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
