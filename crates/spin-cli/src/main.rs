//! `spin` — the drop-in command-line driver (E1). A faithful port of C's `main()`
//! option loop (`Src/main.c:900-1200`) over the existing library entry points:
//! `spin_pangen::generate*` (`-a`) and `spin_sim::simulate*` (the default random
//! simulation / `-t` trail replay). The mechanism surface (`GenOpts`/`SimOpts`)
//! already exists and is byte-exact; this crate is only the driver.
//!
//! Scope of E1: the CORE dispatches — `-a` generation, the default `-n<seed>
//! -u<cutoff>` simulation, `-t`/`-k` trail replay, `-V` version, the no-file error,
//! and the `usage()` banner — plus the already-ported flags (`-S1`/`-S2`, `-m`,
//! `-o1..4`, `-Z`). The display / MSC / utility flags whose FEATURE lands in a later
//! milestone (E2 `-M`/`-c`, E3 `-v`/`-l`/`-i`/…, E5 `-A`/`-e`/`-L`/`-O`) are
//! RECOGNIZED by the parser (so they never fall through to `usage()`),
//! but a set-yet-unwired flag is rejected up front by [`Cli::unsupported`] with a
//! clear message — never a silently-wrong run. Each milestone deletes its line there.

use std::process::ExitCode;

const SPIN_VERSION: &str = "Spin Version 6.5.2 -- 18 September 2025";
/// C's `out1` (`main.c:87`, set at `main.c:1076`): the file cpp's output is redirected
/// to. A bare relative name, so it lands in the CWD.
const OUT1: &str = "pan.pre";
/// C's `ltl_claims` (`main.c:80`, set at `main.c:1209`): the scratch file every inline
/// `ltl {}` claim is written to and then re-read from. Also a bare relative name, so it
/// too lands in the CWD — and, unlike [`OUT1`], nothing on a clean run removes it.
const LTL_CLAIMS: &str = "_spin_nvr.tmp";
/// The verbatim `usage()` banner (`Src/main.c` `usage()`), captured from the 6.5.2
/// oracle — 86 tab-indented lines, printed to stdout before `alldone(1)`.
const USAGE: &str = include_str!("usage.txt");

/// The parsed command line — C's `main()` globals (`main.c:44-61`), only the ones the
/// driver acts on. Field names track the C globals.
#[derive(Default, Clone)]
struct Cli {
    // --- ported dispatches / flags ---
    analyze: bool,             // -a / -S1 / -S2 (analyze=1)
    separate: u8,              // -S1=1 / -S2=2
    m_loss: bool,              // -m
    seed: Option<i64>,         // -nN (else time-based, like C)
    cutoff: i32,               // -uN (0 = no limit)
    s_trail: bool,             // -t / -k
    ntrail: i32,               // -tN
    trailfile: Option<String>, // -k file
    preprocessonly: bool,      // -Z
    // -o1..7: dataflow/deadvar/merger/rvopt/ccache/old_priority_rules/implied_semis.
    dataflow: bool,
    deadvar: bool,
    merger: bool,
    rvopt: bool,
    ccache: bool,
    old_priority_rules: bool,
    implied_semis: bool,
    usedopts: bool, // any -o1..5 seen (for the "-o ignored in simulations" warning)
    // cpp control (-D/-E/-U passed through to the preprocessor).
    pre_args: Vec<String>,
    /// C's `PreProc` (`main.c:121`): the preprocessor COMMAND LINE. Seeded with the
    /// `CPP` macro (`main.c:896-897`, = [`spin_lexer::preprocess::DEFAULT_CPP`]) and
    /// replaced wholesale by `-P<cmd>` (`main.c:936-938`). `None` = the default.
    preproc: Option<String>,
    // --- wired, or recognized-but-deferred to E2/E3/E5 (the latter gated in
    // `unsupported`; `-C`/`-d`/`-I` and the wired verbose bits are live) ---
    export_ast: bool,         // -A (E5)
    caccess: bool,            // -C (E5)
    dumptab: bool,            // -d (E5)
    columns: u8,              // -c=1 / -M=2 (E2)
    verbose: u32,             // -v/-g/-l/-p/-s/-r/-w bitset (E3)
    no_wrapup: bool,          // -B (E3)
    no_print: bool,           // -b (E3)
    interactive: bool,        // -i (E3)
    inlineonly: bool,         // -I (E5: repro_src)
    like_java: bool,          // -J (E3)
    jumpsteps: i32,           // -jN (E3)
    seedy: bool,              // -h (E3)
    product: bool,            // -e (E5)
    strict: bool,             // -L (E5)
    old_scope_rules: bool,    // -O (E5)
    notabs: bool,             // -T (E3-ish)
    add_ltl: Option<String>,  // -f "formula" (E5)
    ltl_file: Option<String>, // -F file (E5)
    nvr_file: Option<String>, // -N file (E5)
    ltl_requested: bool,      // -f or -F was seen (for "missing argument to -f")
    xyz: bool,                // -X/-x/-Y (E5, xspin hooks)
    /// C's `qh_lst` (mesg.c:25), the queue numbers `-q<N>` hid via `qhide`
    /// (main.c:944-946 -> mesg.c:628-633). Threaded to `SimOpts::qhide`.
    qhide: Vec<i32>,
    /// C's `buzzed` (main.c:953/1031): 2 for `-run`/`-search`/`-replay`, 1 for `-x`.
    /// Non-zero means "compile and run `pan`", which the port cannot do yet.
    buzzed: u8,
    /// C's `replay` (main.c:994) — `-replay` re-runs an existing error trail.
    replay: bool,
    /// C's `norecompile` (main.c:971/1026) — `-W`, only meaningful with `-run`.
    norecompile: bool,
    /// C's `pan_comptime`/`pan_runtime` (main.c:81-82): the flags forwarded to the C
    /// COMPILER and to the generated `pan` binary respectively, accumulated by
    /// [`add_comptime`]/[`add_runtime`] as `samecase` consumes the tail of the argv.
    pan_comptime: String,
    pan_runtime: String,

    file: Option<String>,
}

impl Cli {
    fn opts_default() -> Cli {
        // C's post-parse optimization defaults (`main.c:55-61`): the analysis flags on.
        Cli {
            dataflow: true,
            deadvar: true,
            merger: true,
            implied_semis: true,
            ..Default::default()
        }
    }

    /// Does this command line end in the random/trail SIMULATION, rather than in one of
    /// the four utility dispatches? Mirrors `run`'s dispatch chain, which mirrors C's:
    /// `-I` (main.c:1183) beats `-C` (:1188) beats `-d` beats `-a` (sched.c:630 vs :650),
    /// and the simulator is what is left.
    fn simulates(&self) -> bool {
        !(self.inlineonly || self.caccess || self.dumptab || self.analyze)
    }

    /// The first RECOGNIZED-but-not-yet-wired flag, or `None` when the run uses only
    /// implemented features. Mirrors `GenOpts::unsupported`/`SimOpts::unsupported`: the
    /// driver never dispatches a half-supported mode. Each E2-E5 milestone removes its
    /// line as the feature lands. (The `-o5/6/7` scope-outs are enforced by
    /// `GenOpts::unsupported` on the generate path.)
    fn unsupported(&self) -> Option<&'static str> {
        // E2 — MSC / column output.
        if self.columns != 0 {
            return Some("-c / -M (message-sequence-chart / column output) [E2]");
        }
        // E3 — the unwired verbose bits: `-l` (2), `-v` (32) and `-w` (64). (`-p`=4,
        // `-g`=1, `-r`=8 and `-s`=16 are wired.) Refuse each ONLY where C reads it, so a
        // dispatch that cannot observe the bit is not refused for nothing — which 6.2's
        // `+=` made reachable by accident, since `-g -g` is bit 2.
        //
        // `-l` and `-w` are read by nothing outside `sched()`'s random-simulation display
        // (`sched.c:717`). `dumptab`/`gensrc` return before it (`sched.c:630-653`) and
        // `-C`/`-I` return from `main()` earlier still, so `spin -a -l m.pml` writes the
        // same six `pan.*` as `spin -a m.pml` and exits 0. Measured identical for
        // `-l`/`-w` under all four of `-a`, `-C`, `-d`, `-I`.
        if self.simulates() && self.verbose & (2 | 64) != 0 {
            return Some("-l / -w (verbose sim display) [E3]");
        }
        // `-v` is NOT display-only, and refusing it outside the simulator would be right
        // for the wrong reason: `chanaccess()` gates its `'<type> <name>' variable is
        // never used (other than in print stmnts)` warning on `verbose&32` (`sym.c:682`),
        // and `main()` calls `chanaccess()` at `main.c:1187` — on the `-a`, `-C` and `-d`
        // paths. Measured: `spin -a -v`, `spin -C -v` and `spin -d -v` each print that
        // line and the port does not. `-I` alone escapes, because it returns at
        // `main.c:1183-1186`, before that call.
        if !self.inlineonly && self.verbose & 32 != 0 {
            return Some("-v (verbose: + the 'variable is never used' warnings) [E3]");
        }
        if self.simulates() && self.interactive {
            return Some("-i (interactive simulation) [E3]");
        }
        if self.simulates() && self.like_java {
            return Some("-J (reverse unless eval order) [E3]");
        }
        // `-j` (jumpsteps) gates the per-step display on the RANDOM path (wired via
        // `SimOpts.jumpsteps`); the `-t` replay path does not honor it yet, so reject the
        // combination rather than silently ignore it.
        if self.jumpsteps != 0 && self.s_trail {
            return Some("-j with -t (skip N trail steps) [E3]");
        }
        if self.seedy {
            return Some("-h (print seed at end of run) [E3]");
        }
        if self.notabs {
            return Some("-T (do not indent printf output) [E3]");
        }
        // E5 — utility / preprocessing / AST-export / claim-from-file.
        if self.export_ast {
            return Some("-A (slicing / AST export) [E5]");
        }
        if self.product || self.strict {
            return Some("-e / -L (never-claim product) [E5]");
        }
        if self.old_scope_rules {
            return Some("-O (old scope rules) [E5]");
        }
        if self.xyz {
            return Some("-X / -x / -Y (xspin hooks) [E5]");
        }
        // `-run`/`-search`/`-x` compile and run the verifier ([`drive_verifier`]).
        // `-replay` instead re-execs `spin -t` with a rebuilt flag string (main.c:290-341)
        // or re-uses an existing `./pan` (:348-361); that half is not ported.
        if self.replay {
            return Some("-replay (re-run an existing error trail)");
        }
        None
    }

    fn gen_opts(&self) -> spin_pangen::GenOpts {
        spin_pangen::GenOpts {
            m_loss: self.m_loss,
            rvopt: self.rvopt,
            separate: self.separate,
            merger: self.merger,
            dataflow: self.dataflow,
            deadvar: self.deadvar,
            ccache: self.ccache,
            old_priority_rules: self.old_priority_rules,
            implied_semis: self.implied_semis,
        }
    }

    fn sim_opts(&self) -> spin_sim::SimOpts {
        spin_sim::SimOpts {
            m_loss: self.m_loss,
            s_trail: self.s_trail,
            ntrail: self.ntrail,
            trailfile: self.trailfile.clone(),
            no_print: self.no_print,
            no_wrapup: self.no_wrapup,
            verbose: self.verbose,
            jumpsteps: self.jumpsteps,
            qhide: self.qhide.clone(),
        }
    }
}

/// C's `atoi(&argv[1][2])` — the conversion behind `-j` (`main.c:923`), `-n` (`:933`),
/// `-S` (`:1001`), `-t` (`:1013-1016`) and `-u` (`:1020`). `atoi` is specified as
/// `(int) strtol(nptr, (char **) NULL, 10)`, i.e. **a leading-integer prefix**: skip
/// leading whitespace, take an optional sign and the longest run of decimal digits, and
/// STOP at the first character that is not one — the remainder of the string is ignored,
/// and a string with no digits at all converts to 0.
///
/// `str::parse` instead rejects the whole string, so `tail.parse().unwrap_or(0)` turned
/// `-u3x` into "no cutoff" rather than into C's 3: the limit was silently discarded (B53).
///
/// Overflow follows `strtol`, then the `(int)` cast: the magnitude is accumulated wide,
/// the SIGN IS APPLIED FIRST, and only then is the result clamped to `[LONG_MIN,
/// LONG_MAX]` (64-bit `long` here) and truncated to the low 32 bits. Clamping the
/// magnitude instead is wrong at exactly one input: `-9223372036854775807` is
/// representable, so `strtol` returns it and `(int)` gives 1, whereas a saturated
/// magnitude cannot tell it from an overflow and yields `LONG_MIN` → 0.
fn c_atoi(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    // `strtol`'s leading `isspace()` skip, in the "C" locale.
    while matches!(b.get(i), Some(b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')) {
        i += 1;
    }
    let neg = match b.get(i) {
        Some(b'-') => {
            i += 1;
            true
        }
        Some(b'+') => {
            i += 1;
            false
        }
        _ => false,
    };
    // `i128` holds the full `long` range with the sign applied, so the clamp below is the
    // only place a value is lost — exactly where `strtol` loses it.
    let mut mag: i128 = 0;
    while let Some(d) = b.get(i).and_then(|c| (*c as char).to_digit(10)) {
        // Saturating at `i128::MAX` is safe: it is far outside the clamp window, so any
        // digit string long enough to reach it is already an overflow either way.
        mag = mag.saturating_mul(10).saturating_add(i128::from(d));
        i += 1;
    }
    let signed = if neg { -mag } else { mag };
    let clamped = signed.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64;
    clamped as i32
}

/// `-oN` (`optimizations`, main.c:711): toggle a flag; returns whether it counts as a
/// "usedopts" optimization (`-o1..5` do, `-o6/-o7` do not). A bad parameter → usage.
fn apply_opt(cli: &mut Cli, c: char) -> bool {
    match c {
        '1' => cli.dataflow = !cli.dataflow,
        '2' => cli.deadvar = !cli.deadvar,
        '3' => cli.merger = !cli.merger,
        '4' => cli.rvopt = !cli.rvopt,
        '5' => cli.ccache = !cli.ccache,
        '6' => {
            cli.old_priority_rules = true;
            return false;
        }
        '7' => {
            cli.implied_semis = false;
            return false;
        }
        _ => {
            print!("spin: bad or missing parameter on -o\n{USAGE}");
            std::process::exit(1);
        }
    }
    true
}

impl Cli {
    /// C's `PreProc` (`main.c:121`) as one string: the `CPP` macro (`main.c:106`, the
    /// same tokens as [`spin_lexer::preprocess::DEFAULT_CPP`]) unless `-P` replaced it
    /// (`main.c:936-938`).
    fn preproc(&self) -> String {
        match &self.preproc {
            Some(p) => p.clone(),
            None => spin_lexer::preprocess::DEFAULT_CPP.join(" "),
        }
    }

    /// C's `precmd` (`main.c:597-601`): `PreProc`, then every `-D`/`-U`/`-E` argument,
    /// joined with single spaces. Note this is TEXT being concatenated, not an argv —
    /// see [`preprocess`].
    fn precmd(&self) -> String {
        let mut s = self.preproc();
        for a in &self.pre_args {
            s.push(' ');
            s.push_str(a);
        }
        s
    }
}

/// C's `preprocess(a, b, a_tmp)` (`Src/main.c:580-614`), ported whole. `b` is always
/// [`OUT1`]; `a` is the model file, or the `<model>.nvr` wrapper on the `-f`/`-F`/`-N`
/// path, in which case `a_tmp` is set and C deletes it afterwards.
///
/// ```c
/// strcpy(precmd, PreProc);
/// for (i = 1; i <= PreCnt; i++) { strcat(precmd, " "); strcat(precmd, PreArg[i]); }
/// sprintf(cmd, "%s \"%s\" > \"%s\"", precmd, a, b);
/// if (e_system(2, (const char *) cmd)) {          /* e_system(2, s) is plain system(s) */
///         (void) unlink((const char *) b);
///         if (a_tmp) (void) unlink((const char *) a);
///         fprintf(stdout, "spin: preprocessing failed %s\n", cmd);
///         alldone(1); /* no return, error exit */
/// }
/// if (a_tmp) (void) unlink((const char *) a);
/// ```
///
/// It is ONE mechanism and has to be ported as one — splitting it is what produced a
/// synthetic `pan.pre` write, a second reconstruction of the command string for the error
/// message, and an argv-shaped `-P`. Four consequences, every one of them observable:
///
///  * **`PreProc` and the `PreArg`s are shell TEXT, not argv entries.** `system()` is
///    defined as `/bin/sh -c <string>`, so `spin '-Pecho LEAK; cat' m.pml` runs two
///    commands and C's redirect binds to `cat` alone, while `-D'GOOD=1; echo LEAK'`
///    likewise splits. Running the `-P` value as `sh -c '<cmd> "$@"'` gets the first of
///    those wrong (it redirects the whole pipeline) and a direct `execvp` of the default
///    gets the second wrong.
///  * **`> "pan.pre"` is a real redirect**, so cpp's output IS the file — there is no
///    separate "write the captured bytes" step that could disagree with it, and the file
///    exists on exactly the runs C leaves it on.
///  * **A redirect that cannot be opened fails through this same arm.** `mkdir pan.pre`
///    then `spin -a m.pml` is `spin: preprocessing failed …` on stdout, exit 1 — not an
///    I/O error from a separate write.
///  * **`e_system(2, …)` is a plain `system()`** — the `-v`/`-w` echo and the `-w`
///    suppression are `v == 1` only (`main.c:251-258`) — so stderr is inherited and cpp's
///    own diagnosis reaches the terminal interleaved, exactly where C puts it.
///
/// The message goes to **stdout** (`fprintf(stdout, …)`), which is PD-S.
fn preprocess(cli: &Cli, a: &str, a_tmp: bool) -> Result<(), ExitCode> {
    let cmd = format!("{} \"{a}\" > \"{OUT1}\"", cli.precmd());
    // `system(3)`: `/bin/sh -c <cmd>`, stdin/stdout/stderr inherited. A non-zero status —
    // including the 127 the shell reports for a command it cannot find, and the 1 it
    // reports when the redirect cannot be opened — is C's `if (e_system(...))`.
    let failed = !std::process::Command::new("sh")
        .arg("-c")
        .arg(&cmd)
        .status()
        .is_ok_and(|s| s.success());
    if a_tmp {
        // C unlinks the temp on BOTH arms (main.c:609 and :613).
        let _ = std::fs::remove_file(a);
    }
    if failed {
        let _ = std::fs::remove_file(OUT1);
        println!("spin: preprocessing failed {cmd}");
        return Err(ExitCode::FAILURE);
    }
    Ok(())
}

/// C's `yyin = fopen(out1, "r")` (`main.c:1106-1109`) — reading the preprocessed source
/// back out of `pan.pre`. Separate from [`preprocess`] because `-Z` exits between the two
/// (`main.c:1102-1104`), which is exactly why `-Z` leaves the file behind.
fn read_out1() -> Result<String, ExitCode> {
    let Ok(bytes) = std::fs::read(OUT1) else {
        // main.c:1107 — `printf("spin: cannot open %s\n", out1); alldone(1);`
        println!("spin: cannot open {OUT1}");
        return Err(ExitCode::FAILURE);
    };
    String::from_utf8(bytes).map_err(|e| {
        // Pre-existing residual G04: C is byte-based and accepts non-UTF-8 model text.
        // Documented at length in `spin-lexer/src/preprocess.rs`; unchanged here.
        eprintln!("spin: preprocessor output not UTF-8: {e}");
        ExitCode::FAILURE
    })
}

/// C's `recompile:` rewrite of `PreProc` into a COMPILER command (`main.c:435-440`): a
/// command whose name contains `cpp` is replaced wholesale by `gcc`; otherwise the string
/// is truncated at the first `-E`, dropping the preprocessing flags. C's `CPP` macro puts
/// `-E -x c` last precisely so this truncation works (`main.c:97-104`).
fn cc_command(preproc: &str) -> String {
    if preproc.contains("cpp") {
        "gcc".to_string()
    } else if let Some(i) = preproc.find("-E") {
        preproc[..i].to_string()
    } else {
        preproc.to_string()
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().collect();
    run(&argv)
}

/// C's `alldone(estatus)` (main.c:264-274), the part the driver needs:
///
/// ```c
/// if (preprocessonly == 0 && strlen(out1) > 0) { (void) unlink((const char *) out1); }
/// (void) unlink(TMP_FILE1);
/// (void) unlink(TMP_FILE2);
/// ```
///
/// `out1` is `"pan.pre"` (main.c:1076) and the two `TMP_FILE`s are the never-claim
/// scratch files C never creates on these paths — so what this does, and all it does, is
/// remove the preprocessed source unless `-Z` asked for exactly that file.
///
/// It matters WHO calls it. Every mode ends here EXCEPT `-I` (`repro_src(); return 0;`,
/// main.c:1183-1186) and `-C` (`chanaccess()`, then the `if (!Caccess)` block is skipped
/// and `main` falls to `return 0`, main.c:1188-1199): those two return from `main()`
/// without ever calling `alldone`, which is why — and only why — they leave `pan.pre`
/// behind. Note `_spin_nvr.tmp` is NOT in the list: on a clean run nothing removes it.
///
/// The unlink is split out as [`alldone_files`] because C does it FIRST, at the top of
/// `alldone`, and only then falls through to the `-run` compile-and-run driver further
/// down the same function (`main.c:344`). Rust evaluates `dispatch_generate()` — which
/// contains that driver — before it can call this wrapper, so the driver has to invoke
/// the cleanup itself to keep C's order.
fn alldone(cli: &Cli, code: ExitCode) -> ExitCode {
    alldone_files(cli);
    code
}

/// `alldone`'s opening file cleanup (main.c:270-275), on its own so the `-run` driver can
/// run it at the point C does.
fn alldone_files(cli: &Cli) {
    if !cli.preprocessonly {
        let _ = std::fs::remove_file(OUT1);
    }
}

/// How C leaves `main()`, which decides what is left in the CWD. There are exactly three
/// routes and they differ only in their cleanup, so the dispatches name the one they take
/// instead of each re-deciding:
///
///  * [`Exit::Alldone`] — `alldone(nr_errs)` (`main.c:1196`), reached by `-a`, `-d` and
///    the simulator. Unlinks `pan.pre`.
///  * [`Exit::Direct`] — `return 0` straight out of `main()`: `-I` at `main.c:1184`, `-C`
///    at `:1199`, and the LTL translator's `Fatal`, which is a bare `exit(1)` from inside
///    `tl_main` (`tl_main.c:287-291`). Cleans up nothing.
enum Exit {
    Alldone(ExitCode),
    Direct(ExitCode),
}

impl Exit {
    /// Run the cleanup this route implies and yield the process status.
    fn finish(self, cli: &Cli) -> ExitCode {
        match self {
            Exit::Alldone(code) => alldone(cli, code),
            Exit::Direct(code) => code,
        }
    }
}

/// C's `fatal()` from inside the option loop (main.c:951/1029), where no file has been
/// read yet: `Fname`/`oFname` are still null and `lineno` is 1, so the prefix is the
/// literal `nofilename:1`. `printf` → stdout, then `alldone(1)`.
fn combine_fatal(msg: &str) -> ExitCode {
    println!("spin: nofilename:1, Error: {msg}");
    ExitCode::FAILURE
}

/// C's `samecase:` block (main.c:950-992), shared by `-run`, `-search` and `-replay`.
/// Sets `buzzed`/`analyze`, then consumes EVERY remaining `-` argument as a flag for the
/// generated verifier rather than for `spin` — so `spin -run -bfs m.pml` passes `-bfs` to
/// `pan`, and `m.pml` is still the model. `-ltl <name>` and `-link <file>` each swallow a
/// following argument (main.c:975-983); `-W` sets `norecompile` and is not forwarded.
/// Returns the index of the last argument consumed, so the caller's `i += 1` lands on the
/// model file — C's `argc++; argv--;` fixup at main.c:992.
///
/// Every forwarded flag goes through [`add_runtime`], which is where C decides whether it
/// is really a COMPILE-time define instead (`pats[]`, main.c:780-803).
fn samecase(cli: &mut Cli, argv: &[String], start: usize) -> Result<usize, ExitCode> {
    // main.c:951 — `-x` (buzzed 1) already claimed the run, or a second `-run`/`-search`/
    // `-replay` did (buzzed 2).
    if cli.buzzed != 0 {
        return Err(combine_fatal(
            "cannot combine -x with -run -replay or -search",
        ));
    }
    cli.buzzed = 2;
    cli.analyze = true;
    let mut i = start + 1;
    while i < argv.len() && argv[i].starts_with('-') {
        let a = argv[i].clone();
        match a.as_bytes().get(1).copied().unwrap_or(0) as char {
            // `-D<macro>` / `-O<n>` / `-U<macro>` are compiler flags (main.c:957-963).
            // C's `case 'E'` is commented out there — it conflicts with a runtime arg.
            'D' | 'O' | 'U' => add_comptime(cli, &a),
            'W' => cli.norecompile = true,
            'l' if a == "-ltl" => {
                // `-ltl <name>` selects one claim: forwarded as pan's `-N <name>`.
                add_runtime(cli, "-N")?;
                i += 1;
                if let Some(name) = argv.get(i) {
                    add_runtime(cli, name)?;
                }
            }
            'l' if a == "-link" => {
                // `-link <file>` adds a C file to the COMPILE line.
                i += 1;
                if let Some(f) = argv.get(i) {
                    add_comptime(cli, f);
                }
            }
            _ => add_runtime(cli, &a)?,
        }
        i += 1;
    }
    Ok(i - 1)
}

/// C's `pats[]` (main.c:780-803): a forwarded runtime flag whose PREFIX matches becomes a
/// compile-time define instead. The `keeparg` column means it is also kept as a runtime
/// flag (it carries a value pan needs), rather than being consumed.
const PATS: &[(&str, &str, bool)] = &[
    ("-bfspar", "-DBFS_PAR", false),
    ("-bfs", "-DBFS", false),
    ("-bcs", "-DBCS", false),
    ("-bitstate", "-DBITSTATE", false),
    ("-bit", "-DBITSTATE", false),
    ("-hc", "-DHC4", false),
    ("-collapse", "-DCOLLAPSE", false),
    ("-noclaim", "-DNOCLAIM", false),
    ("-noreduce", "-DNOREDUCE", false),
    ("-np", "-DNP", false),
    ("-permuted", "-DPERMUTED", false),
    ("-p_permute", "-DPERMUTED", true),
    ("-p_rotate", "-DPERMUTED", true),
    ("-p_reverse", "-DPERMUTED", true),
    ("-rhash", "-DPERMUTED", true),
    ("-safety", "-DSAFETY", false),
    ("-i", "-DREACH", true),
    ("-l", "-DNP", true),
];

/// C's `add_comptime` (main.c:767-778) — append unless already present as a SUBSTRING.
fn add_comptime(cli: &mut Cli, s: &str) {
    if s.is_empty() || cli.pan_comptime.contains(s) {
        return;
    }
    cli.pan_comptime.push(' ');
    cli.pan_comptime.push_str(s);
}

/// C's `add_runtime` (main.c:818-865). Note it does NOT dedup — only `add_comptime` does.
fn add_runtime(cli: &mut Cli, s: &str) -> Result<(), ExitCode> {
    // `-swarm`/`-biterate` (main.c:823-847) drive `alldone`'s iterative-search-refinement
    // loop (main.c:494-534), which randomises `-w`/`-h`/`-k`/`-T`/`-P`/`-p_rotate`/`-RS`
    // across repeated runs. That loop is NOT ported, and a silently-single run would be a
    // wrong answer rather than a missing one, so refuse.
    if s.starts_with("-swarm") || s.starts_with("-biterate") {
        eprintln!("spin: {s} (iterative search refinement) is not supported by spin-rs");
        return Err(ExitCode::FAILURE);
    }
    for (ifsee, thendo, keeparg) in PATS {
        if s.starts_with(ifsee) {
            add_comptime(cli, thendo);
            if *keeparg {
                break;
            }
            return Ok(());
        }
    }
    if s.starts_with("-dfspar") {
        add_comptime(cli, "-DNCORE=4");
        return Ok(());
    }
    cli.pan_runtime.push(' ');
    cli.pan_runtime.push_str(s);
    Ok(())
}

/// C's `final_fiddle` (main.c:130-162), run just before the compile line is assembled:
/// pick a search mode when the user named none.
fn final_fiddle(cli: &mut Cli, has_accept: bool) {
    let has_a = |c: &Cli| c.pan_runtime.contains("-a");
    let has_l = |c: &Cli| c.pan_runtime.contains("-l");
    let has_f = cli.pan_runtime.contains("-f");

    if !has_l(cli) && !has_a(cli) && cli.pan_comptime.contains("-DNP") {
        cli.pan_runtime.push_str(" -l");
    }
    if !has_a(cli) && !has_l(cli) && !cli.pan_comptime.contains("-DSAFETY") {
        if has_accept
            && !cli.pan_comptime.contains("-DBFS")
            && !cli.pan_comptime.contains("-DNOCLAIM")
        {
            cli.pan_runtime.push_str(" -a");
        } else {
            add_comptime(cli, "-DSAFETY");
        }
    }
    if (has_a(cli) || has_l(cli)) && !has_f && !cli.pan_comptime.contains("-DNOFAIR") {
        add_comptime(cli, "-DNOFAIR");
    }
}

fn run(argv: &[String]) -> ExitCode {
    let mut cli = Cli::opts_default();
    // C's option loop (`main.c:900-1047`): consume leading `-` args; the file is the
    // first non-`-` argument (and must be last). Flags carry an inline value (`-nN`,
    // `-S1`, `-oN`, `-uN`, `-tN`, `-jN`) or consume the NEXT argument (`-F`, `-N`,
    // `-k`, `-f`).
    let mut i = 1;
    // C's guard is just `argv[1][0] == '-'` (main.c:900), so a BARE `-` enters the loop,
    // reads `argv[1][1] == '\0'`, and falls to `default: usage()` — it is never a
    // filename. Model the NUL with a 0 byte so it lands in the `_` arm.
    while i < argv.len() && argv[i].starts_with('-') {
        let a = argv[i].clone();
        let c = a.as_bytes().get(1).copied().unwrap_or(0) as char; // argv[1][1]
        let tail = a.get(2..).unwrap_or(""); // argv[1][2..], the inline value
        match c {
            'a' => cli.analyze = true,
            'A' => cli.export_ast = true,
            'B' => cli.no_wrapup = true,
            'b' => cli.no_print = true,
            'C' => cli.caccess = true,
            'c' => cli.columns = 1,
            'd' => cli.dumptab = true,
            'D' | 'U' => cli.pre_args.push(a.clone()), // -Dyyy / -Uyyy verbatim
            'E' => cli.pre_args.push(tail.to_string()), // -Eyyy: pass yyy
            'e' => cli.product = true,
            'F' => {
                // -F file: LTL formula in a 1-line file (next arg).
                i += 1;
                cli.ltl_file = argv.get(i).cloned();
                cli.ltl_requested = true;
            }
            'f' => {
                // -f "formula": next arg is the formula.
                i += 1;
                cli.add_ltl = argv.get(i).cloned();
                cli.ltl_requested = true;
            }
            // C ACCUMULATES the verbose bits with `+=`, never `|=` (main.c:918 `case 'g'`,
            // :928 `'l'`, :943 `'p'`, :998 `'r'`, :1011 `'s'`, :1021 `'v'`, :1025 `'w'`).
            // A repeated flag therefore CARRIES into the adjacent bit rather than being
            // idempotent: `-r -r` is 8+8 = 16 = `-s`, `-p -p` is 4+4 = 8 = `-r`, and
            // `-s -s` is 16+16 = 32 = `-v` (B52).
            'g' => cli.verbose += 1,
            'h' => cli.seedy = true,
            'i' => cli.interactive = true,
            'I' => cli.inlineonly = true,
            'J' => cli.like_java = true,
            'j' => cli.jumpsteps = c_atoi(tail), // main.c:923
            'k' => {
                // -k fname: explicit trail file (next arg); implies -t.
                cli.s_trail = true;
                i += 1;
                cli.trailfile = argv.get(i).cloned();
            }
            'L' => cli.strict = true,
            'l' => cli.verbose += 2,
            'M' => cli.columns = 2,
            'm' => cli.m_loss = true,
            'N' => {
                i += 1;
                cli.nvr_file = argv.get(i).cloned();
            }
            // main.c:933 — `T = atoi(&argv[1][2]); tl_terse = 1;`. `T` is an `int`.
            'n' => cli.seed = Some(i64::from(c_atoi(tail))),
            'O' => cli.old_scope_rules = true,
            'o' => {
                if apply_opt(&mut cli, tail.chars().next().unwrap_or(' ')) {
                    cli.usedopts = true;
                }
            }
            // main.c:936-938 — `assert(strlen(&argv[1][2]) < sizeof(PreProc));
            // strcpy(PreProc, &argv[1][2]);`. C's `assert` on a >511-byte value is an
            // abort (SIGABRT) and is deliberately not reproduced.
            'P' => cli.preproc = Some(tail.to_string()),
            'p' => {
                if tail == "p" {
                    // `-pp`: C runs `pretty_print(); alldone(0)` INLINE in the option
                    // loop (main.c:939-942), reading the model from stdin, before any
                    // file handling. Mirror that precedence here (like `-V`).
                    return pretty_print_stdin();
                }
                cli.verbose += 4;
            }
            // main.c:944-946 — `case 'q': if (isdigit(argv[1][2])) qhide(atoi(&argv[1][2]));`
            // hides queue N from the simulator's channel-i/o printout. The `isdigit` guard
            // is on the FIRST tail byte only, so a bare `-q` (and `-qx`) is an exact no-op
            // in C, and `-q1x` hides queue 1. The check itself is `qishidden` at the top of
            // `sr_talk` (mesg.c:636-641, :644-649) — see `SimOpts::qhide`.
            'q' => {
                if tail.as_bytes().first().is_some_and(u8::is_ascii_digit) {
                    cli.qhide.push(c_atoi(tail));
                }
            }
            // C matches these with `strcmp(&argv[1][1], …)` BEFORE falling through to
            // the single-letter meaning (main.c:948/993), so `-run` is not `-r`.
            'r' if a == "-run" => {
                // `Srand((unsigned int) T)` (main.c:949) — reseeding is a no-op here
                // because the port seeds at simulation start, and `-run` never simulates.
                match samecase(&mut cli, argv, i) {
                    Ok(n) => i = n,
                    Err(code) => return code,
                }
            }
            'r' if a == "-replay" => {
                cli.replay = true; // + `add_runtime("-r")` (main.c:995)
                match samecase(&mut cli, argv, i) {
                    Ok(n) => i = n,
                    Err(code) => return code,
                }
            }
            'r' => cli.verbose += 8,
            'S' => {
                // main.c:1001 — `separate = atoi(&argv[1][2]);`. C's `separate` is an
                // `int` used to index `Cfile[].nm[separate]` (pangen2.c:197-205), so only
                // 1/2 are meaningful and anything else is C's own undefined behaviour;
                // the port keeps it in a `u8` and treats every other value as `separate 0`.
                cli.separate = c_atoi(tail) as u8;
                cli.analyze = true;
            }
            // `-simulate` is an EXACT no-op in C (`break;`, main.c:1005-1006) — it exists
            // so a driver can pass it harmlessly; `-search` is an alias of `-run`.
            's' if a == "-simulate" => {}
            's' if a == "-search" => match samecase(&mut cli, argv, i) {
                Ok(n) => i = n,
                Err(code) => return code,
            },
            's' => cli.verbose += 16,
            'T' => cli.notabs = true,
            't' => {
                // main.c:1013-1016 — `s_trail = 1; if (isdigit(argv[1][2])) ntrail =
                // atoi(&argv[1][2]);`. The guard is `isdigit` on the FIRST tail byte
                // only (so `-t` leaves `ntrail` alone and `-tx` does too), and what runs
                // behind it is `atoi`, not a whole-string parse: `-t3x` is trail 3.
                cli.s_trail = true;
                if tail.as_bytes().first().is_some_and(u8::is_ascii_digit) {
                    cli.ntrail = c_atoi(tail);
                }
            }
            'u' => cli.cutoff = c_atoi(tail), // main.c:1020
            'v' => cli.verbose += 32,
            'V' => {
                println!("{SPIN_VERSION}");
                return ExitCode::SUCCESS;
            }
            'w' => cli.verbose += 64,
            'W' => { /* -W norecompile (swarm/biterate) — accepted, no-op */ }
            'x' | 'X' | 'Y' => {
                // `-x` after `-run`/`-search`/`-replay` is a fatal — note C's word order
                // here differs from the one `samecase` prints (main.c:1029 vs :951).
                if c == 'x' {
                    if cli.buzzed != 0 {
                        return combine_fatal("cannot combine -x with -run -search or -replay");
                    }
                    cli.buzzed = 1; // main.c:1031 — implies `-a -o3`, `pan_runtime = "-d"`
                    cli.pan_runtime = " -d".to_string();
                }
                cli.xyz = true;
            }
            'Z' => cli.preprocessonly = true,
            _ => {
                // default: usage() -> alldone(1) (main.c:1044).
                print!("{USAGE}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }
    // The remaining argument (if any) is the model file.
    if i < argv.len() {
        cli.file = Some(argv[i].clone());
    }

    // `-o[1..5]` in a non-analyze run: C warns (main.c:1053).
    if cli.usedopts && !cli.analyze {
        println!("spin: warning -o[1..5] option ignored in simulations");
    }

    // Standalone LTL translation (`spin -f`/`-F` with NO model file): translate the
    // formula to a never claim on stdout and exit (`main.c:1056-1070`, `1127-1132`).
    // The with-a-model-file path (claim injection into pan.*) is E5-b and stays gated
    // by `unsupported()` below (reached only when a model file is present).
    if cli.file.is_none() && cli.ltl_requested {
        // -F file: read the formula from the file's first line (getline, main.c:1063).
        if let Some(ref path) = cli.ltl_file {
            match read_ltl_first_line(path) {
                Some(formula) => cli.add_ltl = Some(formula),
                None => {
                    // main.c:1058-1060: "spin: cannot open <file>" then alldone(1).
                    println!("spin: cannot open {path}");
                    return ExitCode::FAILURE;
                }
            }
        }
        return match cli.add_ltl {
            Some(ref formula) => {
                let r = spin_ltl::translate_f(formula);
                print!("{}", r.text);
                if r.errs != 0 {
                    ExitCode::FAILURE
                } else {
                    ExitCode::SUCCESS
                }
            }
            // main.c:1130: `spin -f` with no formula argument.
            None => {
                println!("spin: missing argument to -f");
                ExitCode::FAILURE
            }
        };
    }

    // No file: version to stdout + error to stderr, exit 1 (main.c:1133-1136).
    let Some(file) = cli.file.clone() else {
        println!("{SPIN_VERSION}");
        eprintln!("spin: error, no filename specified");
        return ExitCode::FAILURE;
    };

    // Reject a recognized-but-not-yet-wired feature flag up front (never a silently
    // wrong run). Each E2-E5 milestone un-gates its flag in `Cli::unsupported`.
    if let Some(what) = cli.unsupported() {
        eprintln!("spin: {what} is not yet supported by this build");
        return ExitCode::FAILURE;
    }

    // Preprocess (cpp) then parse. With a claim from the command line (`-f`/`-F`/`-N`
    // WITH a model file), C injects it via a `<model>.nvr` = `#include "<model>"` +
    // claim, then preprocesses THAT (main.c:1078-1100); otherwise it preprocesses the
    // model directly (`preprocess(argv[1], "pan.pre", 0)`).
    if cli.add_ltl.is_some() || cli.ltl_file.is_some() || cli.nvr_file.is_some() {
        // `preprocess(out2, out1, 1)` on the `<model>.nvr` wrapper (main.c:1093/:1097).
        if let Err(code) = build_injected_source(&mut cli, &file) {
            return code; // the tl banner / cpp error was already printed
        }
    } else if let Err(code) = preprocess(&cli, &file, false) {
        // `preprocess(argv[1], out1, 0)` (main.c:1099).
        return code;
    }
    if cli.preprocessonly {
        // -Z: stop right after the preprocessing step (`alldone(0)`, main.c:1102-1104),
        // BEFORE `pan.pre` is read back. C has no "dump the preprocessed text" mode;
        // cpp's redirect already put the text in the file, and `alldone` skips its
        // `unlink(out1)` exactly when `preprocessonly` (main.c:270-272), so the file
        // survives and stdout stays empty. xspin's `-Z` entry point reads it.
        return ExitCode::SUCCESS;
    }
    let pre = match read_out1() {
        Ok(s) => s,
        Err(code) => return alldone(&cli, code),
    };
    let prog = match spin_parser::parse_program(&pre) {
        Ok(p) => p,
        Err(e) => {
            // C's parse errors are `non_fatal`s, not `fatal`s: the parse runs on and the
            // MODE still decides where `main()` ends — `alldone(nr_errs)` for
            // `-a`/`-d`/simulation (main.c:1196) but a bare `return 0` for `-I`/`-C`
            // (main.c:1184/:1199). The port cannot resume a failed parse, so it diverges
            // on the message SHAPE and on the exit status (that half is ROADMAP 8.4), but
            // it can still leave the CWD the way the mode it was asked for leaves it.
            //
            // STDOUT, not stderr (ROADMAP 1.3 / N1 / PD-Q). `yyerror` (main.c:1226-1229)
            // is `non_fatal("%s", ...)`, and every byte `non_fatal` emits goes through
            // `printf` (main.c:1235-1255) — C writes NOTHING about a parse error to
            // stderr. The whole of C's stderr, outside `tl_*` and the msc/postscript
            // helper, is five sites: `main.c:1134` (no filename), `spin.y:476-479` (the
            // array-init placement warning), `spin.y:522-529` (the `'%s' in array bound`
            // warning), `spinlex.c:1584` (`value out of range`), and the two mtype
            // type-mismatch reports (`sym.c:253`, `mesg.c:820`) — and the port already
            // has each of those on stderr. This was the only misrouted site.
            println!("spin: {e}");
            if cli.inlineonly || cli.caccess {
                return ExitCode::FAILURE;
            }
            return alldone(&cli, ExitCode::FAILURE);
        }
    };

    // C's `if (inlineonly) { repro_src(); return 0; }` (main.c:1182) sits between
    // `loose_ends()` and `chanaccess()`, so `-I` wins over every other mode. Then
    // `chanaccess` (main.c:1187) runs BEFORE the `if(!Caccess)` block that leads to
    // `sched()` (dumptab/analyze), so `-C` wins over `-d`/`-a`; `-d` in turn wins over `-a`
    // (sched.c:630 vs :650).
    //
    // `-I` and `-C` are also the two modes that `return 0` from `main()` DIRECTLY
    // (main.c:1184 and main.c:1199) instead of ending at `alldone(nr_errs)`
    // (main.c:1196) — and `alldone` is the only thing that unlinks `out1`. That is the
    // whole of PD-2: those two, and only those two, leave `pan.pre` in the CWD.
    //
    // They are also outside `ltl_list`'s `s_trail || analyze || dumptab` guard
    // (main.c:1205-1207), so no claim is translated and no `_spin_nvr.tmp` appears —
    // which is why only the other three dispatches thread one out.
    let exit = if cli.inlineonly {
        Exit::Direct(dispatch_repro(&cli, &prog, &file))
    } else if cli.caccess {
        Exit::Direct(dispatch_caccess(&cli, &prog, &file))
    } else if cli.dumptab {
        dispatch_dumptab(&cli, &prog, &file)
    } else if cli.analyze {
        dispatch_generate(&cli, &prog, &file)
    } else {
        dispatch_simulate(&cli, &prog, &file)
    };
    exit.finish(&cli)
}

/// C's `ltl_list` side effect (`main.c:1203-1228`): write the translated claims to
/// `_spin_nvr.tmp` in the CWD.
///
/// C does this DURING THE PARSE — `ltl_list` is called from the grammar (`spin.y:202`) —
/// and only when `s_trail || analyze || dumptab` (`main.c:1205-1207`), the three modes
/// that go on to re-read the file (`main.c:1164-1177`). Nothing removes it on a clean
/// run: `alldone` unlinks `out1` and the two `TMP_FILE`s and no more (`main.c:270-275`).
/// So `spin -a`/`-d`/`-t` on a model with an inline `ltl {}` LEAVES it behind — which is
/// what the port's own `pan.m` `// STATE … _spin_nvr.tmp:N` comments have been pointing
/// at all along (N2/PD-1).
///
/// `None` means C never reached `fopen`, so there must be NO file — not an empty one.
/// The port writes it after the claim lowering rather than during the parse, which is
/// unobservable: the only thing that can intervene is a `fatal()`, and that deletes the
/// file anyway ([`fatal_cleanup`]).
fn write_nvr(nvr: Option<String>) -> Result<(), ExitCode> {
    let Some(text) = nvr else { return Ok(()) };
    std::fs::write(LTL_CLAIMS, &text).map_err(|e| {
        // C's failure here is `fatal("cannot open tmp file %s", ltl_claims)`
        // (main.c:1211); use this crate's I/O-failure form, as the `pan.*` writes do,
        // rather than invent a `<file>:<line>` we do not have.
        eprintln!("spin: cannot write {LTL_CLAIMS}: {e}");
        ExitCode::FAILURE
    })
}

/// C's `tl_main` `Fatal` (`Src/tl_main.c:287-291`) as an exit path of its own:
///
/// ```c
/// void Fatal(char *s1, char *s2) { tl_non_fatal(s1, s2); exit(1); }
/// ```
///
/// `exit(1)`, directly — so unlike every other rejection in this driver it reaches
/// NEITHER `main.c`'s `fatal()` (which unlinks the six `pan.*`, `pan.pre` and
/// `_spin_nvr.tmp`, `main.c:1259-1273`) NOR `alldone` (which unlinks `pan.pre`,
/// `:270-272`). Whatever is on disk stays on disk: `pan.pre`, and the claims `ltl_list`
/// had already flushed into `_spin_nvr.tmp` before handing the failing one to `tl_main`.
fn claim_rejected(stdout: &str, nvr: Option<String>) -> Exit {
    // The partial file first — C wrote it before `tl_main` ever ran.
    if let Some(text) = nvr {
        let _ = std::fs::write(LTL_CLAIMS, text);
    }
    print!("{stdout}");
    Exit::Direct(ExitCode::FAILURE)
}

/// Print a generator/utility-path fatal to STDOUT the way C does. C emits its fatals with
/// `printf`, so the exact byte count matters: most `Error` renderings are one unterminated
/// line (`spin: <file>:<line>, Error: <msg>`), but an [`spin_pangen::Error::FatalVerbatim`]
/// payload is C's own multi-line block and ALREADY ends in the newline of its final
/// `printf` (`close_seq`, flow.c:207). Adding a second one would emit a trailing blank line
/// the oracle never prints — invisible to the corpus lanes, since no corpus model has a
/// misplaced label (E5-I review finding 8).
fn print_fatal(e: &spin_pangen::Error) {
    let s = e.to_string();
    if s.ends_with('\n') {
        print!("{s}");
    } else {
        println!("{s}");
    }
}

/// The file half of C's `fatal()` (main.c:1259-1273): after `non_fatal()` has printed it
/// unlinks `pan.b`/`pan.c`/`pan.h`/`pan.m`/`pan.t`/`pan.p` and `pan.pre`, and — unless
/// `-v` (`verbose&32`) — `_spin_nvr.tmp`, then `alldone(1)`. The six `pan.*` the port
/// never wrote, but the other two it does.
///
/// Split from [`print_fatal`] because the `-I` dispatch must print WITHOUT it: the fatals
/// the port raises there are ones C detects later, in `sched()`, which `-I` returns before
/// reaching (main.c:1183-1186) — so the oracle never calls `fatal()` on that path and
/// keeps its `pan.pre`. (That the port raises them at all under `-I` is a separate,
/// pre-existing divergence; see the Phase 6 report.)
fn fatal_cleanup(cli: &Cli) {
    let _ = std::fs::remove_file(OUT1);
    if cli.verbose & 32 == 0 {
        let _ = std::fs::remove_file(LTL_CLAIMS);
    }
}

/// `spin -I` (`inlineonly`): reprint every process from its flow graph — the source after
/// SPIN's parse-time rewrites (main.c:1182 `repro_src`). C returns 0 straight after, so a
/// successful dump always exits 0; a flow-graph fatal fires during the parse (before
/// `repro_src` is reached) and prints to stdout like the other pre-`sched` paths.
fn dispatch_repro(cli: &Cli, prog: &spin_ast::Program, file: &str) -> ExitCode {
    // `-v` (`verbose&32`) is accepted on this dispatch and no other (see
    // `Cli::unsupported`); it adds `check_sequence`'s `redundant skip` reports.
    match spin_pangen::repro_src(prog, file, cli.verbose) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            // No `fatal_cleanup`: see its doc — C's `-I` never reaches `fatal()`.
            print_fatal(&e);
            ExitCode::FAILURE
        }
    }
}

/// `spin -C` (chanaccess): the `ltl` echoes + a `chan_check` report per channel to stdout.
/// The `-g` bit (`verbose & 1`) forces the full report (C's `chan_check` `verbose&1`
/// short-circuit). No flow graph is built on this path, so it cannot fatal.
fn dispatch_caccess(cli: &Cli, prog: &spin_ast::Program, file: &str) -> ExitCode {
    print!("{}", spin_pangen::chanaccess(prog, file, cli.verbose));
    ExitCode::SUCCESS
}

/// `spin -d` (dumptab): the `ltl` echoes + `symdump` + `dumplabels` to stdout. A fatal
/// (e.g. an undefined-label `goto`) prints to stdout and exits 1, matching the oracle.
fn dispatch_dumptab(cli: &Cli, prog: &spin_ast::Program, file: &str) -> Exit {
    match spin_pangen::dumptab(prog, file) {
        Ok((out, nvr, nr_errs)) => {
            if let Err(code) = write_nvr(nvr) {
                return Exit::Alldone(code);
            }
            print!("{out}");
            // `sched.c:630`'s dumptab arm returns into `main`'s `alldone(nr_errs)`
            // (main.c:1196), exactly as `-a` does, so a parse-time `non_fatal` sets the
            // exit status here too.
            //
            // TRUNCATE, do not saturate. `alldone` ends in `exit(estatus)`
            // (main.c:283) and POSIX hands the waiter only the low 8 bits, so C's
            // observable status is `nr_errs % 256` — which is 0, not 255, at exactly
            // 256 errors. `.min(255)` agreed with that only when `nr_errs % 256 == 255`.
            Exit::Alldone(ExitCode::from(nr_errs as u8))
        }
        // `tl_main`'s `Fatal` is `exit(1)`, not `fatal()` — nothing is cleaned up.
        Err(spin_pangen::Error::ClaimRejected { stdout, nvr }) => claim_rejected(&stdout, nvr),
        Err(e) => {
            // C routes dumptab-path fatals through `printf` (stdout), like `-a`.
            print_fatal(&e);
            fatal_cleanup(cli);
            Exit::Alldone(ExitCode::FAILURE)
        }
    }
}

/// `spin -a` (`gensrc`): write the six `pan.*` files to the CWD and print `gen.txt`
/// (ltl echoes + parse/gensrc diagnostics) to stdout. A fatal → the message to stderr,
/// no artifacts (matching the oracle, which `unlink`s on `fatal`).
/// C's `alldone` compile-and-run driver (main.c:344-542) for `-run`/`-search`/`-x`: build
/// the verifier that `-a` just wrote, run it, then delete the six `pan.*` sources.
///
/// The command C assembles is one string handed to `system()`:
/// `"%s %s %s %s %s"` = `PreProc C_X pan_comptime "-o pan pan.c && ./pan" pan_runtime`
/// (main.c:453). It is split at `" && "` so the compile and the run are separate
/// `system()` calls, and the run is skipped when the compile fails (main.c:465-493).
///
/// `PreProc` starts as the cpp command and is turned into a COMPILER command at the
/// `recompile:` label (main.c:436-440): a command whose name contains `cpp` becomes plain
/// `gcc`, otherwise the `-E` is stripped in place. `C_X` is `-O` for `-run`/`-search`
/// (`buzzed == 2`) and empty for `-x`.
///
/// NOT ported, and refused rather than approximated: `-replay` (rejected by
/// `Cli::unsupported`), and the `-swarm`/`-biterate` iterative-refinement loop
/// (main.c:494-534), rejected by [`add_runtime`].
fn drive_verifier(cli: &mut Cli, has_accept: bool, has_ltl: bool) -> ExitCode {
    // The driver lives INSIDE `alldone` (main.c:344), so everything at the top of
    // `alldone` has already happened — in particular `unlink(out1)` at main.c:270-272.
    // The generated verifier can observe that: `spin -run` on a model whose `c_code`
    // stats `pan.pre` must not find one.
    alldone_files(cli);

    final_fiddle(cli, has_accept);

    // `recompile:` (main.c:435-440) rewrites the SAME `PreProc` string `-P` overrides,
    // so the compiler follows the preprocessor: `spin -P<cmd> -run` compiles with
    // `<cmd>` truncated at its `-E`, exactly as C does.
    let cc = cc_command(&cli.preproc());
    let c_x = if cli.buzzed == 2 { "-O" } else { "" };
    let compile = format!("{cc} {c_x}{} -o pan pan.c", cli.pan_comptime);
    let runit = format!("./pan{}", cli.pan_runtime);

    // main.c:470-472 — `if (has_ltl) { (void) unlink("_spin_nvr.tmp"); }`. This is the one
    // place a CLEAN run removes the claim scratch file: the verifier has been generated,
    // so nothing will re-read it.
    //
    // The `has_ltl` guard is NOT redundant. It is a global set by the grammar when this
    // model declared an `ltl` (`spin.y:203`, declared `pangen2.c:59`), so it says "a file
    // THIS run wrote" — an unconditional unlink would also delete a stale `_spin_nvr.tmp`
    // left in the CWD by an earlier `spin -a`, which C keeps.
    if has_ltl {
        let _ = std::fs::remove_file(LTL_CLAIMS);
    }

    // main.c:474-481 — make sure a failed compile cannot leave a stale binary that the
    // run step would then execute.
    if !cli.norecompile {
        let _ = std::fs::remove_file("./pan");
    }

    // `e_system(1, s)` (main.c:244-260) echoes the command under `-v`/`-w` and returns
    // `system()`'s status.
    let mut status = e_system(cli, &compile);
    if status == 0 {
        status = e_system(cli, &runit);
    }

    // `skipahead:` (main.c:535-541) — the generated sources are scratch; `./pan` stays.
    for f in ["pan.b", "pan.c", "pan.h", "pan.m", "pan.p", "pan.t"] {
        let _ = std::fs::remove_file(f);
    }
    ExitCode::from(status as u8)
}

/// C's `e_system(1, s)` (main.c:244-260): echo the command under `-v`/`-w`, suppress the
/// call itself under `-w` alone, and return the child's status.
fn e_system(cli: &Cli, cmd: &str) -> i32 {
    use std::process::Command;
    if cli.verbose & (32 | 64) != 0 {
        // C's counter is a `static int count = 1` shared by every call in the process.
        static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        println!("cmd{n:02}: {cmd}");
    }
    if cli.verbose & 64 != 0 {
        return 0;
    }
    Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .status()
        .map_or(1, |s| s.code().unwrap_or(1))
}

fn dispatch_generate(cli: &Cli, prog: &spin_ast::Program, file: &str) -> Exit {
    match spin_pangen::generate_with_opts(prog, file, &cli.gen_opts()) {
        Ok(pan) => {
            use std::io::Write;
            // `ltl_list` (main.c:1203-1228) — see `write_nvr`. The text is a by-product
            // of the claim lowering `generate_with_opts` just did, so it costs nothing.
            // `has_ltl_written` is C's `has_ltl` global (spin.y:203): the model declared
            // an `ltl`, so `ltl_list` opened the file and `-run` may unlink it.
            let has_ltl_written = pan.nvr_text.is_some();
            if let Err(code) = write_nvr(pan.nvr_text) {
                return Exit::Alldone(code);
            }
            // C's `Cfile[].nm[separate]` (pangen2.c:197-205): `pan.{c,h,t,m,b}` for the
            // default (`separate==0`), `pan_s.*` for `-S1` (model side), `pan_t.*` for
            // `-S2` (claim side). `pan.p` (the BFS_PAR template) is invariant.
            let suffix: &str = match cli.separate {
                1 => "_s",
                2 => "_t",
                _ => "",
            };
            for (stem, ext, bytes) in [
                ("pan", "c", &pan.pan_c),
                ("pan", "h", &pan.pan_h),
                ("pan", "t", &pan.pan_t),
                ("pan", "m", &pan.pan_m),
                ("pan", "b", &pan.pan_b),
            ] {
                let name = format!("{stem}{suffix}.{ext}");
                if let Err(e) = std::fs::write(&name, bytes) {
                    eprintln!("spin: cannot write {name}: {e}");
                    return Exit::Alldone(ExitCode::FAILURE);
                }
            }
            if let Err(e) = std::fs::write("pan.p", &pan.pan_p) {
                eprintln!("spin: cannot write pan.p: {e}");
                return Exit::Alldone(ExitCode::FAILURE);
            }
            // gen.txt is C's captured stdout (ltl echoes, multi-claim block, diagnostics).
            std::io::stdout().write_all(&pan.gen_txt).ok();
            // `-run`/`-search`/`-x`: `alldone` compiles and runs the verifier it just
            // wrote (main.c:344-542). Guarded on `!estatus` there, so a non-zero
            // `nr_errs` skips it.
            if cli.buzzed != 0 && pan.nr_errs == 0 {
                return Exit::Direct(drive_verifier(
                    &mut cli.clone(),
                    pan.has_accept,
                    has_ltl_written,
                ));
            }
            // `sched()` returns straight after `gensrc()` (sched.c:653) into
            // `alldone(nr_errs)` (main.c:1196), so `spin -a` exits with the `non_fatal`
            // COUNT — a model can carry a diagnostic and still write all six pan.*.
            // Truncating, not saturating: see the `-d` arm above.
            Exit::Alldone(ExitCode::from(pan.nr_errs as u8))
        }
        // `tl_main`'s `Fatal` is `exit(1)`, not `fatal()` — nothing is cleaned up, and
        // the partial `_spin_nvr.tmp` C had already flushed stays on disk.
        Err(spin_pangen::Error::ClaimRejected { stdout, nvr }) => claim_rejected(&stdout, nvr),
        Err(e) => {
            // C's `fatal`/`non_fatal` print to STDOUT via `printf` (main.c:1235), not
            // stderr — and `unlink` the artifacts (the port simply never wrote them).
            print_fatal(&e);
            fatal_cleanup(cli);
            Exit::Alldone(ExitCode::FAILURE)
        }
    }
}

/// The default random simulation (`spin -n<seed> -u<cutoff>`) or `-t`/`-k` trail replay,
/// writing the produced stdout bytes. The seed defaults to the wall clock (C's
/// `T = time(0)`, main.c:888) when `-n` is absent — so only `-n<seed>` is deterministic.
fn dispatch_simulate(cli: &Cli, prog: &spin_ast::Program, file: &str) -> Exit {
    use std::io::Write;
    // `-t`/`-k` is inside `ltl_list`'s guard (`s_trail`, main.c:1205) but is the one mode
    // there that neither generates nor dumps, so it is the one place the driver has to ask
    // for the claim text on its own. A plain random simulation is OUTSIDE the guard: C
    // echoes the formula and never translates it.
    if cli.s_trail {
        match spin_pangen::nvr_text(prog, file) {
            Ok(nvr) => {
                if let Err(code) = write_nvr(nvr) {
                    return Exit::Alldone(code);
                }
            }
            Err(spin_pangen::Error::ClaimRejected { stdout, nvr }) => {
                return claim_rejected(&stdout, nvr)
            }
            Err(e) => {
                print_fatal(&e);
                fatal_cleanup(cli);
                return Exit::Alldone(ExitCode::FAILURE);
            }
        }
    }
    let seed = cli.seed.unwrap_or_else(now_seed) as u32;
    let (bytes, status) =
        spin_sim::simulate_with_status(prog, seed, cli.cutoff, file, &cli.sim_opts());
    std::io::stdout().write_all(&bytes).ok();
    // C ends the simulation path with `alldone(nr_errs)` (main.c:1196) — the exit status
    // is the COUNT of `non_fatal`s, not a boolean, except on the `wrapup(1)`/`fatal()`
    // paths that pin it at 1. `exit()` keeps only the low byte, like C.
    Exit::Alldone(ExitCode::from(status as u8))
}

/// `-F file`: read the LTL formula from the file's first line (`main.c:1063`, a
/// `getline`). The trailing newline is kept (C's `getline` includes the delimiter);
/// `translate_f` folds it to a space in `uform`, so the `/* … */` echo matches the
/// oracle's trailing-space form. `None` means the file couldn't be opened.
fn read_ltl_first_line(path: &str) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;
    Some(match content.find('\n') {
        Some(i) => content[..=i].to_string(),
        None => content,
    })
}

/// `spin -pp` (main.c:939-942): pretty-print the ProMeLa source read from **stdin**
/// (the C `pretty_print()` drives `lex()` on the default `yyin`) to stdout, then
/// `alldone(0)`. Delegates to the existing `spin_pp` port of `reprosrc.c`. A lex
/// error routes through C's `fatal()`→`non_fatal()`, which also prints (to stdout,
/// via `printf`) and then `alldone(1)` — so both the pretty-printed prefix and the
/// error line are on stdout, and the exit code is 1.
fn pretty_print_stdin() -> ExitCode {
    use std::io::{Read, Write};
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("spin: cannot read stdin");
        return ExitCode::FAILURE;
    }
    let (out, had_error) = spin_pp::pretty_print_status(&input);
    std::io::stdout().write_all(out.as_bytes()).ok();
    if had_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Claim injection for `-f`/`-F`/`-N` WITH a model file (`main.c:1078-1100`): build
/// `<model>.nvr` = `#include "<model>"` followed by the never claim (the translated
/// `-f`/`-F` formula, or `#include "<nvrfile>"` for `-N`), then run `cpp` on THAT so
/// the model + claim are spliced with the exact `#line` markers C produces —
/// `src_file0` = the model, `src_file1` = `<model>.nvr`, and the claim's line numbers
/// shifted by the `#include`. Returns the preprocessed source, or `Err(exit code)`
/// after printing the tl error banner (bad formula) / cpp error, mirroring C's
/// `tl_out = fd; tl_main(...)` fatal-to-stdout + `alldone(1)`.
///
/// Step ORDER matches C exactly (`main.c:1081-1093`): the `#include "<model>"` line is
/// written FIRST, then the formula is translated. So a tl error (`Fatal → exit(1)`,
/// `tl_main.c:287`) fires BEFORE `preprocess`'s temp unlink and leaves the `.nvr`
/// behind with just the include line — as C does.
///
/// Residuals inherited from E1 (pre-existing, NOT introduced here; byte-exactness holds
/// for ABSOLUTE-path invocations, as the corpus/harness use):
///  - A RELATIVE `<model>` makes the lexer's `#line` canonicalization diverge from the
///    oracle's relative `src_file` strings (documented E1 residual; the removed `.nvr`
///    then canonicalizes inconsistently, mixing relative/absolute).
///  - A formula referencing an UNDECLARED proposition: the oracle `fatal`s
///    ("undeclared variable"); the port has no undeclared-variable detection (a general
///    pre-existing semantic gap) and generates output. Define props via `#define`.
fn build_injected_source(cli: &mut Cli, file: &str) -> Result<(), ExitCode> {
    // -F: read the formula from the file's first line (getline, main.c:1063).
    if let Some(path) = cli.ltl_file.clone() {
        match read_ltl_first_line(&path) {
            Some(f) => cli.add_ltl = Some(f),
            None => {
                println!("spin: cannot open {path}");
                return Err(ExitCode::FAILURE);
            }
        }
    }
    // C opens the .nvr and writes `#include "<model>"` (main.c:1086) BEFORE running
    // tl_main, so the include line is committed to disk first.
    let nvr_path = format!("{file}.nvr");
    if std::fs::write(&nvr_path, format!("#include \"{file}\"\n")).is_err() {
        println!("spin: cannot create tmp file {nvr_path}");
        return Err(ExitCode::FAILURE);
    }
    // The trailer appended to the include line: the translated claim (`-f`/`-F`), or a
    // second `#include` of the never file (`-N`, main.c:1095).
    let trailer = if let Some(formula) = cli.add_ltl.clone() {
        let r = spin_ltl::translate_f(&formula);
        if r.errs != 0 {
            // C's tl `Fatal` routes the banner via printf → stdout and exits BEFORE the
            // temp unlink, so the `.nvr` (just the include line) is left behind.
            print!("{}", r.text);
            return Err(ExitCode::FAILURE);
        }
        r.text
    } else if let Some(nvrfile) = cli.nvr_file.clone() {
        format!("#include \"{nvrfile}\"\n")
    } else {
        String::new()
    };
    if !trailer.is_empty() {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&nvr_path) {
            let _ = f.write_all(trailer.as_bytes());
        }
    }
    // `preprocess(out2, out1, 1)` (main.c:1093/:1097): `a_tmp` is set, so the `.nvr` is
    // unlinked after cpp runs on either arm, and the failure message names it (its name
    // is already baked into pan.*'s `src_file1`).
    preprocess(cli, &nvr_path, true)
}

/// C's default seed `T = (int) time(0)` (main.c:888) when `-n` is absent.
fn now_seed() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
