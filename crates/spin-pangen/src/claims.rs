//! Lower `ltl name { f }` formulas to never-claim proctypes, as `spin -a` does
//! (`Src/main.c:1202` `ltl_list`): render `f` to C's `recursive()` form `fm`, build
//! `!(fm)`, run `spin_ltl::translate_claim(name, …)` (the `tl_main -c name -f` path),
//! and parse the resulting `never name { … }` back into a `Unit::Never`.
//!
//! The generated claims are appended **after** all source units, in ltl-declaration
//! order — matching C, which re-reads `_spin_nvr.tmp` *after* the main file, so every
//! claim's `tn` follows the user proctypes (and the last-declared claim is the
//! default, `claimnr`). The original `Unit::Ltl`s are kept (they still drive the
//! gen.txt echo and the H1-H4 `has_claim`/`NCLAIMS` facts); `spin_flow` ignores them
//! and flows only the injected `Unit::Never`s, so `g.procs` gains the claim proctypes
//! that pan.h H5 / pan.t/m/b need.
//!
//! ## Translation cache
//! A few hard formulas (patterns.pml's Dwyer catalog) build inherently large Büchi
//! automata — ~55s each, matching the C oracle's own cost. To keep the corpus gates
//! (which call `generate()` per model, across several test processes) fast, the Büchi
//! result is cached on disk under the OS temp dir, content-addressed by the exact
//! `translate_claim` input plus a version salt. Writes are atomic (temp + rename) so
//! parallel test binaries can share it safely; any I/O failure falls back to a direct
//! translate (the cache is a pure speedup, never a source of truth).
//!
//! Set `SPIN_LTL_NO_CACHE=1` to bypass it entirely (roadmap 0d / B25): a cache hit
//! answers from a *previous build*, so without a cold lane the LTL gates cannot fail
//! on a `spin_ltl` regression that forgot to bump `CLAIM_CACHE_VERSION`.

use std::path::PathBuf;

use spin_ast::{MtypeTable, Program, Unit};

/// Bump if `spin_ltl::translate_claim`'s output ever changes, to invalidate stale
/// cache entries (the key includes this, so a bump simply misses the old files).
const CLAIM_CACHE_VERSION: u32 = 1;

/// A claim the translator REFUSED (codex review #4). C reaches `tl_main` for every `ltl`
/// only on the paths `ltl_list` guards — `s_trail || analyze || dumptab` (main.c:1205), i.e.
/// `-t`/`-a`/`-d` — and a rejected formula there prints `tl_non_fatal`'s three-line banner
/// and `alldone(1)`s with NO artifacts. A plain simulation never translates at all, so it
/// echoes the formula and runs on; `-C`/`-I` likewise (they return from `main` before
/// `sched`). The port used to `continue` past the failure on every path: six pan.* and
/// exit 0 where the oracle wrote nothing and exited 1.
#[derive(Debug)]
pub(crate) struct ClaimRejected {
    /// How many `ltl` units precede the failing one, so the caller can echo exactly the
    /// claims C had already echoed (it translates them one at a time, in source order).
    pub(crate) echoed_before: usize,
    /// C's `tl_spin:` banner, verbatim, newline-terminated.
    pub(crate) banner: String,
    /// What `_spin_nvr.tmp` holds at the moment the translator gives up — see
    /// [`LoweredClaims::nvr`]. C opened the file and flushed each earlier claim into it
    /// (`main.c:1210-1224`) before `tl_main` ran, and the translator's `Fatal` calls
    /// `exit(1)` DIRECTLY (`tl_main.c:287-291`), reaching neither `main.c`'s `fatal()`
    /// nor `alldone` — so nothing cleans it up and the partial file survives. `Some("")`
    /// when the very first claim is the rejected one: C had `fopen`ed, written nothing.
    pub(crate) nvr: Option<String>,
}

/// Why [`lower_ltl`] could not finish.
#[derive(Debug)]
pub(crate) enum LowerFailed {
    /// The LTL translator refused the formula — `tl_main`'s `Fatal`; see [`ClaimRejected`].
    Rejected(ClaimRejected),
    /// The generated never claim did not PARSE when read back.
    ///
    /// C re-opens `_spin_nvr.tmp` and runs the whole grammar over it again
    /// (`main.c:1164-1177`), so a claim body the grammar rejects is a genuine C outcome,
    /// not an internal error: `ltl c { empty(q) }` translates fine, but the claim
    /// `tl_main` produces negates the channel-state predicate — `(! ((empty(q))))` — and
    /// `Expr` cannot be negated (`spin.y:897`). The oracle then prints the re-read's
    /// `syntax error` (twice, via bison error recovery) and `aborting (ana_stmnt)`,
    /// unlinks everything and exits 1.
    ///
    /// The port reproduces the EXIT and the empty CWD but not that text: the duplicate
    /// needs bison's error recovery and the tail needs `ana_stmnt`. Inventing two of the
    /// four lines would be worse than refusing, so this becomes an
    /// [`crate::Error::Unsupported`] — the port's own refusal — rather than a silently
    /// dropped claim, which is what it used to be (`if let Ok(parsed) = …`), exit 0 and
    /// six `pan.*` and all.
    NvrReparse(String),
}

/// [`lower_ltl`]'s result: the program with claims appended, plus the exact bytes C's
/// `ltl_list` put in `_spin_nvr.tmp` on the way.
pub(crate) struct LoweredClaims {
    pub(crate) program: Program,
    /// C's `_spin_nvr.tmp` content, or `None` when C never created the file.
    ///
    /// The two states are distinct and BOTH reachable, which is why this is not a plain
    /// `String`. C creates the file lazily, inside `ltl_list`, on the first call with a
    /// non-null formula (`main.c:1208-1213`; the grammar's guard is `if ($4)` at
    /// `spin.y:202`, so an `ltl` whose body failed to parse never calls it at all). So:
    ///   * `None` — `ltl_claims` stayed NULL: no `ltl` unit, or none whose formula
    ///     rendered. `spin -a` on `ltl q { () }` leaves NO file.
    ///   * `Some("")` — `fopen` happened but nothing was written. Reachable via
    ///     [`ClaimRejected::nvr`] when the FIRST claim is the rejected one.
    ///
    /// Keying on "is the text empty" conflates them and creates a 0-byte file the oracle
    /// does not create.
    pub(crate) nvr: Option<String>,
}

/// A program with each `ltl` formula's never claim appended as a `Unit::Never`, and the
/// `_spin_nvr.tmp` text that came with it.
///
/// `wanted` is C's `ltl_list` guard, `s_trail || analyze || dumptab` (`main.c:1205-1207`):
/// the modes that will re-read the claim file. When it is false C never calls `tl_main`
/// at all — a plain simulation, `-C` and `-I` echo the formula and run on — so the program
/// comes back structurally unchanged and `nvr` is `None`.
///
/// This is the ONLY place the port translates an inline `ltl`. It used to be two places:
/// a `nvr_text` copy in `lib.rs` recomputed the identical concatenation for the CLI to
/// write, which doubled the Büchi construction whenever the on-disk cache missed and,
/// being a second implementation, could drift from this one without any gate noticing.
pub(crate) fn lower_ltl(program: &Program, wanted: bool) -> Result<LoweredClaims, LowerFailed> {
    let mut units = program.0.clone();
    let mut claims: Vec<Unit> = Vec::new();
    let mut claim_labels: Vec<spin_ast::DumpLabel> = Vec::new(); // `-d` dumplabels (`.6`)
    let mut nltl = 0u32; // unnamed `ltl { }` counter (matches gentxt naming)
    let mut nclaims_before = 0usize; // ltl units successfully translated so far

    // The claim is re-parsed from the translator's `never {…}` text, which carries no
    // mtype declarations. C keeps its mtype table across the `_spin_nvr.tmp` re-read
    // (main.c:1171), so a poll/recv arg naming an mtype (e.g. `inp?[red]`) is a
    // `Const(Mtype)` *match*, not a bound var. Seed the re-parse with the program's
    // mtype value names to reproduce that (order is irrelevant — the renderer maps the
    // name to its number via the main symbol table).
    let mtypes: Vec<String> = program
        .0
        .iter()
        .filter_map(|u| match u {
            Unit::Mtype(m) => Some(m.names.iter().cloned()),
            _ => None,
        })
        .flatten()
        .collect();
    // The formula echo resolves an mtype-constant leaf via the global list (comwork's
    // CONST case), so `render_formula` needs the model's mtype table.
    let mtype_table = MtypeTable::from_program(program);
    // Proctype names seed the parse so a remote var `P[i]:v` in the formula parses (§3.3).
    let proctypes = crate::gentxt::proctype_names(program);

    // C writes EVERY claim's `never {…}` text to a SINGLE `_spin_nvr.tmp` (ltl_list,
    // main.c:1209, appending per formula) and re-reads that one file — so a state's line
    // number is its physical line in the *concatenated* file, cumulative across claims in
    // declaration order. Build the same concatenation, then parse it ONCE so the line
    // numbers match (fixes the `// STATE … _spin_nvr.tmp:N` comment for multi-claim
    // models). A single-claim model is unchanged (one text = the whole file).
    //
    // `opened` tracks C's `ltl_claims != NULL`: set the first time a formula RENDERS,
    // because that is the first time C reaches `ltl_list`'s `fopen`. It is deliberately
    // not `!nvr_text.is_empty()` — see [`LoweredClaims::nvr`].
    let mut nvr_text = String::new();
    let mut opened = false;
    for u in &program.0 {
        let Unit::Ltl(p) = u else { continue };
        // `ltl_list`'s own guard (main.c:1205-1207). C still ECHOES the formula on the
        // other paths (spin.y:1114) — that is `gentxt`'s job, not this one.
        if !wanted {
            continue;
        }
        // Claim name = the ltl name, or `ltl_N` for an unnamed `ltl { }` (spin.y optname2).
        let name = match &p.name {
            Some(n) => n.clone(),
            None => {
                let s = format!("ltl_{nltl}");
                nltl += 1;
                s
            }
        };
        // `spin.y:202`'s guard is `if ($4) ltl_list(...)`, and `ltl_body : error`
        // (`:208`) yields NULL — so a body that did not parse never reaches `ltl_list`:
        // no `fopen` of `_spin_nvr.tmp`, no claim. Leaving `opened` false here is what
        // keeps the port from writing a claim file C never created. The check sits AFTER
        // the name above because `optname2` (`spin.y:235-238`) reduces BEFORE `ltl_body`,
        // so a rejected unnamed `ltl { }` still consumes its number — measured: with the
        // check first, `ltl { [] } ltl { [](x<2) }` named the second claim `ltl_0` where
        // the oracle names it `ltl_1`.
        if p.reject.is_some() {
            continue;
        }
        // render -> `!(fm)` -> claim-mode translate. A formula that does not PARSE/translate
        // is skipped: no claim is injected (never a wrong one). The corpus case is
        // patterns.pml's `ltl pc10`, whose `!R&` is a bitwise `&` (a typo for `&&`)
        // immediately followed by the temporal `X(...)`; C leniently embeds it as a
        // garbage ProMeLa leaf, which we deliberately do NOT reproduce (see the
        // panc_section note). A genuinely-unsupported-but-valid formula would land here too
        // and is a real gap to close later. (Skipping a claim shifts the line numbers of
        // LATER claims vs C — an accepted divergence only for the already-diverging
        // malformed-formula model; see the panh multi-claim `nclaims` note, review #9.)
        // A formula that does not RENDER never reached `tl_main` in C either (the echo
        // itself would be empty), so it is skipped rather than rejected.
        let Some(fm) = crate::gentxt::render_formula(&p.formula, &mtype_table, &proctypes) else {
            continue;
        };
        // The formula rendered, so C entered `ltl_list` and the file now exists — even if
        // the translation that follows never writes to it.
        opened = true;
        let never_text = match cached_translate_claim(&name, &format!("!({fm})")) {
            Ok(t) => t,
            Err(banner) => {
                return Err(LowerFailed::Rejected(ClaimRejected {
                    echoed_before: nclaims_before,
                    banner,
                    nvr: Some(nvr_text),
                }))
            }
        };
        nvr_text.push_str(&never_text);
        nclaims_before += 1;
    }
    // C re-reads `_spin_nvr.tmp` with `lineno = 0` (main.c:1171-1172): the first physical
    // line is 0, file `_spin_nvr.tmp`. Parse the whole concatenation once with that origin.
    if !nvr_text.is_empty() {
        // Seed the re-parse with the main model's block-scope counter (`program.7`) and
        // mark it a claim re-read, so the ltl-claim labels get C's continued `{scope _<K>_}`
        // for `-d` (`.6`). The claim AST is unaffected (a generated claim has no nested-block
        // local decls), so `generate`'s pan.* is byte-identical to the un-seeded parse.
        // NOT `if let Ok(...)`: C's second `yyparse()` over this text is a real parse
        // with real diagnostics, so a failure here is an outcome to report, never one to
        // skip past — see [`LowerFailed::NvrReparse`].
        let parsed = spin_parser::parse_claim_reparse(
            &nvr_text,
            0,
            Some("_spin_nvr.tmp".into()),
            &mtypes,
            &proctypes,
            program.7,
        )
        .map_err(LowerFailed::NvrReparse)?;
        claim_labels = parsed.6;
        claims.extend(parsed.0.into_iter().filter(|u| matches!(u, Unit::Never(_))));
    }

    units.extend(claims);
    // Preserve the inline-actual read set (`.1`, finding 017) so downstream `ProcMeta`/
    // `hidden_globals` see it on the lowered program too. Parse diagnostics (`.2`) stay on
    // the original program `generate` renders from, so an empty `.2` is right. `.3` (inline
    // call-site actuals) IS preserved: the codegen passes that reproduce a remote actual's
    // per-caller effects (`collect_check2`, `body_refs_remote`, `proc_makes_remote_label_ref`)
    // run on the lowered program (W20, M6).
    Ok(LoweredClaims {
        program: Program(
            units,
            program.1.clone(),
            Vec::new(),
            program.3.clone(),
            program.4.clone(),
            Vec::new(),
            // `.6` carries the ltl-claim labels (with their continued `{scope}`) for
            // `spin -d`'s `dumplabels`; `generate` ignores it. Source labels stay on the
            // original `.6`.
            claim_labels,
            0,
        ),
        nvr: opened.then_some(nvr_text),
    })
}

/// C's `_:never_template:_` empty-claim name (`Src/pangen2.c:322`). Emitted verbatim
/// into `procname[]`/`Btypes[]`/the `P{tn}` struct comment, so it is byte-visible.
pub(crate) const NEVER_TEMPLATE: &str = "_:never_template:_";

/// Build C's `_:never_template:_` synthetic claim (`pangen2.c:318-324`), the empty
/// never that `-S1` (model side) injects when the model declares no claim so `pan_s.*`
/// still compiles standalone against the separately compiled claim side's `ini_claim`/
/// `step_claim`. In C it is a bare `Sequence` with `s->minel = -1` — an EMPTY body with
/// no `-end-` element (`maxel == 0`, `last == NULL`), so `spin_flow` builds a bare
/// sequence for it (see `build.rs`'s `Unit::Never` empty arm) and it flows to
/// `_nstates{tn} 0`/`_endstate{tn} 0`. The caller sets `has_claim`/`claimnr` (→ `VERI`)
/// while `nclaims` stays 0 (→ `NCLAIMS 0`); the claim is skipped in the walk under `-S1`,
/// so only its extern stubs + P-struct + procname/Btypes + init glue are emitted — all
/// shared with the real-claim `-S1` path. (T5.1 A2.)
pub(crate) fn never_template_unit() -> Unit {
    Unit::Never(spin_ast::Never {
        name: NEVER_TEMPLATE.to_string(),
        body: spin_ast::Sequence(Vec::new()),
        end_line: 0,
        end_file: None,
    })
}

/// `SPIN_LTL_NO_CACHE=1` bypasses the disk cache in BOTH directions — no read, no
/// publish — so the run genuinely re-derives every Büchi automaton.
///
/// The key is content-addressed over the translator's *input*, not over the
/// translator, so a `spin_ltl` change without a matching `CLAIM_CACHE_VERSION` bump
/// is served the previous build's answer and the LTL lanes pass on a stale artifact.
/// The cold switch is what makes those lanes able to fail.
fn cache_disabled() -> bool {
    std::env::var("SPIN_LTL_NO_CACHE").ok().as_deref() == Some("1")
}

/// `spin_ltl::translate_claim` behind a content-addressed disk cache (see module doc).
fn cached_translate_claim(name: &str, neg: &str) -> Result<String, String> {
    if cache_disabled() {
        return spin_ltl::tl::translate_claim(name, neg);
    }
    let key = format!(
        "v{CLAIM_CACHE_VERSION}_{:016x}",
        fnv1a(&format!("{name}\0{neg}"))
    );
    let dir = cache_dir();
    let path = dir.join(format!("{key}.nvr"));
    if let Ok(s) = std::fs::read_to_string(&path) {
        return Ok(s);
    }
    let out = spin_ltl::tl::translate_claim(name, neg)?;
    // Best-effort atomic publish; ignore errors (the cache is optional).
    if std::fs::create_dir_all(&dir).is_ok() {
        let tmp = dir.join(format!("{key}.{}.tmp", std::process::id()));
        if std::fs::write(&tmp, out.as_bytes()).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
    Ok(out)
}

fn cache_dir() -> PathBuf {
    let mut d = std::env::temp_dir();
    d.push("spin_ltl_claim_cache");
    d
}

/// FNV-1a (64-bit) — a tiny deterministic content hash for cache filenames. The
/// formula population is small, so a 64-bit key has negligible collision risk.
fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}
