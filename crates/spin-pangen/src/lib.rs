//! `spin-pangen` — the verifier generator: a Rust port of Spin's `spin -a`
//! (`Src/pangen1-7.c`, driven by `gensrc()` at `Src/pangen2.c:207`).
//!
//! `spin -a model.pml` emits six files — `pan.c`, `pan.h`, `pan.m`, `pan.t`,
//! `pan.b`, `pan.p` — plus the captured stdout/stderr (`gen.txt`). The crate's
//! **goal** is to reproduce all seven **byte-for-byte** against the frozen oracle
//! goldens in `tests/golden/<model>/`, built up incrementally (see
//! `plans/archive/spin-rust-migration-phase8.md` for the section map and staged TDD
//! sequence). **Current coverage:** `pan.p` 78/78 and the empty-`gen.txt` case
//! 61/78 are byte-exact end-to-end; the `pan.h` H1-H4 and `pan.c` C1-C6 *heads*
//! are byte-exact as golden prefixes; the rest of each file is still being filled
//! in (the per-file `FLOOR_*` in `tests/corpus_gen.rs` track exact-match status).
//!
//! Design decisions enforced here (plan §0.6):
//!   * **D1** — buffers are `Vec<u8>`, not `String`: `gensrc` writes the source
//!     path byte-by-byte and future models could carry non-ASCII literals.
//!   * **D2** — `generate(program, model_path) -> Result<GeneratedPan, Error>`
//!     owns the internal pipeline (`sym::build` → `flow::build` → `ana_src`).
//!   * **D3** — the six buffers are filled in the *same statement order* as
//!     `gensrc()`; byte-identity depends on C's exact interleaving and on shared
//!     counters advancing in order, so emits are never reordered to "tidy".

mod chanaccess;
mod claims;
mod comment;
mod cstate;
mod dstep;
mod dumptab;
mod emit;
mod facts;
mod forsel;
mod fsm;
mod gentxt;
mod globals;
mod opts;
mod panc;
mod pang;
mod panh;
mod pant;
mod putstmnt;
mod remote;
mod reprosrc;
mod srcmap;
mod structexp;
mod templates;
mod walk;

pub use opts::GenOpts;
pub use pant::{model_has_code, trail_info, TrailInfo};

/// Render one flow-graph element as C's `comment()` does (`Src/pangen3.c:539` →
/// `comwork`, terse), appending to `b`. This is the exact statement text the verbose
/// simulator prints in its per-step trace (`spin -p`: `comment(stdout, LastStep->n, 0)`,
/// sched.c:713) — the SAME renderer the generator uses for the `settr "txt"` field, so
/// the two are guaranteed consistent. `context` is the running process's proctype name
/// (for the struct-track / printm-list checks); `in_settr` is `false` on the display path
/// (a `printm` list then renders `, "list"` with double quotes, not the settr `'list'`).
pub fn render_comment(
    b: &mut Vec<u8>,
    node: &spin_flow::ElNode,
    syms: &spin_sym::SymbolTable,
    context: Option<&str>,
) {
    // The sim's flow keeps struct message / `run` / poll args UNEXPANDED (the sim expands
    // them at send/enable time); C's parser expands them at parse time (`structexp`), so the
    // settr `"txt"` — and hence the `-p` trace — is the scalar-leaf form (`x!foo.b,foo.i,foo.c`,
    // not `x!foo`). Expand a CLONED leaf statement here so the trace matches pan.t; the
    // generator path calls `comment_node` directly with args C already expanded. A no-op for
    // a non-struct statement.
    if let spin_flow::ElNode::Stmt(s) = node {
        let mut s2 = s.clone();
        structexp::expand_stmt(&mut s2, syms, context);
        pant::comment_node(b, &spin_flow::ElNode::Stmt(s2), syms, context, false);
    } else {
        pant::comment_node(b, node, syms, context, false);
    }
}

/// The seven artifacts of `spin -a`. Each is intended to be byte-identical to the
/// oracle golden; coverage is being filled in step by step (see the crate docs).
///
/// `pan_p` is a pure template (invariant across all 78 corpus models); the other
/// five `pan_*` buffers are model-specific. `gen_txt` is the captured
/// stdout/stderr (`ltl` lines + the multi-claim block), not a `pangen` file.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GeneratedPan {
    pub pan_c: Vec<u8>,
    pub pan_h: Vec<u8>,
    pub pan_m: Vec<u8>,
    pub pan_t: Vec<u8>,
    pub pan_b: Vec<u8>,
    pub pan_p: Vec<u8>,
    pub gen_txt: Vec<u8>,
    /// C's `nr_errs` at `alldone(nr_errs)` (main.c:1196) — the PROCESS EXIT STATUS. The
    /// generation path reaches that same `alldone` (`sched()` returns after `gensrc()`,
    /// sched.c:653), so a model that draws a `non_fatal` while still producing artifacts
    /// — `label X redeclared`, a misplaced initialized-channel declaration — exits
    /// non-zero with all six pan.* on disk. Zero for every valid model.
    pub nr_errs: u32,
    /// C's `has_accept` (flow.c:21/623): the model has an `accept…` label that is not
    /// `accept_all…`. `final_fiddle` (main.c:147-156) reads it on the `-run` path to
    /// decide between adding `-a` to the verifier's runtime flags and compiling it
    /// `-DSAFETY`.
    pub has_accept: bool,
    /// What C's `ltl_list` left in `_spin_nvr.tmp` (`main.c:1203-1228`), or `None` when
    /// it never opened that file. RETURNED rather than recomputed: it is a by-product of
    /// the claim lowering this call already performed, and translating a second time to
    /// obtain it would double the Büchi construction (measurably: ~39 s → ~79 s on a hard
    /// formula with the on-disk cache disabled) and create a second implementation that
    /// could silently drift. The driver writes it to the CWD.
    pub nvr_text: Option<String>,
}

/// Generation failure. Raised for (a) a model feature or Tier-5 CLI flag the
/// generator does not yet implement (`Unsupported`), or (b) invalid input the oracle
/// `fatal`s on (`Fatal`/`FatalVerbatim`, M7.5c). A default-`GenOpts` run over a valid
/// corpus model never errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A model feature not yet supported by the generator, OR a non-default `GenOpts`
    /// flag whose codegen has not landed yet (see [`GenOpts::unsupported`]).
    Unsupported(String),
    /// The model is invalid input that the oracle `fatal()`s on (C prints
    /// `spin: <file>:<line>, Error: <msg>` and emits no artifacts). `msg` is the bare
    /// `<msg>` (e.g. `cannot hide channels (c)`); it lets the port REJECT what the
    /// oracle rejects instead of emitting a plausible-but-wrong pan.c (M7.5c). Detected
    /// in `generate` before any artifact is written.
    ///
    /// `loc` carries C's `<file>:<line>` prefix WHEN the fatal's `lineno` is a clean
    /// AST-node line the port can reproduce faithfully (the offending recv/param/goto/
    /// active clause — B6). It is `None` for the fatals whose C `lineno` is a codegen-walk
    /// artifact not in the AST (`dohidden`'s hidden-channel/non-global and `gensrc`'s
    /// "no runable process" report C's global `lineno` at genheader/gensrc time — a
    /// first-proctype / proctype-closing line the port does not thread; a documented
    /// B1-class residual, NOT corpus-fit). `None` renders `spin: Error: <msg>`.
    Fatal { msg: String, loc: Option<SrcLoc> },
    /// Invalid input rejected with a VERBATIM stdout block (no `spin: … Error:`
    /// prefix) — C's bespoke `printf` fatals like `close_seq`'s multi-line "label
    /// placed incorrectly" (flow.c:162-207, W18). The payload is the exact text C
    /// prints (including its trailing newline).
    FatalVerbatim(String),
    /// The LTL translator refused an inline `ltl` formula. **A distinct outcome, not a
    /// `fatal()`**: `tl_main`'s `Fatal` prints `tl_non_fatal`'s banner and calls
    /// `exit(1)` DIRECTLY (`Src/tl_main.c:287-291`), so it reaches neither `main.c`'s
    /// `fatal()` (which unlinks `pan.*`, `pan.pre` and `_spin_nvr.tmp`, `main.c:1259-1273`)
    /// nor `alldone` (which unlinks `pan.pre`, `:270-272`). Everything already on disk
    /// stays: `pan.pre`, and whatever `ltl_list` had flushed into `_spin_nvr.tmp`.
    ///
    /// `stdout` is the block to print verbatim; `nvr` is that partial claim file (see
    /// `claims::LoweredClaims::nvr` — `Some("")` when the first claim is the rejected
    /// one, because C had opened the file and written nothing).
    ClaimRejected { stdout: String, nvr: Option<String> },
}

/// The `<file>:<line>` source location C prints in its `spin: <file>:<line>, Error: …`
/// fatal prefix (B6). `file` is the source path the port was invoked with (the oracle's
/// `Fname`, == `generate`'s `model_path` for the single-file corpus); `line` is the
/// offending AST node's line (C's global `lineno` at the fatal, when it is a real node).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrcLoc {
    pub file: String,
    pub line: u32,
}

impl Error {
    /// A fatal with no reproducible source line — renders `spin: Error: <msg>`.
    pub(crate) fn fatal(msg: impl Into<String>) -> Error {
        Error::Fatal {
            msg: msg.into(),
            loc: None,
        }
    }
    /// A fatal at a known AST-node line — renders `spin: <file>:<line>, Error: <msg>` (B6).
    pub(crate) fn fatal_at(msg: impl Into<String>, file: &str, line: u32) -> Error {
        Error::Fatal {
            msg: msg.into(),
            loc: Some(SrcLoc {
                file: file.to_string(),
                line,
            }),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Unsupported(what) => write!(f, "spin -a: unsupported feature: {what}"),
            // C's `fatal()` prints `spin: <file>:<line>, Error: <msg>` when a source
            // line is known, else `spin: Error: <msg>` (B6).
            Error::Fatal { msg, loc: Some(l) } => {
                write!(f, "spin: {}:{}, Error: {msg}", l.file, l.line)
            }
            Error::Fatal { msg, loc: None } => write!(f, "spin: Error: {msg}"),
            // Verbatim: the payload already carries C's exact text + trailing newline.
            // Callers must therefore NOT add one (`spin-cli`'s `print_fatal`).
            Error::FatalVerbatim(text) => write!(f, "{text}"),
            Error::ClaimRejected { stdout, .. } => write!(f, "{stdout}"),
        }
    }
}

impl std::error::Error for Error {}

/// Run the full `spin -a` pipeline over a parsed model and return all seven
/// artifacts. `model_path` is the source path the oracle was invoked with (it is
/// embedded verbatim in the pan.c/.h banners and the pan.m `// STATE` comments —
/// plan §0.6 D5), so the differential harness must pass the same absolute path.
///
/// The body is filled in incrementally across the Phase-8 step sequence; for now
/// `pan.p` (the model-invariant BFS_PAR boilerplate) and the empty-`gen.txt` case
/// are emitted.
/// Render an `ltl {}` formula body to C's `recursive()` echo form — the
/// `<formula>` half of the `ltl <name>: <formula>` line — or `None` if it does not
/// parse. Parse + render only (no never-claim translation), exposed for the
/// differential echo fuzzer (`tools/oracle/ltl_echo_fuzz.sh`), which cross-checks
/// the `comwork` token-number leak (a temporal operator used inside a ProMeLa
/// expression) against the oracle over random temporal/expression-mixed formulas.
/// Production echoes via `build_gen_txt`, which threads the model's mtype table; a
/// bare mtype-constant leaf here (empty table) would render by its numeric value,
/// which the fuzzer's atom set avoids.
pub fn ltl_echo(formula: &str) -> Option<String> {
    // No proctype seeding: the fuzzer's atoms are byte vars, not proctype names.
    gentxt::render_formula(formula, &spin_ast::MtypeTable::default(), &[])
}

/// C's `ltl_list` (`Src/main.c:1203-1228`) run on its own: translate every inline
/// `ltl name { f }` and return what that puts in `_spin_nvr.tmp`, without generating
/// anything. For `-t`, the one mode inside `ltl_list`'s `s_trail || analyze || dumptab`
/// guard that does not go on to build a verifier or a symbol dump.
///
/// `Ok(None)` means C never created the file. `Err` is the translator refusing a claim,
/// which is [`Error::ClaimRejected`] — a distinct outcome, not a `fatal()`.
///
/// `-a` and `-d` must NOT call this: they get the same text back from
/// [`generate_with_opts`] and [`dumptab`], which is what keeps the translation to one
/// pass.
pub fn nvr_text(program: &spin_ast::Program, model_path: &str) -> Result<Option<String>, Error> {
    match claims::lower_ltl(program, true) {
        Ok(l) => Ok(l.nvr),
        Err(e) => Err(lower_failed_error(program, model_path, &e)),
    }
}

/// The default `spin -a` path — identical to `generate_with_opts(program,
/// model_path, &GenOpts::default())`. The corpus/differential gates call this, so it
/// stays byte-exact against the oracle's default invocation.
pub fn generate(program: &spin_ast::Program, model_path: &str) -> Result<GeneratedPan, Error> {
    generate_with_opts(program, model_path, &GenOpts::default())
}

/// Map a flow-build `fatal()` to the [`Error`] its consumer renders, or `None` when the
/// graph is clean. The single conversion for every mode that builds a flow graph
/// (`generate`, `-d`, `-I`).
///
/// C reaches `alldone(1)` from inside `close_seq`/`fatal`, so anything it had ALREADY
/// printed still comes out first — in particular the non-aborting `close_seq(6)`
/// label-on-option blocks (`FlowGraph::parse_diags`). The port's callers return before
/// they assemble `gen.txt`, so those blocks are prepended to the fatal's payload here;
/// that is what puts them on stdout ahead of it, exactly as C's print order does.
pub(crate) fn flow_error(flow: &spin_flow::FlowGraph, model_path: &str) -> Option<Error> {
    Some(match flow.fatal.as_ref()? {
        // A misplaced label prints C's bespoke multi-line block verbatim (W18); every
        // other flow fatal uses the `spin: … Error: <msg>` form.
        f @ spin_flow::Fatal::LabelPlaced { .. } => {
            Error::FatalVerbatim(f.placed_incorrectly_text(model_path).unwrap_or_default())
        }
        // A flow `NonFatal` (e.g. an undefined-label `goto`) carries the offending node's
        // line (`get_lab`'s `lineno`), a clean AST line — render C's full
        // `spin: <file>:<line>, Error: <msg>` prefix (B6).
        spin_flow::Fatal::NonFatal { msg, line } => Error::fatal_at(msg.clone(), model_path, *line),
    })
}

/// The lowering pipeline up to `spin_flow::build`, MINUS `claims::lower_ltl` — the
/// pipeline C runs for a mode that never re-reads `_spin_nvr.tmp`. `ltl_list`
/// (main.c:1205) materializes and re-parses the generated claim only when
/// `s_trail || analyze || dumptab`, so under `-C` and `-I` an `ltl {}` is echoed
/// (spin.y:1114) but never translated, and the flow graph holds only the source
/// proctypes. Shared by [`chanaccess`] and [`repro_src`](reprosrc::repro_src).
///
/// RESIDUAL, pre-existing and deliberately left alone here: this keys on the MODE
/// (`-C`/`-I` are its only callers) rather than on C's actual guard, which is
/// `s_trail || analyze || dumptab` evaluated independently of the mode. C's claim
/// re-read is at `main.c:1164`, *before* the `-I`/`-C` branches, so `spin -a -I`
/// reprints the claim block and the port omits it. `claims::lower_ltl` now takes that
/// guard as a parameter, so closing this is threading one `bool` through
/// [`chanaccess`] and [`repro_src`] — out of Phase 6's scope, and its own commit.
pub(crate) fn lower_for_flow(
    program: &spin_ast::Program,
) -> (spin_sym::SymbolTable, spin_flow::FlowGraph) {
    let lowered = remote::decompose(program.clone());
    let mut syms = spin_sym::build(&lowered);
    let (lowered, for_temps) = forsel::lower(lowered, &syms);
    for t in for_temps {
        syms.insert(t);
    }
    let lowered = structexp::expand(lowered, &syms);
    let flow = spin_flow::build(&lowered);
    (syms, flow)
}

/// `spin -d` (dumptab, sched.c:630): the `ltl` echoes, then `symdump` (every
/// `all_names` entry), then `dumplabels`. Reads the parse-time `all_names` side-table
/// ([`spin_ast::Program`]'s `.5`) for the symbols and builds the flow graph for the
/// labels' state numbers. See [`crate::dumptab`].
/// Returns the dump, the `_spin_nvr.tmp` text the claim lowering produced on the way (so
/// the driver never has to translate twice), and — like [`generate_with_opts`] — C's
/// `nr_errs`.
///
/// `-d` ends at the SAME `alldone(nr_errs)` as `-a` and the simulator (`main.c:1196`;
/// `sched.c:630`'s `dumptab` arm returns into it), so a `non_fatal` raised during the
/// parse is the process exit status here too. It was being dropped: `spin -d` on
/// `int x; active proctype P(){ c_expr { x = 1 } -> skip }` printed C's
/// `c_expr c_code1 has side-effects` and still exited 0, where the oracle exits 1.
pub fn dumptab(
    program: &spin_ast::Program,
    model_path: &str,
) -> Result<(String, Option<String>, u32), Error> {
    // `dumplabels` builds the flow first — its invalid-input fatals (undefined-label goto,
    // misplaced label) must surface before any output, matching the oracle. Then the
    // symbol dump (which cannot fatal) is prepended.
    let (labels, flow_diags, nvr) = dumptab::dumplabels(program, model_path)?;
    let mut out = dumptab::symdump(program, model_path, &flow_diags);
    out.push_str(&labels);
    // Exactly `generate`'s tally, and for the same reason — see the comment there.
    let nr_errs = program.2.iter().filter(|d| d.counts()).count() as u32
        + flow_diags.iter().filter(|d| d.counts()).count() as u32
        + spin_ast::ltl_reject_errs(program)
        + spin_ast::parse_time_warnings_counted(program, model_path).1;
    Ok((out, nvr, nr_errs))
}

/// `spin -C` (chanaccess, sym.c:655): the `ltl` echoes, then a `chan_check` report for
/// every non-struct-field channel in `all_names` order. `verbose` carries the CLI verbose
/// bitset — `verbose & 1` (`-g`) forces the full report (balanced / formal-parameter
/// channels are otherwise skipped). See [`crate::chanaccess`].
pub fn chanaccess(program: &spin_ast::Program, model_path: &str, verbose: u32) -> String {
    chanaccess::chanaccess(program, model_path, verbose)
}

/// `spin -I` (`inlineonly` → `repro_src`, main.c:1182 / reprosrc.c:132): the `ltl`
/// echoes, then every process reprinted from its flow graph — the source as SPIN sees it
/// after the parse-time rewrites (inline splice, struct-arg expansion, `for`/`select`
/// lowering, `break` → `goto :bN`). See [`crate::reprosrc`].
///
/// `verbose` is C's global of the same name; the only bit `repro_src` can observe is
/// `32` (`-v`), which turns on `check_sequence`'s `redundant skip` reports
/// (`flow.c:122-124`). Those are printed during the PARSE, so they precede the dump.
pub fn repro_src(
    program: &spin_ast::Program,
    model_path: &str,
    verbose: u32,
) -> Result<String, Error> {
    reprosrc::repro_src(program, model_path, verbose)
}

/// Run the full `spin -a` pipeline under the command-line options `opts` (Tier 5).
/// `opts == &GenOpts::default()` reproduces the default generator byte-for-byte;
/// a non-default flag that is not yet wired is rejected up front with
/// [`Error::Unsupported`] (see [`GenOpts::unsupported`]) rather than emitting
/// half-wired bytes. See [`generate`] for `model_path`.
pub fn generate_with_opts(
    program: &spin_ast::Program,
    model_path: &str,
    opts: &GenOpts,
) -> Result<GeneratedPan, Error> {
    // C prints its parse-time diagnostics as it parses, so whatever it had already put on
    // stdout survives a LATER `fatal()` — the goto / remote-label / hidden / param fatals
    // below all reach `alldone(1)` well after the parse. The port only discovers the
    // `close_seq(6)` label-on-option blocks during the flow build, and would otherwise
    // drop them on every error path, so capture them once and prepend them to whichever
    // fatal escapes.
    let mut prefix = String::new();
    match generate_inner(program, model_path, opts, &mut prefix) {
        Err(e) => Err(with_parse_prefix(&prefix, e)),
        ok => ok,
    }
}

/// Prepend already-printed parse-time diagnostics to a fatal's rendering.
/// [`Error::Unsupported`] is left alone: it is the PORT's own refusal, not one of C's
/// messages, so it never shares stdout with them.
pub(crate) fn with_parse_prefix(prefix: &str, e: Error) -> Error {
    if prefix.is_empty() || matches!(e, Error::Unsupported(_)) {
        return e;
    }
    let mut s = String::from(prefix);
    let text = e.to_string();
    s.push_str(&text);
    // `Fatal`'s rendering leaves its terminating newline to the print site; a
    // `FatalVerbatim` payload already carries C's own.
    if !text.ends_with('\n') {
        s.push('\n');
    }
    Error::FatalVerbatim(s)
}

/// A parse-time `fatal()` recorded on `program.2`: C prints every diagnostic up to and
/// including it, then unlinks the artifacts and `alldone(1)` — so the port must reject
/// with that exact prefix and emit nothing. Returns `None` when the parse raised no fatal.
pub(crate) fn parse_fatal(program: &spin_ast::Program, model_path: &str) -> Option<Error> {
    let end = program
        .2
        .iter()
        .position(|d| matches!(d, spin_ast::Diagnostic::Fatal { .. }))?;
    let mut out = String::new();
    for d in &program.2[..=end] {
        out.push_str(&d.render(model_path));
        out.push('\n');
    }
    Some(Error::FatalVerbatim(out))
}

/// Map a [`claims::LowerFailed`] to the [`Error`] its driver renders.
pub(crate) fn lower_failed_error(
    program: &spin_ast::Program,
    model_path: &str,
    e: &claims::LowerFailed,
) -> Error {
    match e {
        claims::LowerFailed::Rejected(r) => claim_reject_error(program, model_path, r),
        // C's SECOND `yyparse()`, over `_spin_nvr.tmp` (main.c:1164-1177), rejected the
        // claim it had just generated. That is a real C outcome — exit 1, nothing left on
        // disk — but its stdout is bison error recovery plus `ana_stmnt`'s abort, neither
        // of which the port reproduces, so it refuses instead of inventing the text. See
        // [`claims::LowerFailed::NvrReparse`].
        claims::LowerFailed::NvrReparse(why) => Error::Unsupported(format!(
            "the generated never claim does not parse ({why}) --              the oracle rejects this model in its `_spin_nvr.tmp` re-read"
        )),
    }
}

/// C's stdout for a claim the translator REFUSED (`claims::ClaimRejected`): the parse-time
/// diagnostics, then the `ltl <name>: <formula>` echoes for every claim it had already
/// translated PLUS the failing one, then `tl_non_fatal`'s banner.
///
/// The exit is `exit(1)` from inside the translator (`tl_main.c:287-291`), NOT `fatal()`
/// and not `alldone` — so this returns [`Error::ClaimRejected`], which tells the driver to
/// print, exit 1, and clean up NOTHING. It carries the partial `_spin_nvr.tmp` with it,
/// because C had already flushed the earlier claims into that file.
pub(crate) fn claim_reject_error(
    program: &spin_ast::Program,
    model_path: &str,
    e: &claims::ClaimRejected,
) -> Error {
    let mut s = parse_diag_prefix(program, &[], model_path);
    let mtypes = spin_ast::MtypeTable::from_program(program);
    let proctypes = gentxt::proctype_names(program);
    let mut nltl = 0u32;
    let (echoes, _) = gentxt::ltl_echoes(
        program,
        &mtypes,
        &proctypes,
        &mut nltl,
        Some(e.echoed_before + 1),
        model_path,
    );
    s.push_str(&String::from_utf8_lossy(&echoes));
    s.push_str(&e.banner);
    Error::ClaimRejected {
        stdout: s,
        nvr: e.nvr.clone(),
    }
}

/// Render every PARSE-time diagnostic C had already printed by the time a later fatal
/// fires — the parser's (`program.2`) and the flow build's (`close_seq(6)`), interleaved
/// into C's single stdout order. Dropping either group would under-report a rejected
/// model: C prints as it parses and the fatal only stops what comes AFTER.
/// The parse-time diagnostics a mode should print, with `check_sequence`'s redundant-skip
/// reports (`flow.c:122-124`) folded in when the caller has `verbose&32` — C's own gate on
/// that `printf`, and the reason `FlowGraph::redundant_skips` is collected apart from
/// `FlowGraph::parse_diags` at all.
///
/// Both inputs are already in source order and both are written by the parser as it
/// reduces, so the merge key is the reported line — the same key `in_source_order` uses one
/// level up for the parser/flow merge. A tie keeps the `parse_diags` entry first: the only
/// one that can share a line with a redundant skip is `close_seq(6)`'s label-on-option
/// block, which fires at the OPTION reduction, before the `IF options FI` reduction that
/// runs `prune_opts`.
pub(crate) fn parse_diags_with_verbose(
    flow: &spin_flow::FlowGraph,
    verbose: u32,
) -> Vec<spin_ast::Diagnostic> {
    if verbose & 32 == 0 || flow.redundant_skips.is_empty() {
        return flow.parse_diags.clone();
    }
    spin_ast::in_source_order(&flow.parse_diags, &flow.redundant_skips)
        .into_iter()
        .cloned()
        .collect()
}

pub(crate) fn parse_diag_prefix(
    program: &spin_ast::Program,
    flow_diags: &[spin_ast::Diagnostic],
    model_path: &str,
) -> String {
    let mut s = String::new();
    for d in spin_ast::in_source_order(&program.2, flow_diags) {
        s.push_str(&d.render(model_path));
        s.push('\n');
    }
    s
}

fn generate_inner(
    program: &spin_ast::Program,
    model_path: &str,
    opts: &GenOpts,
    prefix: &mut String,
) -> Result<GeneratedPan, Error> {
    // C starts every process with `Mtypes == NULL`; this library can generate many times
    // in one process, so the "an `_unnamed_` list was created while rendering a comment"
    // state (PD-F) is cleared per run rather than accumulated across runs.
    comment::reset_unnamed_list_touched();

    // Reject any non-default flag whose codegen has not landed yet (the four pillars:
    // never emit plausible-but-wrong bytes). Each Tier-5 milestone un-gates its flag.
    if let Some(what) = opts.unsupported() {
        return Err(Error::Unsupported(what.to_string()));
    }

    // A `fatal()` the PARSER raised (currently `else` + i/o with an `xr`/`xs` assertion,
    // flow.c:429) aborts before any codegen, exactly as C's `alldone(1)` does.
    if let Some(e) = parse_fatal(program, model_path) {
        return Err(e);
    }

    // C's parse-time fatals (they fire mid-parse, before any codegen) — rejected here,
    // ahead of the flow/goto/hidden/param codegen fatals below. A duplicate mtype name
    // (`setmtype`, sym.c:442, B12) and an undeclared / non-const `active [NAME]` count
    // (spin.y:177-188, C5). Cross-precedence between the two (a model with BOTH faults) is
    // not gated — C's is source order; mtype decls usually precede proctypes, so mtype first.
    pang::mtype_dup_fatal(program, model_path)?;
    pang::active_fatal(program, model_path)?;

    let mut bufs = emit::Buffers::default();

    // Per-model analysis flags that drive the pan.h feature `#define`s. Computed on
    // the ORIGINAL program: facts already counts each `Unit::Ltl` as one claim/ready
    // proc (a 1:1 stand-in for the claim it generates), so the H1-H4 flags stay
    // correct and we avoid double-counting the injected claims below. `opts` carries
    // the post-CLI `merger`/`dataflow`/`m_loss` base, which `analyze` ANDs with the
    // model force-offs (`provided`/remote-var, §2.2).
    let mut facts = facts::ModelFacts::analyze(program, opts);

    // Lower each `ltl name { f }` to its never-claim proctype (as `spin -a` does),
    // appended after the source units. `spin_flow`/`spin_sym` then see the claim
    // proctypes; gen.txt/facts stay on the original (they key off the `ltl` units).
    // `analyze` is set on this path, so `ltl_list`'s guard (main.c:1205-1207) is true.
    let claims::LoweredClaims {
        program: mut lowered,
        nvr: nvr_text,
    } = match claims::lower_ltl(program, true) {
        Ok(l) => l,
        Err(e) => return Err(lower_failed_error(program, model_path, &e)),
    };

    // C parses the spec TWICE. `yyparse()` reads the model, then — once `ltl_list` has
    // written every generated never claim to `_spin_nvr.tmp` — main re-opens that file
    // and calls `yyparse()` AGAIN on it (`main.c:1164-1177`), through the same lexer and
    // the same grammar. The parse-time counters are globals, so the second pass keeps
    // adding to them: C's `Etimeouts`/`has_priority`/`has_np`/`has_pcvalue`/
    // `has_enabled`/`has_last`/`has_remote` all see the claim body. `analyze` above
    // modelled only the first parse; replay the second here, over exactly the units
    // `lower_ltl` appended (they follow all the source units, so `program.0.len()` is the
    // boundary). Runs BEFORE the `-S1` template below joins them: that claim is C's own
    // synthesis inside `gensrc`, never text any `yyparse()` reads.
    facts.rescan_claims(&lowered.0[program.0.len()..]);

    // `-S1` on a model with NO claim: C injects a synthetic `_:never_template:_` never
    // (empty body, `s->minel = -1`, pangen2.c:318-324) so the model side compiles
    // standalone against the separately compiled claim side's `ini_claim`/`step_claim`.
    // The injected claim takes the next `tn` (last proctype), so `nrRdy` grows by one and
    // `claimproc`/`VERI` turn on (`fproc(claimproc)`, pangen2.c:441), while `nclaims` stays
    // 0 (`NCLAIMS 0` — the template is not counted as a real claim). Its empty body yields
    // `_nstates{tn} 0`/`_endstate{tn} 0`, and under `-S1` the claim is skipped in the walk,
    // so only its extern stubs + P-struct + procname/Btypes + init glue are emitted — the
    // same shared path a real claim takes under `-S1`. (T5.1 A2.) NB: `-S2` on a no-claim
    // model needs NO template — the oracle emits a real np_-demon-only claim side there and
    // the port matches it byte-for-byte (`emit_claim_side` handles `nclaims == 0`).
    if facts.separate == 1
        && !lowered
            .0
            .iter()
            .any(|u| matches!(u, spin_ast::Unit::Never(_)))
    {
        // nclaims stays 0 (-> `#define NCLAIMS 0`); the template is not a real claim.
        let tn = facts.nr_rdy; // template's proctype number = the next `tn` (C's mk_rdy)
        lowered.0.push(claims::never_template_unit());
        facts.has_claim = true; // claimproc set -> VERI + the claim block
        facts.claimnr = tn; // fproc(claimproc), pangen2.c:441
        facts.nr_rdy += 1; // nrRdy++ (drives `VERI np_ = nrRdy`, pangen2.c:434)
    }
    // A claim compiled separately (`-S1`/`-S2`) may not contain i/o (`send`/`recv`), a
    // side-effecting assignment, or a `timeout` — the model and claim sides would disagree
    // on shared runtime state. C rejects such a claim with `fatal("incompatible with
    // separate compilation")` during `ana_src` (main.c:1371-1408, gated on `separate`);
    // reject here too so the port emits no artifacts for that invalid input (the four
    // pillars). The channel-status polls (`len`/`empty`/`full`/`ch?[…]`/`nfull`/`nempty`)
    // are ALLOWED (they only read), and so is `assert`; only the four side-effecting /
    // state-coupled forms are forbidden. RESIDUAL: the exact 2-line stdout (`spin: never,
    // saw …` + `Error: … near '<kw>'`) and the rare `Ntimeouts && Etimeouts` timeout
    // exception (main.c:1382-1384) are not reproduced — this rejects with the core message.
    // KNOWN RESIDUAL (both reviewers flagged; deliberately NOT ported — a faithful port
    // is intricate and a partial one would be a hack): an ALLOWED channel-status op
    // (`len`/`empty`/`full`/`nfull`/`nempty`/poll `ch?[…]`) in a claim under `-S2` makes C
    // print `make sure that the S1 model also polls channel '<c>' in its claim` once per
    // distinct channel (`xu&XX` dedup, main.c:1386-1396). Verified against `./Src/spin -a
    // -S2`, the behaviour is NOT uniform: an explicit-`never` body's ops warn BEFORE the
    // `ltl` echoes, an `ltl`-formula's `len` warns AFTER its echo, and an `ltl`-formula's
    // `full` does not warn at all — two distinct per-source mechanisms with per-op and
    // per-position nuances. `pan_t.*` stays byte-exact regardless; only this stdout warning
    // is dropped, and no corpus/probe model exercises it (a claim polling a channel under
    // `-S2` is a rare shape). Port faithfully in a dedicated follow-up if it ever matters.
    if facts.separate != 0 {
        if let Some(kw) = first_separate_forbidden(&lowered) {
            // B7 residual: C's exact 2-line stdout (`spin: never, saw …` + line/near)
            // is not reproduced, so no clean AST line is threaded here yet.
            return Err(Error::fatal(format!(
                "incompatible with separate compilation near '{kw}'"
            )));
        }
    }

    // Decompose remote label refs `proc[i]@label` -> `EQ(_p, seqno)` (C's rem_lab),
    // before flow build so ElNodes carry the decomposed expr the settr/pan.m
    // renderers need. gen.txt echoes the ORIGINAL `program` (kept `@`); this only
    // touches the `lowered` copy that feeds sym/flow/codegen (8.E13b).
    let lowered = remote::decompose(lowered);

    // The static symbol table (typed/scoped names + mtype numbering); the Stage E
    // walker uses it to classify each variable reference (global `now.x` vs local
    // `((Pn *)_this)->x`) in the pan.m/pan.b executable C. Built from the lowered
    // program so claim references resolve.
    let mut syms = spin_sym::build(&lowered);

    // Lower `for (structvar in chan)` to its counting `do`-loop (C's `for_index` STRUCT
    // branch, flow.c:966) BEFORE struct expansion, so the synthesized `chan?var`/`chan!var`
    // get expanded like any struct send/recv. Registers the synthetic `_f0r_t3mp` counters
    // (in C's `all_names` order) so `dolocal`/the state vector pick them up. The for-in-
    // array and for-range/`select` forms are lowered later in `spin_flow::build`.
    //
    // A struct index over a NON-channel is a parse-time fatal (flow.c:981) that the
    // lowering below would erase, so it is checked first. The simulator reaches the same
    // fatal through `spin_flow`'s own `for_index` port, which still sees the construct.
    if let Some((name, line)) = forsel::check_chan_source(&lowered, &syms) {
        return Err(Error::fatal_at(
            format!("for ( {name} in .channel_name ) {{ ... }}"),
            model_path,
            line,
        ));
    }
    let (lowered, for_temps) = forsel::lower(lowered, &syms);
    for t in for_temps {
        syms.insert(t);
    }

    // Expand every struct-typed channel send/recv argument into its scalar leaf
    // fields (`x!foo` -> `x!foo.b,foo.i,foo.c`), exactly as C's parse-time `expand`/
    // `mk_explicit` (structs.c:576) does. Runs after `syms` (needs struct layouts +
    // per-context type resolution) but before flow build, so the flow's `ElNode`s carry
    // the scalar arg list every downstream renderer expects. `syms` is unaffected (it
    // keys off declarations, not send/recv args), so it stays valid over the rewrite.
    let lowered = structexp::expand(lowered, &syms);
    // A struct-typed `eval` reaching one of C's three match-test renderers (a NON-random
    // receive statement, its d_step `TestOnly` twin, or an event-trace body at any
    // `now->val`): none has a `,`-chain case, so `putstmnt` reaches its `default:` and
    // aborts the run mid-write (`bad node type 44 (.m)`, pangen2.c:3310-3314). Refuse
    // instead of emitting — see `structexp::unrenderable_struct_eval` for the measurement
    // and why the partial-artifact abort is not reproduced here.
    if structexp::unrenderable_struct_eval(&lowered) {
        return Err(Error::Unsupported(
            "eval(<struct>) in a non-random receive (C: bad node type 44 (.m))".into(),
        ));
    }

    // pan.h H1-H4 — gensrc prologue (guard, macros, feature flags, S_F_MAP).
    panh::preamble(&mut bufs.th, &facts, model_path);

    // pan.h H5 — per-proctype state inventory + extern source-map decls (from the
    // lowered flow graph, so claim proctypes are included). Stops before T_ID/_T5
    // (which need the walker's transition count). P-structs/state-vector/Head* (H6+)
    // land in later steps.
    let flow = spin_flow::build(&lowered);
    // An undefined-label `goto` (`get_lab(n, 1)`, flow.c:688) is a fatal the oracle
    // raises before emitting artifacts — surface it as `Err` here so the port rejects
    // it too (M7.5c). The bare message matches the oracle's `Error:` text.
    *prefix = parse_diag_prefix(program, &flow.parse_diags, model_path);
    if let Some(e) = flow_error(&flow, model_path) {
        return Err(e);
    }
    // The rest of the goto family (C's `huntele`, pangen1.c:1240-1272), once every label
    // target is resolved (undefined-label fatal above ran first, matching C's earlier
    // `get_lab` failure): a self-referential `goto` (`infinite goto loop`), a `goto` that
    // crosses a d_step boundary (`cross_dsteps` → `jump into d_step sequence`), or a
    // non-self goto cycle (`confusing control structure`). Rejected here so the port emits
    // no artifacts, exactly like the oracle (C1/C3). Precedes remote-label/hidden/param.
    fsm::check_goto_fatals(&flow, model_path)?;
    // Built here (not just in the walk block below) so `states` can render an
    // event-trace monitor's `in_s_scope` channel refs with the same `PutCtx` name
    // machinery the walk uses (now./Index/hidden), matching C's putname (8.E17).
    // `end_labs` (pangen1.c:443) emits its label-visibility warnings while writing
    // `fd_tc`, i.e. from inside the pan.c engine emitters — collect them there.
    let mut invisible_diags: Vec<spin_ast::Diagnostic> = Vec::new();
    let meta = globals::ProcMeta::build(
        &lowered,
        &flow,
        &syms,
        facts.has_code,
        facts.deadvar && facts.separate == 0,
    );
    // Now the codegen-time fatals, IN C'S PIPELINE ORDER: `gensrc` runs `putproc`
    // (which resolves remote refs, `remotelab`) BEFORE `genheader`→`dohidden` and
    // `genaddproc`→`put_pinit`. So the fatal precedence is: goto (FSM, above) →
    // remote-label → hidden → array/struct param — each rejected here so the port
    // emits no artifacts, exactly like the oracle (M7.5c). Empty-block is the parser.
    //
    // A remote reference `proc@label` to a NON-existent label is fatal (`remotelab`
    // "unknown labelname", sched.c:1133) — the sibling of the plain-goto undefined-
    // label fatal above, for `proc[i]@label`. `meta` carries the resolved label table.
    if let Some((_proc, label, line)) = remote::first_unknown_label(&lowered, &meta) {
        // C also prints `fix_dest`'s companion lines for this reference, but during the
        // PARSE — they are raised in `spin_flow`'s `fix_dest` and reach every mode
        // through `parse_diags`, so nothing is prepended here. What is left is
        // `remotelab`'s own codegen fatal (sched.c:1133), reported at the line
        // `remotelab` publishes on entry — `lineno = n->ln` (sched.c:1122), the `'q'`
        // node's own stamp, i.e. the LABEL token's line. (PD-R)
        return Err(Error::fatal_at(
            format!("unknown labelname: {label}"),
            model_path,
            line,
        ));
    }
    // Then `dohidden` (a `hidden` channel / non-global) and `genaddproc`→`put_pinit`
    // (an array / struct-with-array proctype parameter).
    pang::check_fatals(&lowered, &syms, model_path)?;
    // `ELSE_IN_GUARD` (dstep.c:262-270): a d_step whose first statement is an `else`
    // guard makes C emit the pan.h define. Detected as a pre-pass (pan.h precedes the
    // transition walk that hits the arm) and emitted between the proctype state defines
    // and the src_ln externs, matching the oracle's fd_th write order.
    let else_in_guard = dstep::model_has_else_in_guard(&flow);
    panh::states(
        &mut bufs.th,
        &flow,
        &syms,
        &meta,
        else_in_guard,
        facts.separate,
    );

    // pan.c C1-C6 — banner, Pre0, decls, globals, c_code-fct boilerplate,
    // Preamble/Separate, Index. Runtime engine + gen* sections land in Stage G.
    panc::head(&mut bufs.tc, &facts, model_path, &flow);

    // pan.t/pan.m/pan.b — the transition-table walker (Stage E). Emits nothing
    // for models with not-yet-supported statement kinds. Walks the lowered program
    // so claim proctypes are emitted alongside the user procs. Returns the final
    // `uniq` (transition count) the H6a block below needs for `_T5`/`_T2`.
    let walk_uniq = pant::emit_tables(&mut bufs, &facts, &syms, &lowered);

    // pan.h H6a — the post-walk `T_ID`/`_T5`/`_T2`/`WS`/`SYNC`/`ASYNC`/`NCORE` block
    // (`Unique` = the flow element count). Only when the walk completed (so `_T5`/`_T2`
    // are real); a bailed walk leaves pan.h ending at H5, still a valid golden prefix.
    if let Some(uniq) = walk_uniq {
        panh::header_defs(
            &mut bufs.th,
            flow.els.len(),
            uniq,
            facts.u_sync,
            facts.u_async,
            facts.separate,
        );
        // pan.h H6b — the per-proctype `P`-structs (header fields + `dolocal` locals +
        // `Air`) + `putunames` typedef structs + the `Pclaim`/`NCLAIMS` tail.
        panh::structs(&mut bufs.th, &facts, &flow, &syms, facts.nclaims);
        // pan.h H8-H9 — the state-vector block: Head0/Header/Header0/Head1 templates,
        // `#define StackSize`, the global `State` members (`doglobal`), the sv[] area,
        // `} State;`, TRIX_v6, `#define HAS_TRACK 0`, and hidden globals (`dohidden`).
        // The auto-hidden global set (C's `chanaccess`/`deadvar`) decides `State`
        // membership vs `dohidden`, matching `putstmnt`'s `now.`-prefix suppression.
        // sym.c:676 gates the deadvar auto-hide on `!separate` too — under `-S1`/`-S2`
        // a write-only global is NOT auto-hidden (both sides must agree on the state
        // vector), so pass an effective-deadvar that is off whenever `separate != 0`.
        let hidden = globals::hidden_globals(
            &lowered,
            &syms,
            facts.has_code,
            facts.deadvar && facts.separate == 0,
            &program.1,
        );
        panh::state_vector(&mut bufs.th, &facts, &syms, &hidden);
        // pan.h H10-H12 — the gensrc tail: move macros, np_/per-proc start defines,
        // ACCEPT_LAB/PROG_LAB, NQS + Q0 + Proto + qsend/Addproc, the LOCAL..ALPHA_F
        // move constants, NTRANS, the BFS_PAR/NCORE block, and the end-of-PAN_H guard.
        let npars = meta.npars();
        panh::tail(&mut bufs.th, &flow, &facts, npars, uniq);

        // pan.c Stage G — the runtime-engine bulk (`gen*` sections after the walk:
        // genaddproc/genother/genaddqueue/genunio/genconditionals/gensvmap,
        // active_procs, Dfa/Xpt, c_wrapper/c_chandump, t_id_lkup). fd_tc only.
        // `hidden` = the auto-hidden (dead) global set, which decides the `now.`
        // prefix in `iniglobals`/`c_globals` (same predicate as putstmnt).
        // sym.c:676 gates the deadvar auto-hide on `!separate` too — under `-S1`/`-S2`
        // a write-only global is NOT auto-hidden (both sides must agree on the state
        // vector), so pass an effective-deadvar that is off whenever `separate != 0`.
        let hidden = globals::hidden_globals(
            &lowered,
            &syms,
            facts.has_code,
            facts.deadvar && facts.separate == 0,
            &program.1,
        );
        // `-S2` (claim side): the pan.c engine is the `ini_claim`/`step_claim`/`rev_claim`
        // wrapper (`gensrc`'s `separate == 2` else-branch), NOT the full model engine.
        if facts.separate == 2 {
            pang::emit_claim_side(
                &mut bufs,
                &facts,
                &syms,
                &flow,
                &lowered,
                &meta,
                &mut invisible_diags,
            );
        } else {
            pang::emit_engine(
                &mut bufs,
                &facts,
                &syms,
                &flow,
                &lowered,
                &meta,
                &hidden,
                &mut invisible_diags,
            );
        }
    }

    // pan.p — BFS_PAR boilerplate, byte-identical across all 78 corpus models
    // (plan §1.6). C: a single `ntimes(fd_th, 0, 1, pan_par)` (Src/pangen2.c:761).
    emit::ntimes(&mut bufs.tp, 0, 1, templates::PAN_PAR);

    // Collect the gensrc-time diagnostics (M7.5d) in the port's emission order: the
    // transition-walk `cannot use an array list initializer here` warnings (putstmnt,
    // pangen2.c:3170 — an array `= {list}` inline element, collected by the flow
    // builder in source order), then the c_state array-init error from globinit
    // (spinlex.c:484). The `unless` in d_step warning (flow.c:1128 walk_atomic +
    // dstep.c:214 put_dstep) is a documented residual — pan.* is already byte-exact
    // (M7.5f), but the put_dstep message's line is C's gensrc EOF `lineno`, a lexer-
    // position artifact not carried by the AST; no corpus/fuzzer model emits it.
    // The array-list warnings come out in source order WITHIN a proctype (verified:
    // two `= {list}` decls in one proctype warn top-down). C's cross-proctype order is
    // ready-list LIFO (proctypes reversed, elements forward within each); the flow
    // builder collects them proctype-by-proctype in source order, so a single-proctype
    // or single-occurrence model (the common case) matches exactly. The cross-proctype
    // multi-occurrence grouping is a documented residual (no corpus/fuzzer exposure).
    let mut gensrc_diags: Vec<spin_ast::Diagnostic> = flow.warnings.clone();
    gensrc_diags.extend(cstate::array_init_diags(&facts));
    // `end_labs`'s "<kind> label inside d_step/atomic - is invisible" warnings
    // (pangen1.c:466-472) come LAST of the three gensrc groups: `gensrc` runs `putproc`
    // (the transition walk) at pangen2.c:603, then `genheader()` (→ `globinit`) at :657,
    // then `genaddproc()`/`genother()` — which is where `end_labs` lives — at :669-670.
    gensrc_diags.extend(invisible_diags);

    // gen.txt — captured stdout. `build_gen_txt` emits the PARSE-time diagnostics
    // (program.2: else+i/o, empty inline, c_expr) first, then the `ltl` echoes and
    // the multi-claim block. The GENSRC-time diagnostics (M7.5d) — c_state array-init
    // (globinit) and `unless` in d_step (walk_atomic/put_dstep) — print later in C's
    // pipeline, so they are appended here. No corpus model emits any diagnostic; the
    // rare ltl-echo/gensrc-diagnostic interleaving (C re-reads _spin_nvr.tmp mid-
    // gensrc) is a documented residual that no gate exercises.
    let mut gen_txt = Vec::new();
    // `-m` xs-tag warning (sym.c:354, T5.2): C prints it during parse, so it precedes the
    // ltl echoes and gensrc diagnostics. Prepend when m_loss (the flag is unknown at
    // parse time in the port). Off by default -> empty.
    if opts.m_loss {
        gen_txt.extend_from_slice(spin_ast::xs_tag_m_loss_warnings(program, model_path).as_bytes());
    }
    gen_txt.extend_from_slice(&gentxt::build_gen_txt(
        program,
        model_path,
        facts.separate,
        &flow.parse_diags,
    ));
    // `-S2` with remote refs: gensrc's header phase prints a 2-line "make sure the S1
    // model includes the same remote references" warning to stdout (pangen2.c:326-329,
    // inside the `separate == 2` block). It runs after the parse-time `ltl` echoes and
    // before the walk-time gensrc diagnostics below, so it lands here. Only for `-S2`.
    if facts.separate == 2 && facts.has_remote > 0 {
        gen_txt.extend_from_slice(
            b"spin: warning, make sure that the S1 model\n\
              \x20\x20\x20\x20\x20\x20includes the same remote references\n",
        );
    }
    for d in gensrc_diags {
        gen_txt.extend_from_slice(d.render(model_path).as_bytes());
        gen_txt.push(b'\n');
    }

    // Move each fd buffer into its artifact, in the C fd order. The other five
    // are still empty; their emitters land in later steps.
    // `nr_errs` at the `alldone(nr_errs)` the generation path shares with the simulator
    // (main.c:1196). Every `non_fatal` bumps it (main.c:1256); the plain `printf`
    // diagnostics — `close_seq(6)`, the empty-inline and label-invisible warnings — do
    // not. `flow.warnings` and `cstate::array_init_diags` are `printf`s too, so only the
    // parse-time groups contribute. See `spin_ast::Diagnostic::counts`.
    let nr_errs = program.2.iter().filter(|d| d.counts()).count() as u32
        + flow.parse_diags.iter().filter(|d| d.counts()).count() as u32
        + spin_ast::ltl_reject_errs(program)
        + spin_ast::parse_time_warnings_counted(program, model_path).1;

    // Move each fd buffer into its artifact, in the C fd order. The other five
    // are still empty; their emitters land in later steps.
    Ok(GeneratedPan {
        pan_c: bufs.tc,
        pan_h: bufs.th,
        pan_t: bufs.tt,
        pan_m: bufs.tm,
        pan_b: bufs.tb,
        pan_p: bufs.tp,
        gen_txt,
        nr_errs,
        has_accept: flow.has_accept,
        nvr_text,
    })
}

/// The keyword of the first construct in any never claim that is forbidden under
/// separate compilation (main.c:1373-1403): `send`/`recv` (`i/o stmnts`), a
/// side-effecting assignment (`ASGN`), or a `timeout`. Returns `None` if the claim(s)
/// are all clean. The status polls (`len`/`empty`/`full`/poll `ch?[…]`/`nfull`/`nempty`)
/// and `assert` are NOT forbidden (they hit C's `forbidden = 0` cases), so they are not
/// scanned here — only the four state-coupled forms. Scans the lowered claims (an `ltl`
/// formula lowers to a never; an explicit `never` keeps its body).
fn first_separate_forbidden(lowered: &spin_ast::Program) -> Option<String> {
    use spin_ast::{Expr, Stmt};
    for u in &lowered.0 {
        let spin_ast::Unit::Never(nv) = u else {
            continue;
        };
        // Statement-level: i/o (`send`/`recv`) and side-effecting assignments. The port's
        // keyword is an approximation (the emitted `near '{kw}'` text is a documented
        // residual, not byte-checked); C's `explain()` (spinlex.c) renders these as `send`
        // / `recv` / `operator: =`, and prints them via a SEPARATE `printf` before the
        // fatal anyway. Only the reject outcome (no artifacts) is verified.
        let mut kw: Option<String> = None;
        crate::walk::seq_visit_stmts(&nv.body, &mut |s| {
            if kw.is_some() {
                return;
            }
            kw = match s {
                Stmt::Send { .. } => Some("!".to_string()),
                Stmt::Recv { .. } => Some("?".to_string()),
                Stmt::Assign(..) | Stmt::Incr(_) | Stmt::Decr(_) => Some("=".to_string()),
                _ => None,
            };
        });
        if let Some(kw) = kw {
            return Some(kw);
        }
        // Expression-level: a `timeout` poll (the common case is forbidden; the rare
        // `Ntimeouts && Etimeouts` exception is a documented residual).
        let mut saw_timeout = false;
        crate::walk::seq_visit(&nv.body, &mut |e| {
            if matches!(e, Expr::Timeout) {
                saw_timeout = true;
            }
        });
        if saw_timeout {
            return Some("timeout".to_string());
        }
    }
    None
}

#[cfg(test)]
mod smoke {
    use super::*;

    #[test]
    fn emits_pan_p_and_the_pan_h_pan_c_heads() {
        // A minimal RUNNABLE program: an empty/decl-only model is rejected by both
        // the oracle and the port (`no runable process`, W3), so use `init { skip }`.
        let prog = spin_parser::parse_program("init { skip }\n").expect("parse");
        let pan = generate(&prog, "/tmp/model.pml").expect("generate");
        // pan.p is the model-invariant boilerplate.
        assert!(pan.pan_p.starts_with(b"#include <sys/ipc.h>\n"));
        assert!(pan.pan_p.ends_with(b"}\n"));
        // pan.h/pan.c carry their heads (H1-H4 / C1-C6); pan.t/m/b and the
        // gen.txt echo are still pending later steps.
        assert!(pan.pan_h.starts_with(b"#ifndef PAN_H\n"));
        // H5 -> H6a -> H6b (P-structs) -> H8-H9 (state-vector) -> H10-H12 (tail) follow
        // S_F_MAP; the full pan.h now ends with the `/* end of PAN_H */` guard.
        assert!(pan.pan_h.ends_with(b"\n\n/* end of PAN_H */\n#endif\n"));
        // The state-vector State struct + the tail's end-guard are present.
        assert!(pan.pan_h.windows(21).any(|w| w == b"typedef struct State "));
        assert!(pan.pan_h.windows(15).any(|w| w == b"#define NTRANS\t"));
        assert!(pan.pan_c.starts_with(b"/*** Generated by Spin Version"));
        // pan.t now carries the settable/Tail frame even for the empty program;
        // gen.txt is still empty (no ltl).
        assert!(pan.pan_t.starts_with(b"#ifdef PEG\n") && pan.gen_txt.is_empty());
    }

    /// T5.0: `generate` == `generate_with_opts(.., &GenOpts::default())` byte-for-byte,
    /// and a non-default flag that is not yet wired is rejected with `Unsupported`
    /// (never half-wired bytes). Each later milestone un-gates its own flag.
    #[test]
    fn default_opts_match_generate_and_ungated_flags_reject() {
        let prog = spin_parser::parse_program("init { skip }\n").expect("parse");
        let a = generate(&prog, "/tmp/model.pml").expect("generate");
        let b =
            generate_with_opts(&prog, "/tmp/model.pml", &GenOpts::default()).expect("with_opts");
        assert_eq!(a, b, "default_with_opts must byte-match generate");

        // Live flags generate rather than rejecting: `-o4` rvopt (T5.3), `-m` message
        // loss (T5.2), and the `-o3`/`-o1`/`-o2` optimizer toggles (T5.4a/b) are all
        // no-ops on this channel-free single-statement model.
        for live in [
            GenOpts {
                rvopt: true,
                ..Default::default()
            },
            GenOpts {
                m_loss: true,
                ..Default::default()
            },
            GenOpts {
                merger: false,
                ..Default::default()
            },
            GenOpts {
                dataflow: false,
                ..Default::default()
            },
            GenOpts {
                deadvar: false,
                ..Default::default()
            },
        ] {
            assert!(generate_with_opts(&prog, "/tmp/model.pml", &live).is_ok());
        }

        // `-S1` (model side) and `-S2` (claim side) are both implemented (T5.1): on a
        // model WITH a claim each generates (the no-claim path is a documented residual,
        // rejected separately). Use a claim model so the accepted path is exercised here.
        let claim_prog = spin_parser::parse_program(
            "byte g;\nactive proctype P() { g++ }\nltl a { [] (g < 5) }\n",
        )
        .expect("parse claim model");
        for sep in [1u8, 2u8] {
            assert!(generate_with_opts(
                &claim_prog,
                "/tmp/model.pml",
                &GenOpts {
                    separate: sep,
                    ..Default::default()
                }
            )
            .is_ok());
        }
        // `-S3` (an invalid separate mode) is still rejected.
        assert!(matches!(
            generate_with_opts(
                &claim_prog,
                "/tmp/model.pml",
                &GenOpts {
                    separate: 3,
                    ..Default::default()
                }
            ),
            Err(Error::Unsupported(_))
        ));

        // Every not-yet-implemented / permanently-scoped Tier-5 flag is still gated.
        for opts in [
            GenOpts {
                ccache: true,
                ..Default::default()
            },
            GenOpts {
                old_priority_rules: true,
                ..Default::default()
            },
            GenOpts {
                implied_semis: false,
                ..Default::default()
            },
        ] {
            assert!(
                matches!(
                    generate_with_opts(&prog, "/tmp/model.pml", &opts),
                    Err(Error::Unsupported(_))
                ),
                "non-default flag must be rejected at T5.0: {opts:?}"
            );
        }
    }

    /// T5.1: a claim containing i/o, a side-effecting assignment, or a `timeout` is
    /// `incompatible with separate compilation` (main.c:1371-1408) — under BOTH `-S1`
    /// and `-S2` the port rejects it with `Error::Fatal` (no artifacts), while the same
    /// claim generates fine WITHOUT separate compilation. Status polls (`len`) and
    /// `assert` are allowed, so a claim using them still generates under `-S{1,2}`.
    #[test]
    fn separate_forbidden_claim_constructs_are_rejected() {
        let forbidden = [
            // a `timeout` guard in the claim.
            "byte g;\nactive proctype P() { g++ }\nnever { do :: timeout -> break :: else od }\n",
            // a send in the claim (i/o).
            "chan c = [1] of { byte };\nactive proctype P() { c!1 }\nnever { do :: c!2 :: else od }\n",
            // a side-effecting assignment in the claim.
            "byte g;\nactive proctype P() { g++ }\nnever { do :: g = 1 :: else od }\n",
        ];
        for src in forbidden {
            let prog = spin_parser::parse_program(src).expect("parse");
            // Default (no -S): generates fine (the constructs are legal in a claim).
            assert!(generate(&prog, "/tmp/model.pml").is_ok(), "default: {src}");
            // -S1 and -S2: rejected as Fatal (no artifacts).
            for sep in [1u8, 2u8] {
                let opts = GenOpts {
                    separate: sep,
                    ..Default::default()
                };
                assert!(
                    matches!(
                        generate_with_opts(&prog, "/tmp/model.pml", &opts),
                        Err(Error::Fatal { .. })
                    ),
                    "-S{sep} must reject forbidden claim construct: {src}"
                );
            }
        }
    }
}
