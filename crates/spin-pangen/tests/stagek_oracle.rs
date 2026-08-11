//! Stage-K synthetic-oracle differential tests.
//!
//! Each Stage-K feature (§3 of `plans/REMAINING-WORK-PLAN.md`) is a *no-corpus*
//! gap: reachable by valid `spin -a` input, but no corpus model exercises it. To
//! prove a port GENERALIZES (four-pillars "no hacks") we run the frozen oracle
//! (`Src/spin -a`) on hand-written probes and diff every compilable artifact
//! (`pan.{c,h,t,m,b,p}`) against `spin_pangen::generate`. This is the permanent
//! regression net for those features, complementing the 78-model corpus gate.
//!
//! Skips gracefully when the oracle binary is absent (like `corpus_gen` skips
//! without goldens). `gen.txt` is NOT compared: the probes are non-LTL, so the
//! oracle writes no stdout, while the dumper always emits an (empty) echo — a
//! harness artifact, not a semantic diff.

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn root() -> String {
    {
        // Normalized, so the path handed to `preprocess` is the SAME one the oracle was
        // invoked with. cpp echoes it verbatim into its `#` line markers and the port now
        // keeps it verbatim (as C's `Fname` does), so a `..`-carrying root would put
        // `crates/spin-pangen/../../Examples/x.pml` into pan.c's `S_F_MAP` and every
        // `file:line` the goldens pin.
        let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
        std::fs::canonicalize(&raw)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(raw)
    }
}

/// Process-wide unique sequence for temp-dir names. `cargo test` runs the tests in one
/// binary on parallel THREADS (same pid), and probe names (`"basic"`, `"nested"`) are
/// reused across features, so keying the scratch dir on `pid + name` alone races: two
/// tests clobber each other's model / oracle output. A per-call counter makes it unique.
static RUN_SEQ: AtomicUsize = AtomicUsize::new(0);

const ARTIFACTS: [&str; 6] = ["pan.c", "pan.h", "pan.t", "pan.m", "pan.b", "pan.p"];

/// The six compilable artifacts (`ARTIFACTS` order).
type Artifacts = [Vec<u8>; 6];

/// Run `Src/spin -a` on `src` (oracle) and `spin_pangen::generate` (spin-rs),
/// returning each side's six artifacts in `ARTIFACTS` order. `Err("no oracle")`
/// when the oracle binary is absent (skip).
fn run_both(name: &str, src: &str) -> Result<(Artifacts, Artifacts), String> {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        return Err("no oracle".into());
    }
    let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp =
        std::env::temp_dir().join(format!("spinrs-stagek-{}-{seq}-{name}", std::process::id()));
    let odir = tmp.join("oracle");
    std::fs::create_dir_all(&odir).map_err(|e| e.to_string())?;
    let model = tmp.join(format!("{name}.pml"));
    std::fs::write(&model, src).map_err(|e| e.to_string())?;
    // ABSOLUTE model path (plans §0 footgun: a relative path from the scratch CWD
    // makes the oracle silently emit garbage).
    let abs = std::fs::canonicalize(&model).map_err(|e| e.to_string())?;

    // Oracle side (nonzero exit is fine as long as the artifacts are written).
    Command::new(&oracle)
        .current_dir(&odir)
        .arg("-a")
        .arg(&abs)
        .output()
        .map_err(|e| e.to_string())?;
    let oracle_arts = ARTIFACTS.map(|n| std::fs::read(odir.join(n)).unwrap_or_default());

    // Rust side.
    let pre = spin_lexer::preprocess(&abs, &[]).map_err(|e| format!("preprocess: {e}"))?;
    let prog = spin_parser::parse_program(&pre).map_err(|e| format!("parse: {e:?}"))?;
    let pan = spin_pangen::generate(&prog, &abs.to_string_lossy())
        .map_err(|e| format!("generate: {e}"))?;
    let rust_arts = [
        pan.pan_c, pan.pan_h, pan.pan_t, pan.pan_m, pan.pan_b, pan.pan_p,
    ];

    let _ = std::fs::remove_dir_all(&tmp);
    Ok((oracle_arts, rust_arts))
}

/// Assert each probe is byte-exact on BOTH the six compilable artifacts AND `gen.txt`
/// — the oracle's stdout (its `spin -a` diagnostics + `ltl` echoes) vs the port's
/// `pan.gen_txt`. For the M7.5d diagnostics (else+i/o, empty inline, c_state array-
/// init, c_expr side-effects), which land in gen.txt while pan.* stays byte-exact.
/// The M7.5d diagnostics all `printf` to stdout (never stderr), so the captured
/// stdout equals the `2>&1` gen.txt the corpus goldens use.
fn assert_gen_txt(feature: &str, cases: &[(&str, &str)]) {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        eprintln!("stagek {feature}: SKIPPED (no Src/spin oracle)");
        return;
    }
    for (name, src) in cases {
        let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp =
            std::env::temp_dir().join(format!("spinrs-stagek-{}-{seq}-{name}", std::process::id()));
        let odir = tmp.join("oracle");
        std::fs::create_dir_all(&odir).unwrap();
        let model = tmp.join(format!("{name}.pml"));
        std::fs::write(&model, src).unwrap();
        let abs = std::fs::canonicalize(&model).unwrap();

        let out = Command::new(&oracle)
            .current_dir(&odir)
            .arg("-a")
            .arg(&abs)
            .output()
            .unwrap();
        let oracle_gen = out.stdout;
        let oracle_arts = ARTIFACTS.map(|n| std::fs::read(odir.join(n)).unwrap_or_default());

        let pre = spin_lexer::preprocess(&abs, &[]).expect("preprocess");
        let prog = spin_parser::parse_program(&pre).expect("parse");
        let pan = spin_pangen::generate(&prog, &abs.to_string_lossy()).expect("generate");
        let rust_arts = [
            &pan.pan_c, &pan.pan_h, &pan.pan_t, &pan.pan_m, &pan.pan_b, &pan.pan_p,
        ];
        for (n, (o, r)) in ARTIFACTS.iter().zip(oracle_arts.iter().zip(rust_arts)) {
            assert!(
                o == r,
                "{feature}/{name}: pan artifact {n} differs from oracle"
            );
        }
        assert!(
            oracle_gen == pan.gen_txt,
            "{feature}/{name}: gen.txt differs\n oracle: {:?}\n port:   {:?}",
            String::from_utf8_lossy(&oracle_gen),
            String::from_utf8_lossy(&pan.gen_txt),
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }
    eprintln!(
        "stagek {feature}: {} probes byte-exact (pan.* + gen.txt) vs oracle",
        cases.len()
    );
}

/// Like [`assert_gen_txt`] but for the Tier-5 flag paths: runs the oracle with EXTRA
/// flags (`oracle_args`, e.g. `["-o4"]`) and the port via
/// `spin_pangen::generate_with_opts(.., opts)`. Diffs the six pan.* artifacts AND
/// gen.txt byte-exact, so a flag that changes stdout diagnostics is covered too.
fn assert_gen_txt_opts(
    feature: &str,
    oracle_args: &[&str],
    opts: &spin_pangen::GenOpts,
    cases: &[(&str, &str)],
) {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        eprintln!("stagek {feature}: SKIPPED (no Src/spin oracle)");
        return;
    }
    for (name, src) in cases {
        let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp =
            std::env::temp_dir().join(format!("spinrs-stagek-{}-{seq}-{name}", std::process::id()));
        let odir = tmp.join("oracle");
        std::fs::create_dir_all(&odir).unwrap();
        let model = tmp.join(format!("{name}.pml"));
        std::fs::write(&model, src).unwrap();
        let abs = std::fs::canonicalize(&model).unwrap();

        let out = Command::new(&oracle)
            .current_dir(&odir)
            .arg("-a")
            .args(oracle_args)
            .arg(&abs)
            .output()
            .unwrap();
        let oracle_gen = out.stdout;
        let oracle_arts = ARTIFACTS.map(|n| std::fs::read(odir.join(n)).unwrap_or_default());

        let pre = spin_lexer::preprocess(&abs, &[]).expect("preprocess");
        let prog = spin_parser::parse_program(&pre).expect("parse");
        let pan = spin_pangen::generate_with_opts(&prog, &abs.to_string_lossy(), opts)
            .expect("generate_with_opts");
        let rust_arts = [
            &pan.pan_c, &pan.pan_h, &pan.pan_t, &pan.pan_m, &pan.pan_b, &pan.pan_p,
        ];
        for (n, (o, r)) in ARTIFACTS.iter().zip(oracle_arts.iter().zip(rust_arts)) {
            assert!(
                o == r,
                "{feature}/{name}: pan artifact {n} differs from oracle"
            );
        }
        assert!(
            oracle_gen == pan.gen_txt,
            "{feature}/{name}: gen.txt differs\n oracle: {:?}\n port:   {:?}",
            String::from_utf8_lossy(&oracle_gen),
            String::from_utf8_lossy(&pan.gen_txt),
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }
    eprintln!(
        "stagek {feature}: {} probes byte-exact (pan.* + gen.txt) vs oracle",
        cases.len()
    );
}

/// Tier-5 T5.1 separate compilation (`-S1`/`-S2`). Runs the oracle with `-a -S{sep}`
/// (which writes the `pan_s.*` model-side column for `-S1` / `pan_t.*` claim-side for
/// `-S2`, `Cfile[i].nm[separate]`, pangen2.c:197-205) and the port via
/// `generate_with_opts(separate=sep)`. Diffs the five column files + `pan.p` byte-exact.
fn assert_separate(feature: &str, sep: u8, cases: &[(&str, &str)]) {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        eprintln!("stagek {feature}: SKIPPED (no Src/spin oracle)");
        return;
    }
    let stem = match sep {
        1 => "pan_s",
        2 => "pan_t",
        _ => "pan",
    };
    // The five column files (`.c/.h/.t/.m/.b`) + the model-invariant `pan.p`.
    let cols = ["c", "h", "t", "m", "b"];
    let opts = spin_pangen::GenOpts {
        separate: sep,
        ..spin_pangen::GenOpts::default()
    };
    for (name, src) in cases {
        let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp =
            std::env::temp_dir().join(format!("spinrs-sep-{}-{seq}-{name}", std::process::id()));
        let odir = tmp.join("oracle");
        std::fs::create_dir_all(&odir).unwrap();
        let model = tmp.join(format!("{name}.pml"));
        std::fs::write(&model, src).unwrap();
        let abs = std::fs::canonicalize(&model).unwrap();

        let out = Command::new(&oracle)
            .current_dir(&odir)
            .arg("-a")
            .arg(format!("-S{sep}"))
            .arg(&abs)
            .output()
            .unwrap();
        // The oracle's stdout is the `gen.txt` captured artifact (the `-S2` `has_remote`
        // warning, pangen2.c:326, lands here — so diff it too, not just the columns).
        let oracle_gen = out.stdout;
        // Oracle: the five column files + pan.p.
        let mut oracle_arts: Vec<Vec<u8>> = cols
            .iter()
            .map(|c| std::fs::read(odir.join(format!("{stem}.{c}"))).unwrap_or_default())
            .collect();
        oracle_arts.push(std::fs::read(odir.join("pan.p")).unwrap_or_default());

        let pre = spin_lexer::preprocess(&abs, &[]).expect("preprocess");
        let prog = spin_parser::parse_program(&pre).expect("parse");
        let pan = spin_pangen::generate_with_opts(&prog, &abs.to_string_lossy(), &opts)
            .expect("generate_with_opts");
        let rust_arts = [
            &pan.pan_c, &pan.pan_h, &pan.pan_t, &pan.pan_m, &pan.pan_b, &pan.pan_p,
        ];
        let labels = [
            format!("{stem}.c"),
            format!("{stem}.h"),
            format!("{stem}.t"),
            format!("{stem}.m"),
            format!("{stem}.b"),
            "pan.p".to_string(),
        ];
        for (lbl, (o, r)) in labels.iter().zip(oracle_arts.iter().zip(rust_arts)) {
            assert!(
                o == r,
                "{feature}/{name}: {lbl} differs from oracle (-S{sep})"
            );
        }
        assert!(
            oracle_gen == pan.gen_txt,
            "{feature}/{name}: gen.txt differs (-S{sep})\n oracle: {:?}\n port:   {:?}",
            String::from_utf8_lossy(&oracle_gen),
            String::from_utf8_lossy(&pan.gen_txt),
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }
    eprintln!(
        "stagek {feature}: {} probes byte-exact ({stem}.* + pan.p + gen.txt) vs oracle -S{sep}",
        cases.len()
    );
}

/// Like [`run_both`] but for INVALID input (M7.5c): instead of diffing artifacts,
/// report whether each side REJECTS the model. Returns `(oracle_rejected,
/// port_error)`: `oracle_rejected` is true when the oracle wrote no `pan.c` (it
/// `fatal`ed / aborted), and `port_error` is `Some(msg)` when the port's
/// parse/generate errored (`None` when it produced pan.c). `Err("no oracle")` to
/// skip.
fn run_reject(name: &str, src: &str) -> Result<(bool, Option<String>), String> {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        return Err("no oracle".into());
    }
    let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp =
        std::env::temp_dir().join(format!("spinrs-stagek-{}-{seq}-{name}", std::process::id()));
    let odir = tmp.join("oracle");
    std::fs::create_dir_all(&odir).map_err(|e| e.to_string())?;
    let model = tmp.join(format!("{name}.pml"));
    std::fs::write(&model, src).map_err(|e| e.to_string())?;
    let abs = std::fs::canonicalize(&model).map_err(|e| e.to_string())?;

    // Oracle: run, then check whether pan.c was written (absent => it fataled).
    Command::new(&oracle)
        .current_dir(&odir)
        .arg("-a")
        .arg(&abs)
        .output()
        .map_err(|e| e.to_string())?;
    let oracle_rejected = !odir.join("pan.c").exists();

    // Port: parse + generate, capturing any error (a fatal => rejected).
    let port_error = (|| -> Result<(), String> {
        let pre = spin_lexer::preprocess(&abs, &[]).map_err(|e| format!("preprocess: {e}"))?;
        let prog = spin_parser::parse_program(&pre).map_err(|e| format!("parse: {e}"))?;
        spin_pangen::generate(&prog, &abs.to_string_lossy()).map_err(|e| format!("{e}"))?;
        Ok(())
    })()
    .err();

    let _ = std::fs::remove_dir_all(&tmp);
    Ok((oracle_rejected, port_error))
}

/// Like [`run_reject`] but capture the oracle's fatal STDOUT and the port's rendered
/// fatal (its `Error` `Display`), for a byte-level reject-TEXT comparison (B6): the port
/// must reproduce C's `spin: <file>:<line>, Error: <msg>` prefix (or W18 verbatim block),
/// not just reject. Returns `(oracle_stdout, port_display)`; `port_display` is `None` when
/// the port accepted. `Err("no oracle")` to skip.
fn run_reject_text(name: &str, src: &str) -> Result<(String, Option<String>), String> {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        return Err("no oracle".into());
    }
    let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!(
        "spinrs-stagekt-{}-{seq}-{name}",
        std::process::id()
    ));
    let odir = tmp.join("oracle");
    std::fs::create_dir_all(&odir).map_err(|e| e.to_string())?;
    let model = tmp.join(format!("{name}.pml"));
    std::fs::write(&model, src).map_err(|e| e.to_string())?;
    let abs = std::fs::canonicalize(&model).map_err(|e| e.to_string())?;

    let out = Command::new(&oracle)
        .current_dir(&odir)
        .arg("-a")
        .arg(&abs)
        .output()
        .map_err(|e| e.to_string())?;
    // C prints fatals via `printf` (stdout); the misplaced-label W18 block too.
    let oracle_stdout = String::from_utf8_lossy(&out.stdout).into_owned();

    let port_display = (|| -> Result<(), String> {
        let pre = spin_lexer::preprocess(&abs, &[]).map_err(|e| format!("preprocess: {e}"))?;
        let prog = spin_parser::parse_program(&pre)?;
        spin_pangen::generate(&prog, &abs.to_string_lossy()).map_err(|e| format!("{e}"))?;
        Ok(())
    })()
    .err();

    let _ = std::fs::remove_dir_all(&tmp);
    Ok((oracle_stdout, port_display))
}

/// Assert the port's rendered fatal matches the oracle's byte-for-byte (modulo the exact
/// count of trailing newlines — C's `fatal` always appends one after the message, so the
/// port's `Display` equals the oracle stdout once both are right-trimmed of `\n`). Gates
/// the `spin: <file>:<line>, Error: <msg>` prefix (B6) and the goto/active/recv fatals
/// (C1/C3/C5) end-to-end. Skips without the oracle.
fn assert_reject_text(feature: &str, cases: &[(&str, &str)]) {
    let mut skipped = false;
    for (name, src) in cases {
        match run_reject_text(name, src) {
            Ok((oracle_stdout, port_display)) => {
                let port = port_display.unwrap_or_else(|| {
                    panic!("{feature}/{name}: port ACCEPTED invalid input the oracle rejects")
                });
                let o = oracle_stdout.trim_end_matches('\n');
                let p = port.trim_end_matches('\n');
                assert_eq!(
                    o, p,
                    "{feature}/{name}: reject text differs\n oracle: {o:?}\n port  : {p:?}"
                );
            }
            Err(e) if e == "no oracle" => skipped = true,
            Err(e) => panic!("{feature}/{name}: {e}"),
        }
    }
    if skipped {
        eprintln!("stagek {feature}: SKIPPED (no Src/spin oracle)");
    } else {
        eprintln!(
            "stagek {feature}: {} probes reject byte-exact (file:line + msg)",
            cases.len()
        );
    }
}

/// Assert every case is REJECTED by BOTH the oracle (no pan.c) and the port (a
/// parse/generate error whose message contains `expect`). Skips without the oracle.
fn assert_rejects(feature: &str, cases: &[(&str, &str, &str)]) {
    let mut skipped = false;
    for (name, src, expect) in cases {
        match run_reject(name, src) {
            Ok((oracle_rejected, port_error)) => {
                assert!(
                    oracle_rejected,
                    "{feature}/{name}: oracle should reject (fatal) but emitted pan.c"
                );
                let msg = port_error.unwrap_or_else(|| {
                    panic!("{feature}/{name}: port ACCEPTED invalid input (emitted pan.c); the oracle rejects it")
                });
                assert!(
                    msg.contains(expect),
                    "{feature}/{name}: port error {msg:?} should mention {expect:?}"
                );
            }
            Err(e) if e == "no oracle" => skipped = true,
            Err(e) => panic!("{feature}/{name}: {e}"),
        }
    }
    if skipped {
        eprintln!("stagek {feature}: SKIPPED (no Src/spin oracle)");
    } else {
        eprintln!(
            "stagek {feature}: {} probes reject (oracle-faithful fatal)",
            cases.len()
        );
    }
}

/// Diff `pan.{c,h,t,m,b,p}` oracle-vs-spin-rs. `Ok(vec![])` = byte-exact;
/// `Ok(diffs)` = the differing files; `Err("no oracle")` = skip.
fn diff_oracle(name: &str, src: &str) -> Result<Vec<String>, String> {
    let (oracle, rust) = run_both(name, src)?;
    let diffs = ARTIFACTS
        .iter()
        .zip(oracle.iter().zip(rust.iter()))
        .filter(|(_, (o, r))| o != r)
        .map(|(n, _)| n.to_string())
        .collect();
    Ok(diffs)
}

/// Assert every probe is byte-exact against the oracle (or skip if no oracle).
fn assert_all(feature: &str, cases: &[(&str, &str)]) {
    let mut skipped = false;
    for (name, src) in cases {
        match diff_oracle(name, src) {
            Ok(diffs) => assert!(
                diffs.is_empty(),
                "{feature}/{name}: spin-rs differs from oracle on {diffs:?}"
            ),
            Err(e) if e == "no oracle" => skipped = true,
            Err(e) => panic!("{feature}/{name}: {e}"),
        }
    }
    if skipped {
        eprintln!("stagek {feature}: SKIPPED (no Src/spin oracle)");
    } else {
        eprintln!(
            "stagek {feature}: {} probes byte-exact vs oracle",
            cases.len()
        );
    }
}

/// §3.4 `unless` — the `put_escp` escape-clause + FSM escape edges. C only accepts
/// `unless` when the normal body ends in `}` (a `{...}` block / `atomic`), because
/// automatic-semicolon-insertion breaks any other statement-ender before `unless`.
#[test]
fn unless_matches_oracle() {
    assert_all(
        "unless",
        &[
            // single-statement block normal body
            (
                "blk",
                "active proctype P() {\n  byte x;\n  { x = 3 }\n  unless\n  { x == 5 -> x = 10 }\n}\n",
            ),
            // multi-statement normal + multi-statement escape (merge chain)
            (
                "multi",
                "active proctype P() {\n  byte x; byte y;\n  { x = 1; y = 2; x = 3 }\n  unless\n  { x == 5 -> y = 9; x = 10 }\n}\n",
            ),
            // do-loop normal body (branch inside the escape scope)
            (
                "doloop",
                "active proctype P() {\n  byte x;\n  { do :: x < 3 -> x++ :: else -> break od }\n  unless\n  { x == 2 -> x = 10 }\n}\n",
            ),
            // atomic normal body (escape attaches to every atomic stmt)
            (
                "atomic",
                "active proctype P() {\n  byte x;\n  { atomic { x = 1; x = 2 } }\n  unless\n  { x == 9 -> x = 10 }\n}\n",
            ),
            // nested unless (an element carries two escapes)
            (
                "nest",
                "active proctype P() {\n  byte x;\n  { { x = 1 } unless { x==7 -> x=8 } }\n  unless\n  { x == 5 -> x = 10 }\n}\n",
            ),
            // unless as one option inside a do-loop
            (
                "inopt",
                "active proctype P() {\n  byte x;\n  do\n  :: { x = 1 } unless { x == 4 -> x = 8 }\n  :: else -> break\n  od\n}\n",
            ),
            // global var in the normal body (no merge; escape reads a global)
            (
                "glob",
                "byte g;\nactive proctype P() {\n  { g = 1 }\n  unless\n  { g == 5 -> g = 10 }\n}\n",
            ),
        ],
    );
}

/// §3.2 random receive statement — the `Q_has` queue scan. `ch??x` (destructive,
/// C `now->val`=1) scans for a matching message and receives it via `qrecv(ch,
/// XX-1, …)`; `ch??<x>` (non-destructive poll, val 3) keeps it. The undo restores
/// `XX` (destructive only) and re-enqueues at that slot.
#[test]
fn random_recv_matches_oracle() {
    assert_all(
        "random_recv",
        &[
            // destructive `??` (val 1): store / const-match / two-field / sink / mixed / eval
            ("store", "chan c=[2] of {byte}; active proctype P(){byte x; c!1;c!2; c??x}\n"),
            ("const", "chan c=[2] of {byte}; active proctype P(){c!1;c!2; c??2}\n"),
            ("two", "chan c=[2] of {byte,byte}; active proctype P(){byte a;byte b; c!1,2; c??a,b}\n"),
            ("sink", "chan c=[2] of {byte,byte}; active proctype P(){byte x; c!1,2; c??_,x}\n"),
            ("sink2", "chan c=[2] of {byte,byte,byte}; active proctype P(){byte x; c!1,2,3; c??_,x,_}\n"),
            ("mixed", "chan c=[2] of {byte,byte}; active proctype P(){byte x; c!1,2; c??x,2}\n"),
            ("eval", "chan c=[2] of {byte}; active proctype P(){byte v=2; c!2; c??eval(v)}\n"),
            // non-destructive random poll (`??<…>`, val 3)
            ("poll_store", "chan c=[2] of {byte}; active proctype P(){byte x; c!1; c??<x>}\n"),
            ("poll_two", "chan c=[2] of {byte,byte}; active proctype P(){byte a;byte b; c!1,2; c??<a,b>}\n"),
            ("poll_sink", "chan c=[2] of {byte,byte}; active proctype P(){byte x; c!1,2; c??<_,x>}\n"),
            // random recv driving a do-loop guard, with an assert after
            ("in_loop", "chan c=[3] of {byte}; active proctype P(){byte x; c!1;c!2;c!3; do :: c??x -> assert(x<9) :: empty(c) -> break od}\n"),
        ],
    );
}

/// §3.4-tail shape 4 (M7.5f-F1): a `d_step` that CONTAINS an `unless` as its body's
/// FIRST element (`d_step { {…} unless … }`). C's `putcode` (dstep.c:213) warns
/// "'unless' inside d_step - ignored" and tail-recurses into the unless's NORMAL
/// sequence only — the escape cannot preempt inside an indivisible step. Byte-exact.
#[test]
fn dstep_contains_unless_matches_oracle() {
    assert_all(
        "dstep_contains_unless",
        &[
            // canonical: the unless is the whole d_step body
            (
                "first",
                "active proctype P() { byte x; d_step { { x = 1 } unless { x == 5 -> x = 10 } } }\n",
            ),
            // followed by another d_step statement (unless still the body's frst)
            (
                "then",
                "active proctype P() { byte x; d_step { { x = 1 } unless { x == 2 -> x = 3 }; x = 4 } }\n",
            ),
            // multi-statement normal body inside the ignored unless
            (
                "multi",
                "active proctype P() { byte x; byte y; d_step { { x = 1; y = 2 } unless { x == 5 -> y = 9 } } }\n",
            ),
        ],
    );
}

/// M7.5f-F4 regression: a `d_step { {block} }` (M2 shape) whose exit successor is
/// ALREADY emitted (DONE2) by a sibling branch. C's `putCode` emits the inner block's
/// last as a BARE `goto` via the `next` param (the block-last has `e->nxt == NULL`,
/// dstep.c:416), then a `; goto` for the block wrapper (dstep.c:390). The port's
/// `loose_ends` pre-wires the nested last's `nxt` (for the sim/atomic settr), so
/// `put_code`'s `nested`-recursion suppresses the `;` check at that last element to match.
/// The un-steered §6.B fuzzer surfaced this latent d_step-block bug (RNG shift).
#[test]
fn dstep_block_done2_successor_matches_oracle() {
    assert_all(
        "dstep_block_done2",
        &[(
            "conv",
            "int g0[3];\n\
             active proctype P0() { RL0: skip }\n\
             active proctype P1() { byte l3; l3 = 4 }\n\
             active proctype P2() {\n\
             \tbyte l4;\n\
             \tdo\n\
             \t:: (P1[0]:l3 == 1) ->\n\
             \t\tif\n\
             \t\t:: (P1[0]:l3 == 12) -> d_step { g0[1] = 0; skip }\n\
             \t\t:: (P0[0]@RL0)      -> d_step { g0[0] = (l4 + g0[1]) }\n\
             \t\t:: (g0[1] < 3)      -> d_step { { skip; l4 = 12 } }\n\
             \t\t:: else -> skip\n\
             \t\tfi\n\
             \t:: else -> break\n\
             \tod\n\
             }\n",
        )],
    );
}

/// §3.15 (M7.5a): an array `= {list}` declaration reached with `!initialization_ok`
/// (after the first statement / in a nested scope). C `non_fatal`-warns but STILL
/// emits an inline element `a[0] = ,list` (spin.y:447 `add_seq(nn(zx, ASGN, zx,
/// $4))`), rendered `a[0] = <first>` in code (pangen2.c:3168 `putstmnt(rgt->lft)`)
/// and `a[0] = ','` in the comment (`comwork` `default:'%c'`). C's `zx` is a BARE
/// NAME, so `ana_var` (pangen5.c:548) records the write, making it UNCONDITIONALLY
/// dead-after-write → a `/* dead */` reset. The inline element keeps the DECL's own
/// line (the `}` reduction does not advance the lookahead). Both the startup
/// list-init AND the inline element are emitted. Was mislabelled "oracle-rejected".
#[test]
fn array_list_non_init_ok_matches_oracle() {
    assert_all(
        "array_list_non_init_ok",
        &[
            // decl after a statement; next stmt overwrites a[0] without reading it.
            (
                "next",
                "active proctype P() { skip; byte a[2] = {1, 2}; a[0] = a[1] }\n",
            ),
            // decl is the last element (no following statement) — still dead-after-write.
            (
                "noeat",
                "active proctype P() { skip; byte a[2] = {1, 2} }\n",
            ),
            // next stmt reads a[0] — C still marks the bare write dead (indexed reads are
            // never recorded by ana_var), so the reset fires regardless.
            (
                "readback",
                "active proctype P() { skip; byte a[3] = {7, 8, 9}; a[1] = a[0] }\n",
            ),
            // three-element list; the inline element still assigns only element 0.
            (
                "three",
                "active proctype P() { skip; byte a[3] = {5, 6, 7}; skip }\n",
            ),
            // SINGLE-element list `{5}`: C's `c_list` is a bare CONST, not a `,`-node
            // (spin.y:430) — the inline comment renders the VALUE `5` (not `','`), the
            // startup init BROADCASTS 5 to every slot, and codegen takes the non-`,`
            // ASGN path (no non_fatal). (Opus review F1/F2.)
            (
                "single",
                "active proctype P() { skip; byte a[2] = {5}; a[0] = a[1] }\n",
            ),
            // SHORT list (fewer values than nel): the trailing slots REUSE the last
            // value in the startup init (C keeps `y = z`, pangen1.c:942). (Opus review F3.)
            (
                "short",
                "active proctype P() { skip; byte a[4] = {5, 6}; a[0] = a[1] }\n",
            ),
            // SINGLE value into a MULTI-slot array `a[3] = {5}`: broadcast (all = 5) at
            // startup, value-comment inline element. (Opus review F1/F2 combined.)
            (
                "single_multislot",
                "active proctype P() { skip; int a[3] = {5}; a[1] = a[0] }\n",
            ),
        ],
    );
}

/// A global read ONLY inside an `ltl {}` formula must NOT be auto-hidden — C marks
/// formula variables accessed during `ltl_list` (main.c). The read can be lost two
/// ways the port now covers: (a) the Büchi translation strips it from the generated
/// never claim, so `hidden_globals` walks the `Unit::Ltl` formula directly; (b) a
/// logical `|`/`&` parsed as a bitwise expr op leaves a nested temporal operator as
/// an `Expr::Ltl` LEAK, so `reads_expr` recurses into the leak. Surfaced by the
/// §6.B array-list campaign (a pre-existing latent bug, fixed with M7.5a un-steer).
#[test]
fn ltl_formula_read_blocks_autohide_matches_oracle() {
    assert_all(
        "ltl_formula_read_autohide",
        &[
            // g2 read only under `|`-nested `V` (the leaked case): the Büchi drops g2
            // from the claim, so only the formula walk + Expr::Ltl recursion keep it.
            (
                "nested_release",
                "mtype = { E0, E1 }\n\
                 mtype g2 = E1;\n\
                 byte g0[2];\n\
                 active proctype P() { g2 = E0; g0[0] = 1 }\n\
                 ltl q1 { ! ((((g0[0] <= 9) <-> (0)) | ((g2 == E0) V (g0[1] != 2)))) }\n",
            ),
            // g2 read only in a SIMPLE top-level formula (retained by the never body):
            // the control case that always worked.
            (
                "simple",
                "mtype = { E0, E1 }\n\
                 mtype g2 = E1;\n\
                 active proctype P() { g2 = E0 }\n\
                 ltl q1 { (g2 == E0) }\n",
            ),
        ],
    );
}

/// §3.4-tail shape 1 (M7.5f-F2): a DIRECT unlabeled `atomic {…} unless …`. C's
/// `do_unless` else-branch (flow.c:267-269) numbers the atomic BODY at parse (before
/// the escape) but its WRAPPER element inside `do_unless`, AFTER the escape — a
/// body/wrapper Seqno split the port reproduces in `build_unless`. Byte-exact.
#[test]
fn atomic_direct_unless_matches_oracle() {
    assert_all(
        "atomic_direct_unless",
        &[
            // single-statement atomic normal body
            (
                "one",
                "active proctype P() { byte x; atomic { x = 1 } unless { x == 2 -> x = 3 } }\n",
            ),
            // multi-statement atomic body + multi-statement escape (merge chain)
            (
                "multi",
                "active proctype P() { byte x; byte y; atomic { x = 1; y = 2 } unless { x == 5 -> y = 9; x = 10 } }\n",
            ),
            // if/do inside the atomic normal body
            (
                "if",
                "active proctype P() { byte x; atomic { if :: x = 1 :: x = 2 fi } unless { x == 7 -> x = 8 } }\n",
            ),
            // atomic-unless embedded in a larger sequence (successor wiring)
            (
                "seq",
                "active proctype P() { byte x; x = 0; atomic { x = 1 } unless { x == 2 -> x = 3 }; x = 9 }\n",
            ),
        ],
    );
}

/// §3.4-tail shape 3 (M7.5f-F3): a LABELED `atomic`/`d_step {…} unless …`. C's
/// `do_unless` `:` branch (flow.c:247-266) discards the inner wrapper, numbers the
/// unless guard/target BEFORE a FRESH outer wrapper of the inner's kind, and BYPASSES
/// `make_atomic` on that outer wrapper (only the inner body carries the atomic bits).
/// The label is lifted onto the wrapper. The labeled `d_step` form additionally routes
/// its emit through the shape-4 `putcode` UNLESS-first case (escape ignored). Byte-exact.
#[test]
fn labeled_wrapper_unless_matches_oracle() {
    assert_all(
        "labeled_wrapper_unless",
        &[
            (
                "atomic_one",
                "active proctype P() { byte x; L: atomic { x = 1 } unless { x == 2 -> x = 3 } }\n",
            ),
            (
                "atomic_multi",
                "active proctype P() { byte x; byte y; L: atomic { x = 1; y = 2 } unless { x == 5 -> y = 9; x = 10 } }\n",
            ),
            (
                "dstep_one",
                "active proctype P() { byte x; L: d_step { x = 1 } unless { x == 2 -> x = 3 } }\n",
            ),
            (
                "atomic_seq",
                "active proctype P() { byte x; x = 0; L: atomic { x = 1 } unless { x == 2 -> x = 3 }; x = 9 }\n",
            ),
        ],
    );
}

/// §3.4-tail shape 2 (M7.5f-F4): a DIRECT `d_step {…} unless …`. Like shape 1 the flow
/// numbers the body/wrapper with a split, and the escape attaches to the d_step HEAD;
/// C's `put_sub` D_STEP branch emits it via `put_escp` (pangen2.c:1251). CRUCIALLY the
/// escape attaches to ONLY the d_step's guard statement (`escape_el`'s D_STEP case,
/// flow.c:487), not every inner statement, so the escape's start state gets a single
/// incoming FSM edge (`merge_in == 1`). Byte-exact.
#[test]
fn dstep_direct_unless_matches_oracle() {
    assert_all(
        "dstep_direct_unless",
        &[
            (
                "one",
                "active proctype P() { byte x; d_step { x = 1 } unless { x == 2 -> x = 3 } }\n",
            ),
            // multi-statement d_step body + multi-statement escape (merge_in probe)
            (
                "multi",
                "active proctype P() { byte x; byte y; d_step { x = 1; y = 2 } unless { x == 5 -> y = 9; x = 10 } }\n",
            ),
            (
                "seq",
                "active proctype P() { byte x; x = 0; d_step { x = 1 } unless { x == 2 -> x = 3 }; x = 9 }\n",
            ),
            // d_step nested in a plain block that is the unless normal
            (
                "in_blk",
                "active proctype P() { byte x; { d_step { x = 1 } } unless { x == 2 -> x = 3 } }\n",
            ),
        ],
    );
}

/// W11 (plans/PENDING-WORK.md) — `xr`/`xs` exclusivity assertions on a channel-ARRAY
/// element (`xr ch[0]`). The `setq_claim` name string dropped the array index
/// (`terse_varref` rendered `"ch"` not `"ch[0]"`); fixed to render the index via the
/// terse `comwork` form (a const as `0`, a var as `((int)i)`), matching C's `putname`
/// with `terse=1` (vars.c:235). Byte-exact on const, variable, and send-side indices.
#[test]
fn xr_xs_array_element_matches_oracle() {
    assert_all(
        "xr_xs_array_element",
        &[
            (
                "xr_elem",
                "chan ch[2] = [1] of { int };\nactive proctype P() { xr ch[0]; ch[0]?0 }\n",
            ),
            (
                "xs_elem",
                "chan ch[2] = [1] of { int };\nactive proctype P() { xs ch[1]; ch[1]!0 }\n",
            ),
            // VARIABLE index — the setq_claim name string must render the terse
            // `putname` form `ch[((int)i)]` (the `((int)` read cast survives because
            // `nocast` stays 0), not the bare `ch[i]` the old comwork path emitted (W11
            // regression caught by the Tier-2 review).
            (
                "xr_var_elem",
                "chan ch[2] = [1] of { int };\nactive proctype P() { byte i = 0; xr ch[i]; ch[i]?0 }\n",
            ),
            // EXPRESSION index — `ch[(1+0)]` in the terse name string.
            (
                "xs_expr_elem",
                "chan ch[2] = [1] of { int };\nactive proctype P() { xs ch[1 + 0]; ch[1 + 0]!0 }\n",
            ),
        ],
    );
}

/// W3 (Tier-1/2 review) — the `active [n]` count is a folded constant: a NAME
/// resolves to its global const initializer (spin.y:187), so `active [Z]` with
/// `Z = 2` starts TWO instances (two `Addproc` calls), and a folded const
/// expression (`active [1 + 1]`) does the same. Byte-exact across all artifacts —
/// this guards the codegen `Addproc` count, which previously defaulted a NAME/expr
/// count to 1 (a pre-existing valid-input divergence surfaced by the review).
#[test]
fn active_count_expr_matches_oracle() {
    assert_all(
        "active_count_expr",
        &[
            ("name_two", "int Z = 2;\nactive [Z] proctype P() { skip }\n"),
            ("expr_two", "active [1 + 1] proctype P() { skip }\n"),
        ],
    );
}

/// §3.4-tail / W9 (plans/PENDING-WORK.md) — a d_step whose `unless` is a DIRECT element
/// of the body (or of an if/do option), reached WITHOUT a block/atomic wrapper at the
/// head. C's `putCode` codes it via the generic `e->sub` fan-out (dstep.c:397): the
/// escape's interrupt semantics are dropped (walk_atomic warns "unless in d_step
/// (ignored)", flow.c:1128 — W14/M7.5d, stdout-only) and the [normal, escape] operands
/// become a blocking d_step selection (`S_NNN_k` options + a "blocking sel in d_step"
/// `Uerror`) — the SAME machinery as an if/do branch. Byte-exact on all six artifacts.
/// (The one still-diverging shape — an `unless` WRAPPED in a block/atomic AT THE HEAD of
/// the d_step — is a detectable bail, `dstep_head_wrapped_unless_bails` below; W9-tail.)
#[test]
fn dstep_unless_fanout_matches_oracle() {
    assert_all(
        "dstep_unless_fanout",
        &[
            // direct: the `unless` is the d_step body's sole element
            (
                "direct",
                "active proctype P() { byte x; d_step { { x = 1 } unless (x > 5) } }\n",
            ),
            // mid-stream: `unless` after a leading statement
            (
                "mid",
                "active proctype P() { byte x; d_step { x = 1; { x = 2 } unless (x > 5) } }\n",
            ),
            // a block-wrapped `unless` as a NON-head element (matches; only a HEAD
            // block-wrapped unless bails)
            (
                "lead_then_block",
                "active proctype P() { byte x; d_step { x = 1; { { x = 2 } unless (x > 5) } } }\n",
            ),
            // nested inside an if option (direct unless head of the option)
            (
                "nested_if",
                "active proctype P() { byte x; d_step { if :: { x = 1 } unless (x > 5) :: skip fi } }\n",
            ),
            // nested inside a do option
            (
                "nested_do",
                "active proctype P() { byte x; d_step { do :: { x = 1 } unless (x > 5) :: break od } }\n",
            ),
            // two `unless` in the same d_step body
            (
                "two",
                "active proctype P() { byte x; d_step { { x = 1 } unless (x > 5); { x = 2 } unless (x > 9) } }\n",
            ),
            // an `unless` with a guarded escape body
            (
                "seq_escape",
                "active proctype P() { byte x; x = 0; d_step { x = 1; { x = 2 } unless { x == 2 -> x = 3 } } }\n",
            ),
        ],
    );
}

/// W9-tail (plans/PENDING-WORK.md) — a d_step whose HEAD element (through if/do options
/// and block/atomic wrappers at the head) is an `unless` WRAPPED in a `{…}` block or
/// `atomic`. The oracle ACCEPTS these (C `putcode`'s NON_ATOMIC head-recursion into the
/// unless, dstep.c:216→213); the port now renders the `putCode` element chain byte-exact
/// on all six artifacts. The fix was three faithful `putCode`/`CollectGuards` corrections
/// (dstep.rs): (1) a DONE2 element always continues to `e->nxt` — never breaks on `last`
/// (dstep.c:322), so the normal operand walks into the shared `.`-join; (2) the `;`-tail
/// (dstep.c:406) runs only in C's `!e->sub` branch, so an `unless`/if/do never emits a
/// spurious continuation goto, and a block's inner-last LEAF whose `nxt` was synthesized
/// by `loose_ends` takes the bare `e==last` goto (C leaves it unwired, `put_sub` only
/// wires the d_step body's top-level last); (3) `CollectGuards` recurses through a
/// NON_ATOMIC-block option into the wrapped `unless`, ORing its normal+escape guards.
/// The direct-head / mid-stream / non-head shapes stay byte-exact (`dstep_unless_fanout`).
#[test]
fn dstep_head_wrapped_unless_matches_oracle() {
    assert_all(
        "dstep_head_wrapped_unless",
        &[
            // block wrapping the unless is the d_step head
            (
                "block_head",
                "active proctype P() { byte x; d_step { { { x = 1 } unless (x > 5) } } }\n",
            ),
            // atomic wrapping the unless is the d_step head
            (
                "atomic_head",
                "active proctype P() { byte x; d_step { atomic { { x = 1 } unless (x > 5) } } }\n",
            ),
            // block-wrapped unless is the head, followed by another statement
            (
                "block_head_then_stmt",
                "active proctype P() { byte x; d_step { { { x = 1 } unless (x > 5) }; x = 2 } }\n",
            ),
            // if is the d_step head; an option head is a block-wrapped unless
            (
                "if_option_block_head",
                "active proctype P() { byte x; d_step { if :: { { x = 1 } unless (x > 5) } :: skip fi } }\n",
            ),
            // double block wrap at the head
            (
                "deep_block_head",
                "active proctype P() { byte x; d_step { { { { x = 1 } unless (x > 5) } } } }\n",
            ),
            // do (not if) is the d_step head; an option head is a block-wrapped unless —
            // exercises the `.` join's `;`-tail (a Nop block-inner-last is NOT suppressed,
            // unlike a statement leaf) that a bare-goto suppression would break
            (
                "do_option_block_head",
                "active proctype P() { byte x; d_step { do :: { { x = 1 } unless (x > 5) } :: break od } }\n",
            ),
            // multi-statement normal operand (the unless normal is a 2-stmt block)
            (
                "multi_normal",
                "active proctype P() { byte x; byte y; d_step { { { x = 1; y = 2 } unless (x > 5) } } }\n",
            ),
            // a guarded escape body (`unless { cond -> stmt }`)
            (
                "guarded_escape",
                "active proctype P() { byte x; d_step { { { x = 1 } unless { x == 2 -> x = 3 } } } }\n",
            ),
            // two block-wrapped unless in the same d_step body (head + mid-stream)
            (
                "two_wrapped",
                "active proctype P() { byte x; d_step { { { x = 1 } unless (x > 5) }; { { x = 2 } unless (x > 9) } } }\n",
            ),
            // atomic wrapping a doubly-block-wrapped unless (atomic → NON_ATOMIC in d_step)
            (
                "atomic_deep",
                "active proctype P() { byte x; d_step { atomic { { { x = 1 } unless (x > 5) } } } }\n",
            ),
        ],
    );
}

/// A direct `if`/`do` as an `unless`'s NORMAL operand (`if …fi unless …`). C's grammar
/// numbers the `if`/`do` OPTIONS at parse (before the escape) and `do_unless`'s else
/// branch creates the `if`/`do` ELEMENT after the escape (flow.c:269) — the same
/// body/wrapper numbering split an `atomic`/`d_step` normal gets. The port previously
/// used the bare-statement catch-all (escape THEN normal), which numbered the options
/// AFTER the escape → a seqno permutation across pan.c/t/m/b (a PRE-EXISTING
/// `build_unless` bug affecting even a plain proctype, surfaced by the W9-tail review).
/// Fixed by splitting `build_branch` into `branch_options` (before escape) +
/// `branch_element` (after). Byte-exact for plain / d_step / atomic contexts, if & do,
/// multi-option, `else`, nested, block-escape.
#[test]
fn dstep_if_do_unless_normal_matches_oracle() {
    assert_all(
        "if_do_unless_normal",
        &[
            // plain proctype (no d_step) — the pre-existing bug in isolation
            ("plain_if", "active proctype P() { byte x; if :: x=1 :: x=2 fi unless (x>5) }\n"),
            (
                "plain_do",
                "active proctype P() { byte x; do :: x<3 -> x++ :: else -> break od unless (x>9) }\n",
            ),
            // inside a d_step (the shape the removed W9-tail bail used to hide)
            (
                "dstep_if",
                "active proctype P() { byte x; d_step { { if :: x=1 :: x=2 fi unless (x>5) } } }\n",
            ),
            (
                "dstep_do",
                "active proctype P() { byte x; d_step { { do :: x<3 -> x++ :: else -> break od unless (x>5) } } }\n",
            ),
            // three options, an `else` option, a nested if, a block escape, in an atomic
            ("if3", "active proctype P() { byte x; if :: x=1 :: x=2 :: x=3 fi unless (x>5) }\n"),
            (
                "if_else",
                "active proctype P() { byte x; if :: x>0 -> x=1 :: else -> x=2 fi unless (x>5) }\n",
            ),
            (
                "nested_if",
                "active proctype P() { byte x; if :: if :: x=1 :: x=2 fi :: x=3 fi unless (x>5) }\n",
            ),
            (
                "if_blk_escape",
                "active proctype P() { byte x; if :: x=1 :: x=2 fi unless { x==2 -> x=9 } }\n",
            ),
            (
                "if_in_atomic",
                "active proctype P() { byte x; atomic { if :: x=1 :: x=2 fi unless (x>5) } }\n",
            ),
        ],
    );
}

/// A `d_step` whose do-loop has a block/atomic-wrapped OPTION (`d_step { do :: {…} … od }`).
/// The block's inner-last leaf gets a `loose_ends`-synthesized `nxt` that here points BACK
/// to the (in-step, DONE2) do-loop head — so C's `putCode` `;`-tail (dstep.c:406) fires,
/// exactly as when the `nxt` is a real link. The port's `;`-tail keys the synth-leaf
/// suppression on whether that target ESCAPED the atomic region (`D_ATOM`): an interior
/// target (loop head) fires; only a target that left the step (the d_step EXIT, e.g.
/// `dstep_block_done2_successor`) is suppressed. This distinguishes these from the
/// exit-escaping case and was a pre-existing divergence surfaced by the W9-tail review.
#[test]
fn dstep_do_block_option_matches_oracle() {
    assert_all(
        "dstep_do_block_option",
        &[
            (
                "block_opt",
                "active proctype P() { byte x; d_step { x=0; do :: x < 3 -> { x++ } :: else -> break od } }\n",
            ),
            (
                "atomic_opt",
                "active proctype P() { byte x; d_step { do :: atomic { x = 1 } :: break od } }\n",
            ),
            (
                "double_block_opt",
                "active proctype P() { byte x; d_step { do :: { { x = 1 } } :: x == 2 -> break od } }\n",
            ),
        ],
    );
}

/// The inline shapes the W10/W2 adversarial review (Opus #1/#2) once forced to a
/// detectable bail — a body-declared LOCAL (#1) and a feature actual (#2) — are now BOTH
/// ported (#1 M4, #2 M6) and byte-exact. This keeps the original review shapes as a
/// permanent regression guard, now asserting byte-exactness on the 6 pan.* AND gen.txt
/// (`assert_gen_txt`) — the `enabled()` actual's "outside never claim" warning lands in
/// gen.txt. Covers enabled/get_priority/_last/remote-label feature actuals with an OTHER
/// active proctype (a realistic multi-proc shape).
#[test]
fn inline_feature_actual_matches_oracle() {
    assert_gen_txt(
        "inline_feature_actual",
        &[
            (
                "unused_enabled",
                "int r;\nactive proctype Q() { skip }\ninline f(c) { r = 1 }\nactive proctype P() { f(enabled(0)) }\n",
            ),
            (
                "unused_get_priority",
                "int r;\ninline f(c) { r = 1 }\nactive proctype P() { f(get_priority(0)) }\n",
            ),
            (
                "unused_last",
                "int r;\ninline f(c) { r = 1 }\nactive proctype P() { f(_last) }\n",
            ),
            (
                "used_remote_label",
                "int r;\nproctype Q() { S: skip }\ninline f(c) { r = c }\nactive proctype P() { f(Q[0]@S) }\n",
            ),
        ],
    );
}

// ---- INLINE-PARSETIME-PLAN M0: target probes (ignored until their milestone) ------
// These document the oracle-faithful TARGET for the parse-time in-scope inline
// rearchitecture (plans/INLINE-PARSETIME-PLAN.md). Each FAILS today (proving the gap
// is real) and is `#[ignore]`d so it does not gate `cargo test` until its milestone
// un-ignores it. Idiom: `crates/spin-cli/tests/differential.rs` ("reached at Phase N").

/// W19 (M4, CLOSED) — a body-declared local is scope-mangled per call site
/// (`_1_1_t`, `_1_2_t`); the parse-time in-scope expansion parses the body in the live
/// parser, so `bump`'s file-global `scope_seq` counter (spinlex.c:1708) + `declare_scoped`
/// reproduce C's lex-order mangling exactly. Verified oracle: pan.h emits both members.
#[test]
fn w19_body_local_scope_matches_oracle() {
    assert_all(
        "w19_body_local_scope",
        &[
            ("two_calls", "inline f() { int t; t = 1 }\ninit { f(); f() }\n"),
            (
                "three_calls",
                "inline f() { int t; t = 1 }\ninit { f(); f(); f() }\n",
            ),
            (
                "two_bodies",
                "inline f() { int t; t = 1 }\ninline g() { int u; u = 2 }\ninit { f(); g(); f() }\n",
            ),
            (
                "nested_block_local",
                "inline f() { { int t; t = 1 } }\ninit { f(); f() }\n",
            ),
        ],
    );
}

/// W20 (M6, CLOSED) — an actual carrying a parse-time-accounted feature is counted at
/// the call site (once) plus per body use: additive `1 + N`. Verified oracle: unused
/// `enabled`→`HAS_ENABLED 1`+`NOREDUCE 1`; remote unused/once/twice→`REM_REFS 1/2/3`.
/// The parser retains each call's actuals (`Program.3`); `facts::scan_inline_actuals`
/// adds the once-per-call feature AND remote count, additive with the per-use count the
/// expanded body already contributes.
#[test]
fn w20_actual_accounting_matches_oracle() {
    assert_all(
        "w20_actual_accounting",
        &[
            (
                "unused_enabled",
                "inline f(a) { skip }\nactive proctype P() { int x; f(enabled(0)) }\n",
            ),
            (
                "remote_unused",
                "inline f(a) { skip }\nproctype Q() { L: skip }\nactive proctype P() { f(Q[0]@L) }\n",
            ),
            (
                "remote_once",
                "inline f(a) { assert(a) }\nproctype Q() { L: skip }\nactive proctype P() { f(Q[0]@L) }\n",
            ),
            (
                "remote_twice",
                "inline f(a) { assert(a); assert(a) }\nproctype Q() { L: skip }\nactive proctype P() { f(Q[0]@L) }\n",
            ),
        ],
    );
}

/// W20/M6 feature-actual corners beyond the four base probes — adversarially surfaced.
/// Each is byte-exact vs the oracle (so the compiled verifier is identical → POR/verdict
/// equivalent). Covers: `get_priority`/`_priority`/`_last` actuals (has_priority/has_last
/// call-site accounting), an `enabled` actual USED in the body (additive 1+1), two
/// `enabled` calls (has_enabled stays a flag), and — the subtle one — an UNUSED remote-VAR
/// actual `Q[0]:v`: it interns the pfld name in the caller (empty VAR_RANGES block) but,
/// unlike a remote-LABEL actual, emits NO `c_splurge` header (the interned name is type-0),
/// and forces `REM_VARS`/merger/dataflow off.
#[test]
fn m6_feature_actual_corners_matches_oracle() {
    assert_all(
        "m6_feature_actual_corners",
        &[
            (
                "get_priority",
                "inline f(a) { skip }\nactive proctype P() { f(get_priority(0)) }\n",
            ),
            (
                "priority_var",
                "inline f(a) { skip }\nactive proctype P() { f(_priority) }\n",
            ),
            (
                "last_used",
                "inline f(a) { c = a }\nactive proctype P() { int c; f(_last) }\n",
            ),
            (
                "enabled_used",
                "inline f(a) { assert(a) }\nactive proctype P() { f(enabled(0)) }\n",
            ),
            (
                "two_enabled",
                "inline f(a) { skip }\nactive proctype P() { f(enabled(0)); f(enabled(1)) }\n",
            ),
            (
                "remote_var_unused",
                "inline f(a) { skip }\nproctype Q() { byte v; L: v = 1 }\nactive proctype P() { f(Q[0]:v) }\n",
            ),
        ],
    );
}

/// 4.2 — `p W q` is the ONE production in the grammar that puts a subtree in two places.
/// `spin.y:885-887` builds `OR(ALWAYS($1), UNTIL($1, $3))`, ALIASING the same `Lextok *`;
/// every parse-time counter has already fired (lexer per token, grammar per reduction,
/// `nn()` per node CREATION), so C's counts stay per SOURCE occurrence. The port's `Ltl`
/// is owned, so the alias is a `clone` and a walk over the finished tree would see the
/// left operand twice — `spin_parser::LtlParse::weak_aliases` hands the copies back and
/// `facts::ParseCounts::discount_alias` removes them.
///
/// The oracle differential covers the whole `pan.*` set; the hard numbers below pin it
/// even without an oracle, and fail if the count drifts in EITHER direction.
#[test]
fn weak_until_alias_is_not_a_second_occurrence() {
    // `_last` appears ONCE in the source formula and ten times in the claim the Büchi
    // translation emits: oracle `#define HAS_LAST 11`. Counting the alias made it 12.
    let one = "byte x;\ninit { x = 1 }\nltl weak { (_last == 0) W (x == 1) }\n";
    // Nested `W`: the outer alias is recorded AFTER the inner rewrite, so it carries the
    // inner duplication with it and the discount is 3, not 2. Oracle `HAS_LAST 101`
    // (was 104).
    let nested = "byte x;\ninit { x = 1 }\nltl w8 { ((_last == 0) W (x == 1)) W (x == 2) }\n";
    for (name, src, want) in [
        ("weak_once", one, "#define HAS_LAST\t11\n"),
        ("weak_nested", nested, "#define HAS_LAST\t101\n"),
    ] {
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = spin_pangen::generate(&prog, "m.pml").expect("generate");
        let h = String::from_utf8_lossy(&pan.pan_h).into_owned();
        assert!(
            h.contains(want),
            "{name}: pan.h should carry {want:?}; it has {:?}",
            h.lines().find(|l| l.starts_with("#define HAS_LAST"))
        );
    }
    // …and the whole artifact set agrees with the oracle, for every counter the alias
    // could have touched plus the operators that must NOT be discounted.
    assert_all(
        "weak_until_alias",
        &[
            ("weak_last", one),
            ("weak_nested", nested),
            // one probe per per-occurrence counter reachable from a formula
            ("weak_np", "byte x;\ninit { x = 1 }\nltl a { (np_) W (x == 1) }\n"),
            (
                "weak_pcvalue",
                "byte x;\ninit { x = 1 }\nltl a { (pc_value(0) == 0) W (x == 1) }\n",
            ),
            (
                "weak_timeout",
                "byte x;\ninit { x = 1 }\nltl a { (timeout) W (x == 1) }\n",
            ),
            (
                "weak_priority",
                "byte x;\ninit { x = 1 }\nltl a { (_priority == 0) W (x == 1) }\n",
            ),
            (
                "weak_remote",
                "byte x;\nproctype Q() { L: x = 1 }\ninit { run Q() }\nltl a { (Q@L) W (x == 1) }\n",
            ),
            // a `W` buried in an `Expr::Ltl` leak: the alias is recorded before the leak
            // wraps it, so it is discounted there too
            (
                "weak_in_expr_leak",
                "byte x;\ninit { x = 1 }\nltl a { ((_last == 0) W (x == 1)) & (x == 2) }\n",
            ),
            // the RIGHT operand is not aliased (spin.y:885-887 repeats `$1`, not `$3`)
            (
                "weak_rhs_not_aliased",
                "byte x;\ninit { x = 1 }\nltl a { (x == 0) W (_last == 1) }\n",
            ),
            // the operators that must keep counting BOTH operands once: `->`/`<->` reuse
            // each side once (spin.y:888-891), `U`/`V` build a plain binary node
            (
                "implies_not_discounted",
                "byte x;\ninit { x = 1 }\nltl a { (_last == 0) -> (x == 1) }\n",
            ),
            (
                "equiv_not_discounted",
                "byte x;\ninit { x = 1 }\nltl a { (_last == 0) <-> (x == 1) }\n",
            ),
            (
                "until_not_discounted",
                "byte x;\ninit { x = 1 }\nltl a { (_last == 0) U (x == 1) }\n",
            ),
            (
                "release_not_discounted",
                "byte x;\ninit { x = 1 }\nltl a { (_last == 0) V (x == 1) }\n",
            ),
            // a LATCHED flag must survive the discount: `has_enabled` is set to 1 by C on
            // the single occurrence, so subtracting it would wrongly clear it
            (
                "weak_enabled_flag_survives",
                "byte x;\ninit { x = 1 }\nltl a { (enabled(0)) W (x == 1) }\n",
            ),
        ],
    );
}

/// W21 declaration-order VIEW (M8, part a — CLOSED) — C re-lexes an inline body at the
/// CALL site, so it sees exactly the symbols declared up to that point (not the whole
/// program). The parse-time in-scope expansion parses the body against the LIVE symbol
/// table at the call, reproducing that: a global/mtype declared AFTER the inline DEF but
/// BEFORE the call is visible in the body (valid, byte-exact). The inverse — a symbol
/// declared AFTER the call — C rejects `undeclared variable` (spin.y:561); the port lacks
/// that general fatal and over-accepts, a SCOPED follow-up (plans §7 / PENDING-WORK): it
/// is INVALID input with zero corpus/fuzzer exposure, and the reject is a broad all-models
/// parser feature with false-reject risk, not an inline-specific fix.
#[test]
fn w21_declaration_order_view_matches_oracle() {
    assert_all(
        "w21_declaration_order_view",
        &[
            // inline DEF before `gv`, but CALLED after gv's decl -> body sees gv (valid).
            (
                "global_between_def_and_call",
                "inline f() { gv = 1 }\nint gv;\ninit { f() }\n",
            ),
            // an mtype declared between the def and the call classifies in the body.
            (
                "mtype_between_def_and_call",
                "inline f() { gv = mB }\nmtype = { mA, mB };\nbyte gv;\ninit { f() }\n",
            ),
            // the ordinary inverse (declare BEFORE everything) stays byte-exact.
            (
                "global_before_all",
                "int gv;\ninline f() { gv = 1 }\ninit { f() }\n",
            ),
        ],
    );
}

/// Review M4-M8 follow-up (pre-existing gaps the adversarial review surfaced) — the
/// `pc_value()` and `np_` feature accounting C does at parse time (spin.y:864/861), which
/// the port omitted (`has_pcvalue`/`has_np` were never set, so `HAS_PCVALUE`/`NOREDUCE`/
/// `HAS_NP` diverged — a POR-soundness gap). Now counted per occurrence in `scan_body`
/// (bodies) and, for pc_value, `scan_inline_actuals` (call-site). Byte-exact on all pan.*.
/// No corpus/Examples model uses either, so this was latent until the un-steered fuzzer.
#[test]
fn pcvalue_and_np_accounting_matches_oracle() {
    assert_all(
        "pcvalue_and_np_accounting",
        &[
            // pc_value in an inline actual (unused) -> HAS_PCVALUE + NOREDUCE (call-site).
            (
                "pcvalue_actual",
                "inline f(a) { skip }\nactive proctype P() { f(pc_value(0)) }\n",
            ),
            // pc_value in a plain body; two occurrences -> HAS_PCVALUE 2.
            (
                "pcvalue_body_twice",
                "active proctype P() { int x; x = pc_value(0) + pc_value(1) }\n",
            ),
            // np_ in a never claim (valid) -> top-level HAS_NP 1 (not the #ifdef NP=2 fallback).
            (
                "np_in_claim",
                "active proctype P() { do :: skip od }\nnever { do :: np_ -> break :: else od }\n",
            ),
            // two np_ in a claim -> HAS_NP 2.
            (
                "np_twice_in_claim",
                "active proctype P() { do :: skip od }\nnever { do :: np_ -> break :: np_ -> skip :: else od }\n",
            ),
        ],
    );
}

/// Review M4-M8 follow-up — `np_` used OUTSIDE a never claim is C's parse-time fatal
/// (`nn`, main.c:1413), the sibling of the enabled/pc_value warning. The port now rejects
/// (shared `flow.fatal` via `spin_ast::first_nonprogress_outside_claim`) with no artifacts,
/// matching the oracle in both `spin -a` and `spin -n` (see `np_outside_never_claim_fatal`).
#[test]
fn np_outside_claim_rejects() {
    assert_rejects(
        "np_outside_claim",
        &[(
            "in_proctype",
            "active proctype P() { do :: np_ -> break :: else od }\n",
            "using np_ outside never claim",
        )],
    );
}

/// W22 reject (M5, CLOSED) — C captures raw actual token text (`IArg_cont`) keeping
/// inner parens, so `f((y))` splices `(y)=1`, a syntax error. The port now splices the
/// raw capture too (not the AST-folded `canonical_actual`), so it likewise REJECTS with
/// no artifacts. The faithful outcome is the rejection: the oracle says `syntax error
/// saw 'operator: ='`; the port, parsing the spliced body `{ (y) = 1 }` as a block, sees
/// `(y)` as a guard then the `=` where the block must end → `expected '}'` (the same
/// block-parse rejection signature as the W2 probes, M3). The exact suffix is Tier-4-class
/// (plans §7); what matters is neither side emits pan.*.
#[test]
fn w22_paren_write_rejects() {
    assert_rejects(
        "w22_paren_write",
        &[(
            "paren_stripped_write",
            "inline f(a) { a = 1 }\ninit { int y; f((y)) }\n",
            "expected '}'",
        )],
    );
}

/// W22 latent correctness bug on VALID input (M5, CLOSED) — `canonical_actual` fully
/// parenthesized a compound actual, so `g(a+b)` into body `x = p * 2` yielded
/// `x = ((a+b)*2)`, but C splices raw text `a+b*2` = `x = (a+(b*2))`. DIFFERENT VALUES,
/// both accepted. Uncaught by the corpus/fuzzer (no compound actual in a larger body
/// expr). The IArg raw-text capture (M5) now splices `a+b*2`, matching C byte-for-byte.
#[test]
fn w22_compound_actual_precedence_matches_oracle() {
    assert_all(
        "w22_compound_actual_precedence",
        &[(
            "add_into_mul",
            "inline g(p) { x = p * 2 }\ninit { int a; int b; int x; a = 1; b = 2; g(a+b) }\n",
        )],
    );
}

/// W22/M5 constant-and-paren capture (plans §5/§6) — the IArg raw-text capture must
/// render an mtype actual by its DECIMAL VALUE (C's CONST `%d` rule, spinlex.c:1987), not
/// its name: the port's lexer emits a bare `Name` for an mtype (classified by the parser),
/// so the capture resolves it via the incremental mtype table. A redundant-paren READ
/// actual `((y))` keeps its parens through the splice but folds in the AST (→ `x = y`);
/// only a paren WRITE rejects (`w22_paren_write_rejects`). Surfaced live by inline_fuzz
/// (an mtype actual was mis-spliced as `mB` instead of `3` — 65 MISMATCH — until fixed).
#[test]
fn m5_mtype_and_paren_actual_matches_oracle() {
    assert_all(
        "m5_mtype_and_paren_actual",
        &[
            (
                "mtype_by_value",
                "mtype = { red, green, blue };\ninline g(p) { x = p * 2 }\ninit { int x; g(green) }\n",
            ),
            (
                "paren_read_folds",
                "inline h(p) { x = p }\ninit { int x; int y; y = 3; h((y)) }\n",
            ),
        ],
    );
}

/// M4 §6.B knobs-ON fuzzer finding: an `unless` ESCAPE clause must take its `settr`
/// `Global_ref` (I_GLOB) bit from C's persistent `mark_seq` (pangen2.c:2121), NOT the
/// walk-time atomic `mark`. `mark_seq` recurses into atomic/d_step bodies and `f->sub`
/// (branch/unless operands) but NEVER `f->esc`, so an escape whose `unless` sits at top
/// level keeps I_GLOB 0 even when its NORMAL body is a global-referencing atomic, while
/// an `unless` nested INSIDE a marked atomic inherits I_GLOB 1 via `f->sub`. The port
/// formerly leaked the enclosing atomic's walk `mark` into the escape's `put_seq` walk
/// (glob 1 vs the oracle's 0), and — the mirror bug — a marked atomic-body element swept
/// into the escape's walk via nxt-chain sharing wrongly LOST its mark once the leak was
/// naively reset. Both are covered here (byte-exact on all six artifacts, both directions).
#[test]
fn unless_escape_iglob_matches_oracle() {
    assert_all(
        "unless_escape_iglob",
        &[
            // escape guard references only a LOCAL — glob 0 (the primary finding). The
            // normal body is a global-referencing atomic, whose `mark` used to leak.
            (
                "atomic_local_esc",
                "short g0;\nactive proctype P(){ short l1; { atomic { g0=1; g0=2 } } unless { (l1>=11) -> skip } skip }\n",
            ),
            // escape guard references a GLOBAL — glob 1 via `has_global` (fallback intact).
            (
                "atomic_global_esc",
                "short g0;\nactive proctype P(){ { atomic { g0=1; g0=2 } } unless { (g0>=11) -> skip } skip }\n",
            ),
            // `unless` nested INSIDE a marked atomic — the escape guard (local!) inherits
            // I_GLOB via `mark_seq`'s `f->sub` recursion, so glob 1 (opposite direction).
            (
                "unless_in_marked_atomic",
                "short g0;\nactive proctype P(){ short l1; atomic { { skip } unless { (l1>=11) -> skip }; g0=1 } }\n",
            ),
            // nested atomic + do-loop reconvergence carrying escapes (the drepper/gustedt
            // shape reduced): the swept `(1)`/`.(goto)` join keeps glob 1 from the set.
            (
                "nested_atomic_do",
                "short g0; chan c=[1] of {byte};\nactive proctype P(){ short l1; { atomic { atomic { do :: c?_ -> break :: else -> break od; g0=1 } } } unless { (l1>=11) -> skip } skip }\n",
            ),
        ],
    );
}

/// §3.7 `run Q(structvar)` — a struct-typed run argument. C's Expand_Ok (spin.y:830)
/// expands the struct ACTUAL into its scalar leaves at parse time (`run Q(foo.a,foo.b)`),
/// exactly like a send arg; the callee's struct FORMAL stays whole in the P-struct
/// (`struct T x`) but genaddproc assigns `par%d` per leaf (`->x.a=par0; ->x.b=par1;`,
/// C's `full_name`, pangen1.c:1180) and `Npars` counts leaves. The per-leaf logval /
/// c_var come from the already-ported `walk_struct` (struct locals). Byte-exact on all
/// six artifacts. (A struct with an ARRAY field is invalid input — C fatals "hidden
/// array in parameter"; the port rejects it faithfully, see
/// `invalid_input_fatals_match_oracle`.)
#[test]
fn run_struct_arg_matches_oracle() {
    assert_all(
        "run_struct_arg",
        &[
            // basic: one struct param, two scalar leaves
            (
                "basic",
                "typedef T { byte a; short b };\nproctype Q(T x) { assert(x.a == 1) }\ninit { T foo; foo.a = 1; foo.b = 2; run Q(foo) }\n",
            ),
            // nested struct param (recurses to x.sub.p / x.sub.q / x.b)
            (
                "nested",
                "typedef I { byte p; bit q };\ntypedef T { I sub; short b };\nproctype Q(T x) { assert(x.b == 2) }\ninit { T foo; foo.sub.p = 1; foo.b = 2; run Q(foo) }\n",
            ),
            // two struct params
            (
                "multi",
                "typedef T { byte a; short b };\nproctype Q(T x; T y) { assert(x.a == y.a) }\ninit { T foo; T bar; run Q(foo, bar) }\n",
            ),
            // mixed scalar + struct + chan params
            (
                "mixed",
                "typedef T { byte a; short b };\nproctype Q(byte n; T x; chan c) { assert(x.a == n) }\ninit { T foo; chan k = [1] of {byte}; run Q(3, foo, k) }\n",
            ),
            // Npars = max expanded count across proctypes (R:1, Q:3)
            (
                "npars",
                "typedef T { byte a; short b; int c };\nproctype R(byte n) { assert(n == 1) }\nproctype Q(T x) { assert(x.a == 1) }\ninit { T foo; run R(1); run Q(foo) }\n",
            ),
            // run in an if-guard (structexp recurses into option sequences)
            (
                "guard",
                "typedef T { byte a; short b };\nproctype Q(T x) { assert(x.a == 1) }\ninit { T foo; foo.a=1; if :: run Q(foo) -> skip :: else -> skip fi }\n",
            ),
        ],
    );
}

/// M7.5c — faithful fatals for the invalid-input corners. The oracle `fatal()`s and
/// emits NO artifacts on each of these; the port must REJECT them (a parse/generate
/// error) rather than emit a plausible-but-wrong pan.c. Four distinct C mechanisms:
///  1. an undefined-label `goto` (`get_lab(n, 1)`, flow.c:688) — shared flow, so both
///     `spin -a` and `spin -n` abort; surfaced from `FlowGraph::fatal`;
///  2. an empty brace body `{ }` (the grammar has no empty-`sequence` production) —
///     shared parser (`body_end_loc`), covering proctype/init/never/block/atomic/
///     d_step/for bodies;
///  3. a `hidden` channel / non-global (`dohidden`, pangen1.c:864-878) — `spin -a`
///     only (the simulator accepts a hidden chan);
///  4. an array / struct-with-array proctype parameter (`genaddproc`, pangen1.c:
///     1170-1185) — `spin -a` only, fired at proctype-declaration time (no `run`).
///
/// (A label placed INSIDE an atomic/block and referenced from outside — `label X
/// placed incorrectly` — is a DISTINCT invalid-input corner the port still accepts;
/// it is out of M7.5c's scope, documented in HARNESS-FINDINGS as a residual lenience.)
#[test]
fn invalid_input_fatals_match_oracle() {
    assert_rejects(
        "invalid_fatals",
        &[
            // 1. undefined-label goto (bare, and a cross-proctype ref — labels are
            //    proctype-scoped, so a ref to another proctype's label is undefined).
            ("undef_goto", "active proctype P() { goto nowhere }\n", "undefined label nowhere"),
            (
                "undef_goto_cross",
                "active proctype P(){ L: skip } active proctype Q(){ goto L }\n",
                "undefined label L",
            ),
            // 1b. a remote reference `proc@label` to a non-existent label — the sibling
            //     "unknown labelname" fatal (remotelab, sched.c:1133).
            (
                "remote_unknown_label",
                "active proctype Q() { L: skip }\nactive proctype P() { do :: (Q[0]@BADLABEL) -> skip od }\n",
                "unknown labelname: BADLABEL",
            ),
            // 2. empty brace body — every body shape funnels through `body_end_loc`.
            ("empty_proctype", "active proctype P() { }\n", "syntax error"),
            ("empty_nested_block", "active proctype P() { skip; { } }\n", "syntax error"),
            ("empty_atomic", "active proctype P() { atomic { } }\n", "syntax error"),
            ("empty_dstep", "active proctype P() { d_step { } }\n", "syntax error"),
            ("empty_init", "init { }\n", "syntax error"),
            // 2b. an EMPTY inline is legal at the DEFINITION (only warned, M7.5d) but a
            //     syntax error when USED — C splices the `{ }` body, which re-parses to
            //     an empty sequence. (The unused-definition warning case is a gen.txt
            //     probe in `missing_diagnostics_match_oracle`.)
            (
                "empty_inline_used",
                "inline foo() { }\nactive proctype P() { foo() }\n",
                "syntax error",
            ),
            // 3. hidden channel (global) and hidden non-global (a local, any type —
            //    the non-global rule is checked before the channel rule).
            (
                "hidden_chan",
                "hidden chan c = [1] of { int };\nactive proctype P() { c!3 }\n",
                "cannot hide channels (c)",
            ),
            (
                "hidden_local",
                "active proctype P() { hidden byte g; g = 3 }\n",
                "cannot hide non-globals (g)",
            ),
            // 4. array parameter, and a struct parameter whose (nested) layout has an
            //    array field — both fire at proctype-decl time; `run` not required.
            (
                "array_param",
                "proctype Q(byte a[2]) { skip }\ninit { skip }\n",
                "array in parameter list, a",
            ),
            (
                "struct_array_param",
                "typedef T { byte a[2] };\nproctype Q(T x) { skip }\ninit { skip }\n",
                "hidden array in parameter x",
            ),
            // struct-array parameter reached via a `run` (the §3.7-tail shape that
            // formerly bailed to an empty pan.t; now a faithful reject).
            (
                "run_struct_array",
                "typedef T { byte arr[2]; short b };\nproctype Q(T x) { assert(x.b == 0) }\ninit { T foo; run Q(foo) }\n",
                "hidden array in parameter x",
            ),
            // two bad proctypes: C walks the `ready` list LIFO, so the LATER-declared
            // R (array param `b`) is reported before the earlier Q (struct-array `x`).
            (
                "two_bad_procs_lifo",
                "typedef T { byte a[2] };\nproctype Q(T x) { skip }\nproctype R(byte b[3]) { skip }\ninit { skip }\n",
                "array in parameter list, b",
            ),
            // 3b. hidden typedef FIELD — C registers fields in `all_names` with `owner`,
            //     so `dohidden` reports the non-global rule (review F1).
            (
                "hidden_field",
                "typedef T { hidden byte x };\nT g;\ninit { skip }\n",
                "cannot hide non-globals (x)",
            ),
            // LIFO ordering across bodies for the goto + remote-label fatals (C's
            // ready-list is LIFO, so the LATER-declared body is reported first) —
            // review F2 / F3.
            (
                "two_bad_gotos_lifo",
                "proctype A(){ goto BAD_A }\nproctype B(){ goto BAD_B }\ninit { skip }\n",
                "undefined label BAD_B",
            ),
            (
                "two_bad_remotes_lifo",
                "proctype T(){ L: skip }\nproctype A(){ assert(T[0]@BAD_A) }\nproctype B(){ assert(T[0]@BAD_B) }\ninit { skip }\n",
                "unknown labelname: BAD_B",
            ),
            // fatal PRECEDENCE: the FSM `get_lab` goto check fires before codegen's
            // `dohidden`, so an undefined-label goto beats a hidden-channel error even
            // though the hidden decl is declared first (review F4).
            (
                "goto_before_hidden",
                "hidden chan c = [1] of { byte };\nactive proctype P(){ goto BAD }\n",
                "undefined label BAD",
            ),
            // fatal PRECEDENCE: `gensrc` runs `putproc` (remotelab) BEFORE
            // `genheader`/`dohidden` and `genaddproc`/`put_pinit`, so a bad remote ref
            // beats a hidden-chan / array-param error (Opus review — remote sibling of F4).
            (
                "remote_before_hidden",
                "hidden chan c = [1] of { int };\nactive proctype Q(){ L: skip }\nactive proctype P(){ do :: (Q[0]@BADLABEL) -> skip od }\n",
                "unknown labelname: BADLABEL",
            ),
            (
                "remote_before_param",
                "proctype Z(byte a[2]){ skip }\nactive proctype Q(){ L: skip }\nactive proctype P(){ do :: (Q[0]@BADLABEL) -> skip od }\n",
                "unknown labelname: BADLABEL",
            ),
            // W1 (plans/PENDING-WORK.md): a `break` with no enclosing `do`/`for`
            // (C's `break_dest`, flow.c:830). A parse/flow-time fatal, so it rejects
            // in both `spin -a` and `spin -n` (see `sim_integration`).
            ("break_outside_loop", "init { break }\n", "misplaced break statement"),
            // W3: no startup process — no `active` proctype and no `init` (C's
            // `if (!run_lst)`, pangen2.c:675). A `run` in a non-startup proctype, or a
            // `never` claim, does not make it runnable. (`spin -n` instead reports
            // `0 processes created` — a `-a`-only reject.)
            ("no_runable_passive", "byte x;\nproctype P() { x = 1 }\n", "no runable process"),
            ("no_runable_run_only", "proctype P() { run P() }\n", "no runable process"),
            (
                "no_runable_never",
                "proctype P() { skip }\nnever { skip }\n",
                "no runable process",
            ),
            // `active [0]` starts ZERO instances, so `run_lst` stays empty — not
            // runnable (unlike `active`/`active [n>0]`, which are valid: ACCEPT).
            (
                "no_runable_active_zero",
                "active [0] proctype P() { skip }\n",
                "no runable process",
            ),
            // The count is a folded CONST EXPRESSION (spin.y:173, `const_expr->val`):
            // `0+0`, `1-1`, `2*0` all evaluate to 0 → not runnable (Tier-1/2 review).
            (
                "no_runable_active_zero_expr",
                "active [0 + 0] proctype P() { skip }\n",
                "no runable process",
            ),
            (
                "no_runable_active_zero_sub",
                "active [1 - 1] proctype P() { skip }\n",
                "no runable process",
            ),
            // A NAME count resolves to its global const initializer (spin.y:187):
            // `Z = 0` → 0 → not runnable; an uninitialized numeric global defaults to
            // 0 (C's `CONST 0` ini) → also not runnable.
            (
                "no_runable_active_name_zero",
                "int Z = 0;\nactive [Z] proctype P() { skip }\n",
                "no runable process",
            ),
            (
                "no_runable_active_name_uninit",
                "int Z;\nactive [Z] proctype P() { skip }\n",
                "no runable process",
            ),
            // W4: a receive storing into the SAME scalar var twice (pangen2.c:2923),
            // adjacent or not. A send (`c!v,v`), an array element (`c?a[0],a[0]`), a
            // struct, and `_` are all allowed (covered by the ACCEPT corpus/probes).
            (
                "recv_dup_scalar",
                "chan c = [2] of { byte, byte };\ninit { byte v; c?v,v }\n",
                "cannot use var ('v') in multiple msg fields",
            ),
            (
                "recv_dup_nonadjacent",
                "chan c = [3] of { byte, byte, byte };\ninit { byte v, w; c?v,w,v }\n",
                "cannot use var ('v') in multiple msg fields",
            ),
            // W7: a remote LABEL ref (`proc@label`) inside a `d_step` — C's `filterbad`
            // (dstep.c:130). Uniformly rejected across assert / printf / assignment and
            // the §3.9 `for`/`select` loop BOUND (the previously-documented residual),
            // while a remote label OUTSIDE a d_step stays valid. A remote VAR (`proc:var`)
            // is rejected in a CONDITION context (below) but valid in an assignment rhs /
            // send arg (`remote_var_in_dstep_assign_ok` accept-guard).
            (
                "remote_label_assert_dstep",
                "proctype Q() { L: skip }\ninit { d_step { assert(Q[0]@L) } }\n",
                "remote reference in d_step",
            ),
            (
                "remote_label_assign_dstep",
                "proctype Q() { L: skip }\ninit { int x; d_step { x = Q[0]@L } }\n",
                "remote reference in d_step",
            ),
            (
                "remote_label_for_bound_dstep",
                "proctype Q() { L: skip }\ninit { int i; d_step { for (i : 1 .. (Q[0]@L)) { skip } } }\n",
                "remote reference in d_step",
            ),
            (
                "remote_label_select_bound_dstep",
                "proctype Q() { L: skip }\ninit { int i; d_step { select (i : 1 .. (Q[0]@L)) } }\n",
                "remote reference in d_step",
            ),
            // A remote VAR (`proc:var`) inside a d_step is `filterbad`'s 'p' operator
            // too — rejected in a CONDITION context (assert / guard / bound), but ALLOWED
            // in an assignment rhs / send arg (see the `remote_var_in_dstep_assign_ok`
            // ACCEPT probe). Review-driven (the initial W7 wrongly allowed all vars).
            (
                "remote_var_assert_dstep",
                "proctype Q() { byte foo; L: skip }\ninit { d_step { assert(Q[0]:foo == 0) } }\n",
                "remote reference in d_step",
            ),
            (
                "remote_var_if_guard_dstep",
                "proctype Q() { byte foo; L: skip }\ninit { d_step { if :: Q[0]:foo -> skip :: else -> skip fi } }\n",
                "remote reference in d_step",
            ),
            (
                "remote_var_for_bound_dstep",
                "proctype Q() { byte foo; L: skip }\ninit { int i; d_step { for (i : 1 .. (Q[0]:foo)) { skip } } }\n",
                "remote reference in d_step",
            ),
            // W7 review follow-up: `filterbad` also rejects a `run` operator in a d_step
            // (dstep.c:118) — a bare `run` (a 'c' expression) or one in a guard. An
            // assignment rhs run (`x = run Q()`) passes filterbad but is caught at
            // codegen (`GenCode` fatal, pangen2.c:2443, distinct message). Both reject.
            (
                "run_op_dstep_bare",
                "proctype Q() { skip }\ninit { d_step { run Q() } }\n",
                "run operator in d_step",
            ),
            (
                "run_op_dstep_guard",
                "proctype Q() { skip }\ninit { d_step { if :: run Q() -> skip :: else fi } }\n",
                "run operator in d_step",
            ),
            (
                "run_assign_dstep",
                "proctype Q() { skip }\ninit { int x; d_step { x = run Q() } }\n",
                "run' in d_step sequence",
            ),
            // W5/W6: a label on the FIRST element of a nested atomic/d_step/block is
            // "placed incorrectly" (C's `close_seq`, flow.c:161) — the label must
            // prefix the whole block (`Label: atomic {…}`, which is VALID: ACCEPT). A
            // leading decl or a non-first label is fine (ACCEPT — covered elsewhere).
            // (`spin -n` also rejects; its exact multi-line `error: (…) =====>` text is
            // a documented diagnostic-text residual — the reject itself is faithful.)
            (
                "label_first_in_atomic",
                "active proctype P() { atomic { L: skip; skip } }\n",
                "placed incorrectly",
            ),
            (
                "label_first_in_dstep",
                "active proctype P() { d_step { L: skip; skip } }\n",
                "placed incorrectly",
            ),
            (
                "label_first_in_block",
                "active proctype P() { { L: skip; skip } }\n",
                "placed incorrectly",
            ),
            // W5/W6 review follow-up: the same `close_seq` rule for an `unless`
            // operand (`do_unless`, flow.c:229-270) — a leading label on the bare
            // normal (`close_seq(2)`), a `{…}` block normal/escape (`close_seq(5)`),
            // or the bare escape (`close_seq(1)`). All rejected; the operand path
            // (`build_operand_seq`) previously bypassed the check.
            (
                "label_unless_normal_bare",
                "active proctype P() { L: skip unless { skip } }\n",
                "placed incorrectly",
            ),
            (
                "label_unless_normal_block",
                "active proctype P() { { L: skip } unless { skip } }\n",
                "placed incorrectly",
            ),
            (
                "label_unless_escape_block",
                "active proctype P() { { skip } unless { L: skip } }\n",
                "placed incorrectly",
            ),
            (
                "label_unless_escape_bare",
                "active proctype P() { skip unless L: skip }\n",
                "placed incorrectly",
            ),
            // W2: writing to a non-lvalue inline actual. C never parses the inline body
            // at its definition — it re-lexes it at the call site with the actual's TEXT
            // spliced in for the formal (spinlex.c:1076/1851). So `inline f(a){a=1} f(3)`
            // splices `3 = 1`, a syntax error (`ana_stmnt`). The port reproduces this
            // faithfully (raw-text re-lex, no heuristic): the spliced body fails to
            // re-parse as a block — a non-lvalue const write/incr/index leaves the `= …`
            // / `++` / `[…]` with no valid statement, so the block's `}` is never reached
            // (M3 parse-time expansion → "expected '}'"). A variable actual (`f(y)`,
            // `f(arr[0])`) and a READ of a const actual are valid; a recv MATCH on a
            // const actual (`c?a` with `a=msg`) is valid too (abp.pml). The `a[0]=1`
            // shape (splices `3[0]=1`) is rejected too — the old write-heuristic missed
            // it because the write target carried an index.
            (
                "inline_write_const_actual",
                "inline f(a) { a = 1 }\ninit { f(3) }\n",
                "expected '}'",
            ),
            (
                "inline_incr_const_actual",
                "inline f(a) { a++ }\ninit { f(3) }\n",
                "expected '}'",
            ),
            (
                "inline_write_indexed_const_actual",
                "inline f(a) { a[0] = 1 }\ninit { f(3) }\n",
                "expected '}'",
            ),
            // The two substitution fatals C raises at the call-site re-lex before
            // splicing a formal (spinlex.c:1865-1888), ported into the lexer's
            // redirect (`inline_actual_for`). (1865) the actual text IS another
            // formal's name — "would be cyclic":
            (
                "inline_cyclic_formal_actual",
                "inline f(a,b) { a = 1 }\nactive proctype P() { byte b; byte x; f(b,x) }\n",
                "contains replacement value",
            ),
            // (1878) the formal's name occurs in the actual next to a `.` (used as a
            // struct field/base):
            (
                "inline_formal_as_struct_field",
                "typedef T { byte a };\nT s;\ninline f(a) { a = 1 }\nactive proctype P() { f(s.a) }\n",
                "used in structure name",
            ),
            // A `run` expression as an inline actual: C's `IArg_cont` concatenates the
            // actual's tokens with no separators (spinlex.c:1965), mangling `run Q()`
            // to the undeclared identifier `runQ()`; the port renders it spaceless too,
            // so the body re-parse rejects it (C: "undeclared variable: runQ").
            (
                "inline_run_actual_mangled",
                "inline usepid(p) { assert(p >= 0) }\nproctype Q() { skip }\ninit { usepid(run Q() priority 3) }\n",
                "expected ')'",
            ),
            // C1: `huntele` goto-chain fatals (pangen1.c:1240-1272). A goto whose resolved
            // label is the goto itself is an "infinite goto loop"; a non-self goto cycle is
            // a "confusing control structure". The port used to ACCEPT these and emit a
            // plausible-but-wrong pan.* (find_target `None`); now it rejects like C.
            ("goto_self_loop", "active proctype P() {\nL: goto L\n}\n", "infinite goto loop"),
            (
                "goto_cycle",
                "active proctype P() {\nL0: goto L1;\nL1: goto L0\n}\n",
                "confusing control structure",
            ),
            // C3 (`cross_dsteps` / `Rjumpslocal` "jump into / non_local jump in d_step
            // sequence") is a DOCUMENTED RESIDUAL — a blanket boundary test false-rejects
            // valid Promela (a goto out of a d_step nested in a `{…}`/`atomic` block is
            // accepted by C), so the port keeps the pre-existing lenience. See
            // `fsm::check_goto_fatals` + SPIN-RS-REMAINING-GAPS C3. No reject probe here.
            // C5: `active [NAME]` with an undeclared / non-const-initialized count
            // (spin.y:177-188). The const-init path (`byte Z=5; active[Z]`) stays valid.
            ("active_undeclared", "active[undeclared] proctype P() { skip }\n", "undeclared variable undeclared"),
            (
                "active_need_const",
                "byte g;\nbyte z = g + 1;\nactive[z] proctype P() { skip }\n",
                "need constant initializer for z",
            ),
        ],
    );
}

/// B6 (+ C1/C3/C5): the port reproduces C's `spin: <file>:<line>, Error: <msg>` fatal
/// prefix BYTE-FOR-BYTE (modulo trailing-newline count) for the fatals whose line is a
/// clean AST node — the goto family (`huntele`), the `active [NAME]` count, a double-store
/// recv, and the shared flow `non_fatal`s (undefined-label goto / misplaced break / np_).
/// The codegen-`lineno` fatals (`dohidden` hidden channel, `no runable process`, the
/// `put_pinit` array param, `filterbad` remote-in-d_step) report C's global `lineno` at
/// genheader/gensrc time — a documented B1-class residual, rendered without a line, so
/// they are NOT in this byte-exact set (only in `invalid_input_fatals_match_oracle`).
#[test]
fn reject_text_matches_oracle() {
    assert_reject_text(
        "reject_text",
        &[
            // goto family (C1/C3) — line is the goto's own line.
            ("self_loop", "active proctype P() {\nL: goto L\n}\n"),
            (
                "self_loop_deep",
                "active proctype P() {\n  int x;\n  x++;\nL: goto L\n}\n",
            ),
            (
                "cycle",
                "active proctype P() {\nL0: goto L1;\nL1: goto L0\n}\n",
            ),
            // (C3 cross_dsteps "jump into d_step" is a documented residual — a blanket
            // boundary test false-rejects valid Promela; the port keeps the pre-existing
            // lenience. See check_goto_fatals / SPIN-RS-REMAINING-GAPS C3. No probe here.)
            // active[NAME] (C5) — line is the `active` clause's line (single & multi-line).
            (
                "active_undecl",
                "active[undeclared] proctype P() { skip }\n",
            ),
            (
                "active_undecl_ml",
                "active[undeclared]\nproctype P() {\n  skip\n}\n",
            ),
            (
                "active_need_const",
                "byte g;\nbyte z = g + 1;\nactive[z] proctype P() { skip }\n",
            ),
            // C5 review follow-up: C does NOT fold a variable initializer, so a foldable
            // ARITHMETIC init (`int Z = 3+4`) is still "need constant initializer" — the
            // check keys on a literal CONST node, not `fold_const`.
            (
                "active_foldable_arith",
                "int Z = 3+4;\nactive [Z] proctype P() { skip }\n",
            ),
            // C5 review follow-up: a FORWARD reference (Z declared after the clause) is
            // "undeclared variable" — C sees only globals declared before the header.
            (
                "active_forward_ref",
                "active [Z] proctype P() { skip }\nint Z = 5;\n",
            ),
            // recv double-store (W4) — line is the recv statement's line.
            (
                "recv_dup",
                "chan c = [2] of { byte, byte };\nactive proctype P() {\n  byte v;\n  c?v,v\n}\n",
            ),
            // shared flow non_fatals — line already threaded (B6 easy win).
            ("undef_goto", "active proctype P() {\n  goto NOWHERE\n}\n"),
            ("misplaced_break", "active proctype P() {\n  break\n}\n"),
            ("np_outside_claim", "active proctype P() {\n  np_\n}\n"),
            // C7: a label inside an inline body — the W18 verbatim block, at the CALL SITE
            // for a return-rewrite (rval) inline, at the DEF line for a plain-call inline.
            (
                "c7_inline_rval",
                "inline f(y) { L: return y }\nactive proctype P() {\n  int x;\n  x = f(3)\n}\n",
            ),
            (
                "c7_inline_plain",
                "inline g() { L: skip }\nactive proctype P() {\n  g()\n}\n",
            ),
            // C7-adjacent: a direct labeled statement in a nested block (already byte-exact).
            (
                "c7_direct_block",
                "active proctype P() {\n  { L: skip }\n}\n",
            ),
            // B12: a duplicate name in one `mtype = {...}` list (setmtype, sym.c:442). The
            // line is the list's FIRST name (`m->ln`): line 1 single-line, the first-name
            // line multi-line. (A name repeated across SEPARATE mtype decls is instead a
            // syntax error — the 2nd occurrence lexes as a constant — a distinct case.)
            (
                "b12_mtype_dup",
                "mtype = { a, b, a };\nactive proctype P() { skip }\n",
            ),
            (
                "b12_mtype_dup_ml",
                "mtype = {\n  a,\n  b,\n  a\n};\nactive proctype P() { skip }\n",
            ),
            (
                "b12_mtype_dup_named",
                "mtype:foo = { a, a };\nactive proctype P() { skip }\n",
            ),
        ],
    );
}

/// C3 regression guard (no oracle needed): a `goto` OUT of a `d_step` from inside a nested
/// `{…}`/`atomic` block is VALID Promela — the oracle accepts it and emits pan.*. An
/// earlier over-eager `cross_dsteps` port (a blanket `D_ATOM`-boundary test) FALSE-REJECTED
/// these; the check was reverted (see `fsm::check_goto_fatals`). This locks in that the port
/// still GENERATES (returns `Ok`) for them. (Their pan.m has a separate, pre-existing
/// d_step-nested-block-goto codegen divergence — a documented residual — so byte-exactness
/// is NOT asserted here; the point is only that no valid model is rejected.)
#[test]
fn goto_out_of_dstep_in_block_not_rejected() {
    for (name, src) in [
        (
            "nested-block",
            "active proctype P() {\n  d_step { { goto OUT } };\nOUT: skip\n}\n",
        ),
        (
            "nested-block-midseq",
            "active proctype P() { byte x;\n  d_step { x=1; { goto OUT }; x=2 };\nOUT: skip\n}\n",
        ),
        (
            "nested-atomic",
            "active proctype P() { byte x;\n  d_step { x=1; atomic { goto OUT }; x=2 };\nOUT: skip\n}\n",
        ),
    ] {
        let prog = spin_parser::parse_program(src).unwrap_or_else(|e| panic!("{name}: parse: {e}"));
        assert!(
            spin_pangen::generate(&prog, "/tmp/m.pml").is_ok(),
            "{name}: port must NOT reject a valid goto-out-of-d_step-in-block model"
        );
    }
}

/// W10: an UNUSED inline is accepted even when its body would not parse. C raw-
/// captures each inline body at its definition and only re-lexes/parses it at a call
/// site (`prep_inline`, spinlex.c:1183), so a never-called inline whose body is
/// syntactically bogus is never parsed and stays legal — the whole model compiles
/// byte-for-byte as if the inline were absent. The port matches this by storing the
/// raw body text and parsing it only on expansion. (A NON-empty bogus body warns
/// nothing — `firstchar` is cleared; the truly-empty `{ }` warning is `diag-empty-
/// inline`.) Byte-exact on the six pan.* AND an empty gen.txt on both sides.
#[test]
fn unused_inline_unparseable_body_accepted() {
    assert_gen_txt(
        "unused-inline-bogus-body",
        &[
            ("semi", "inline foo() { ; }\nactive proctype P() { skip }\n"),
            (
                "bad-assign",
                "inline foo() { x = = 1 }\nactive proctype P() { skip }\n",
            ),
            (
                "else-bare",
                "inline foo() { else }\nactive proctype P() { skip }\n",
            ),
            (
                "garbage",
                "inline foo() { 1 2 3 }\nactive proctype P() { skip }\n",
            ),
            (
                "dangling-fi",
                "inline foo() { fi }\nactive proctype P() { skip }\n",
            ),
        ],
    );
}

/// W7 accept-guard: a remote VAR (`proc:var`) inside a `d_step` is VALID (and
/// byte-exact) in an assignment rhs or a send arg — `filterbad`'s ntyp switch does not
/// cover ASSGN/SEND, so C emits a full verifier. Guards against the remote-var reject
/// (`remote_var_*_dstep`) over-reaching into these contexts.
#[test]
fn remote_var_in_dstep_assign_ok() {
    assert_all(
        "remote_var_dstep_ok",
        &[
            (
                "assign_rhs",
                "proctype Q() { byte foo; L: skip }\ninit { int x; d_step { x = Q[0]:foo } }\n",
            ),
            (
                "send_arg",
                "proctype Q() { byte foo; L: skip }\nchan c = [1] of { int };\ninit { d_step { c!Q[0]:foo } }\n",
            ),
        ],
    );
}

/// §3.8 proctype-to-proctype remote **label** ref `Q[i]@L` from a *live* proctype
/// (not a claim). C's `rem_lab` (main.c:1424) sets the referenced label symbol's
/// `type = LABEL` in the *referring* proctype's context, so `c_splurge_any` counts it
/// and emits the `local vars proc N (P):` header — even though `c_var` prints nothing
/// for a LABEL. `remote::decompose` already rewrites the ref to `EQ(RemotePc,
/// RemoteLabelNum)`; the fix is the `c_splurge_any` scan for `RemoteLabelNum` in the
/// referrer's body. Byte-exact on all six artifacts. (A *mutual* ref is invalid input
/// — the second-declared proctype's name is a forward PNAME, so C's parser fatals with
/// `saw '@'`; that is §3.10, not covered here.)
#[test]
fn remote_label_ref_matches_oracle() {
    assert_all(
        "remote_label_ref",
        &[
            // basic: P references Q's label; Q's label is on an assignment
            (
                "basic",
                "active proctype Q() { byte q; L: q = 1; goto L }\nactive proctype P() { do :: (Q[0]@L) -> break od }\n",
            ),
            // referrer ALSO has a local var (header + the var dump)
            (
                "withvar",
                "active proctype Q() { L: skip; goto L }\nactive proctype P() { byte x; do :: (Q[0]@L) -> x = 1; break od }\n",
            ),
            // array-instance target `Q[1]@L`
            (
                "arr",
                "active [2] proctype Q() { L: skip; goto L }\nactive proctype P() { do :: (Q[1]@L) -> break od }\n",
            ),
            // target label sits on a `goto` (exercises `fix_dest`'s skip insertion)
            (
                "goto",
                "active proctype Q() { M: skip; L: goto M }\nactive proctype P() { do :: (Q[0]@L) -> break od }\n",
            ),
            // two distinct labels referenced from one proctype (still one header)
            (
                "tworefs",
                "active proctype Q() { A: skip; B: skip; goto A }\nactive proctype P() { do :: (Q[0]@A) -> break :: (Q[0]@B) -> break od }\n",
            ),
            // `init` as the referrer (c_splurge_any excludes only claims/traces)
            (
                "init",
                "active proctype Q() { L: skip; goto L }\ninit { do :: (Q[0]@L) -> break od }\n",
            ),
            // ref nested in `atomic` (seq_visit recursion into compound bodies)
            (
                "nested",
                "active proctype Q() { L: skip; goto L }\nactive proctype P() { atomic { do :: (Q[0]@L) -> break od } }\n",
            ),
        ],
    );
}

/// §3.9 (M7.5e) — a remote **label** as a `for`/`select` loop BOUND, e.g.
/// `for (i : 1 .. (Q[0]@L))`. `remote::decompose` + `collect_visible_labels` now walk
/// the `ForRange::Range` bounds (like the already-handled `Select`), and
/// `build_for_range`/`build_select` fire `fix_dest` for the bound expressions BEFORE
/// building the init/guard elements — C does it at parse (spin.y:602), so a bound
/// whose label marks a `goto` splits with its `Unique` numbered ahead of the loop
/// scaffolding (the corner that previously made only the `for` case bail). Byte-exact
/// on all six artifacts; the shared `spin-flow` change is sim-gated by the multi-seed
/// sweep.
#[test]
fn for_select_remote_bound_matches_oracle() {
    assert_all(
        "for_select_remote_bound",
        &[
            // for-bound remote label (previously bailed with empty pan.t/m/b)
            (
                "for",
                "active proctype Q() { L: skip }\nactive proctype P() { int i; for (i : 1 .. (Q[0]@L)) { skip } }\n",
            ),
            // select-bound remote label
            (
                "select",
                "active proctype Q() { L: skip }\nactive proctype P() { int i; select (i : 1 .. (Q[0]@L)) }\n",
            ),
            // fix_dest timing: the bound's label sits on a `goto` (splits mid-numbering)
            (
                "for_goto",
                "active proctype Q() { L: goto e; e: skip }\nactive proctype P() { int i; for (i : 1 .. (Q[0]@L)) { skip } }\n",
            ),
            (
                "select_goto",
                "active proctype Q() { L: goto e; e: skip }\nactive proctype P() { int i; select (i : 1 .. (Q[0]@L)) }\n",
            ),
            // both bounds remote labels, lo's on a goto
            (
                "both_bounds",
                "active proctype Q() { A: goto z; z: skip; B: skip }\nactive proctype P() { int i; for (i : (Q[0]@A) .. (Q[0]@B)) { skip } }\n",
            ),
            // for with a real body statement (exercises body numbering after the split)
            (
                "for_body",
                "active proctype Q() { L: skip }\nactive proctype P() { int i; int s=0; for (i : 1 .. (Q[0]@L)) { s = s + i } }\n",
            ),
        ],
    );
}

/// §3.3 remote variable in an `ltl {}` formula — `P[i]:v`. The parse is seeded with
/// the model's proctype names so `P` classifies as a PNAME (else the `:` is a ternary
/// else-branch); comwork's `ltl_mode` renders the echo/claim-text form `P[i]:v`
/// (colon) so the claim-text re-parse recovers the `RemoteVar`; and has_remvar forces
/// merger=0 + dataflow=0 (REM_VARS/REM_REFS). Byte-exact on all six artifacts.
#[test]
fn remote_var_in_ltl_matches_oracle() {
    assert_all(
        "remote_var_ltl",
        &[
            ("eq", "active proctype P() { byte x; L: x=1; goto L }\nltl p { [] (P[0]:x == 1) }\n"),
            ("noidx", "active proctype P() { byte x; L: x=1; goto L }\nltl q { <> (P:x != 0) }\n"),
            ("arr", "active [2] proctype P() { byte x; L: x=1; goto L }\nltl r { [] (P[1]:x == 0) }\n"),
            ("implies", "byte g;\nactive proctype P() { byte x; L: x=1; goto L }\nltl m { [] ((P[0]:x == 1) -> (g == 0)) }\n"),
            ("two", "active proctype P() { byte x; L: x=1; goto L }\nactive proctype Q() { byte y; M: y=1; goto M }\nltl t { [] (P[0]:x == Q[0]:y) }\n"),
            // A remote var nested in the pid INDEX of another remote var. C's global
            // `ltl_mode` (pangen3.c:497) renders every remote var in the formula with the
            // `:` form — so the nested `P[0]:i` in the index must ALSO be colon, or its
            // claim-text re-parse produces the wrong AST.
            ("nest_pid", "active [3] proctype P() { byte v; byte i; L: v=1; goto L }\nltl np { [] (P[P[0]:i]:v == 0) }\n"),
            // A remote var as a plain array index (through `put_varref`'s index path).
            ("nest_arr", "byte arr[3];\nactive proctype P() { byte i; L: i=1; goto L }\nltl na { [] (arr[P[0]:i] == 0) }\n"),
            // A target-variable index on the remote var (`P[0]:v[j]`). C's ltl_mode echo
            // (pangen3.c:504-506) prints ONLY `P[0]:v` — it drops the target index — and
            // the claim is built from that lossy echo, so it is dropped there too.
            ("nest_vidx", "active proctype P() { byte v[3]; byte i; L: i=1; goto L }\nltl nv { [] (P[0]:v[P[0]:i] == 0) }\n"),
        ],
    );
}

/// §3.6 struct-field channels: a `chan c = [N] of {…}` field inside a `typedef` is a
/// real per-instance queue (`ini_struct`/`cpnn`, structs.c:342). The port registers a
/// `ChanFacts` per instance field (`facts::scan_decl_struct_chans`) at the correct
/// `qmake` qid — globals type-grouped (all top-level chans, THEN struct fields;
/// `doglobal` INIV `Types[]` order), locals in pure declaration order (`dolocal` INIV) —
/// so NQS, the `Q{qid}` structs, ASYNC/SYNC (counted once per typedef field, even
/// uninstantiated), `Mpars`, `addqueue`, and every `qsend`/`qrecv`/… case fall out of the
/// existing queue machinery; `walk_struct` INIV emits `foo.c = addqueue(...)`; and
/// `getNid`/`name` descend `foo.c!x`/`foo.c?y` send/recv to the leaf field. Byte-exact on
/// all six artifacts.
#[test]
fn struct_field_chan_matches_oracle() {
    assert_all(
        "struct_field_chan",
        &[
            // global struct chan field, no send/recv (queue init only)
            (
                "init",
                "typedef T { chan c = [2] of { byte }; byte x };\nT foo;\ninit { foo.x = 1 }\n",
            ),
            // global: send AND recv on the field channel
            (
                "sendrecv",
                "typedef T { chan c = [2] of { byte }; byte x };\nT foo;\ninit { foo.c!5; foo.c?foo.x }\n",
            ),
            // local (proctype) struct chan field
            (
                "local",
                "typedef T { chan c = [2] of { byte }; byte x };\nproctype P() { T foo; foo.c!5; foo.c?foo.x }\ninit { run P() }\n",
            ),
            // nested struct: the chan field is inside an inner struct (`foo.i.c`)
            (
                "nested",
                "typedef Inner { chan c = [1] of { byte } };\ntypedef Outer { Inner i; byte y };\nOuter foo;\ninit { foo.i.c!3; foo.i.c?foo.y }\n",
            ),
            // two chan fields with a scalar between (qid ordering within a struct)
            (
                "multi",
                "typedef T { chan a = [2] of { byte }; byte m; chan b = [1] of { short } };\nT foo;\ninit { foo.a!1; foo.b!2; foo.a?foo.m }\n",
            ),
            // mtype message field (per-field mtype comment on the queue)
            (
                "mtype",
                "mtype = { RED, GREEN };\ntypedef T { chan c = [2] of { mtype, byte } };\nT foo; mtype col;\ninit { foo.c!RED,7; foo.c?col,foo.c }\n",
            ),
            // rendezvous (0-slot) struct chan field (SYNC, is_rv addqueue)
            (
                "rv",
                "typedef T { chan c = [0] of { byte } };\nT foo;\nactive proctype S() { foo.c!9 }\nactive proctype R() { byte y; foo.c?y }\n",
            ),
            // a top-level chan AND a struct field chan (global type-grouped qids)
            (
                "mixed",
                "typedef T { chan c = [2] of { byte } };\nchan g = [1] of { byte };\nT foo;\ninit { g!1; foo.c!2; foo.c?foo.c }\n",
            ),
            // a struct-TYPED message field inside the field channel
            (
                "structmsg",
                "typedef M { byte a; short b };\ntypedef T { chan c = [2] of { M } };\nT foo; M msg;\ninit { foo.c!msg.a,msg.b; foo.c?msg.a,msg.b }\n",
            ),
            // an uninstantiated typedef chan field still bumps ASYNC/Mpars (ch_init at
            // parse), while only the instantiated `g` gets a queue (NQS 1)
            (
                "uninst",
                "typedef T { chan c = [2] of { byte, int, short } };\nchan g = [1] of { bit };\ninit { g!1 }\n",
            ),
            // a chan-ARRAY field (`chan c[2]`) = N queues at consecutive qids, per-element
            // addqueue + per-element logval (the `sp->ini->ntyp == CHAN` array path)
            (
                "chanarr",
                "typedef T { chan c[2] = [1] of { byte } };\nT foo;\ninit { foo.c[0]!1; foo.c[1]!2 }\n",
            ),
            // ...with a channel-status op, exercising the `q_cond` per-element done_case
            (
                "chanarr_qcond",
                "typedef T { chan c[2] = [1] of { byte } };\nT foo;\nactive proctype P() { foo.c[0]!1; (nempty(foo.c[0])) -> foo.c[0]?_ }\n",
            ),
        ],
    );
}

/// §3.6 tail: a struct *array* whose element type contains a channel field needs a
/// per-element channel Nid + queue (`ini_struct`'s `for i` loop, structs.c:313). This is
/// ported (M5.2/M7.5b): the walkers loop the field's `nel`, so `pan.t` is byte-exact. The
/// `init {}` variant here complements `struct_array_chan_field_matches_oracle`.
#[test]
fn struct_field_chan_array_matches_oracle() {
    // §3.13 (M5.2): a struct-ARRAY with a chan field is now byte-exact (was a clean
    // bail). This `init {}` variant complements `struct_array_chan_field_matches_oracle`.
    assert_all(
        "struct_field_chan_array",
        &[(
            "init",
            "typedef T { chan c = [2] of { byte } };\nT foo[2];\ninit { foo[0].c!1 }\n",
        )],
    );
}

/// "bad else" (`if_seq`, flow.c:424): an if/do with an `else` option AND a non-else
/// option whose guard references a channel (send/recv/full/…) sets `has_badelse` →
/// `#define HAS_BADELSE` + `NOREDUCE`, and marks the `else` transition Global
/// (`has_global(ELSE) = n->val`, pangen2.c:2286). Byte-exact on all six artifacts.
#[test]
fn badelse_matches_oracle() {
    assert_all(
        "badelse",
        &[
            // never claim: channel-status guard + else (the reviewer's case)
            (
                "never",
                "chan c = [1] of { byte };\nactive proctype P() { c!1 }\nnever { do :: nempty(c) -> break :: else od }\n",
            ),
            // do-loop with a send guard + else
            (
                "send",
                "chan c = [1] of { byte };\nactive proctype P() { do :: c!1 :: else -> break od }\n",
            ),
            // if with a recv guard + else
            (
                "recv",
                "chan c = [1] of { byte };\nactive proctype P() { byte x; if :: c?x :: else fi }\n",
            ),
            // if with a full() probe guard + else
            (
                "full",
                "chan c = [1] of { byte };\nactive proctype P() { if :: full(c) -> skip :: else fi }\n",
            ),
            // control: else WITHOUT any channel guard is NOT a bad else (no HAS_BADELSE)
            (
                "plain",
                "byte g;\nactive proctype P() { if :: (g==1) -> skip :: else fi }\n",
            ),
        ],
    );
}

/// `if_seq` else-move (flow.c:405): an `else` option not already last is moved to the
/// END of the option list (so it is the fallback). Element numbering stays source-order;
/// only the branch's option chain order changes. Byte-exact vs the oracle.
#[test]
fn else_not_last_matches_oracle() {
    assert_all(
        "else_not_last",
        &[
            // else first, plain condition after (no channel)
            (
                "plain",
                "byte g;\nactive proctype P() { if :: else :: (g==1) -> skip fi }\n",
            ),
            // else in the middle of three options
            (
                "middle",
                "byte g;\nactive proctype P() { if :: (g==1) :: else :: (g==2) fi }\n",
            ),
            // else first + a channel guard after (else-move AND bad-else together)
            (
                "chan",
                "chan c = [1] of { byte };\nactive proctype P() { if :: else :: nempty(c) -> skip fi }\n",
            ),
        ],
    );
}

/// `xr`/`xs` exclusive-channel assertions (`setxus`, sym.c:318): set `has_xu`, so every
/// send emits the `q_S_check` guard and every recv the `q_R_check` guard (`#if
/// !defined(XUSAFE) && !defined(NOREDUCE)`, pangen2.c:2596/2751), plus the `setq_claim`
/// dumpclaims block. The assertion is honored in any process (proctype/init) — not just a
/// proctype top-level. Byte-exact on all six artifacts.
#[test]
fn xr_xs_matches_oracle() {
    assert_all(
        "xr_xs",
        &[
            // xr on a global, asserted + used inside `init` (not a proctype)
            (
                "init",
                "chan c = [2] of { byte };\ninit { xr c; c!1 }\n",
            ),
            // xr receive side
            (
                "recv",
                "chan c = [2] of { byte };\nactive proctype P() { xr c; byte y; c?y }\n",
            ),
            // xs sender + xr receiver in two proctypes
            (
                "sendrecv",
                "chan c = [2] of { byte };\nactive proctype S() { xs c; c!1 }\nactive proctype R() { xr c; byte y; c?y }\n",
            ),
        ],
    );
}

/// A `d_step` whose first statement is a channel op needs its executability guard
/// hoisted to the d_step entry (`putcode`, dstep.c:205): send → `if ((boq != -1) ||
/// !(!q_full(ch))) continue;` (dstep.c:246), recv → `if (!(((q_len(ch))…))) continue;`
/// (the recv-statement TestOnly form, pangen2.c:2694). Byte-exact on all six artifacts.
#[test]
fn dstep_channel_guard_matches_oracle() {
    assert_all(
        "dstep_chan",
        &[
            // send first
            (
                "send",
                "chan c = [2] of { byte };\ninit { d_step { c!1; c!2 } }\n",
            ),
            // send-only d_step in a proctype
            (
                "send1",
                "chan c = [1] of { byte };\nactive proctype P() { d_step { c!1 } }\n",
            ),
            // recv first (global store var)
            (
                "recv",
                "chan c = [2] of { byte };\nbyte y;\ninit { c!1; d_step { c?y; y++ } }\n",
            ),
            // recv with an eval-match arg
            (
                "evalrecv",
                "chan c = [2] of { byte };\nbyte y;\ninit { c!5; d_step { c?eval(y); y++ } }\n",
            ),
            // recv first on a RENDEZVOUS ([0]) channel — the u_sync boq/q_zero alternation
            // (`(boq == -1 && …) || (boq == ch && q_zero(ch))`, pangen2.c:2696-2703)
            (
                "rv_recv",
                "chan c = [0] of { byte };\nbyte y;\ninit { d_step { c?y; y++ } }\n",
            ),
            // a rendezvous recv-first d_step with a buffered channel also present (u_sync
            // is model-wide, so the boq alternation appears; regression guard for the
            // `now.cq_len` splice bug)
            (
                "rv_mixed",
                "chan c = [2] of { byte };\nchan r = [0] of { byte };\nbyte y;\ninit { c!1; d_step { c?y; y++ } }\n",
            ),
            // a rendezvous POLL recv (`c?<y>`, val>=2) first — the q_zero alternation is
            // omitted (pangen2.c:2700 `val<=1`). NB the oracle itself emits unbalanced
            // parens here (a SPIN quirk); we reproduce it byte-for-byte.
            (
                "rv_poll",
                "chan c = [0] of { byte };\nbyte y;\ninit { d_step { c?<y>; y++ } }\n",
            ),
            // d_step starting with a guarded `if` — `CollectGuards` ORs the option guards
            // (`if (!((boq==-1 && g==2) || (boq==-1 /* else */)))`, dstep.c:147)
            (
                "if_guard",
                "byte g;\ninit { g = 1; d_step { if :: g == 2 -> skip :: else -> g = 3 fi } }\n",
            ),
            // ...with a channel-recv option in the guarded if (recv guard in CollectGuards)
            (
                "if_chan",
                "chan c = [1] of { byte };\nbyte g;\ninit { c!1; d_step { if :: g == 2 -> skip :: c?g -> skip :: else -> g=3 fi } }\n",
            ),
        ],
    );
}

/// `unless` with a BARE-statement normal body (`x=1 unless (x==2)`): `do_unless`
/// (flow.c:229) numbers a bare normal body INSIDE the reduction, AFTER the (also-bare)
/// escape — so the escape gets the lower seqno. A BLOCK normal body is numbered at its
/// source position (before the escape). §3.4's port only covered block normal bodies.
/// Byte-exact on all six artifacts across bare/block × bare/block.
#[test]
fn unless_bare_body_matches_oracle() {
    assert_all(
        "unless_bare",
        &[
            // bare normal, bare escape (escape numbered first)
            ("bare_bare", "init { byte x; x=1 unless (x==2) }\n"),
            // bare normal, block escape
            (
                "bare_block",
                "init { byte x; x=1 unless { x==2 -> x=3 } }\n",
            ),
            // block normal, bare escape (normal numbered first — regression guard)
            ("block_bare", "init { byte x; { x=1 } unless (x==2) }\n"),
            // block normal, block escape (the §3.4-covered shape)
            ("block_block", "init { byte x; { x=1 } unless { x==2 } }\n"),
        ],
    );
}

/// Block-scope variable naming (`disambiguate`, sym.c:50): a variable declared inside a
/// NESTED block (`{}`/atomic/d_step within a proctype body) is renamed `_seq0_seq1_…_name`
/// (its `CurScope`), and in-scope references resolve to the mangled name; a top-level
/// local / global is unchanged. Covered here for CHANNEL declarations (whose queue init
/// stays at process startup, so no inline-init element is needed). Byte-exact on all six.
#[test]
fn block_scope_chan_decl_matches_oracle() {
    assert_all(
        "block_scope_chan",
        &[
            // chan declared + used inside an atomic block
            (
                "atomic",
                "init { atomic { chan c = [2] of { byte }; c!1 } }\n",
            ),
            // chan declared + used inside a plain `{}` block
            ("block", "init { { chan c = [2] of { byte }; c!7 } }\n"),
            // chan in an atomic inside a proctype (mangled name in a P-struct)
            (
                "proc",
                "active proctype P() { atomic { chan c = [1] of { byte }; c!9 } }\n",
            ),
        ],
    );
}

/// §3.5 embedded C — global `c_code { ... }` / `c_decl { ... }` fragments
/// (Stage K.5a). A fragment is plunked verbatim into pan.c (`c_decl` before
/// `#include "pan.h"`, `c_code` after the verifier globals) and registered in
/// `code_lookup[]` (reverse parse order). Any embedded C also sets `has_code`,
/// which disables the deadvar auto-hide (a write-only global stays `now.g`).
#[test]
fn c_code_frag_matches_oracle() {
    assert_all(
        "c_code_frag",
        &[
            // a single global c_code fragment (write-only `g` stays in the vector)
            (
                "frag",
                "byte g;\nc_code { int shared = 0; }\nactive proctype P() { g = 1 }\n",
            ),
            // a c_decl fragment (plunked before the pan.h include)
            (
                "decl",
                "byte g;\nc_decl { extern int foo; }\nactive proctype P() { g = 1 }\n",
            ),
            // multiple frags + a c_decl, interleaved: code_lookup lists them in
            // reverse parse order; the verbatim blocks in parse order.
            (
                "multi",
                "byte g; byte h;\nc_code { int a = 1; }\nc_decl { struct foo { int x; }; }\nc_code { char *s = \"hi %d\\n\"; }\nactive proctype P() { g = 1; h = g }\n",
            ),
            // a read+written global (deadvar would not hide it anyway): isolates
            // the fragment emission from the has_code deadvar effect.
            (
                "readvar",
                "byte g;\nc_code { void f(void){} }\nactive proctype P() { g = 1; g = g + 1 }\n",
            ),
            // an empty c_code body.
            (
                "empty",
                "byte g;\nc_code { }\nactive proctype P() { g = 1 }\n",
            ),
        ],
    );
}

/// §3.5 embedded C — `c_code { ... }` statements (Stage K.5b). A c_code statement
/// is one transition: the settr echo is `{c_codeN}`, pan.m plunks the body inside
/// `{ sv_save(); ... }` + a `c_update` capture, pan.b undoes it with `sv_restor()`.
/// The settr `g` (global) flag comes from `glob_inline` (body mentions `now.` or a
/// `(` call). c_code is never merged (`eligible`, pangen5.c:135). A c_code inside a
/// d_step uses the GenCode form (no sv_save/c_update); as the d_step's FIRST
/// statement it bails cleanly (unported `default` guard).
#[test]
fn c_code_stmt_matches_oracle() {
    assert_all(
        "c_code_stmt",
        &[
            // a c_code statement + a following global fragment (code_lookup order)
            (
                "stmt",
                "byte g;\nactive proctype P() {\n  c_code { shared++; };\n  g = 1\n}\nc_code { int shared = 0; }\n",
            ),
            // body references now. -> settr g flag = 1 (glob_inline)
            (
                "glob",
                "byte g;\nactive proctype P() {\n  c_code { now.g = now.g + 1; };\n  g = 2\n}\n",
            ),
            // a c_code inside an atomic block
            (
                "atomic",
                "byte g;\nactive proctype P() {\n  atomic { c_code { printf(\"hi\\n\"); }; g = 1 }\n}\n",
            ),
            // two consecutive c_code statements are NOT merged (pangen5.c:135)
            (
                "twostmt",
                "byte g;\nc_code { int shared = 0; }\nactive proctype P() {\n  c_code { shared++; };\n  c_code { shared--; };\n  g = 1\n}\n",
            ),
            // a c_code as a non-first statement of a d_step (GenCode form) — plus the
            // d_step-first-ASGN `IfNotBlocked` guard.
            (
                "dstep",
                "byte g;\nactive proctype P() {\n  d_step { g = 1; c_code { shared = 2; }; g = 2 }\n}\nc_code { int shared; }\n",
            ),
        ],
    );
}

/// §3.5 embedded C — `c_expr { ... }` expressions (Stage K.5c). A c_expr is a
/// `'c'` guard whose executable form is `( body )` (C's `plunk_expr`, pangen2.c:
/// 3249) wrapped by the guard's `if (!(...))`, its settr echo is `({name})`, and
/// its settr `g` flag comes from `glob_inline`. It appears in `code_lookup[]` but
/// is not plunked (a proctype-local CODE_FRAG). Bodies here are side-effect-free
/// (a body with a call/`;`/`=` triggers C's `no_side_effects` gen.txt warning — a
/// stdout-diagnostic-only divergence, not compared here).
#[test]
fn c_expr_matches_oracle() {
    assert_all(
        "c_expr",
        &[
            // a c_expr guard referencing global state (settr g = 1)
            (
                "guard",
                "byte g;\nactive proctype P() {\n  c_expr { now.g == 0 };\n  g = 1\n}\n",
            ),
            // c_expr as each option guard of an if
            (
                "ifopt",
                "byte g;\nactive proctype P() {\n  if\n  :: c_expr { now.g > 0 } -> g = 1\n  :: c_expr { now.g == 0 } -> g = 2\n  fi\n}\n",
            ),
            // a c_expr with no global ref (settr g = 0) inside an atomic
            (
                "local",
                "byte g;\nactive proctype P() {\n  atomic { c_expr { 1 }; g = 1 }\n}\n",
            ),
        ],
    );
}

/// M7.5d — the parse/gensrc DIAGNOSTICS the port drops into `gen.txt` while pan.*
/// stays byte-exact. Each shape is byte-exact on ALL SIX artifacts AND gen.txt
/// (`assert_gen_txt`). Covers: `else`+i/o (`if_seq` non_fatal, flow.c:433, whose
/// suffix is the parser lookahead — `}`/`;`/`od`); empty inline definition
/// (spinlex.c:1267, only when UNUSED — a used empty inline is a reject, in
/// `invalid_input_fatals_match_oracle`); c_state array-init (spinlex.c:484, reverse
/// declaration order, Global+Hidden, only with an initializer); c_expr side-effects
/// (`no_side_effects`, spinlex.c:1056). The no-warning controls (poll guard, brace
/// init, `==`) guard against over-firing.
#[test]
fn missing_diagnostics_match_oracle() {
    assert_gen_txt(
        "diag-else-io",
        &[
            (
                "brace",
                "chan c=[1] of {int};\nactive proctype P(){ int x; if :: c?x :: else -> skip fi }\n",
            ),
            (
                "semi",
                "chan c=[1] of {int};\nactive proctype P(){ int x; if :: c?x :: else -> skip fi; x=1 }\n",
            ),
            (
                "do-od",
                "chan c=[1] of {int};\nactive proctype P(){ int x;\n do :: if :: c?x :: else -> skip fi od }\n",
            ),
            (
                "full-probe",
                "chan c=[1] of {int};\nactive proctype P(){ if :: full(c) -> skip :: else fi }\n",
            ),
            // controls: a poll guard (`?[…]`) and a non-channel guard do NOT warn.
            (
                "poll-noguard",
                "chan c=[1] of {int};\nactive proctype P(){ int x; if :: c?[x] :: else -> skip fi }\n",
            ),
            (
                "plain-nowarn",
                "active proctype P(){ int x; if :: x>0 :: else -> skip fi }\n",
            ),
        ],
    );
    assert_gen_txt(
        "diag-empty-inline",
        &[
            ("unused", "inline foo() { }\nactive proctype P() { skip }\n"),
            (
                "multiline",
                "byte g;\n\ninline foo() {\n\n}\nactive proctype P() { g=1 }\n",
            ),
            // control: a non-empty inline does not warn.
            (
                "nonempty",
                "inline foo() { skip }\nactive proctype P() { foo() }\n",
            ),
        ],
    );
    assert_gen_txt(
        "diag-c_state",
        &[
            (
                "bad",
                "c_state \"int arr[5]\" \"Global\" \"0\"\nactive proctype P() { skip }\n",
            ),
            (
                "two-reverse",
                "c_state \"int a[2]\" \"Global\" \"0\"\nc_state \"int b[2]\" \"Global\" \"0\"\nactive proctype P() { skip }\n",
            ),
            (
                "hidden",
                "c_state \"int arr[5]\" \"Hidden\" \"0\"\nactive proctype P() { skip }\n",
            ),
            // (Local c_state array-init also warns in C via locinit, but its pan.* is a
            // pre-existing embedded-C gap — out of the "pan.* already match" premise —
            // so it is a documented residual, not gated here.)
            // controls: a brace initializer and a no-initializer array do NOT warn.
            (
                "brace-nowarn",
                "c_state \"int arr[5]\" \"Global\" \"{0,0,0,0,0}\"\nactive proctype P() { skip }\n",
            ),
            (
                "noival-nowarn",
                "c_state \"int arr[5]\" \"Global\"\nactive proctype P() { skip }\n",
            ),
        ],
    );
    assert_gen_txt(
        "diag-array-list",
        &[
            // A single array `= {list}` declared at a non-init_ok point (after a
            // statement) is emitted as an inline element AND warns (pangen2.c:3170).
            // The line is the decl's own.
            (
                "single",
                "active proctype P() {\n  byte g;\n  g = 1;\n  int arr[3] = {7,8,9};\n  g = arr[0]\n}\n",
            ),
            // TWO in one proctype: the warnings come out in SOURCE order (top-down).
            (
                "two-same-proc",
                "active proctype P() {\n  byte g;\n  g = 1;\n  int a[2] = {1,2};\n  int b[2] = {3,4};\n  g = a[0] + b[0]\n}\n",
            ),
            // B3: ACROSS proctypes, C walks the ready list LIFO (mk_rdy prepends), so the
            // LATER-declared proctype's warning comes FIRST. The flow builder reverses the
            // per-unit warning segments to match (within a unit stays forward).
            (
                "cross-proc-lifo",
                "inline foo() { byte a[2] = {1,2}; a[0]=5 }\ninline bar() { byte b[2] = {3,4}; b[0]=6 }\nactive proctype P() { foo() }\nactive proctype Q() { bar() }\n",
            ),
            // B3: mixed — proctype P has TWO (forward within P), then Q has one; across
            // the two units the order is Q's segment first, then P's (both forward inside).
            (
                "cross-proc-mixed",
                "inline foo() { byte a[2]={1,2}; byte c[2]={5,6}; a[0]=c[0] }\ninline bar() { byte b[2]={3,4}; b[0]=6 }\nactive proctype P() { foo() }\nactive proctype Q() { bar() }\n",
            ),
            // control: a single-element `{c}` is a scalar CONST, no `,`-node, no warning.
            (
                "single-elem-nowarn",
                "active proctype P() {\n  byte g;\n  g = 1;\n  int arr[3] = {7};\n  g = arr[0]\n}\n",
            ),
        ],
    );
    assert_gen_txt(
        "diag-c_expr",
        &[
            ("incr", "active proctype P() { c_expr { x++ }; }\n"),
            ("assign", "active proctype P() { c_expr { x = 5 }; }\n"),
            ("fct", "active proctype P() { c_expr { foo() }; }\n"),
            ("semi", "active proctype P() { c_expr { x; y }; }\n"),
            // controls: a side-effect-free body (relational, `==`) does NOT warn.
            (
                "clean-nowarn",
                "int y;\nactive proctype P() { c_expr { now.y > 0 }; }\n",
            ),
            (
                "eq-nowarn",
                "int y;\nactive proctype P() { c_expr { now.y == 5 }; }\n",
            ),
        ],
    );
    // B5: a label on the FIRST statement of a do/if option — C's `close_seq(6)`
    // (flow.c:196) prints the 11-line "placed incorrectly" block but CONTINUES (nottop 6
    // skips `alldone`), so pan.* is byte-exact and only the block lands in gen.txt. It
    // prints at PARSE time, so it precedes any `ltl` echo (verified both source orders).
    assert_gen_txt(
        "diag-label-on-option",
        &[
            ("do", "active proctype P() {\n  do\n  :: L: skip\n  od\n}\n"),
            ("if", "active proctype P() {\n  if\n  :: L: skip\n  fi\n}\n"),
            // ordering: the warning precedes the ltl echo regardless of source order.
            (
                "with-ltl-after",
                "active proctype P() {\n  do\n  :: L: skip\n  od\n}\nltl foo { [] true }\n",
            ),
            (
                "with-ltl-before",
                "ltl foo { [] true }\nactive proctype P() {\n  do\n  :: L: skip\n  od\n}\n",
            ),
            // control: a label NOT on the first statement (guard first) does NOT warn.
            (
                "guard-first-nowarn",
                "active proctype P() {\n  byte x;\n  do\n  :: x>0 -> L: skip; goto L\n  od\n}\n",
            ),
        ],
    );
}

/// §3.5 embedded C — `c_state` / `c_track` tracked state (Stage K.5d). A `c_state`
/// adds a `Global` state-vector member / `Local` P-struct member (with C's leftover
/// `/* XXX */` debug line) / bare `Hidden` global, optionally initialized in
/// `globinit`/`locinit` (`jump_etc` extracts the name). A `c_track` copies a memory
/// region into `now.c_state[]` (Matched) or the unmatched `c_stack[]`
/// (`UnMatched`/`StackOnly`) via c_update/c_revert/c_stack/c_unstack. All set
/// `has_state` (→ Air=0, `#define C_States 1`); a c_track sets HAS_TRACK.
#[test]
fn c_state_matches_oracle() {
    assert_all(
        "c_state",
        &[
            // Global c_state, no initializer (state-vector member)
            (
                "global",
                "byte g;\nc_state \"int shared\" \"Global\"\nactive proctype P() {\n  c_code { shared = shared + 1; };\n  g = 1\n}\n",
            ),
            // Global c_state with an initializer (globinit `now.q = 17`)
            (
                "globalinit",
                "byte g;\nc_state \"int q\" \"Global\" \"17\"\nactive proctype P() {\n  c_code { q = q + 1; };\n  g = 1\n}\n",
            ),
            // Local c_state (P-struct member + the leftover XXX debug comment)
            (
                "local",
                "byte g;\nc_state \"int z\" \"Local P\"\nactive proctype P() {\n  c_code { z = z + 1; };\n  g = 1\n}\n",
            ),
            // Hidden c_state with an initializer (bare global, no `now.` prefix)
            (
                "hidden",
                "byte g;\nc_state \"int hv\" \"Hidden\" \"42\"\nactive proctype P() {\n  c_code { hv = hv + 1; };\n  g = 1\n}\n",
            ),
            // c_track, default (Matched): c_update/c_revert memcpy, c_state[size]
            (
                "track",
                "byte g;\nc_code { int obj[4]; }\nc_track \"obj\" \"sizeof(obj)\"\nactive proctype P() { g = 1 }\n",
            ),
            // c_track UnMatched: c_stack/c_unstack + StackSize + HAS_STACK
            (
                "unmatched",
                "byte g;\nc_code { int obj[4]; }\nc_track \"obj\" \"sizeof(obj)\" \"UnMatched\"\nactive proctype P() { g = 1 }\n",
            ),
            // multiple c_state + a c_track together
            (
                "combined",
                "byte g;\nc_state \"int a\" \"Global\"\nc_state \"short b\" \"Global\" \"3\"\nc_code { int reg[8]; }\nc_track \"reg\" \"sizeof(reg)\"\nactive proctype P() {\n  c_code { a = b; };\n  g = 1\n}\n",
            ),
        ],
    );
}

/// §3.5 embedded-C adversarial-review fixes (2026-07-10). Three cases the initial
/// port mishandled, each now byte-exact vs the oracle:
///  - B1: a `c_state`/`c_track` initializer containing a `"`/`'`/`\` — C's ival
///    transform differs from a plain quote-strip (globinit `\`→space+keep-next,
///    spinlex.c:505-510; locinit only `"`→space, :541-543). A string init is valid
///    C (the previous `\"hi\"` output was uncompilable).
///  - M1: a `c_code` as the FIRST statement of a `d_step` (C's `putcode` `default`
///    arm prints `/* default <C_CODE-token> */`, dstep.c:275).
///  - M2: a `c_expr` guard with a `[precondition]` (C's `preruse`, spinlex.c:940).
#[test]
fn embedded_c_review_fixes_match_oracle() {
    assert_all(
        "embedded_c_review",
        &[
            // B1: string initializer (Global — globinit `\`-handling)
            (
                "ival_str",
                "c_state \"char *s\" \"Global\" \"\\\"hi\\\"\"\nint x;\nactive proctype A() { x = 1 }\n",
            ),
            // B1: string initializer (Local — locinit keeps the `\`)
            (
                "ival_local",
                "c_state \"char *s\" \"Local A\" \"\\\"lo\\\"\"\nint x;\nactive proctype A() { x = 1 }\n",
            ),
            // B1: char-literal initializer (Hidden, no `now.` prefix)
            (
                "ival_char",
                "c_state \"char ch\" \"Hidden\" \"'z'\"\nint x;\nactive proctype A() { x = 1 }\n",
            ),
            // M1: c_code as a d_step's first statement (`/* default 261 */` guard)
            (
                "dstep_first",
                "int x;\nactive proctype A() {\n  d_step { c_code { x = 1; }; x = 2 }\n}\nc_code { }\n",
            ),
            // M2: c_expr guard with a precondition (preruse block)
            (
                "prec",
                "int x;\nactive proctype A() {\n  c_expr [x > 0] { x == 1 };\n  x = 2\n}\n",
            ),
        ],
    );
}

/// §3.14 explicit `hidden` variable. The `hidden` keyword sets `hidden&1`
/// (sym.c:283 / structs.c:117) — the SAME bit as the dead-scalar auto-hide
/// (`chanaccess`, sym.c:680) — so a hidden global of ANY type is demoted out of
/// the state vector: initialized/accessed by its bare name (not `now.`), skipped by
/// `logval` and by the `c_globals` printf dump, and dumped by `dohidden` as
/// `/* hidden variable: */`. Each hidden var also bumps `#define HAS_HIDDEN <n>`
/// (pangen2.c:368). Unlike auto-hide, the explicit keyword is unconditional (any
/// type, ignores the `has_code` gate). A local `hidden` fatals in C (`cannot hide
/// non-globals`) — invalid input, not probed here.
#[test]
fn hidden_var_matches_oracle() {
    assert_all(
        "hidden_var",
        &[
            // scalar hidden, write-only (also dead → auto-hide agrees)
            (
                "byte",
                "hidden byte g;\nactive proctype P() {\n  g = 3;\n  printf(\"%d\\n\", g)\n}\n",
            ),
            // scalar hidden that IS read in a guard (auto-hide would NOT fire; the
            // explicit keyword must still render it bare)
            (
                "read",
                "hidden byte g;\nactive proctype P() {\n  g = 3;\n  if\n  :: g == 3 -> skip\n  :: else -> skip\n  fi\n}\n",
            ),
            // hidden struct: bare `foo.a` init, no logval, no c_globals dump
            (
                "struct",
                "typedef T { byte a; short b };\nhidden T foo;\nactive proctype P() {\n  foo.a = 1;\n  foo.b = 2\n}\n",
            ),
            // two hidden vars (HAS_HIDDEN 2) mixed with a normal global
            (
                "multi",
                "hidden byte g;\nhidden short s = 5;\nbyte normal;\nactive proctype P() {\n  g = 1; s = 2; normal = 3;\n  assert(s == 2)\n}\n",
            ),
            // hidden array + hidden int with initializer
            (
                "array",
                "hidden byte a[3];\nhidden int k = 7;\nactive proctype P() {\n  a[0] = 1;\n  if :: k > 0 -> skip :: else fi\n}\n",
            ),
            // hidden mtype
            (
                "mtype",
                "mtype = { red, green };\nhidden mtype col = red;\nactive proctype P() { col = green; assert(col == green) }\n",
            ),
            // hidden nested struct (struct-within-struct)
            (
                "nested",
                "typedef Inner { byte x; bit y };\ntypedef Outer { Inner in; short z };\nhidden Outer o;\nactive proctype P() { o.in.x = 1; o.z = 2 }\n",
            ),
            // hidden unsigned bit-field with initializer
            (
                "unsigned",
                "hidden unsigned u : 5 = 3;\nactive proctype P() { u = 4; assert(u == 4) }\n",
            ),
        ],
    );
}

/// §3.15 scalar declaration inline-init when `initialization_ok == 0`. A scalar
/// decl that is NOT in the leading run of decls at the proctype's top level —
/// inside a nested scope (atomic/d_step/`{}`/if-do option), or after the first
/// statement — has its initializer emitted INLINE as a body element (an extra flow
/// state), not at process startup (C's `!initialization_ok` path, spin.y:434-485;
/// `initialization_ok` is a global flipped false by `open_seq(0)` and after the
/// first statement, spin.y:572-573). Bare → `z = 0` (spin.y:435), `= expr` →
/// `z = expr`. The last var in a `byte a=1,b=2` list takes the following
/// statement's line (bison lookahead); earlier vars keep the decl's line. A chan
/// decl keeps its startup `addqueue` (no element). Verified byte-exact on all six
/// artifacts here AND transition-for-transition by the simulator + Stage-J
/// verdict-equivalence (see the port commit).
#[test]
fn nested_scalar_inline_init_matches_oracle() {
    assert_all(
        "nested_scalar_inline_init",
        &[
            // scalar init inside atomic (same-line decl+use)
            (
                "atomic",
                "active proctype P() {\n  atomic { byte z = 1; z = z + 1 }\n}\n",
            ),
            // plain nested block, init referencing an outer var
            (
                "block",
                "active proctype P() {\n  byte top;\n  { byte w = 5; top = w }\n}\n",
            ),
            // init-only inside atomic (bare +1 state)
            ("initonly", "active proctype P() {\n  atomic { byte z = 1 }\n}\n"),
            // bare decl inside atomic (inline `z = 0`, then merges with `z = 1`)
            (
                "bare",
                "active proctype P() {\n  atomic { byte z; z = 1 }\n}\n",
            ),
            // TOP-LEVEL decl AFTER the first statement → inline (named `z`, line = next stmt)
            (
                "after_stmt",
                "active proctype P() {\n  skip;\n  byte z = 1;\n  z = z + 1\n}\n",
            ),
            // d_step body
            (
                "dstep",
                "active proctype P() {\n  d_step { byte y = 4; y = y + 1 }\n}\n",
            ),
            // decl inside an if option
            (
                "if_opt",
                "active proctype P() {\n  byte top = 0;\n  if\n  :: byte z = 5; top = z\n  :: top = 1\n  fi\n}\n",
            ),
            // decl inside a do option
            (
                "do_opt",
                "active proctype P() {\n  byte n;\n  do\n  :: byte t = 2; n = n + t; break\n  :: else -> break\n  od\n}\n",
            ),
            // init expression referencing an outer var, inside atomic
            (
                "expr_init",
                "active proctype P() {\n  byte top = 3;\n  atomic { byte z = top + 1; top = z }\n}\n",
            ),
            // multi-var decl after a statement (per-var lookahead line)
            (
                "multivar",
                "active proctype P() {\n  skip;\n  byte a = 1, b = 2;\n  a = b\n}\n",
            ),
            // bare ARRAY decl → inline `a[0] = 0` (C's bare NAME renders element 0,
            // spin.y:434-445); merges with the following `a[0] = 1`
            (
                "bare_array",
                "active proctype P() {\n  atomic { byte a[2]; a[0] = 1 }\n}\n",
            ),
        ],
    );
}

/// §3.15 array `= expr` BROADCAST at a non-`init_ok` point. Unlike a scalar `= expr`
/// (whose `ini` C nulls, spin.y:483-484, so it inlines and drops the startup init),
/// an array `= expr` keeps its startup broadcast with NO inline element: C only WARNS
/// (`initialization of a[] could fail if placed here`, spin.y:474-479) and leaves
/// `ini` intact. The port had nulled the array's `ini` too, dropping the pan.c
/// `for (l_in...) a[l_in] = <expr>` broadcast. Fixed in `add_decl_inits`
/// (`crates/spin-pangen/src/pang.rs`): null only a non-array scalar. Each shape is
/// byte-exact on all six artifacts.
#[test]
fn array_broadcast_init_matches_oracle() {
    assert_all(
        "array_broadcast_init",
        &[
            // nested block, const rhs
            (
                "block",
                "active proctype P() {\n  { byte a[3] = 5;\n    a[0] = 1 }\n}\n",
            ),
            // top-level decl AFTER the first statement (name `a`, not scoped)
            (
                "after_stmt",
                "active proctype P() {\n  skip;\n  byte a[3] = 5;\n  a[0] = 1\n}\n",
            ),
            // inside a do option
            (
                "do_opt",
                "active proctype P() {\n  do\n  :: byte a[4] = 7; a[1] = a[0]\n  :: else -> break\n  od\n}\n",
            ),
            // inside an if option
            (
                "if_opt",
                "active proctype P() {\n  if\n  :: byte a[2] = 9; skip\n  fi\n}\n",
            ),
            // inside atomic
            (
                "atomic",
                "active proctype P() {\n  atomic { byte a[3] = 2; a[0] = 1 }\n}\n",
            ),
            // rhs references an outer global (non-const broadcast expr)
            (
                "expr_rhs",
                "byte g = 4;\nactive proctype P() {\n  { byte a[3] = g + 1;\n    a[0] = 1 }\n}\n",
            ),
            // two enclosing blocks
            (
                "deep",
                "active proctype P() {\n  { { byte a[3] = 5;\n      a[0] = 1 } }\n}\n",
            ),
        ],
    );
}

/// §3.15 struct/typedef BARE decl at a non-`init_ok` point. C builds the synthetic
/// `foo = 0` node (bare NAME, no index even for a struct array), `keep_track_off`s it
/// (spin.y:442), and `add_seq`s it. In codegen `check_track(now) == STRUCT` breaks at
/// every site (body pangen2.c:3140, comment pangen3.c:442, backup pangen2.c:1443 +
/// pangen4.c:164), so it renders as a NO-CODE element — empty label `[]`, empty pan.m
/// body, empty pan.b restore — that still occupies a flow state. The port keeps it a
/// bare whole-struct `Assign` (the only such shape valid Promela produces) and gates
/// the codegen via `is_struct_track`. Byte-exact on all six artifacts; the sim already
/// no-ops a whole-struct assignment.
#[test]
fn struct_bare_inline_matches_oracle() {
    assert_all(
        "struct_bare_inline",
        &[
            // nested block
            (
                "block",
                "typedef T { byte x };\nactive proctype P() {\n  { T foo;\n    foo.x = 1 }\n}\n",
            ),
            // inside atomic
            (
                "atomic",
                "typedef T { byte x };\nactive proctype P() {\n  atomic { T foo; foo.x = 1 }\n}\n",
            ),
            // inside an if option
            (
                "if_opt",
                "typedef T { byte x };\nactive proctype P() {\n  if\n  :: T foo; foo.x = 1\n  fi\n}\n",
            ),
            // inside a do option
            (
                "do_opt",
                "typedef T { byte x };\nactive proctype P() {\n  do\n  :: T foo; foo.x = 1; break\n  :: else -> break\n  od\n}\n",
            ),
            // top-level decl AFTER the first statement
            (
                "after_stmt",
                "typedef T { byte x };\nactive proctype P() {\n  skip;\n  T foo;\n  foo.x = 1\n}\n",
            ),
            // two struct vars in one nested decl
            (
                "two_vars",
                "typedef T { byte x };\nactive proctype P() {\n  { T a; T b;\n    a.x = b.x }\n}\n",
            ),
            // nested struct field
            (
                "nested",
                "typedef In { byte y };\ntypedef T { In n };\nactive proctype P() {\n  { T foo;\n    foo.n.y = 1 }\n}\n",
            ),
            // struct ARRAY (still the bare `foo = 0` no-code element, no index)
            (
                "array",
                "typedef T { byte x };\nactive proctype P() {\n  { T foo[2];\n    foo[0].x = 1 }\n}\n",
            ),
            // struct decl followed by a scalar decl (both inline elements)
            (
                "then_scalar",
                "typedef T { byte x };\nactive proctype P() {\n  { T foo; byte z = 1;\n    foo.x = z }\n}\n",
            ),
        ],
    );
}

/// finding 017: a global passed as an INLINE actual argument is marked accessed by C
/// at the call site (`trapwonly`, `hidden|=128`, main.c:1306) — even when the inline
/// body ignores the parameter — so it is NOT auto-hidden, and stays in the state
/// vector (`now.g`, with `logval`/`c_globals`). The port had over-hidden it (bare `g`)
/// because inline expansion erases the call sites before the dead-var read analysis.
/// Fixed by capturing every variable in each inline actual (`spin-parser`, stored in
/// `Program.1`) and seeding `hidden_globals`' read set with it. Every variable in the
/// actual EXPRESSION counts (`foo(g+h)` → both), across nested inline calls.
#[test]
fn inline_actual_read_matches_oracle() {
    assert_all(
        "inline_actual_read",
        &[
            // body WRITES the arg (the characterized repro): g kept, not hidden
            (
                "writes",
                "inline foo(a) { d_step { a = 1; a = 2 } }\nbyte g;\nactive proctype P() { foo(g); skip }\n",
            ),
            // body IGNORES the arg — passing g still marks it accessed
            (
                "ignores",
                "inline foo(a) { skip }\nbyte g;\nactive proctype P() { foo(g); skip }\n",
            ),
            // expression arg: every referenced variable is marked
            (
                "expr",
                "inline foo(a) { skip }\nbyte g;\nactive proctype P() { foo(g + 1); skip }\n",
            ),
            // two args, both write-only globals
            (
                "two",
                "inline foo(a, b) { a = 1 }\nbyte g; byte h;\nactive proctype P() { foo(g, h); skip }\n",
            ),
            // nested inline: the inner call's actual resolves to the outer's variable
            (
                "nested",
                "inline outer(x) { inner(x) }\ninline inner(a) { a = 1 }\nbyte g;\nactive proctype P() { outer(g); skip }\n",
            ),
            // a variable used only in a struct-field's ARRAY INDEX of an actual
            // (`foo(s.a[g])`) is still read — the visitor must recurse the field chain's
            // indices (M5 review finding 1).
            (
                "field_index",
                "typedef T { byte a[2] };\nT s;\nbyte g;\ninline foo(x) { skip }\nactive proctype P() { foo(s.a[g]); d_step { g = 1; g = 2 } }\n",
            ),
            // control: a DIRECT write-only global is still auto-hidden (both sides)
            (
                "direct_hidden",
                "byte g;\nactive proctype P() { d_step { g = 1; g = 2 } }\n",
            ),
        ],
    );
}

/// §3.16 block-flow corners. Sibling `{}{}` blocks and deeply-nested empty blocks were
/// already byte-exact (regression-guarded here); the labeled-block `unless` is newly
/// ported: C's `do_unless` label-lift (flow.c:247-266) treats the inner block's sequence
/// as the unless normal, wraps the whole unless in a fresh block, and lifts the label
/// onto that wrapper (`Unless{Label{name,{seq}}, esc}` → `Label{name,{[Unless{{seq},esc}]}}`).
/// A labeled ATOMIC/D_STEP normal body is a distinct mechanism (the C lift bypasses
/// `make_atomic`) and is a documented clean bail.
#[test]
fn block_flow_corners_match_oracle() {
    assert_all(
        "block_flow_corners",
        &[
            // sibling blocks (already closed; regression guard)
            (
                "sibling",
                "active proctype P() {\n  { byte x = 1; x = 2 }\n  { byte y = 3; y = 4 }\n}\n",
            ),
            (
                "sibling_three",
                "active proctype P() {\n  { skip } { skip } { skip }\n}\n",
            ),
            // deeply-nested empty blocks (already closed; regression guard)
            (
                "deep_nested",
                "active proctype P() {\n  { { chan c = [1] of { byte }; c ! 3 } }\n}\n",
            ),
            (
                "deep_triple",
                "active proctype P() {\n  { { { skip } } }\n}\n",
            ),
            // labeled-block unless (newly ported)
            (
                "labeled_block_unless",
                "active proctype P() {\n  byte x;\n  L: { x = 1 } unless { x == 2 -> x = 3 }\n}\n",
            ),
            (
                "labeled_block_multi",
                "active proctype P() {\n  byte x;\n  L: { x = 1; x = 2 } unless { x == 5 -> x = 9 }\n}\n",
            ),
            (
                "endlabeled_block_unless",
                "active proctype P() {\n  byte x;\n  end: { x = 1 } unless { x == 2 -> x = 3 }\n}\n",
            ),
            (
                "labeled_unless_goto",
                "active proctype P() {\n  byte x;\n  do\n  :: L: { x = 1 } unless { x == 2 -> goto L }\n  :: else -> break\n  od\n}\n",
            ),
            // label on its OWN line: C stamps the wrapper/unless with the LABEL's line
            // (No->ln), not the block's `{`/`}` line — a pan.c `src_ln` case the
            // single-line probes miss (M5 review finding 1).
            (
                "labeled_own_line",
                "active proctype P() {\n  byte x;\nL:\n  { x = 1\n  } unless { x == 2 -> x = 3 }\n}\n",
            ),
            (
                "endlabeled_own_line",
                "active proctype P() {\n  byte x;\n  myend:\n  { x = 1; x = 2 }\n  unless\n  { x == 5 -> x = 9 }\n}\n",
            ),
        ],
    );
}

/// §3.13 a struct-ARRAY variable (`T foo[N]`) whose typedef has a CHANNEL field. Each
/// element is a distinct struct instance with its own per-instance channel queue + Nid
/// (C's `ini_struct` `for i` + `cpnn`, structs.c:313/342): `foo[0].c = addqueue(...,1)`,
/// `foo[1].c = addqueue(...,2)`, and a `q_cond` `done_case` per element. Previously a
/// clean bail (`has_struct_array`); now ported via per-element loops in the chan-facts
/// pass and the `q_cond` Nid/`walk2_struct` path. Byte-exact on all six artifacts; the
/// simulator materializes each element's queue lazily on access.
#[test]
fn struct_array_chan_field_matches_oracle() {
    assert_all(
        "struct_array_chan_field",
        &[
            // one chan field, 2 elements (global)
            (
                "one_chan",
                "typedef T { chan c = [1] of { byte } };\nT foo[2];\nactive proctype P() {\n  foo[0].c ! 1\n}\n",
            ),
            // scalar + chan field mix
            (
                "scalar_mix",
                "typedef T { byte v; chan c = [1] of { byte } };\nT foo[2];\nactive proctype P() {\n  foo[1].c ! foo[0].v\n}\n",
            ),
            // 3 elements, queued chan
            (
                "three",
                "typedef T { chan c = [2] of { int } };\nT foo[3];\nactive proctype P() {\n  foo[2].c ! 5\n}\n",
            ),
            // two chan fields per element
            (
                "two_chans",
                "typedef T { chan c1 = [1] of { byte }; chan c2 = [1] of { byte } };\nT foo[2];\nactive proctype P() {\n  foo[0].c1 ! 1; foo[1].c2 ! 2\n}\n",
            ),
            // nested struct with a chan field, in a struct array
            (
                "nested_chan",
                "typedef In { chan c = [1] of { byte } };\ntypedef T { In n };\nT foo[2];\nactive proctype P() {\n  foo[0].n.c ! 1\n}\n",
            ),
            // struct-array chan field as a LOCAL
            (
                "local",
                "typedef T { chan c = [1] of { byte } };\nactive proctype P() {\n  T foo[2];\n  foo[0].c ! 1\n}\n",
            ),
        ],
    );
}

/// §3.13-tail (M7.5b): a `typedef` FIELD that is itself a struct ARRAY
/// (`typedef T { In inr[2] }`). C's `walk_struct`/`c_struct`/`walk2_struct`/`ini_struct`
/// loop `ix = 0..nel` at EACH nesting level (structs.c:313/422/444/464), so the walkers
/// recurse a struct-array field per element — `foo.inr[0].p`, `foo.inr[1].p`. Previously a
/// clean bail (`has_struct_array`); now ported by looping the field's own `nel` in the
/// INIV/LOGV/state-dump prefix walkers, the qid pass (`push_struct_chan_queues`), and the
/// Nid pass (`struct_field_chan_nids`)/`walk2_struct`. The Nid pass also became TWO-PHASE
/// (all direct chan fields first, then nested structs — C's `cpnn` over `s->Slst` before
/// the recursive `ini_struct`), which the `mixed`/`multichan` cases pin. Byte-exact on all
/// six artifacts (verified across scalar / chan / 3-level / struct-array-of-array / local /
/// scalar-array-inside shapes).
#[test]
fn nested_struct_array_field_matches_oracle() {
    assert_all(
        "nested_struct_array_field",
        &[
            // scalar leaves: `In inr[2]` inside `T`, plus a trailing scalar field
            (
                "scalar",
                "typedef In { byte p; short q };\ntypedef T { In inr[2]; byte tag };\nT foo;\ninit { foo.inr[0].p = 1; foo.tag = 3 }\n",
            ),
            // chan leaves with DIRECT chans on both sides of the nested array — pins the
            // two-phase Nid order (d, e before inr[*].c) vs the walk-order qid (d,
            // inr[0].c, inr[1].c, e).
            (
                "chan",
                "typedef In { chan c = [1] of {byte}; byte p };\ntypedef T { chan d = [1] of {byte}; In inr[2]; chan e = [1] of {byte} };\nT foo;\ninit { foo.inr[0].c!1; foo.d!2; foo.e!3 }\n",
            ),
            // the NON-array mixed case the two-phase order also fixes (direct d,e before
            // nested inr.c) — a previously-latent divergence outside the old bail.
            (
                "mixed_noarr",
                "typedef In { chan c = [1] of {byte} };\ntypedef T { chan d = [1] of {byte}; In inr; chan e = [1] of {byte} };\nT foo;\ninit { foo.d!1; foo.e!2; foo.inr.c!3 }\n",
            ),
            // two chan fields per nested element + surrounding direct chans
            (
                "multichan",
                "typedef In { chan c = [1] of {byte}; chan f = [1] of {byte} };\ntypedef T { chan pre = [1] of {byte}; In inr[2]; chan post = [1] of {byte} };\nT foo;\ninit { foo.pre!1; foo.inr[0].c!2; foo.inr[1].f!3; foo.post!4 }\n",
            ),
            // three levels of nesting, innermost has an array + a chan
            (
                "deep",
                "typedef A { byte x; chan k = [1] of {byte} };\ntypedef B { A aa[2]; byte y };\ntypedef C { B bb[2]; chan z = [2] of {int} };\nC foo;\ninit { foo.bb[0].aa[1].x = 5; foo.bb[1].aa[0].k!7; foo.z!9 }\n",
            ),
            // a struct-ARRAY variable whose element type has a nested struct-array field
            (
                "arr_of_arr",
                "typedef In { byte p; chan c = [1] of {byte} };\ntypedef T { In inr[2] };\nT foo[2];\ninit { foo[0].inr[1].p = 1; foo[1].inr[0].c!2 }\n",
            ),
            // proctype-LOCAL nested struct-array
            (
                "local",
                "typedef In { short p };\ntypedef T { In inr[3]; byte tag };\nproctype P() { T loc; loc.inr[2].p = 9; loc.tag = 1 }\ninit { run P() }\n",
            ),
            // a scalar-ARRAY field inside the nested struct-array element
            (
                "scalar_array_inside",
                "typedef In { byte a[2]; short q };\ntypedef T { In inr[2] };\nT foo;\ninit { foo.inr[0].a[1] = 3; foo.inr[1].q = 7 }\n",
            ),
        ],
    );
}

/// A5 (SPIN-RS-REMAINING-GAPS.md §2.A) — the exact audit shape: a *scalar* struct
/// variable whose typedef field is itself a struct ARRAY whose element type carries a
/// `chan` field (`typedef T { chan c }; typedef U { T arr[2] }; U u;`). The audit
/// flagged this as a possible SILENT divergence (the stale `has_struct_array` comment
/// at pang.rs implied a bail that no longer exists). These probes prove the per-element
/// `ini_struct`/`cpnn` Nid + queue cloning (structs.c:313/342/442) is byte-exact on all
/// six artifacts — including the highest-risk NEVER-TOUCHED global, materialized only at
/// genheader `ini_struct` time (a shape none of the `nested_struct_array_field` cases,
/// which all `init{}`-touch their chans, exercised). Complements
/// `nested_struct_array_field_matches_oracle` and `struct_array_chan_field_matches_oracle`.
#[test]
fn a5_nested_struct_array_chan_matches_oracle() {
    assert_all(
        "a5_nested_struct_array_chan",
        &[
            // the audit's exact shape, NEVER touched (no init, no reference to `u`): the
            // per-element queues + Nids exist only via genheader `ini_struct`.
            (
                "untouched",
                "typedef T { chan c = [1] of { int } };\ntypedef U { T arr[2] };\nU u;\nactive proctype P() { skip }\n",
            ),
            // same shape, one element touched (send into u.arr[0].c).
            (
                "touched",
                "typedef T { chan c = [1] of { int } };\ntypedef U { T arr[2] };\nU u;\nactive proctype P() { u.arr[0].c ! 1 }\n",
            ),
            // both elements touched + a struct-typed message field in the queue.
            (
                "struct_msg",
                "typedef Pt { int x; int y };\ntypedef T { chan c = [2] of { int } };\ntypedef U { T arr[2] };\nU u;\ninit { u.arr[0].c!1; u.arr[1].c!2 }\n",
            ),
            // never-touched, larger array + a queued (nslots>1) chan.
            (
                "untouched_three",
                "typedef T { chan c = [3] of { byte } };\ntypedef U { T arr[3] };\nU u;\ninit { skip }\n",
            ),
            // proctype-LOCAL of the audit shape, never touched.
            (
                "local_untouched",
                "typedef T { chan c = [1] of { int } };\ntypedef U { T arr[2] };\nproctype P() { U u; skip }\ninit { run P() }\n",
            ),
            // two U variables: pins that each variable's per-element Nids/qids continue
            // the global counter distinctly (u.arr[*].c vs v.arr[*].c).
            (
                "two_vars",
                "typedef T { chan c = [1] of { int } };\ntypedef U { T arr[2] };\nU u;\nU v;\ninit { u.arr[1].c!5; v.arr[0].c!6 }\n",
            ),
        ],
    );
}

/// Per-instance struct-channel Nid ordering WITHIN a comma-group. C's `cpnn`
/// (structs.c:335-342) assigns `++Nid_nr` in POST-order over the cloned field list, so
/// two or more `chan` fields declared in ONE comma-separated declaration (`chan a, b`)
/// get their per-instance Nids in REVERSE, while fields in separate declarations stay
/// forward. The Nid is the `q_cond` `Done_case` `case N:` label (walk2_struct →
/// Done_case, pangen2.c:845), so the reversal is emitted verbatim into pan.c/pan.t.
/// `struct_field_chan_nids` originally iterated the flat field list forward (correct only
/// when every comma-group holds ≤1 chan — which every corpus typedef does), so this was a
/// latent divergence. Verified byte-exact after the comma-group-reversal fix.
#[test]
fn struct_chan_comma_group_nid_matches_oracle() {
    assert_all(
        "struct_chan_comma_group_nid",
        &[
            // partial: `chan a, b` reversed (a>b), `chan c` forward.
            (
                "partial",
                "typedef T { chan a, b; chan c };\nT foo;\nactive proctype P() { do :: nempty(foo.a) -> break :: nempty(foo.b) :: nempty(foo.c) od }\n",
            ),
            // full 3-chan group reversal (a>b>c).
            (
                "all_one",
                "typedef T { chan a, b, c };\nT foo;\nactive proctype P() { do :: nempty(foo.a) -> break :: nempty(foo.b) :: nempty(foo.c) od }\n",
            ),
            // mixed: `chan a` forward; `chan b, c` reversed.
            (
                "mixed",
                "typedef T { chan a; chan b, c };\nT foo;\nactive proctype P() { do :: nempty(foo.a) -> break :: nempty(foo.b) :: nempty(foo.c) od }\n",
            ),
            // a comma-group inside a NESTED struct-array element (A5 × comma-group).
            (
                "nested_array",
                "typedef In { chan a, b };\ntypedef T { In inr[2] };\nT foo;\nactive proctype P() { do :: nempty(foo.inr[0].a) -> break :: nempty(foo.inr[1].b) od }\n",
            ),
            // a comma-group in a struct-ARRAY VARIABLE (per-element × within-group reverse).
            (
                "array_var",
                "typedef T { chan a, b };\nT foo[2];\nactive proctype P() { do :: nempty(foo[0].a) -> break :: nempty(foo[1].b) od }\n",
            ),
            // a comma-group in a proctype-LOCAL struct.
            (
                "local",
                "typedef T { chan a, b; chan c };\nproctype P() { T foo; do :: nempty(foo.a) -> break :: nempty(foo.b) :: nempty(foo.c) od }\ninit { run P() }\n",
            ),
        ],
    );
}

/// A3 (SPIN-RS-REMAINING-GAPS.md §2.A) — `return <expr>` inside an inline used as an
/// r-value (`x = f(...)`). C's `return_statement` (spinlex.c:298) rewrites `return e`
/// to an assignment `x = e` to the call's l-value target (`Inline_stub->rval`, set by
/// `pickup_inline` on the `varref ASGN INAME(args)` rule, spin.y:745). `return` is NOT a
/// real control-flow return — code after it still runs; multiple returns just re-assign.
/// So the generated code is a plain assignment (no new codegen). Byte-exact vs oracle.
#[test]
fn a3_inline_return_rval_matches_oracle() {
    assert_all(
        "a3_inline_return_rval",
        &[
            // basic: `x = f()` where f returns a const → `x = 5`.
            (
                "const",
                "inline f() { return 5 }\nactive proctype P() { int x; x = f() }\n",
            ),
            // return uses a parameter → `x = 10 + 1`.
            (
                "param",
                "inline f(a) { return a + 1 }\nactive proctype P() { int x; x = f(10) }\n",
            ),
            // code AFTER the return still runs (return is not control flow).
            (
                "after",
                "inline f(a) { return a; x = x + 1 }\nactive proctype P() { int x; x = f(3) }\n",
            ),
            // the l-value target is a global var.
            (
                "global_lhs",
                "int g;\ninline f() { return 7 }\nactive proctype P() { g = f() }\n",
            ),
            // return expression reads another variable.
            (
                "expr_read",
                "inline f() { return y * 2 }\nactive proctype P() { int x; int y = 4; x = f() }\n",
            ),
        ],
    );
}

/// A3/C4 — a `return` that is NOT inside an inline used as an r-value is invalid: C's
/// `return_statement` (spinlex.c:307) `fatal`s `return statement outside inline` for a
/// `return` in a plain-call inline, and SEGFAULTS on a bare top-level `return` (a null
/// `Inline_stub[0]`). Either way the oracle writes no pan.c. The port rejects cleanly at
/// parse time (no crash, no truncated verifier) — the exact fatal text/file:line is a
/// documented residual (C4, same class as B6), so only the core message is asserted.
#[test]
fn a3_return_outside_inline_rejects() {
    assert_rejects(
        "a3_return_outside_inline",
        &[
            // `return` in a plain-call inline (no r-value target) — C fatals.
            (
                "plain_call",
                "inline f() { return 5 }\nactive proctype P() { f() }\n",
                "return statement outside inline",
            ),
            // bare `return` at top level in a proctype — C segfaults (null stub); the port
            // rejects cleanly instead of crashing.
            (
                "top_level",
                "active proctype P() { return 5 }\n",
                "return statement outside inline",
            ),
        ],
    );
}

/// finding 019: a struct/typedef FIELD with a scalar/array default
/// (`typedef T { byte x = 3 }`) is copied into each instance at startup (C's
/// `ini_struct` copies the field template, structs.c). The port had dropped every
/// non-chan field init in `lower_fields`, initializing `foo.x = 0`. Fixed by
/// capturing the field's `scalar_init` and forwarding it through `walk_struct_iniv`.
/// A scalar default emits `foo.x = <expr>`; an array default broadcasts / per-element.
#[test]
fn struct_field_default_matches_oracle() {
    assert_all(
        "struct_field_default",
        &[
            // scalar field default (local)
            (
                "scalar",
                "typedef T { byte x = 3 };\nactive proctype P() {\n  T foo; foo.x = foo.x\n}\n",
            ),
            // two field defaults
            (
                "multi",
                "typedef T { byte x = 3; short y = 7 };\nactive proctype P() {\n  T foo; foo.x = foo.y\n}\n",
            ),
            // array field default (broadcast)
            (
                "array",
                "typedef T { byte a[2] = 5 };\nactive proctype P() {\n  T foo; foo.a[0] = 1\n}\n",
            ),
            // const-expr default (rendered `(2+3)`, not folded)
            (
                "expr",
                "typedef T { byte x = 2 + 3 };\nactive proctype P() {\n  T foo; foo.x = foo.x\n}\n",
            ),
            // nested struct field default
            (
                "nested",
                "typedef In { byte y = 9 };\ntypedef T { In n };\nactive proctype P() {\n  T foo; foo.n.y = foo.n.y\n}\n",
            ),
            // global struct with a field default
            (
                "global",
                "typedef T { byte x = 4 };\nT g;\nactive proctype P() {\n  g.x = g.x\n}\n",
            ),
            // struct ARRAY var whose field has a default (per-instance broadcast)
            (
                "struct_array",
                "typedef T { byte x = 6 };\nactive proctype P() {\n  T foo[2]; foo[0].x = 1\n}\n",
            ),
        ],
    );
}

/// Finding 004: a proctype header `priority N` is honored (via parse-time
/// `runnable`, spin.y:149) ONLY for an **active** proctype. A non-active proctype
/// never has `runnable` called at generation time, so its `ProcList->priority`
/// stays 0 and genaddproc prints `/* was: 1 */` (clamped, pangen1.c:1148), not the
/// header value. The 78-model corpus never pairs a header priority with a
/// non-active proctype, so this shape was corpus-unseen.
#[test]
fn nonactive_proctype_priority_matches_oracle() {
    assert_all(
        "nonactive_priority",
        &[
            // NON-active proctype with header priority 2, started via run:
            // oracle emits `/* was: 1 */` (run weight default), not `/* was: 2 */`.
            (
                "nonactive_hdr",
                "proctype P() priority 2 { skip }\ninit { run P() }\n",
            ),
            // ACTIVE proctype with a header priority: honored → `/* was: 3 */`.
            ("active_hdr", "active proctype P() priority 3 { skip }\n"),
            // NON-active, no header: default 1 on both sides (control).
            (
                "nonactive_nohdr",
                "proctype P() { skip }\ninit { run P() }\n",
            ),
            // run WITH an explicit priority on a non-active proctype: the run
            // weight is a runtime concept; at gen time the header is still dead,
            // so genaddproc still prints `/* was: 1 */`.
            (
                "run_with_prio",
                "proctype P() priority 5 { skip }\ninit { run P() priority 4 }\n",
            ),
            // active [2] with header priority — multiple auto-start instances.
            (
                "active_multi",
                "active [2] proctype P() priority 2 { skip }\n",
            ),
            // Finding 005 #5: an ACTIVE proctype (header priority) ALSO `run`
            // explicitly, mixed with active[2] and a non-active proctype, each with
            // its own run weight — the genaddproc `/* was: */` values and the Addproc
            // case order must all match (the runnable-list ordering interaction).
            (
                "active_and_run",
                "active proctype P() priority 4 { skip }\nactive [2] proctype Q() priority 2 { skip }\nproctype R() priority 5 { skip }\ninit {\n  run P() priority 3;\n  run Q();\n  run R() priority 1\n}\n",
            ),
        ],
    );
}

/// Finding 002: any embedded C sets `has_code` model-wide, which suppresses the
/// ENTIRE dead-variable reset loop (`deadvar && !has_code`, pangen2.c:1537) — SPIN
/// cannot prove liveness when C may touch any variable. The 78-model corpus has no
/// embedded C, so `has_code` was always false there and the missing gate never
/// showed. Skipping the loop also cascades to pan.b (no backup case) via the bup
/// counter, so all artifacts are exercised.
#[test]
fn deadvar_has_code_gate_matches_oracle() {
    assert_all(
        "deadvar_has_code",
        &[
            // dead-after-write (special 2) + c_expr: oracle emits NO dead reset.
            (
                "write_cexpr",
                "proctype P(byte p) {\n  byte l;\n  c_expr { 1 };\n  l = 7;\n  p = l\n}\ninit { run P(0) }\n",
            ),
            // dead-after-read (special 1) + c_code: exercises the backup/dobackward
            // cascade (pan.b) — still suppressed under has_code.
            (
                "read_ccode",
                "proctype P() {\n  byte l;\n  c_code { ; };\n  l = 7;\n  if :: l > 0 -> skip :: else -> skip fi\n}\ninit { run P() }\n",
            ),
            // c_state is another has_code trigger (pangen2.c:58).
            (
                "read_cstate",
                "c_state \"int gc\" \"Global\"\nproctype P() {\n  byte l;\n  l = 7;\n  if :: l > 0 -> skip :: else -> skip fi\n}\ninit { run P() }\n",
            ),
            // CONTROL: identical model with NO embedded C — the dead reset MUST still
            // be emitted (has_code off), proving the gate is not a blanket suppression.
            (
                "read_nocode",
                "proctype P() {\n  byte l;\n  l = 7;\n  if :: l > 0 -> skip :: else -> skip fi\n}\ninit { run P() }\n",
            ),
        ],
    );
}

/// Finding 003: C's `putcode` default arm (dstep.c:275) prints `/* default <ntyp> */`
/// with the first statement's REAL bison token for EVERY kind reaching it, not just
/// `c_code`. A d_step whose first statement is printf/assert/printm/set_priority hit
/// the (previously silent) default arm. The corpus only ever led a d_step with a
/// putcode-cased statement, so these tokens were never exercised.
#[test]
fn dstep_default_token_matches_oracle() {
    assert_all(
        "dstep_default_token",
        &[
            // printf-first: /* default 258 */ (PRINT).
            ("printf", "init {\n  d_step { printf(\"x\\n\"); skip }\n}\n"),
            // assert-first: /* default 257 */ (ASSERT).
            ("assert", "init {\n  d_step { assert(1); skip }\n}\n"),
            // printm-first: /* default 259 */ (PRINTM); needs an mtype value.
            (
                "printm",
                "mtype = { red, green }\ninit {\n  d_step { printm(red); skip }\n}\n",
            ),
            // c_code-first: /* default 261 */ (C_CODE) — the originally-handled case.
            ("ccode", "init {\n  d_step { c_code { ; }; skip }\n}\n"),
            // set_priority-first: /* default 269 */ (SET_P).
            (
                "setp",
                "init {\n  d_step { set_priority(_pid, 2); skip }\n}\n",
            ),
        ],
    );
}

/// Finding 014: an inline may FORWARD-reference another inline defined later (C
/// stores bodies as raw text and re-lexes at call sites, by which time all inlines
/// exist — the futexes condvars call `mutex_unlock`/`mutex_lock` from a later
/// `#include`). The port parses bodies eagerly, so it now pre-declares every inline
/// name before parsing (`prescan_inline_names`); without it a forward call mis-parsed
/// (`NAME(` -> "expected '}', found '('") and the model RUST-BAILed.
#[test]
fn forward_inline_ref_matches_oracle() {
    assert_all(
        "forward_inline_ref",
        &[
            // caller() references callee() defined AFTER it.
            (
                "fwd",
                "inline caller() { callee() }\ninline callee() { skip }\nactive proctype P() { caller() }\n",
            ),
            // a chain of forward refs (a->b->c, all defined out of order).
            (
                "chain",
                "inline a() { b() }\ninline c() { skip }\ninline b() { c() }\nactive proctype P() { a() }\n",
            ),
            // forward ref with arguments (substitution still applies).
            (
                "args",
                "inline setit(v) { x = v }\ninline useit() { setit(7) }\nactive proctype P() { byte x; useit() }\n",
            ),
        ],
    );
}

/// Finding 013 (c1, file dimension): a cpp marker INSIDE an inline body that changes
/// FILE (an `#include` within an inline) is stripped by C's `prep_inline` (spinlex.c:
/// 1274) along with the line markers, so the whole re-lexed body keeps the inline's
/// opening file — the included statements are attributed to the inline's file, not the
/// fragment's. The port compacts the LINE and must likewise pin the FILE to the body's
/// opening file (`cur_file`). Multi-file, so it can't use `assert_all`; it writes both
/// files to a temp dir and compares all artifacts directly.
#[test]
fn inline_include_file_matches_oracle() {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        eprintln!("stagek inline_include_file: SKIPPED (no oracle)");
        return;
    }
    let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("spinrs-incfile-{}-{seq}", std::process::id()));
    let odir = tmp.join("oracle");
    std::fs::create_dir_all(&odir).unwrap();
    // A fragment #include'd INSIDE the inline body — its statements must land in
    // main.pml (the inline's file), not frag.pml.
    std::fs::write(tmp.join("frag.pml"), "\ty = 1;\n\ty = 2\n").unwrap();
    let main = "inline foo() {\n#include \"frag.pml\"\n\tx = 1\n}\nactive proctype P() { byte x; byte y; foo() }\n";
    let model = tmp.join("main.pml");
    std::fs::write(&model, main).unwrap();
    let abs = std::fs::canonicalize(&model).unwrap();

    Command::new(&oracle)
        .current_dir(&odir)
        .arg("-a")
        .arg(&abs)
        .output()
        .unwrap();
    let oracle_arts = ARTIFACTS.map(|n| std::fs::read(odir.join(n)).unwrap_or_default());

    let pre = spin_lexer::preprocess(&abs, &[]).unwrap();
    let prog = spin_parser::parse_program(&pre).unwrap();
    let pan = spin_pangen::generate(&prog, &abs.to_string_lossy()).unwrap();
    let rust_arts = [
        pan.pan_c, pan.pan_h, pan.pan_t, pan.pan_m, pan.pan_b, pan.pan_p,
    ];
    let diffs: Vec<&str> = ARTIFACTS
        .iter()
        .zip(oracle_arts.iter().zip(rust_arts.iter()))
        .filter(|(_, (o, r))| o != r)
        .map(|(n, _)| *n)
        .collect();
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(
        diffs.is_empty(),
        "inline_include_file: spin-rs differs from oracle on {diffs:?}"
    );
}

/// Finding 005 #2 (cross-option inline call site): the option-to-option join lookahead
/// in `build_branch` must read a step's `head_file` (call site), not `file` (inline
/// def). When an if/do option that ENDS in a nested if/do is followed by an option whose
/// FIRST step is an inline call from an `#include`d file, that trailing nested join is C's
/// pre-`pickup_inline` `Fname` = the CALLER's file, while the inline body keeps the def
/// file. Reading `file` split the caller's `src_file0` range and mis-attributed the join
/// to the inline definition file (pan.c only; line was already correct via `head_line`).
/// Cross-file, so like `inline_include_file` it writes both files and compares directly.
#[test]
fn inline_option_boundary_file_matches_oracle() {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        eprintln!("stagek inline_option_boundary_file: SKIPPED (no oracle)");
        return;
    }
    let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("spinrs-optbound-{}-{seq}", std::process::id()));
    let odir = tmp.join("oracle");
    std::fs::create_dir_all(&odir).unwrap();
    std::fs::write(
        tmp.join("inc.pml"),
        "inline foo(a) { d_step { a = 1; a = 2 } }\n",
    )
    .unwrap();
    // Option 1 ends with a nested `if` (its `.` join looks ahead to option 2's first
    // step); option 2's first step is the included inline call. The join must stay in
    // main.pml (caller), not inc.pml (inline def).
    let main = "#include \"inc.pml\"\nbyte g;\nactive proctype P() {\n  if\n  :: g == 0 ->\n       if :: g == 1 -> skip :: else -> skip fi\n  :: foo(g)\n  fi\n}\n";
    let model = tmp.join("main.pml");
    std::fs::write(&model, main).unwrap();
    let abs = std::fs::canonicalize(&model).unwrap();

    Command::new(&oracle)
        .current_dir(&odir)
        .arg("-a")
        .arg(&abs)
        .output()
        .unwrap();
    let oracle_arts = ARTIFACTS.map(|n| std::fs::read(odir.join(n)).unwrap_or_default());

    let pre = spin_lexer::preprocess(&abs, &[]).unwrap();
    let prog = spin_parser::parse_program(&pre).unwrap();
    let pan = spin_pangen::generate(&prog, &abs.to_string_lossy()).unwrap();
    let rust_arts = [
        pan.pan_c, pan.pan_h, pan.pan_t, pan.pan_m, pan.pan_b, pan.pan_p,
    ];
    let diffs: Vec<&str> = ARTIFACTS
        .iter()
        .zip(oracle_arts.iter().zip(rust_arts.iter()))
        .filter(|(_, (o, r))| o != r)
        .map(|(n, _)| *n)
        .collect();
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(
        diffs.is_empty(),
        "inline_option_boundary_file: spin-rs differs from oracle on {diffs:?}"
    );
}

/// Finding 013 (c2): a `d_step` whose guard is an `else` makes C's `putcode`
/// `case ELSE` (dstep.c:262-270) emit `#ifndef ELSE_IN_GUARD / #define ELSE_IN_GUARD /
/// #endif` to the pan.h header. The port omitted it (no d_step-else in the 78-model
/// corpus; surfaced by the futexes drepper/gustedt mutexes). The `else` case + a
/// no-else control prove the trigger is the d_step guard, not any `else`.
#[test]
fn else_in_guard_matches_oracle() {
    assert_all(
        "else_in_guard",
        &[
            // an `else`-guarded d_step option → ELSE_IN_GUARD defined in pan.h.
            (
                "else",
                "active proctype P() {\n  byte x;\n  if\n  :: d_step { x == 0 -> x = 1 }\n  :: d_step { else -> x = 2 }\n  fi\n}\n",
            ),
            // d_step with a non-else guard → NO ELSE_IN_GUARD (control: not every
            // d_step, and not every `else`, triggers it — only an else-guarded d_step).
            (
                "noelse",
                "active proctype P() {\n  byte x;\n  d_step { x == 0 -> x = 1 }\n}\n",
            ),
            // a plain `if :: else` (else NOT inside a d_step) → NO ELSE_IN_GUARD.
            (
                "if_else",
                "active proctype P() {\n  byte x;\n  if\n  :: x == 0 -> x = 1\n  :: else -> x = 2\n  fi\n}\n",
            ),
        ],
    );
}

/// Finding 013 (c1): inline `#line` compaction. When a large `#if`-elided region
/// sits INSIDE an inline body, cpp emits a `# <n> "file"` resync marker (not blank
/// lines). C's `prep_inline` raw-captures the body and STRIPS every such marker
/// (spinlex.c:1274 `p--; do_directive`), so at re-lex the body's line numbers count
/// continuously across the elided gap (COMPACTED) — while the main `lineno` (used at
/// the CALL site, outside the body) keeps resyncing to the true line. The port lexes
/// the body once, so it applies the same compaction via a `marker_jump` offset scoped
/// to the inline body. Surfaced by the futexes futex_wake (`#if NUM_THREADS > 2`).
#[test]
fn inline_line_compaction_matches_oracle() {
    // A big elided block forces cpp to a `# <n>` marker rather than blank lines.
    let big = "\tskip;\n".repeat(20);
    // Inside an inline body: `x = 1`/`x = 2` must compact (definition-relative),
    // but the `foo()` CALL keeps its true line.
    let compact = format!(
        "inline foo() {{\n#if 0\n{big}#endif\n\tx = 1;\n\tx = 2\n}}\n\
         active proctype P() {{\n\tbyte x;\n\tfoo()\n}}\n"
    );
    // Control: the SAME elided block OUTSIDE any inline — the marker resyncs
    // normally (no compaction), proving the offset is scoped to inline bodies.
    let outside =
        format!("active proctype P() {{\n\tbyte x;\n#if 0\n{big}#endif\n\tx = 1;\n\tx = 2\n}}\n");
    for (name, src) in [("compact", compact.as_str()), ("outside", outside.as_str())] {
        match diff_oracle(name, src) {
            Ok(diffs) => assert!(
                diffs.is_empty(),
                "inline_line_compaction/{name}: spin-rs differs from oracle on {diffs:?}"
            ),
            Err(e) if e == "no oracle" => {
                eprintln!("stagek inline_line_compaction: SKIPPED (no oracle)");
                return;
            }
            Err(e) => panic!("inline_line_compaction/{name}: {e}"),
        }
    }
}

/// Finding 005 #2 (print/printm): C's `nn` takes a node's line from its first non-null
/// arg token (main.c:1344). `nn($3=STRING, PRINT, $5, ZN)` (spin.y:682) stamps a printf
/// at the format STRING's line, and `nn(ZN, PRINTM, $3, ZN)` (spin.y:683-684) stamps a
/// printm at its arg (varref/CONST) line — NOT the `printf`/`printm` keyword's. They
/// differ when the `(` and the arg sit on different source lines. The port stamped the
/// statement head (keyword) line — off by one on a multi-line printf (drepper_mutex2
/// pan.c src table + pan.m STATE comment) / printm. Fixed by publishing the arg's line
/// via `nn_line` and treating `Print`/`Printm` as nn-headed.
#[test]
fn print_multiline_line_matches_oracle() {
    assert_all(
        "print_multiline",
        &[
            // `(` on the keyword line, STRING on the next line → the print's line is the
            // string's line (the drepper_mutex2 shape).
            (
                "str_next_line",
                "byte g;\nactive proctype P() {\n  printf(\n    \"val %d\\n\",\n    g)\n}\n",
            ),
            // control: a single-line printf — head line == string line, unchanged.
            (
                "single_line",
                "byte g;\nactive proctype P() {\n  printf(\"val %d\\n\", g)\n}\n",
            ),
            // multi-line printm with an mtype-const arg → the const's line.
            (
                "printm_const_next_line",
                "mtype = { A, B };\nactive proctype P() {\n  printm(\n    A)\n}\n",
            ),
            // multi-line printm with a variable arg → the varref's line.
            (
                "printm_var_next_line",
                "mtype = { A, B };\nactive proctype P() {\n  byte m = 1;\n  printm(\n    m)\n}\n",
            ),
            // multi-line set_priority → the VALUE (second) arg's line. C's
            // `nn(ZN, SET_P, $3=two_args, ZN)` where `two_args = nn(ZN, ',', pid, val)`
            // takes `rl` = val's line (spin.y:680/951).
            (
                "setpriority_val_next_line",
                "active proctype P() {\n  byte q = 2;\n  set_priority(_pid,\n    q);\n  skip\n}\n",
            ),
            // set_priority with the keyword/`(` split (both args on the next line) →
            // still the value arg's line, not the keyword's.
            (
                "setpriority_paren_split",
                "active proctype P() {\n  byte q = 2;\n  set_priority(\n    _pid, q);\n  skip\n}\n",
            ),
        ],
    );
}

/// Finding 005 #2 (inline call site): C's `pickup_inline` splices an inline's opening
/// `{` at the DEFINITION line (`prep_inline` `#line dln`), but the if/do join that
/// PRECEDES the call is stamped by C's lookahead BEFORE `pickup_inline` switches
/// `lineno`/`Fname` — so that join takes the CALL-SITE line/file while the block-wrapper
/// element takes the def. The port expanded the call into a block whose `head_line`/
/// `head_file` (what the preceding join reads) were the def, so the join was mis-stamped
/// to the inline definition (gustedt_mutex2 pan.c src table). Fixed by giving the
/// expanded wrapper Step a call-site `head_line`/`head_file` while its state `line`/
/// `file` stay at the def.
#[test]
fn inline_call_site_line_matches_oracle() {
    assert_all(
        "inline_call_site",
        &[
            // an inline call after an `if` — the if-convergence join takes the call-site
            // line, the inline's d_step wrapper the def line.
            (
                "after_if",
                "inline foo(a) {\n  d_step {\n    a = 1;\n    a = 2\n  }\n}\nbyte g;\nactive proctype P() {\n  if\n  :: g == 0 -> skip\n  :: else -> skip\n  fi;\n  foo(g)\n}\n",
            ),
            // an inline call after a `do` loop — the loop-exit join takes the call site.
            (
                "after_do",
                "inline foo(a) {\n  d_step {\n    a = 1;\n    a = 2\n  }\n}\nbyte g;\nactive proctype P() {\n  do\n  :: g < 3 -> g++\n  :: else -> break\n  od;\n  foo(g)\n}\n",
            ),
        ],
    );
}

/// Finding 001: `for (x in a)` over an ARRAY lowers to `for (x : 0..nel-1)` using
/// only the compile-time `nel` (flow.c:1040) and never references the array — so the
/// array is NOT accessed by the loop header and (if unread in the body) is auto-hidden
/// out of the state vector via the scalar-array `chanaccess` rule. The read-collector
/// wrongly recorded the `In` source as read, blocking the hide. The CHANNEL form
/// (`for (struct in chan)`) genuinely accesses the source (recv/send) and is unaffected.
#[test]
fn for_in_array_hide_matches_oracle() {
    assert_all(
        "for_in_array_hide",
        &[
            // array iterated, body only WRITES a[x] → `a` dead-unread → auto-hidden.
            (
                "hide",
                "byte a[3];\nactive proctype P() {\n  byte x;\n  for (x in a) {\n    a[x] = x\n  }\n}\n",
            ),
            // array genuinely READ in the body → NOT hidden (control: proves the fix
            // is not a blanket suppression of the `In` source).
            (
                "noread",
                "byte a[3];\nactive proctype P() {\n  byte x; byte y;\n  for (x in a) {\n    y = a[x]\n  }\n}\n",
            ),
            // CHANNEL source (struct loop var): the recv/send lowering DOES access the
            // channel; channels are never scalar-auto-hidden, but this guards the branch.
            (
                "chan",
                "typedef Msg { byte a; byte b };\nchan c = [2] of { Msg };\nMsg m;\nactive proctype P() {\n  for (m in c) {\n    skip\n  }\n}\n",
            ),
        ],
    );
}

/// Bug F: C's `yylex` inserts an implied SEMI after `else` (or `}`) when the next
/// token does not abut (spinlex.c:1919/1928), and its `MS` separator collapses a
/// doubled `;;` (an empty statement). The Rust parser only did NEWLINE-based ASI, so
/// `else skip`, `} stmt`, and macro-produced `fi; ; if` on one line failed to parse.
#[test]
fn implied_semi_matches_oracle() {
    assert_all(
        "implied_semi",
        &[
            // `else` directly followed by a statement (no arrow) — needham's `else k3(..)`.
            (
                "else_stmt",
                "active proctype P() {\n  byte x;\n  if\n  :: (1) -> skip\n  :: else x = 1\n  fi\n}\n",
            ),
            // doubled separator `;;` inside an if option (macro `k(x); k(x)` → `fi; ; if`).
            (
                "double_semi",
                "active proctype P() {\n  byte x;\n  if\n  :: (1) -> x = 1; ; x = 2\n  :: else -> skip\n  fi\n}\n",
            ),
            // `}` followed by a statement on the SAME line (brace-abut implied semi).
            (
                "brace_stmt",
                "active proctype P() {\n  byte x;\n  atomic { x = 1 } x = 2\n}\n",
            ),
        ],
    );
}

/// Bug F (second half, previously masked by the parse panic): two d_steps in the
/// same do-loop both jump to the shared join. C's `Dested` sets `LastGoto` only for a
/// NEWLY-recorded target (dstep.c:40-48), so the second d_step (whose join is already
/// a known exit-label) keeps `LastGoto=0` and still emits its `_m = …; goto P999`
/// epilogue. The Rust `dested` set it unconditionally, dropping that epilogue.
#[test]
fn dstep_shared_join_epilogue_matches_oracle() {
    assert_all(
        "dstep_shared_join",
        &[
            // two recv-first d_steps sharing the do-loop join (minimal needham shape).
            (
                "two_recv",
                "chan ca = [1] of { mtype };\nchan cb = [1] of { mtype };\nactive proctype P() {\n  mtype x;\n  do\n  :: d_step { ca ? x; x = 0 }\n  :: d_step { cb ? x; x = 0 }\n  od\n}\n",
            ),
            // three d_steps sharing the join (exercises the third past the second).
            (
                "three",
                "chan ca = [1] of { mtype };\nactive proctype P() {\n  mtype x;\n  do\n  :: d_step { ca ? x; x = 1 }\n  :: d_step { ca ? x; x = 2 }\n  :: d_step { ca ? x; x = 3 }\n  od\n}\n",
            ),
        ],
    );
}

/// Bug D: the LOGV display name strips a leading `_`/digit run from the struct-field
/// LEAF (`m._id` → display `m.id`), while the C reference keeps `m._id` (pangen1.c
/// `do_var` LOGV). The Rust synthetic field symbol carries the full dotted path, so
/// the strip must apply to the last dotted component, not position 0.
#[test]
fn logval_struct_field_strip_matches_oracle() {
    assert_all(
        "logval_field_strip",
        &[
            // struct with underscore-prefixed fields, logged via VAR_RANGES.
            (
                "underscore_fields",
                "typedef Msg { byte _id; byte _body };\nactive proctype P() {\n  Msg m;\n  m._id = 1;\n  m._body = 2\n}\n",
            ),
            // nested struct: strip applies at each field leaf, prefix untouched.
            (
                "nested",
                "typedef Inner { byte _x };\ntypedef Outer { Inner _in; byte _y };\nactive proctype P() {\n  Outer o;\n  o._in._x = 1;\n  o._y = 2\n}\n",
            ),
        ],
    );
}

/// Bug E: an IF/DO option whose `huntstart` start is a constant-false condition
/// (`'c'` with CONST 0) and has no `unless` escape is a "dead link" — C wraps its
/// settr in `#if 0 / * dead link: */ … #endif` (pangen2.c:2040-2068), dead code kept
/// for FSM-structure fidelity. The Rust walker omitted it.
#[test]
fn dead_link_option_matches_oracle() {
    assert_all(
        "dead_link",
        &[
            // if with a constant-false option (`:: (0) -> …`).
            (
                "if_false",
                "active proctype P() {\n  byte x;\n  if\n  :: x == 1 -> x = 2\n  :: (0) -> x = 3\n  :: else -> x = 4\n  fi\n}\n",
            ),
            // do-loop with a constant-false option.
            (
                "do_false",
                "active proctype P() {\n  byte x;\n  do\n  :: x < 3 -> x++\n  :: (0) -> x = 9\n  :: else -> break\n  od\n}\n",
            ),
            // the dead-link option as the FIRST option (head edge), not last.
            (
                "false_first",
                "active proctype P() {\n  byte x;\n  if\n  :: (0) -> x = 1\n  :: else -> x = 2\n  fi\n}\n",
            ),
        ],
    );
}

/// Bug B: a struct-typed argument in a channel POLL `ch?[args]` / `ch??[args]` must
/// be leaf-expanded like a recv arg (C bumps Expand_Ok around the poll's rargs). The
/// Rust struct-expansion pass handled send/recv statements but not the poll
/// EXPRESSION, so `c?[t, m]` emitted the bare `m` instead of its scalar leaves.
#[test]
fn poll_struct_arg_expand_matches_oracle() {
    assert_all(
        "poll_struct_expand",
        &[
            // poll guard with a nested-struct arg → expands to all scalar leaves.
            (
                "nested_struct",
                "typedef Hdr { byte request_id; byte object_key };\ntypedef Msg { byte kind; Hdr mhdr };\nchan c = [2] of { byte, Msg };\nactive proctype P() {\n  byte t;\n  Msg m;\n  if\n  :: c?[t, m] -> c ? t, m\n  :: else -> skip\n  fi\n}\n",
            ),
            // random poll `??[..]` with a struct arg.
            (
                "random_poll",
                "typedef Msg { byte a; byte b };\nchan c = [2] of { Msg };\nactive proctype P() {\n  Msg m;\n  if\n  :: c??[m] -> c ? m\n  :: else -> skip\n  fi\n}\n",
            ),
            // poll nested inside a boolean guard (recursion past the top level).
            (
                "nested_in_bool",
                "typedef Msg { byte a; byte b };\nchan c = [2] of { Msg };\nactive proctype P() {\n  Msg m;\n  byte x;\n  if\n  :: (c?[m] && x == 0) -> skip\n  :: else -> skip\n  fi\n}\n",
            ),
        ],
    );
}

/// Bug A: after FSM_MERGER, C forces the START state's `merge_in = 1` (pangen5.c:737),
/// resolving the body's first element with `huntele` (which FOLLOWS gotos). A proctype
/// that opens with `goto S` therefore sets the merge_in of S's real step, overriding
/// its over-counted `f->in`. The Rust override used `huntstart` (does not follow
/// gotos), so the resolved step kept its high incoming count (visible in the pan.m
/// `//STATE … (m_start:m:nrbups - merge_in)` comment).
#[test]
fn start_state_merge_in_matches_oracle() {
    assert_all(
        "start_merge_in",
        &[
            // body opens with `goto S2`; S2 (a receive) has multiple incoming gotos —
            // its merge_in must be forced to 1 (barlett shape).
            (
                "goto_start_recv",
                "chan cin = [1] of { byte, bit };\nactive proctype B() {\n  byte mr;\n  bit ar;\n  goto S2;\nS1:\n  mr = 1;\n  goto S2;\nS2:\n  cin?mr,ar;\n  if\n  :: (ar == 1) -> goto S1\n  :: (ar == 0) -> goto S3\n  :: goto S5\n  fi;\nS3:\n  mr = 2;\n  goto S2;\nS5:\n  skip\n}\n",
            ),
            // body opens with `goto L` to a plain multiply-entered assignment state.
            (
                "goto_start_asgn",
                "active proctype P() {\n  byte x;\n  goto L;\nA:\n  x = 1;\n  goto L;\nL:\n  x = x + 1;\n  if\n  :: goto A\n  :: goto B\n  fi;\nB:\n  x = 2;\n  goto L\n}\n",
            ),
        ],
    );
}

/// Bug C: C renders an array index via `putstmnt` (putname's `cat3`), which spells the
/// ternary conditional `( (c) ? (t) : (f) )`, whereas the surrounding `comment`/
/// `comwork` spells it `( (c) -> (t) : (f) )` (pangen3.c:432). So a ternary INSIDE an
/// array index must use `?`; one outside stays `->`. The Rust comment renderer used
/// `->` for both.
#[test]
fn ternary_in_array_index_matches_oracle() {
    assert_all(
        "ternary_index",
        &[
            // ternary as an array index → `?`.
            (
                "index",
                "byte a[5];\nactive proctype P() {\n  byte i; byte x;\n  x = a[(i < 3 -> i : (i - 1))]\n}\n",
            ),
            // ternary NOT in an index (assignment RHS) → stays `->`.
            (
                "plain",
                "active proctype P() {\n  byte x; byte i;\n  x = (i < 3 -> i : (i - 1))\n}\n",
            ),
            // NESTED ternary in an array index → both `?` (the plc shape).
            (
                "nested_index",
                "byte a[20];\nactive proctype P() {\n  byte i; byte x;\n  x = a[( i < 12 -> i : ( (i == 12 || i == 13) -> (i - 1) : (i - 2) ) )]\n}\n",
            ),
        ],
    );
}

/// Finding 005 (atomic_remotevar_settr): a NESTED `atomic` inside another atomic is
/// redundant — C's `walk_atomic` converts it to NON_ATOMIC ("sub-sequence", atom 0,
/// flow.c:1103), and `make_atomic` marks the DEEPEST last step as the atomicity
/// boundary. The Rust flow kept the inner as ATOMIC (atom 2) and left the deepest
/// nested last's successor dangling (settr `to = 0`), because `loose_ends` wired
/// wrappers inner-first. No corpus model nests atomic-in-atomic.
#[test]
fn nested_atomic_matches_oracle() {
    assert_all(
        "nested_atomic",
        &[
            // atomic containing a block containing an atomic, then a break (the
            // minimized atomic_remotevar_settr shape).
            (
                "atomic_block_atomic",
                "proctype P0() { byte l1; l1 = 1 }\nactive proctype P1(byte p2) {\n  byte l2;\n  do\n  :: (P0[0]:l1 == 5) ->\n    atomic {\n      printf(\"%d\\n\", p2);\n      {\n        atomic { printf(\"%d\\n\", l2) }\n        skip\n      }\n    }\n    break\n  :: else -> break\n  od\n}\ninit { run P0() }\n",
            ),
            // directly nested `atomic { atomic { … } }` (no remote var, merger on).
            (
                "atomic_in_atomic",
                "active proctype P() {\n  byte x;\n  atomic {\n    x = 1;\n    atomic { x = 2; x = 3 }\n  }\n}\n",
            ),
            // three-deep nesting.
            (
                "triple",
                "active proctype P() {\n  byte x;\n  atomic { atomic { atomic { x = 1 } } }\n}\n",
            ),
            // d_step containing a nested atomic (→ NON_ATOMIC inside d_step).
            (
                "dstep_atomic",
                "active proctype P() {\n  byte x;\n  d_step {\n    x = 1;\n    atomic { x = 2 }\n  }\n}\n",
            ),
        ],
    );
}

/// Finding 010δ / 013c — a `d_step` that is an option of an `if` INSIDE an
/// `atomic`. C's `walk_atomic` (flow.c:1108-1111, `case D_STEP: if (added) goto
/// mknonat; break;`) does NOT descend a nested `d_step` inside a *plain* atomic, so
/// the d_step's inner steps keep the `D_ATOM|L_ATOM` from their own `make_atomic`
/// and never acquire the outer `ATOM` bit. `huntele` stops only on `o & ATOM`
/// (pangen1.c:1266), so a d_step-inner step (no ATOM) collapses the if-convergence
/// `.(goto)` past the atomic boundary to the loop head — keeping that join a
/// `merge_single` (generic casenr 1). The old flat status-OR set `ATOM` on the
/// d_step-inner step, so `huntele` stopped at the convergence and the port
/// over-merged it (a real backup id, NTRANS off by one). Verdict-equivalent but
/// wrong bytes; this closes the finding's documented minimal repro and the shapes
/// around it. (The full drepper_mutex3/3b models carry a *separate*, still-open
/// residual if-convergence merge divergence — see plans/HARNESS-FINDINGS.md.)
#[test]
fn dstep_atomic_if_merge_matches_oracle() {
    assert_all(
        "dstep_atomic_if_merge",
        &[
            // finding 010δ documented minimal repro: a d_step option of an if inside
            // an atomic, whose convergence returns to the enclosing do-loop head.
            (
                "minimal",
                "active proctype P() {\n  byte l2; bool l1;\n  do\n  :: (l2 <= 5) ->\n    atomic {\n      if\n      :: (l2 > 1) -> skip\n      :: (l2 < 3) -> d_step { l1 = 1 }\n      fi\n    }\n  :: else -> break\n  od\n}\n",
            ),
            // drepper_mutex3 lock() shape: an EMPTY first option + an `assert` before
            // the d_step (`xchg`), the convergence returning to a following do-loop.
            (
                "empty_first_option",
                "byte word; byte old_value;\nactive proctype P() {\n  atomic {\n    if\n    :: old_value == 2\n    :: else -> assert(old_value == 1);\n       d_step { old_value = word; word = 2 }\n    fi\n  }\n  do\n  :: old_value == 0 -> break\n  :: else -> skip\n  od\n}\n",
            ),
            // fuller lock() shape: the atomic{if} inside an outer if-option, preceded
            // by another atomic, with a struct-field d_step.
            (
                "outer_if_context",
                "typedef Futex { byte word };\nFutex futex;\nbyte old_value;\nactive proctype P() {\n  if\n  :: atomic { old_value != 0 -> skip }\n     atomic {\n       if\n       :: old_value == 2\n       :: else -> assert(old_value == 1);\n          d_step { old_value = futex.word; futex.word = 2 }\n       fi\n     }\n     do\n     :: old_value == 0 -> break\n     :: else -> skip\n     od\n  :: atomic { else -> skip }\n  fi\n}\n",
            ),
            // control: a plain `{…}` block option (NOT a d_step) was already byte-exact
            // and must stay so — the fix must not perturb the non-d_step path.
            (
                "block_option_control",
                "active proctype P() {\n  byte l1;\n  do\n  :: (l1 < 5) ->\n    atomic {\n      if\n      :: (l1 > 1) -> skip\n      :: else -> { l1 = 1 }\n      fi\n    }\n  :: else -> break\n  od\n}\n",
            ),
        ],
    );
}

/// Finding 005 #3 (unless_badhop): when a merge chain hops onto an element that
/// neither merges nor is a merge_single before reaching its `stopat` target, C's
/// `nrhops` emits an inline STATE-comment note `// bad hop <file>:<ln> -- at <seqno>,
/// <<comment>> looking for <stopat> -- merge <m>:<ms>:<msingle>` (pangen2.c:1503).
/// The Rust `nrhops` computed the count but dropped the note (and `comment_node` did
/// not render an `unless` element).
#[test]
fn merge_bad_hop_note_matches_oracle() {
    assert_all(
        "bad_hop",
        &[
            // two `{ … } unless { … }` escape clauses whose merge chains hop onto the
            // unless escape element (the minimized unless_badhop shape).
            (
                "two_unless",
                "chan c0 = [0] of { byte };\nshort g0 = 6;\nactive [2] proctype P0(short p0) {\n  byte l0;\n  byte l3;\n  {\n    select(l3 : 2 .. 6);\n  }\n  unless\n  { ((10 + l0) != 12) -> skip }\n  p0 = (1 + l3);\n  {\n    c0 ?? eval(l0);\n  }\n  unless\n  { nfull(c0) -> skip }\n}\n",
            ),
        ],
    );
}

/// `fix_dest`'s `CHECK2` merge boundary (flow.c:768, pangen5.c:133/169). A step that is
/// the target of a remote `proc@label` reference is "treated as if global" and must not
/// be merged into (or start a chain onto) its successor — otherwise its seqno, which the
/// `@label` comparison resolves to, would move. Surfaced by the §6.B generator fuzzer:
/// a `RLn: skip;` (`(1)` guard) referenced by `P[i]@RLn` was over-merged by the port
/// because `canfill_in`/`eligible` did not consult the `CHECK2` set.
#[test]
fn remote_ref_merge_boundary_matches_oracle() {
    assert_all(
        "remote_merge",
        &[
            // A remotely-referenced labelled `(1)` guard: the oracle keeps it and the
            // following `x = 1` as two transitions (no `/* m: */`); the port must not
            // open a `merge_start` chain onto `x = 1` (canfill_in CHECK2).
            (
                "guard",
                "active [2] proctype P() {\n\tbyte x;\n\tRL: skip;\n\tx = 1\n}\nactive proctype Q() {\n\tdo :: (P[0]@RL) -> break od\n}\n",
            ),
            // Control: the SAME labelled `(1)` with NO remote reference DOES merge on
            // both sides — the boundary is the reference (CHECK2), not the label.
            (
                "control",
                "active [2] proctype P() {\n\tbyte x;\n\tRL: skip;\n\tx = 1\n}\nactive proctype Q() { skip }\n",
            ),
            // A remotely-referenced `goto` is split by fix_dest into a `(1)` skip that
            // carries the CHECK2 mark; that skip must not become a merge_start either.
            (
                "gotosplit",
                "active [2] proctype P() {\n\tbyte x;\n\tRL: goto DONE;\n\tx = 1;\nDONE: skip\n}\nactive proctype Q() {\n\tdo :: (P[0]@RL) -> break od\n}\n",
            ),
        ],
    );
}

/// `typ_seq`/`cnt_seq` transition type-pair (`TPE`, pangen2.c:1063). `cnt_seq` recurses
/// ONLY into `f->sub` (if/do branch options + `unless` operands), NEVER into a nested
/// atomic/d_step/`{…}` block body (those hang off `f->n->sl`). So a send/recv buried in
/// a nested block does NOT contribute its `valTpe` (e.g. a recv on chan #1 = `2+DELTA+1`
/// = 503) to the enclosing atomic's TPE — it stays the default `2`. Surfaced by the §6.B
/// fuzzer: the port used a `child_seqs` helper that descended into the block, emitting
/// `503` where the oracle emits `2`. A recv/send DIRECTLY in a branch option IS counted.
#[test]
fn nested_atomic_tpe_matches_oracle() {
    assert_all(
        "atomic_tpe",
        &[
            // recv inside a `{…}` block inside atomic: TPE stays 2 (not 2+DELTA+Nid).
            (
                "recv_block",
                "mtype = { E0, E1 };\nchan c0 = [2] of { mtype, mtype };\nactive proctype P() {\n\tatomic {\n\t\t{\n\t\t\tc0 ?? _, _;\n\t\t}\n\t}\n}\n",
            ),
            // send inside a `{…}` block inside atomic: TPE stays 2 (not 2+Nid).
            (
                "send_block",
                "mtype = { E0, E1 };\nchan c0 = [2] of { mtype, mtype };\nactive proctype P() {\n\tatomic {\n\t\t{\n\t\t\tc0 ! E0, E1;\n\t\t}\n\t}\n}\n",
            ),
            // recv DIRECTLY in an if-option inside atomic: `f->sub` descent DOES count it
            // (the fix must not over-correct and drop branch-option types).
            (
                "recv_ifbranch",
                "mtype = { E0, E1 };\nchan c0 = [2] of { mtype, mtype };\nactive proctype P() {\n\tbyte x;\n\tatomic {\n\t\tif\n\t\t:: c0 ? E0, x -> skip\n\t\t:: else -> skip\n\t\tfi\n\t}\n}\n",
            ),
        ],
    );
}

/// Copy-poll receive statement `ch?<…>` / `ch??<…>` backup case (any_undo / undostmnt,
/// pangen4.c:208/64-69). C's `any_undo` returns 1 for ANY receive, so a copy-poll gets a
/// pan.b backup CASE and its settr's 5th arg (the bupcase) = that case number — even when
/// every field is const/eval and the case BODY is empty (`undostmnt` breaks at
/// `j == 0 && val >= 2`). Surfaced by the §6.B fuzzer: the port suppressed the case (5th
/// arg 0, no pan.b case) via a corpus-fit `any_undo` special-case for const polls.
#[test]
fn copy_poll_backup_case_matches_oracle() {
    assert_all(
        "copy_poll",
        &[
            // plain copy-poll, all-const arg: empty pan.b body, but the case exists.
            (
                "copy_const",
                "chan c0 = [2] of { byte };\nactive proctype P() {\n\tc0 ? <11>;\n\tskip\n}\n",
            ),
            // random copy-poll, all-const arg: same (val>=2, j==0 -> empty body + case).
            (
                "randcopy_const",
                "chan c0 = [2] of { byte };\nactive proctype P() {\n\tc0 ?? <11>;\n\tskip\n}\n",
            ),
            // copy-poll INTO a var (j>0): the early-exit must NOT fire — restore the var.
            (
                "copy_var",
                "chan c0 = [2] of { byte };\nactive proctype P() {\n\tbyte x;\n\tc0 ? <x>;\n\tskip\n}\n",
            ),
        ],
    );
}

/// `d_step` whose FIRST statement is a nested `{…}` block (C's `NON_ATOMIC`,
/// dstep.c:216-219/285). C recurses `putcode(inner, justguards=1)` — emitting the inner
/// first-stmt's `IfNotBlocked`/guard + reached preamble + `if (TstOnly) return 1` — then
/// falls through to emit the OUTER reached block (so a `d_step { {…} }` gets TWO reached
/// blocks) and SKIPS its own `if (TstOnly)` (the first statement is NON_ATOMIC). Found by
/// the Phase-1 adversarial review: the port emitted neither the inner guard nor the second
/// reached block.
#[test]
fn dstep_nested_block_matches_oracle() {
    assert_all(
        "dstep_block",
        &[
            // block as the sole d_step statement (the review's minimal repro).
            (
                "single",
                "active proctype P() {\n\tbyte x;\n\td_step { { x = 1 } }\n}\n",
            ),
            // doubly-nested block (the inner NON_ATOMIC recurses again, justguards).
            (
                "double",
                "active proctype P() {\n\tbyte x;\n\td_step { { { x = 1 } } }\n}\n",
            ),
            // block with two inner statements (the reached preamble uses the block start).
            (
                "multi",
                "active proctype P() {\n\tbyte x;\n\td_step { { x = 1; x = 2 } }\n}\n",
            ),
        ],
    );
}

/// Finding 011: a `d_step` whose body is a nested `{…}` block FOLLOWED by another
/// in-d_step statement. C's `close_seq` (flow.c:222) freezes `extent = last` for
/// EVERY sequence; the d_step emitter's `putCode` recursion stops at a block body's
/// `extent` and emits `goto S_<successor>_0;` before continuing to the successor's
/// label (dstep.c:344/416-421). The port left wrapper-body `extent` at `None` (it set
/// it only for proctype bodies, branch options, and unless operands), so the `e ==
/// last` check never fired and the port DROPPED that `goto` — the `S_<succ>_0:` label
/// still appeared but the jump to it was gone (verdict-equivalent, wrong bytes).
/// This is the residual that flipped drepper_mutex3/3b + gustedt_mutex1 (and cleared
/// gustedt_mutex2's pan.m) to MATCH once `build_wrapper` set `extent = last`.
///
/// `dstep_nested_block` (above) does NOT cover this: there the block is the SOLE/last
/// d_step element, so the successor is OUTSIDE the d_step (no `D_ATOM`) and the exit
/// `goto` came from the "left the d_step" branch — never touching `extent`. The
/// distinguishing shape is a block with an in-d_step (`D_ATOM`) statement AFTER it.
#[test]
fn dstep_block_then_stmt_matches_oracle() {
    assert_all(
        "dstep_block_tail",
        &[
            // finding 011 minimal repro: `{ block } stmt` — the dropped `goto S_stmt_0`.
            (
                "block_then_stmt",
                "byte g;\nactive proctype P() { d_step { { g = 1; g = 2 } printf(\"x%d\\n\", g) } }\n",
            ),
            // two blocks then a statement: each block body's `extent` boundary emits its
            // own `goto` to the next in-d_step element.
            (
                "two_blocks_then_stmt",
                "byte g;\nactive proctype P() { d_step { { g = 1 } { g = 2 } printf(\"b%d\\n\", g) } }\n",
            ),
            // a leading statement, then a block, then a statement (block is neither first
            // nor last of the d_step body).
            (
                "stmt_block_stmt",
                "byte g;\nactive proctype P() { d_step { g = 9; { g = 1; g = 2 } printf(\"c%d\\n\", g) } }\n",
            ),
            // doubly-nested block then a statement (the inner NON_ATOMIC recursion also
            // needs its `extent` to bridge to the outer block's successor).
            (
                "nested_block_then_stmt",
                "byte g;\nactive proctype P() { d_step { { { g = 1; g = 2 } } printf(\"d%d\\n\", g) } }\n",
            ),
            // block then a branch: the `extent` boundary bridges into an if (the branch
            // is the block's successor, reached via the kept `goto`).
            (
                "block_then_if",
                "byte g;\nactive proctype P() { d_step { { g = 1 } if :: g == 1 -> g = 2 :: else -> g = 3 fi } }\n",
            ),
        ],
    );
}

/// Finding 015: a `d_step` whose FIRST statement is a bare `do` loop. C's `putcode`
/// guard switch has a `case '.'` (dstep.c:227-235): when the d_step's first element is
/// the loop-back `.` join and its successor is a `DO`, C emits the loop-entry
/// executability guard `if (!(<OR of option guards>)) continue;` (via `CollectGuards`
/// on the DO branch), exactly as the IF-first case does. The port's guard-prefix match
/// had no `Nop`→`Branch{Do}` arm, so a do-headed d_step fell through to the catch-all
/// and emitted an EMPTY guard — a blocking do-headed d_step was then treated as
/// always-enabled (verdict-affecting). Pre-existing (independent of finding 011),
/// surfaced by the finding-011 adversarial review. `for`/`select` as the first d_step
/// statement do NOT trip this: their synthesized `var = lo` init precedes the do-loop,
/// so `frst` is an `Assign` (the ASGN arm), verified MATCH below.
#[test]
fn dstep_do_first_guard_matches_oracle() {
    assert_all(
        "dstep_do_first",
        &[
            // the review's minimal repro: bare do-first, followed by a statement.
            (
                "do_then_stmt",
                "byte x;\nactive proctype P() { d_step { do :: x < 5 -> x = x+1 :: else -> break od; x = 99 } }\n",
            ),
            // do as the SOLE d_step statement (no tail).
            (
                "do_only",
                "byte x;\nactive proctype P() { d_step { do :: x < 5 -> x++ :: else -> break od } }\n",
            ),
            // multiple option guards ORed at loop entry.
            (
                "do_multi_guard",
                "byte x;\nactive proctype P() { d_step { do :: x < 5 -> x++ :: x > 10 -> x-- :: else -> break od; x = 1 } }\n",
            ),
            // control: a `for` as the first d_step statement — the synthesized `x = 1`
            // init makes `frst` an ASGN, NOT a `.`→DO, so the do-first arm must NOT fire.
            (
                "for_first_control",
                "active proctype P() { byte i; d_step { for (i : 1 .. 3) { skip } } }\n",
            ),
        ],
    );
}

/// A remote-label reference (`proc@label`) interns a context symbol (`_p`) in the
/// REFERRING proctype (C's `rem_lab`, main.c:1420), which bumps `dolocal`'s `k` so the
/// referrer gets the (empty) `#ifdef VAR_RANGES` block in its proc-init even with no
/// typed local. Found by the Phase-1 review: the port omitted the block for a referrer
/// whose body has no other `k`-bumper (do-loop / printf / user-label / typed local).
#[test]
fn remote_ref_referrer_var_ranges_matches_oracle() {
    assert_all(
        "remote_var_ranges",
        &[
            // referrer proctype with NO other k-bumper: needs the empty VAR_RANGES block.
            (
                "bare",
                "active proctype P() {\n\tbyte x;\n\tRL: skip;\n\tx = 1\n}\nactive proctype Q() {\n\t(P@RL);\n\tskip\n}\n",
            ),
            // referrer WITH a typed local: block already present — must not double-emit.
            (
                "typed",
                "active proctype P() {\n\tbyte x;\n\tRL: skip;\n\tx = 1\n}\nactive proctype Q() {\n\tbyte y;\n\t(P@RL);\n\ty = 1\n}\n",
            ),
            // control: NO remote ref — the referrer must NOT get the block.
            (
                "noref",
                "active proctype P() {\n\tbyte x;\n\tRL: skip;\n\tx = 1\n}\nactive proctype Q() { skip }\n",
            ),
            // a remote VARIABLE ref `P:x` ALSO bumps the referrer's k (rem_var interns
            // the referenced var name; main.c:1444) — same empty block (review Finding 1).
            (
                "var",
                "active proctype P() {\n\tbyte x;\n\tskip\n}\nactive proctype Q() {\n\t(P[0]:x == 0);\n\tskip\n}\n",
            ),
            // remote var into an ARRAY element `P:x[1]`.
            (
                "var_array",
                "active proctype P() {\n\tbyte x[2];\n\tskip\n}\nactive proctype Q() {\n\t(P[0]:x[1] == 0);\n\tskip\n}\n",
            ),
        ],
    );
}

/// `for` loop `src_ln` line stamping when the for-BODY contains a nested `do`/`if`
/// (finding 005 #2). C's `for_body` (flow.c:1053) appends the `var++` increment only
/// AFTER the for-body sequence is CLOSED, so the last body statement's loop-back `.`
/// join is numbered against the for-body CLOSE `}` line, not the increment's (for-head)
/// line. The port models this with an `opt_marker = end_line` on the synthesized
/// increment. Was the last open fuzzer class (21 of 22 remaining mismatches were this
/// one pan.c `src_ln` entry). A simple for-body was already byte-exact.
#[test]
fn for_nested_srcln_matches_oracle() {
    assert_all(
        "for_srcln",
        &[
            // for + nested do: the nested loop-back join takes the for-body close line.
            (
                "nested_do",
                "active proctype P() {\n\tbyte l0; byte x;\n\tfor (l0 : 2 .. 6) {\n\t\tdo\n\t\t:: (x < 9) -> x++\n\t\t:: else -> break\n\t\tod\n\t}\n}\n",
            ),
            // for + nested if.
            (
                "nested_if",
                "active proctype P() {\n\tbyte l0; byte x;\n\tfor (l0 : 2 .. 6) {\n\t\tif\n\t\t:: (x < 9) -> x++\n\t\t:: else -> skip\n\t\tfi\n\t}\n}\n",
            ),
            // for + a body statement THEN a nested do (nested not the first body stmt).
            (
                "stmt_then_do",
                "active proctype P() {\n\tbyte l0; byte x;\n\tfor (l0 : 2 .. 6) {\n\t\tx = 1;\n\t\tdo :: (x < 9) -> x++ :: else -> break od\n\t}\n}\n",
            ),
            // control: a simple for-body (no nested loop) — already byte-exact.
            (
                "simple",
                "active proctype P() {\n\tbyte l0; byte x;\n\tfor (l0 : 2 .. 6) {\n\t\tx = l0\n\t}\n}\n",
            ),
        ],
    );
}

/// A label/goto on a `for` loop must target the DO-loop HEAD (guard), not the `var=lo`
/// init (review Finding 2 — a verdict-flipping missed bug). C's `for` statement is the DO
/// node (the init is `add_seq`'d separately, flow.c), so `goto L` re-enters at the guard
/// and the loop can terminate; targeting the init would re-run `var=lo` forever. The port
/// had returned the init as the for's entry.
#[test]
fn goto_for_label_matches_oracle() {
    assert_all(
        "goto_for",
        &[
            // goto L from INSIDE the loop (the missed-bug case): must terminate.
            (
                "inside",
                "active proctype P() {\n\tbyte i;\nL:\tfor (i : 0 .. 3) {\n\t\ti = 7;\n\t\tgoto L\n\t}\n\tassert(false)\n}\n",
            ),
            // goto L from AFTER the loop.
            (
                "after",
                "active proctype P() {\n\tbyte i;\nL:\tfor (i : 0 .. 3) {\n\t\ti = i + 1\n\t}\n\tif :: goto L :: else -> skip fi\n}\n",
            ),
            // a labeled for with NO goto — the label still attaches to the loop head.
            (
                "no_goto",
                "active proctype P() {\n\tbyte i;\nL:\tfor (i : 0 .. 3) {\n\t\ti = i + 1\n\t}\n\tskip\n}\n",
            ),
        ],
    );
}

/// W23 (Tier 4) — the `label X redeclared` non_fatal (`set_lab`, flow.c:619). A label
/// whose name matches an earlier label that is still IN SCOPE (its block scope is a
/// prefix of the new one), in the SAME context and inline instance, warns; pan.* stays
/// byte-exact (a non_fatal keeps the artifacts). The redeclare KEY (name + context +
/// `uiid` + scope-prefix visibility) and the `yychar`/`yytext` suffix are both checked:
/// the suffix is the sequence-reduction lookahead C's `non_fatal` reads — a `;` between
/// steps stays SEMI (yytext = the next token), a trailing `;` before `}` is the block's
/// OS (spin.y:353) so yychar = `}`; the `near` clause prints the raw `yytext` spelling,
/// so a folded keyword-CONST follower keeps its word form (`skip`/`true`).
#[test]
fn duplicate_label_redeclared_matches_oracle() {
    assert_gen_txt(
        "dup-label",
        &[
            // yychar = `}` (the trailing `;` before `}` is the block OS).
            ("brace", "active proctype P() {\nL: skip;\nL: skip\n}\n"),
            // yychar = SEMI; yytext = the next step's first token (`skip`, raw spelling).
            ("semi_skip", "active proctype P() {\nL: skip;\nL: skip;\nskip\n}\n"),
            // yytext = `true`/`false` (folded to CONST) must keep its word form.
            ("semi_true", "active proctype P() {\nL: skip;\nL: skip;\ntrue\n}\n"),
            // yytext = `goto` (a keyword follower).
            ("semi_goto", "active proctype P() {\nL: skip;\nL: skip;\ngoto L\n}\n"),
            // an `->` separator (MS = SEMI | ARROW): yychar = `->` (`saw '->'`), yytext =
            // the token after it. A trailing `->` before `}` is the OS → yychar = `}`.
            ("arrow_mid", "active proctype P() { L: skip; L: 1 -> skip }\n"),
            ("arrow_tail", "active proctype P() {\nL: skip;\nL: skip ->\n}\n"),
            // `od`/`fi` followers: the ASI SEMI stays (not `}`), so yychar = SEMI and
            // yytext = the closer keyword (` statement separator near 'od'`/`'fi'`).
            (
                "od_follow",
                "active proctype P() {\n  skip;\nL: skip;\n  do\n  :: break\n  :: skip; L: skip\n  od\n}\n",
            ),
            (
                "fi_follow",
                "active proctype P() {\n  skip;\nL: skip;\n  if\n  :: skip\n  :: skip; L: skip\n  fi\n}\n",
            ),
            // TWO redeclares (one per redeclaring decl): line 4 (SEMI) + line 5 (`}`).
            ("three", "active proctype P() {\nL: skip;\nL: skip;\nL: skip\n}\n"),
            // scope visibility: a top-level label is visible in a nested block.
            (
                "topnested",
                "active proctype P() {\n  skip;\nL: skip;\n  { skip; L: skip }\n}\n",
            ),
            // the outer label is visible in the nested block AND to a later sibling
            // (two redeclares).
            (
                "outer_visible",
                "active proctype P() {\n  skip;\nL: skip;\n  { skip; L: skip };\n  L: skip\n}\n",
            ),
            // a label in a deeper block (level-1 ancestor of level-3).
            (
                "deep",
                "active proctype P() {\n  skip;\nL: skip;\n  { skip;\n    { skip; L: skip }\n  }\n}\n",
            ),
            // `atomic {` opens a scope via `{`, so the outer label is visible inside it.
            (
                "atomic_scope",
                "active proctype P() {\n  skip;\nL: skip;\n  atomic { skip; L: skip }\n}\n",
            ),
            // two labels in ONE inline body (same instance) collide, at the def line.
            (
                "two_in_body",
                "inline foo() { skip; L: skip; L: skip }\nactive proctype P() { foo() }\n",
            ),
            // ---- controls: NO redeclare (empty gen.txt) ----
            // a label in a CLOSED sibling block does not leak to a later same-name label.
            (
                "closed_block",
                "active proctype P() {\n  { skip; L: skip };\n  skip;\n  L: skip\n}\n",
            ),
            // two sibling blocks with the same label do not collide.
            (
                "siblings",
                "active proctype P() {\n  { skip; L: skip };\n  { skip; L: skip }\n}\n",
            ),
            // same label in two proctypes (different context) does not collide.
            (
                "two_procs",
                "active proctype P() { L: skip }\nactive proctype Q() { L: skip }\n",
            ),
            // a caller label and an inline-body label (different uiid) do not collide.
            (
                "caller_vs_inline",
                "inline foo() { skip; L: skip }\nactive proctype P() {\n  skip;\n  L: skip;\n  foo()\n}\n",
            ),
            // two calls of one inline (different block scopes) do not collide.
            (
                "inline_twice",
                "inline foo() { skip; L: skip }\nactive proctype P() { foo(); foo() }\n",
            ),
        ],
    );
}

/// W18 (Tier 4) — the misplaced-label reject prints C's exact `close_seq` block
/// (flow.c:162-207) to stdout: an `error: (<file>:<line>) label X placed incorrectly`
/// header, the `nottop` hint pair, then `alldone(1)` (no artifacts). The reject itself
/// is W5/W6; here the port's rendered fatal text is diffed BYTE-FOR-BYTE against the
/// oracle's `spin -a` stdout. `nottop`: atomic=3, d_step=4, `{…}`=5, a bare `unless`
/// normal=2, an `unless` escape guard=1.
#[test]
fn label_placed_incorrectly_reject_text_matches_oracle() {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        eprintln!("stagek label-placed: SKIPPED (no Src/spin oracle)");
        return;
    }
    let cases: &[(&str, &str)] = &[
        (
            "atomic",
            "active proctype P() { atomic { L: skip; skip } }\n",
        ),
        (
            "dstep",
            "active proctype P() { d_step { L: skip; skip } }\n",
        ),
        ("block", "active proctype P() { { L: skip; skip } }\n"),
        (
            "unless_normal_bare",
            "active proctype P() { L: skip unless { skip } }\n",
        ),
        (
            "unless_escape_bare",
            "active proctype P() { skip unless L: skip }\n",
        ),
        (
            "unless_normal_block",
            "active proctype P() { { L: skip } unless { skip } }\n",
        ),
        (
            "unless_escape_block",
            "active proctype P() { { skip } unless { L: skip } }\n",
        ),
    ];
    for (name, src) in cases {
        let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp =
            std::env::temp_dir().join(format!("spinrs-stagek-{}-{seq}-{name}", std::process::id()));
        let odir = tmp.join("oracle");
        std::fs::create_dir_all(&odir).unwrap();
        let model = tmp.join(format!("{name}.pml"));
        std::fs::write(&model, src).unwrap();
        let abs = std::fs::canonicalize(&model).unwrap();

        let out = Command::new(&oracle)
            .current_dir(&odir)
            .arg("-a")
            .arg(&abs)
            .output()
            .unwrap();
        let oracle_stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(
            !odir.join("pan.c").exists(),
            "label-placed/{name}: oracle should reject (no pan.c)"
        );

        let pre = spin_lexer::preprocess(&abs, &[]).expect("preprocess");
        let prog = spin_parser::parse_program(&pre).expect("parse");
        let err = spin_pangen::generate(&prog, &abs.to_string_lossy())
            .expect_err("port should reject the misplaced label");
        assert_eq!(
            err.to_string(),
            oracle_stdout,
            "label-placed/{name}: rendered fatal text differs from oracle stdout"
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }
    eprintln!(
        "stagek label-placed: {} reject-text probes byte-exact vs oracle",
        cases.len()
    );
}

/// T5.4a — D4 `-o3` (merger) / `-o1` (dataflow) optimizer toggles. Both default ON;
/// `-o3` disables statement merging (unmerges chains -> more states), `-o1` disables the
/// dead-variable dataflow resets (`/* dead N: v */ v = 0`). The model force-offs
/// (`provided`/remote-var) already turn these off TOGETHER, but the CLI can turn ONE off
/// independently — the crossed states (`-o3` with dataflow ON, `-o1` with merger ON) are
/// new to the port (plan §2.2 risk). Diffs `spin -a -o3` / `-o1` / `-o1 -o3` vs
/// `generate_with_opts` byte-exact on models that exercise both mechanisms.
#[test]
fn opt_merger_dataflow_toggle_matches_oracle() {
    // A mergeable deterministic chain (exercises the merger) + a dead local written then
    // overwritten without a read (exercises the dead-var dataflow reset).
    let models: &[(&str, &str)] = &[
        // Consecutive local assignments merge into one chain (merger); `a` is also dead
        // between writes (dataflow).
        (
            "chain",
            "int g;\n\
             active proctype P() { int a; a = 1; g = a; a = 2; g = a; a = 3; g = a }\n",
        ),
        // A local written then overwritten without a read -> dead-var reset.
        (
            "deadvar",
            "int g;\n\
             active proctype P() { int a; a = 5; g = 1; a = 7; g = 2 }\n",
        ),
        // A loop with a guarded chain + a channel (merger + dataflow over a back-edge).
        (
            "loopchan",
            "chan c = [1] of { byte };\n\
             active proctype P() { int a; do :: a = 1; c!a; a = 2 :: c?a -> break od }\n",
        ),
        // Both mechanisms in one proctype (merge chain AND a dead local).
        (
            "combined",
            "int g;\n\
             active proctype P() { int a; int b; a = 1; b = a; a = 5; g = b; a = 9; g = a }\n",
        ),
    ];
    // `-o3`: merger OFF, dataflow ON (crossed).
    assert_gen_txt_opts(
        "opt_merger_o3",
        &["-o3"],
        &spin_pangen::GenOpts {
            merger: false,
            ..Default::default()
        },
        models,
    );
    // `-o1`: dataflow OFF, merger ON (crossed).
    assert_gen_txt_opts(
        "opt_dataflow_o1",
        &["-o1"],
        &spin_pangen::GenOpts {
            dataflow: false,
            ..Default::default()
        },
        models,
    );
    // `-o1 -o3`: both OFF (the combined state, = a remote-var/provided model).
    assert_gen_txt_opts(
        "opt_both_o1_o3",
        &["-o1", "-o3"],
        &spin_pangen::GenOpts {
            merger: false,
            dataflow: false,
            ..Default::default()
        },
        models,
    );
}

/// T5.4b — D4 `-o2` (deadvar) toggle. `deadvar` (default ON) auto-hides a write-only
/// global out of the state vector (`chanaccess`, sym.c:678): pan.h renders it as
/// `/* hidden variable: */ int wo;` below `State`, and pan.m/pan.c reference it bare
/// (no `now.`). `-o2` disables the auto-hide, keeping it inside `State` (`int wo;`,
/// `now.wo`). Diffs `spin -a -o2` vs `generate_with_opts(deadvar=false)` byte-exact.
#[test]
fn opt_deadvar_toggle_matches_oracle() {
    assert_gen_txt_opts(
        "opt_deadvar_o2",
        &["-o2"],
        &spin_pangen::GenOpts {
            deadvar: false,
            ..Default::default()
        },
        &[
            // A write-only global: auto-hidden by default, kept in State under -o2.
            (
                "writeonly",
                "int wo;\n\
                 active proctype P() { wo = 5; wo = 7 }\n",
            ),
            // A global that IS read stays in State regardless (control: -o2 is a no-op).
            (
                "read_global",
                "int g;\n\
                 active proctype P() { g = 5; printf(\"%d\\n\", g) }\n",
            ),
            // Mixed: one write-only + one read global (only the write-only differs).
            (
                "mixed_globals",
                "int wo; int rd;\n\
                 active proctype P() { wo = 1; rd = 2; printf(\"%d\\n\", rd); wo = 3 }\n",
            ),
            // A dead LOCAL (written then overwritten without a read): under -o2 the
            // `/* dead N: v */` RESET loop is suppressed (deadvar && !has_code,
            // pangen2.c:1537) — but the backup/count is unchanged. (codex T5.4 review:
            // the global-only probe missed this local-reset path.)
            (
                "dead_local",
                "active proctype P() { int a; a = 1; a = 2 }\n",
            ),
            // A dead local AND a write-only global together: -o2 removes the reset AND
            // keeps the global in State.
            (
                "dead_local_and_global",
                "int g;\n\
                 active proctype P() { int a; a = 5; g = 1; a = 7; g = 2 }\n",
            ),
            // A dead-after-READ local (`special 1`): read in an if-guard then dead. -o2
            // removes the reset but keeps the backup count (grab_ints) — the count is NOT
            // gated on deadvar, only the reset emission is.
            (
                "dead_after_read",
                "active proctype P() { int a; int b; a = 5; \
                 if :: a > 0 -> b = 1 :: else -> b = 2 fi; printf(\"%d\\n\", b) }\n",
            ),
        ],
    );
}

/// T5.2 — D2 `-m` message loss (`m_loss`). A send to a FULL channel drops the message
/// instead of blocking: the full-channel test becomes `{ nlost++; delta_m = 1; } else {`
/// (pangen2.c:2612, closed after qsend at :2666), the settr weight carries `+delta_m;
/// delta_m = 0` (pangen2.c:1826/1228), the pan.b undo guards `unsend` on `_m == 2`
/// (pangen4.c:56), and the d_step first-statement guard test is `1` (pangen2.c:2590).
/// The `#define M_LOSS` / `uchar delta_m` boilerplate is already byte-exact (static
/// templates). Diffs `spin -a -m` vs `generate_with_opts(m_loss=true)` byte-exact.
#[test]
fn message_loss_matches_oracle() {
    assert_gen_txt_opts(
        "message_loss",
        &["-m"],
        &spin_pangen::GenOpts {
            m_loss: true,
            ..Default::default()
        },
        &[
            // A buffered send: the full-channel test drops instead of blocking.
            (
                "ml_async",
                "chan c = [2] of { byte };\n\
                 active proctype S() { c!1; c!2; c!3 }\n\
                 active proctype R() { byte x; c?x }\n",
            ),
            // Multiple channels + multiple sends: every send gets the m_loss form.
            (
                "ml_multi",
                "chan a = [1] of { byte };\n\
                 chan b = [3] of { int };\n\
                 active proctype S() { a!1; b!2 }\n\
                 active proctype R() { byte x; int y; a?x; b?y }\n",
            ),
            // A send inside d_step: the first-statement guard test becomes `1`, and the
            // d_step settr weight carries the delta (pangen2.c:1228 first-node send).
            (
                "ml_dstep_send",
                "chan c = [2] of { byte };\n\
                 active proctype S() { d_step { c!1; c!2 } }\n\
                 active proctype R() { byte x; c?x }\n",
            ),
            // A sorted send under -m.
            (
                "ml_sorted",
                "chan c = [2] of { byte };\n\
                 active proctype S() { c!!1 }\n\
                 active proctype R() { byte x; c?x }\n",
            ),
            // A multi-field send (arg padding + the m_loss drop path together).
            (
                "ml_fields",
                "chan c = [2] of { byte, int };\n\
                 active proctype S() { c!1, 2 }\n\
                 active proctype R() { byte x; int y; c?x, y }\n",
            ),
            // An `xs` (exclusive-send) tag under -m draws the gen.txt warning
            // (sym.c:354); `xr` does NOT. The pan.* stay byte-exact.
            (
                "ml_xs_warn",
                "chan c = [2] of { byte };\n\
                 active proctype S() { xs c; c!1 }\n\
                 active proctype R() { byte x; c?x }\n",
            ),
        ],
    );
}

/// T5.1 (increment 1) — D1 `-S1` separate compilation, MODEL side. The oracle splits
/// generation into a model side (`pan_s.*`, everything EXCEPT the claim proctype, plus
/// the `ini_claim`/`step_claim` glue) and a claim side (`pan_t.*`, T5.1 increment 2).
/// `-S1` skips the claim in the transition walk (shifting the case numbers), omits the
/// np_ demon, points the move-file macros at `pan_s.*` (+`#define SEPARATE`, `extern
/// ini_claim`), and defers the claim's init/matrix to the separately compiled
/// `ini_claim`. Diffs `spin -a -S1` (`pan_s.{c,h,t,m,b}` + `pan.p`) vs
/// `generate_with_opts(separate=1)` byte-exact, across claim shapes: an `ltl`, an
/// explicit `never`, multi-claim (`ltl`+`never`), remote refs, `xr`/`xs` tags, and a
/// user accept label in a non-claim proctype. A model with NO claim exercises the
/// `_:never_template:_` empty-claim injection (pangen2.c:318-324, T5.1 A2): the port
/// injects a synthetic empty never so `pan_s.*` compiles standalone (`NCLAIMS 0`,
/// `VERI` = the template's tn, `_nstates 0`).
#[test]
fn separate_s1_model_side_matches_oracle() {
    assert_separate(
        "separate-S1",
        1,
        &[
            // ltl claim + two procs + a buffered channel + a global.
            (
                "s1_ltl",
                "mtype = { A, B };\n\
                 chan c = [2] of { mtype };\n\
                 byte g;\n\
                 active proctype P() { c!A; g++ }\n\
                 active proctype Q() { mtype x; c?x }\n\
                 ltl safe { [] (g < 5) }\n",
            ),
            // explicit never claim + a buffered channel.
            (
                "s1_never",
                "chan c = [1] of { byte };\n\
                 byte x;\n\
                 active proctype P() { c!1; x++ }\n\
                 active proctype Q() { byte y; c?y }\n\
                 never { do :: x < 10 -> skip od }\n",
            ),
            // remote label ref (`P@L`) from a monitor proc + an ltl claim.
            (
                "s1_remote",
                "byte g;\n\
                 active proctype P() { L: g++; goto L }\n\
                 active proctype Mon() { (P@L) -> skip }\n\
                 ltl p { <> (g > 3) }\n",
            ),
            // multi-claim: an ltl AND an explicit never (nclaims == 2).
            (
                "s1_multi",
                "byte g;\n\
                 active proctype P() { g++ }\n\
                 ltl a { [] (g < 5) }\n\
                 never { do :: g >= 0 -> skip od }\n",
            ),
            // xr/xs exclusive-access tags + an ltl claim.
            (
                "s1_xrxs",
                "chan c = [2] of { byte };\n\
                 active proctype Snd() { xs c; c!1; c!2 }\n\
                 active proctype Rcv() { xr c; byte y; c?y }\n\
                 ltl q { [] <> (len(c) == 0) }\n",
            ),
            // a user accept label in a NON-claim proctype (acceptors counting).
            (
                "s1_useraccept",
                "byte g;\n\
                 active proctype P() { accept_here: g++; goto accept_here }\n\
                 ltl a { <> (g > 2) }\n",
            ),
            // a `provided` clause + a claim: the claim's put_pinit early-returns before
            // the provided-case emission (pangen1.c:1125 vs :1156), so `provided()` must
            // NOT emit a case for the claim on the model side (codex S1 review finding).
            (
                "s1_provided",
                "byte g;\n\
                 active [2] proctype P() priority 3 provided (g < 3) { g++ }\n\
                 ltl bound { [] (g < 5) }\n",
            ),
            // a `proc@label` ref inside the CLAIM (P@L) alongside one inside a REAL proc
            // (Q@M): under -S1 the claim is not walked, so `remotelab` never marks P@L
            // visible — `visstate[P][L]` must NOT be emitted, but Q@M (real proc) must.
            // The `s1_remote` case above only refs from a real proc, so it missed the
            // claim-only leak (Opus S1 review finding). bakery/train/zune are this shape.
            (
                "s1_claimremote",
                "byte g;\n\
                 active proctype P() { L: g++; goto L }\n\
                 active proctype Q() { M: g--; goto M }\n\
                 active proctype Mon() { (Q@M) -> skip }\n\
                 ltl a { [] (P@L) }\n",
            ),
            // NO claim: the `_:never_template:_` empty-claim injection (A2). A single
            // proc + a channel + a global, so the template sits at tn=1 (np_ at tn=2).
            (
                "s1_noclaim",
                "byte g;\n\
                 chan c = [1] of { byte };\n\
                 active proctype P() { c!1; g++ }\n",
            ),
            // NO claim, two procs + `init` + a buffered channel read: the template lands
            // at tn=3 (P=0, Q=1, init=2, template=3, np_=4) → `VERI 3`, `_nstates3 0`.
            (
                "s1_noclaim_multi",
                "byte g;\n\
                 chan c = [2] of { byte };\n\
                 active proctype P() { c!1; g++ }\n\
                 active proctype Q() { byte y; c?y }\n\
                 init { run P() }\n",
            ),
        ],
    );
}

/// Tier-5 T5.1 increment 2 — `-S2` (claim side) byte-exact. The oracle's `spin -a -S2`
/// emits the claim-only `pan_t.*` column (`Cfile[i].nm[2]`, pangen2.c:197-205): the
/// `set_claim` transition table, the `step_claim`/`rev_claim`/`ini_claim` wrappers, the
/// claim's forward/backward moves (with BARE `o_pm`/`tau` params — `step_claim`, not
/// `trpt->`), and a `goto doless`/`goto here`/`goto shortcut`-pruned pan_t.h. Every
/// non-claim proc is skipped (its tables live on the S1 model side). Diffs the five
/// `pan_t.*` column files + `pan.p` byte-exact vs `generate_with_opts(separate=2)`.
///
/// Exit criterion (verified out-of-band): the port's `pan_s.*` (S1) + `pan_t.*` (S2)
/// compile and link into a working verifier with the SPIN-6.5.2-era `cc -fcommon`
/// (SPIN's separate output has tentative globals in both files; the oracle's own output
/// needs the same flag — so a naive `cc` "multiple definition" is SPIN's design, not a
/// port defect).
#[test]
fn separate_s2_claim_side_matches_oracle() {
    assert_separate(
        "separate-S2",
        2,
        &[
            // ltl claim + a proc with a do-loop (the canonical claim side).
            (
                "s2_ltl",
                "byte g;\n\
                 active proctype P() { do :: g < 3 -> g++ :: else -> break od }\n\
                 ltl bound { [] (g < 5) }\n",
            ),
            // an explicit never claim.
            (
                "s2_never",
                "byte g;\n\
                 active proctype P() { g++ }\n\
                 never { do :: g > 0 -> break :: else od }\n",
            ),
            // a `proc[i]@label` remote ref INSIDE the claim (decomposed to `Q[0]._p == n`):
            // under -S2 the claim IS walked, so `remote::decompose` must fire on it.
            (
                "s2_remote",
                "byte g;\n\
                 active proctype Q() { byte q; L: q = 1; goto L }\n\
                 never { do :: (Q[0]@L) -> break :: else od }\n",
            ),
            // multi-claim: two ltl formulas (nclaims == 2). -S2 emits BOTH claims' tables
            // + the aggregate `multi_init`/`select_claim` machinery in ini_claim. All-ltl,
            // so the default claim `q` is ltl-derived -> the multi_claims `spin -search`
            // line names `_spin_nvr.tmp` (Fname = the reparsed claim file).
            (
                "s2_multi",
                "byte g;\n\
                 active proctype P() { g++ }\n\
                 ltl a { [] (g < 5) }\n\
                 ltl b { <> (g == 1) }\n",
            ),
            // multi-claim with an EXPLICIT never (nclaims == 2): the default claim `q` is the
            // explicit never (nevers sort last in `ready`), so the multi_claims `spin -search`
            // line names the MODEL path, not `_spin_nvr.tmp` — the case that catches a naive
            // `separate == 2 -> _spin_nvr.tmp` shortcut. Also exercises the ltl-echo +
            // explicit-never enumeration in the claim list ("a, never_0").
            (
                "s2_ltl_never",
                "byte g;\n\
                 active proctype P() { g++ }\n\
                 ltl a { [] (g < 5) }\n\
                 never { do :: g >= 0 -> skip od }\n",
            ),
            // two real procs + a claim (the non-claim procs contribute only `extern`
            // src_ln/loopstate stubs to pan_t.h; their tables are the model side's).
            (
                "s2_two",
                "byte g; byte h;\n\
                 active proctype P() { g++ }\n\
                 active proctype Q() { h++ }\n\
                 ltl bound { [] (g < 5 && h < 5) }\n",
            ),
            // a user `accept` label in the claim (end_labs `accpstate` on the claim side).
            (
                "s2_useraccept",
                "byte g;\n\
                 active proctype P() { g++ }\n\
                 never { accept_all: do :: g < 9 -> skip :: else od }\n",
            ),
            // a `progress` label in the claim (end_labs `progstate`), placed VALIDLY on
            // the `do` (labeling a do-option GUARD is "placed incorrectly", a separate W18
            // diagnostic — not what this shape is testing).
            (
                "s2_progress",
                "byte g;\n\
                 active proctype P() { g++ }\n\
                 never { progress_x: do :: g < 9 :: else -> break od }\n",
            ),
            // a nested `if` + an `assert` inside the claim (exercises branch/leaf walk
            // + `spin_assert` on the claim side; `assert`/nested control flow are allowed
            // under separate — only i/o, side-effect assigns, and `timeout` are forbidden).
            (
                "s2_nested",
                "byte g;\n\
                 active proctype P() { g++ }\n\
                 never { do :: if :: g < 3 :: g >= 3 -> break fi :: assert(g < 10) :: else od }\n",
            ),
            // an anonymous `ltl { !(...) }` — its claim `else` renders BARE `if (o_pm&1)`
            // under -S2 (pangen2.c:3119) and drives the np_ demon's bare `o_pm`/`tau`.
            (
                "s2_np",
                "byte g;\n\
                 active proctype P() { do :: g < 3 -> g++ :: else -> break od }\n\
                 ltl { !( [] (g < 5)) }\n",
            ),
            // NO claim: the oracle still emits a real np_-demon-only claim side under -S2
            // (`set_claim` = just the np_ demon, empty `genother` claim loops, `ini_claim`
            // gets only the np_ case). The port matches it (nclaims==0 handled) — NOT
            // rejected (unlike no-claim -S1, which needs the unported `_:never_template:_`).
            (
                "s2_noclaim",
                "byte g;\n\
                 active proctype P() { do :: g < 3 -> g++ :: else -> break od }\n",
            ),
        ],
    );
}

/// T5.3 — D3 `-o4` rendezvous optimization (`rvopt`). For a pure-rendezvous model
/// (`u_sync && !u_async`) the oracle emits the `no_recvs()` helper into pan.c
/// (pangen5.c:792) and an early `if (no_recvs(II)) continue;` in each send's forward
/// move (pangen2.c:2622). The gate is directional: a model with ANY async channel
/// emits neither line, so `spin -a -o4` on a mixed model equals the default output.
/// Diffs `spin -a -o4` vs `generate_with_opts(rvopt=true)` byte-exact.
#[test]
fn rvopt_matches_oracle() {
    assert_gen_txt_opts(
        "rvopt",
        &["-o4"],
        &spin_pangen::GenOpts {
            rvopt: true,
            ..Default::default()
        },
        &[
            // Sync-only: one rendezvous channel, a sender + a receiver -> both the
            // no_recvs body and the send continue line appear.
            (
                "rv_send",
                "chan c = [0] of { byte };\n\
                 active proctype S() { c!1 }\n\
                 active proctype R() { byte x; c?x }\n",
            ),
            // Multiple rendezvous channels + multiple sends in one proc: the continue
            // line is emitted per send transition; no_recvs walks all procs.
            (
                "rv_multi",
                "chan a = [0] of { byte };\n\
                 chan b = [0] of { byte };\n\
                 active proctype S() { a!1; b!2 }\n\
                 active proctype R() { byte x; a?x; b?x }\n",
            ),
            // A `priority` run sets has_priority so the send carries the TstOnly `T1`
            // guard: the rvopt continue must come AFTER it (pangen2.c:2619-2623). (An
            // `enabled()` guard would instead trip the orthogonal "cannot use enabled()
            // with synchronous channels" oracle error, so priority is the clean lever.)
            (
                "rv_priority",
                "chan c = [0] of { byte };\n\
                 proctype S() { c!1 }\n\
                 active proctype R() { byte x; c?x }\n\
                 init { run S() priority 2 }\n",
            ),
            // Mixed sync + async: u_async>0 so the gate `u_sync && !u_async` fails ->
            // NEITHER no_recvs nor the continue line appears. Proves the direction: if
            // the port emitted either, the byte diff would fail.
            (
                "sync_async_mix",
                "chan c = [0] of { byte };\n\
                 chan d = [1] of { byte };\n\
                 active proctype S() { c!1; d!2 }\n\
                 active proctype R() { byte x; c?x; d?x }\n",
            ),
            // A `trace` monitor's send hits the eventmap early-exit (pangen2.c:2587,
            // BEFORE the rvopt line at :2622), so it must get NO continue while the real
            // proctype send does. Pins the one send path that must SKIP the line (opus
            // T5.3 review). Also exercises the port's trace-proc codegen under -o4.
            (
                "rv_trace_skip",
                "chan c = [0] of { byte };\n\
                 active proctype S() { c!1 }\n\
                 active proctype R() { byte x; c?x }\n\
                 trace { c!1 }\n",
            ),
            // A sorted send (`c!!`) on a rendezvous channel still reaches the rvopt line.
            (
                "rv_sorted",
                "chan c = [0] of { byte };\n\
                 active proctype S() { c!!1 }\n\
                 active proctype R() { byte x; c?x }\n",
            ),
            // A send inside `atomic` still emits the continue (non-GenCode send path).
            (
                "rv_atomic",
                "chan c = [0] of { byte };\n\
                 active proctype S() { atomic { c!1 } }\n\
                 active proctype R() { byte x; c?x }\n",
            ),
        ],
    );
}

/// C's `dont_simplify` (spin.y:54/1098-1100): while `recursive()` renders a parsed
/// `ltl {}` formula back to text, `putname` skips its whole prefix/simplify block
/// (pangen2.c:3386), so names print VERBATIM. That text is not a comment — it goes
/// through `_spin_nvr.tmp` into the never claim — so applying the terse `simplify_name`
/// (which strips leading `_` and digits, pangen2.c:3319) RENAMES the variable: a global
/// `_x` becomes an undeclared `x` and the generated `pan.m` no longer compiles.
/// Divergence is visible in BOTH the gen.txt `ltl p: …` echo and `pan.m`.
#[test]
fn ltl_formula_names_are_not_simplified_matches_oracle() {
    assert_gen_txt(
        "dont_simplify",
        &[
            // A global whose name starts with `_`: the terse `simplify_name`
            // (pangen2.c:3319) would strip it, renaming the variable in the claim text
            // that round-trips through `_spin_nvr.tmp` — so `pan.m` would reference an
            // undeclared `x` and stop compiling. `dont_simplify` (spin.y:1098) is what
            // prevents that.
            (
                "ds_underscore_global",
                "byte _x;\nactive proctype P() { _x = 1 }\nltl p { [] (_x == 0) }\n",
            ),
            // `simplify_name` strips leading `_` AND digits, so a `_2_3_bar` (the shape
            // a block-scope prefix produces) would lose its whole prefix.
            (
                "ds_underscore_digits",
                "byte _2_3_bar;\nactive proctype P() { _2_3_bar = 1 }\n\
                 ltl p { [] (_2_3_bar == 0) }\n",
            ),
            // The name in index position (the array base) and inside the index
            // sub-expression both go through `putname`.
            (
                "ds_array",
                "byte _a[3];\nactive proctype P() { _a[1] = 1 }\nltl p { [] (_a[1] == 0) }\n",
            ),
            // Struct base AND field: C's field position (`pre == \".\"`) skips only the
            // procname prefix, not the simplify — so both halves need the verbatim path.
            (
                "ds_struct_field",
                "typedef T { byte _f };\nT _s;\nactive proctype P() { _s._f = 1 }\n\
                 ltl p { [] (_s._f == 0) }\n",
            ),
            // A channel name inside `len(...)`.
            (
                "ds_chan_len",
                "chan _c = [2] of { byte };\nactive proctype P() { _c!1 }\n\
                 ltl p { [] (len(_c) == 0) }\n",
            ),
            // --- controls: already correct, and must stay correct. ---
            // A PREDEF name is exempt from `simplify_name` even with dont_simplify == 0
            // (the block is also gated on `type != PREDEF`), so `_nr_pr` survives either
            // way — this arm fails if the fix ever gets inverted into "always simplify".
            (
                "ds_predef",
                "byte q;\nactive proctype P() { q = 1 }\nltl p { [] (_nr_pr > 0) }\n",
            ),
            // A remote variable renders through `putremote`, not `putname`, so it never
            // saw `simplify_name` at all.
            (
                "ds_remote_var",
                "byte g;\nproctype Q() { byte _v; _v = 1; L: skip }\ninit { run Q() }\n\
                 ltl p { [] (Q[0]:_v == 0) }\n",
            ),
            // An ordinary name: unaffected by the policy change (the corpus case).
            (
                "ds_plain",
                "byte x;\nactive proctype P() { x = 1 }\nltl p { [] (x == 0) }\n",
            ),
        ],
    );
}

/// C's `close_seq` (flow.c:161) tests `has_lab(s->frst, 0)` on the BUILT sequence, not on
/// the source's first statement. `if_seq` adds a `do`'s loop-back target UPFRONT
/// (flow.c:445) and the `for`/`select` lowering its init assignment, so in those shapes
/// the label is NOT on `frst` and C accepts. The port used to test the AST
/// (`body.0.first()` is a `Stmt::Label`), which cannot see that — a FALSE REJECT of valid
/// Promela in all six checked contexts, and a spurious `nottop` 6 warning in a seventh.
/// Every arm here is a shape the oracle ACCEPTS; the rejected shapes are pinned by
/// `label_placed_incorrectly_*` in `spin-cli/tests/cli.rs`.
#[test]
fn label_on_upfront_target_is_accepted_matches_oracle() {
    assert_gen_txt(
        "close_seq_built_seq",
        &[
            // nottop 5 — a `{…}` block.
            (
                "cs_block_do",
                "byte x;\nactive proctype P() { { L: do :: x=1 od } }\n",
            ),
            (
                "cs_block_for",
                "byte x;\nactive proctype P() { byte i;\n  { L: for (i : 1 .. 3) { x=1 } } }\n",
            ),
            // A `select` with NON-literal bounds goes through `sel_index` (flow.c:1078)
            // and gets the same init-first shape; with literal bounds the LEXER expands it
            // (spinlex.c:1605) to an `if` or an `i=a; do …`, whose first element IS the
            // labelled one — so those stay rejected and are pinned in cli.rs.
            (
                "cs_block_select_var",
                "byte x, lo, hi, i;\nactive proctype P() { { L: select (i : lo .. hi) } }\n",
            ),
            // nottop 3 / 4 — atomic and d_step.
            (
                "cs_atomic_do",
                "byte x;\nactive proctype P() { atomic { L: do :: x=1 od } }\n",
            ),
            (
                "cs_dstep_do",
                "byte x;\nactive proctype P() { d_step { L: do :: x=1 od } }\n",
            ),
            // nottop 2 / 1 — the `unless` normal and escape operands.
            (
                "cs_unless_normal_do",
                "byte x;\nactive proctype P() { L: do :: x=1 od unless x==9 }\n",
            ),
            (
                "cs_unless_escape_do",
                "byte x;\nactive proctype P() { x=1 unless L: do :: x==9 od }\n",
            ),
            // nottop 6 — a do/if OPTION. Non-aborting, so a spurious block here is a
            // gen.txt divergence with byte-identical pan.*; `assert_gen_txt` covers both.
            (
                "cs_option_do",
                "byte x;\nactive proctype P() { if :: L: do :: x=1 od :: x=2 fi }\n",
            ),
            (
                "cs_option_for",
                "byte x, i;\nactive proctype P() { if :: L: for (i : 1 .. 2) { x=1 } :: x=2 fi }\n",
            ),
            // Stacked labels on a `do`: `has_lab` would report the OUTER `L1` (colons
            // interns inner-first), but neither is on `frst`, so C accepts.
            (
                "cs_stacked_do",
                "byte x;\nactive proctype P() { { L1: L2: do :: x=1 od } }\n",
            ),
            // A special label must not change the verdict either.
            (
                "cs_accept_do",
                "byte x;\nactive proctype P() { { accept: do :: x=1 od } }\n",
            ),
            // --- controls: still REJECTED / still WARNED, and byte-identical. ---
            // An `if` has no upfront target, so its guard IS `frst`: nottop 6 warning,
            // pan.* still emitted (the warning does not abort).
            (
                "cs_option_if_warns",
                "byte x;\nactive proctype P() { if :: L: if :: x=1 fi :: x=2 fi }\n",
            ),
            // Two offending options: C prints one block per option, in source order.
            (
                "cs_option_two_warns",
                "byte x;\nactive proctype P() { if :: L1: x=1 :: L2: x=2 fi }\n",
            ),
            // A leading declaration takes the first slot, so a label after it is fine.
            (
                "cs_decl_then_label",
                "byte x;\nactive proctype P() { { byte y = 1; L: x = y } }\n",
            ),
        ],
    );
}

/// C's `add_el` goto guard (flow.c:559-566) + `mov_lab` (flow.c:709-723). An
/// `accept`/`end`/`progress` label must mark a REAL state, so a bare `goto` gets a `(1)`
/// skip spliced in front of it and ONE label moved onto the skip. Two properties the
/// AST-level version missed:
///  * the test is `has_lab(e, 1|2|4)` over the BUILT element, so the special label need
///    not be the goto's DIRECT parent — `end0: L1: goto end0` was missed entirely, and
///    `spin -a` then FALSE-REJECTED it with `infinite goto loop`;
///  * `mov_lab` moves exactly ONE entry, the newest-interned (= OUTERMOST) label, and not
///    necessarily the special one that triggered the move — so `accept: progress: goto L`
///    leaves one marker on the goto. Getting this wrong shifted `progstate` onto the
///    wrong state, i.e. changed a verification verdict.
#[test]
fn special_label_on_goto_skip_matches_oracle() {
    assert_gen_txt(
        "add_el_mov_lab",
        &[
            // The false-reject shapes: a special label that is not the goto's parent.
            (
                "ml_selfloop_end_plain",
                "active proctype P() { end0: L1: goto end0 }\n",
            ),
            (
                "ml_selfloop_accept_plain",
                "active proctype P() { accept: L1: goto accept }\n",
            ),
            (
                "ml_outer_end_inner_plain",
                "byte x;\nactive proctype P() { M: x=1; end0: L1: goto M }\n",
            ),
            // Stacked specials: only ONE moves.
            (
                "ml_accept_progress",
                "byte x;\nactive proctype P() { L: x=1; accept: progress: goto L }\n",
            ),
            (
                "ml_triple",
                "byte x;\nactive proctype P() { M: x=1; accept: progress: end0: goto M }\n",
            ),
            // Plain outer + special inner: the PLAIN one is what moves.
            (
                "ml_plain_outer_accept_inner",
                "byte x;\nactive proctype P() { M: x=1; L1: accept: goto M }\n",
            ),
            (
                "ml_plain_outer_end_inner",
                "byte x;\nactive proctype P() { L1: x=1; L1b: end0: goto L1 }\n",
            ),
            // `break` parses as a goto, so it takes the same path.
            (
                "ml_accept_break",
                "byte x;\nactive proctype P() { do :: x=1; accept: break od }\n",
            ),
            (
                "ml_stacked_break",
                "byte x;\nactive proctype P() { do :: x=1; accept: progress: break od }\n",
            ),
            // --- controls: no skip may appear. ---
            (
                "ml_plain_goto",
                "byte x;\nactive proctype P() { L: x=1; goto L }\n",
            ),
            (
                "ml_plain_stacked_goto",
                "byte x;\nactive proctype P() { M: x=1; L1: L2: goto M }\n",
            ),
            (
                "ml_special_nongoto",
                "byte x;\nactive proctype P() { accept: progress: x=1; x=2 }\n",
            ),
            (
                "ml_forward_goto",
                "byte x;\nactive proctype P() { accept: goto M; M: x=1 }\n",
            ),
        ],
    );
}

/// `end_labs` (pangen1.c:466-472): an `end`/`progress`/`accept` label marking a state
/// that no observer can ever see draws `spin: %3d:%s, warning, <kind> label inside
/// d_step - is invisible`. `D_ATOM` warns for all three kinds; a plain `atomic` warns
/// only for `progress`/`accept` (C's `j > 0`), because `make_atomic` clears `ATOM` on the
/// step's LAST element — the one place an `end` label is useful. Printed at gensrc time
/// (`genother`, after the transition walk and `globinit`), so it lands last in `gen.txt`.
#[test]
fn invisible_label_warning_matches_oracle() {
    assert_gen_txt(
        "end_labs_invisible",
        &[
            // d_step: all three kinds warn.
            (
                "inv_dstep_end",
                "byte x;\nactive proctype P() { d_step { x=1; end0: x=2 } }\n",
            ),
            (
                "inv_dstep_accept",
                "byte x;\nactive proctype P() { d_step { x=1; accept: x=2 } }\n",
            ),
            (
                "inv_dstep_progress",
                "byte x;\nactive proctype P() { d_step { x=1; progress: x=2 } }\n",
            ),
            // atomic: `accept`/`progress` warn only on a NON-final element (the last one
            // has `ATOM` cleared), and `end` never does.
            (
                "inv_atomic_accept_mid",
                "byte x;\nactive proctype P() { atomic { x=1; accept: x=2; x=3 } }\n",
            ),
            (
                "inv_atomic_accept_last",
                "byte x;\nactive proctype P() { atomic { x=1; accept: x=2 } }\n",
            ),
            (
                "inv_atomic_end_mid",
                "byte x;\nactive proctype P() { atomic { x=1; end0: x=2; x=3 } }\n",
            ),
            // A labelled `do` inside an atomic/d_step — accepted only since `close_seq`
            // started testing the built sequence, and the shape that first exposed the
            // missing warning.
            (
                "inv_atomic_accept_do",
                "byte x;\nactive proctype P() { atomic { accept: do :: x=1 od } }\n",
            ),
            (
                "inv_dstep_end_do",
                "byte x;\nactive proctype P() { d_step { end0: do :: x=1 od } }\n",
            ),
            // Control: outside any atomic, nothing warns.
            (
                "inv_plain_accept",
                "byte x;\nactive proctype P() { x=1; accept: x=2 }\n",
            ),
        ],
    );
}

/// `preruse` (spinlex.c:941): a `c_expr [precondition]` guard's runtime check prints
/// `uerror("c_expr line %d …", tmp->dln)` — and `dln` is `prep_inline`'s `dln = lineno`,
/// recorded AFTER consuming the body's opening `{` (spinlex.c:1230), NOT the line of the
/// `c_expr` keyword. The two coincide for a one-line `c_expr`, so this pins the
/// multi-line form where they differ (the port used to report the keyword's line).
/// `plunk_inline`'s `c_code [precondition]` uerror (spinlex.c:1002) reads the same `dln`.
#[test]
fn c_expr_precondition_line_is_dln_matches_oracle() {
    assert_gen_txt(
        "c_expr_dln",
        &[
            // The `[prec]` and the `{ body }` on different lines: `dln` is the `{`'s line
            // (5), the keyword's is 4.
            (
                "cexpr_dln_split",
                "int x;\nc_code { int cx; };\nactive proctype P() {\n  c_expr [cx >= 0]\n\
                 { cx > 0 } -> x = 1\n}\n",
            ),
            // Same construct on one line: keyword line == `{` line, so this arm stays
            // green either way and guards against an off-by-one in the new reading.
            (
                "cexpr_dln_oneline",
                "int x;\nc_code { int cx; };\nactive proctype P() {\n\
                 c_expr [cx >= 0] { cx > 0 } -> x = 1\n}\n",
            ),
            // A `c_code [prec]` statement whose body `{` is on the next line: the same
            // `dln` feeds `plunk_inline`'s precondition uerror.
            (
                "ccode_dln_split",
                "int x;\nc_code { int cx; };\nactive proctype P() {\n  x = 1;\n\
                 c_code [cx > 0]\n  { cx = 2; };\n  x = 2\n}\n",
            ),
        ],
    );
}

/// C builds an `unless`'s join with `new_el(nn(ZN, '.', ZN, ZN))` (`unless_seq`,
/// flow.c:510), and a `nn` with no source operands takes the CURRENT `lineno`
/// (main.c:1353) — the last line the LEXER reached when `stmt unless stmt` reduced. So
/// the join's line depends on whether the ESCAPE operand is self-terminating: a rule
/// ending in a fixed terminal (`}`/`fi`/`od`/`)`/`++`) reduces with no further token
/// read, while a rule ending in an open-ended expression or argument list only ends once
/// the parser has read the FOLLOWING token. The port used the escape's end line
/// unconditionally, so every bare-escape `unless` whose next token sat on a later line
/// had `src_ln0` one line early (codex adversarial review #11; pre-existing and
/// independent of labels).
///
/// `x++` and `printf(…)` are the discriminating arms — both look like ordinary
/// statements but reduce without lookahead, while `assert(x==2)` (an UNPARENTHESISED
/// `full_expr`) and `q!1` do not.
///
/// EVERY self-terminating case above is written on ONE line, which is why they all
/// passed while the port was reading the escape's LAST STATEMENT's line rather than the
/// line of its CLOSING TOKEN — the two coincide only on one line. The `*_multiline`
/// cases below separate them (`{ x==2;` on one line, the `}` on the next), so a port
/// that reads the last statement fails them.
#[test]
fn unless_join_target_line_matches_oracle() {
    assert_gen_txt(
        "unless_join_line",
        &[
            // lookahead arms — the join takes the enclosing `}`'s line
            (
                "uj_bare_expr",
                "active proctype P(){ byte x;\n x=1 unless x==2\n}\n",
            ),
            (
                "uj_assert",
                "active proctype P(){ byte x;\n x=1 unless assert(x==2)\n}\n",
            ),
            (
                "uj_send",
                "chan q=[2] of {byte};\nactive proctype P(){ byte x;\n x=1 unless q!1\n}\n",
            ),
            (
                "uj_recv",
                "chan q=[2] of {byte};\nactive proctype P(){ byte x;\n x=1 unless q?x\n}\n",
            ),
            (
                "uj_skip",
                "active proctype P(){ byte x;\n x=1 unless skip\n}\n",
            ),
            // self-terminating arms — the join keeps the escape's own last line
            (
                "uj_block",
                "active proctype P(){ byte x;\n x=1 unless { x==2 }\n}\n",
            ),
            (
                "uj_atomic",
                "active proctype P(){ byte x;\n x=1 unless atomic { x==2 }\n}\n",
            ),
            (
                "uj_dstep",
                "active proctype P(){ byte x;\n x=1 unless d_step { x==2 }\n}\n",
            ),
            (
                "uj_printf",
                "active proctype P(){ byte x;\n x=1 unless printf(\"h\")\n}\n",
            ),
            (
                "uj_incr",
                "active proctype P(){ byte x;\n x=1 unless x++\n}\n",
            ),
            (
                "uj_ccode",
                "active proctype P(){ byte x;\n x=1 unless c_code { ; }\n}\n",
            ),
            // the shape the review reported, where the escape is bare and the enclosing
            // `}` is on the next line
            (
                "uj_labelled_do_bare_escape",
                "active proctype P(){ atomic { L1: L2: do :: break od unless skip\n } }\n",
            ),
            // control: escape and lookahead on the SAME line, so both rules agree
            (
                "uj_same_line",
                "active proctype P(){ byte x; x=1 unless skip }\n",
            ),
            // The closing token on a LATER line than the escape's last statement: the
            // join takes the `}`, not the statement. The normal operand is a block /
            // atomic / d_step in every case, because those are numbered BEFORE the
            // escape — so only the join line is under test here.
            (
                "uj_block_normal_block_escape",
                "active proctype P(){ byte x;\n { x=1 } unless { x==2;\n  x=3\n }\n}\n",
            ),
            (
                "uj_atomic_normal_block_escape",
                "active proctype P(){ byte x;\n atomic { x=1 } unless { x==2;\n  x=3\n }\n}\n",
            ),
            (
                "uj_dstep_normal_block_escape",
                "active proctype P(){ byte x;\n d_step { x=1 } unless { x==2;\n  x=3\n }\n}\n",
            ),
            (
                "uj_block_normal_atomic_escape",
                "active proctype P(){ byte x;\n { x=1 } unless atomic { x==2;\n  x=3\n }\n}\n",
            ),
            (
                "uj_block_normal_dstep_escape",
                "active proctype P(){ byte x;\n { x=1 } unless d_step { x==2;\n  x=3\n }\n}\n",
            ),
            // the same join, built by the label-lift paths (`build_labeled_wrapper_unless`
            // for the atomic form, `lift_labeled_unless` for the block form)
            (
                "uj_labelled_atomic_block_escape",
                "active proctype P(){ byte x;\n L: atomic { x=1 }\n unless { x==2;\n  x=3\n }\n}\n",
            ),
            (
                "uj_labelled_block_block_escape",
                "active proctype P(){ byte x;\n L: { x=1 }\n unless { x==2;\n  x=3\n }\n}\n",
            ),
        ],
    );
}

/// A BARE label (`L:` with no statement) guards a `skip` that C builds with
/// `nn(ZN, 'c', nn(ZN,CONST,ZN,ZN), ZN)` (spin.y:637-645) — no source operand, so the
/// `nn` falls through to the CURRENT `lineno` (main.c:1353), NOT the label's own line
/// (only the `':'` node above it takes that, via `nn($1, ':', …)`).
///
/// `Special: NAME ':' .` is a shift/reduce against `Special: NAME ':' . stmnt`, so bison
/// must read a lookahead before reducing and `lineno` is the FOLLOWING token's line. When
/// that token is `;`/`->`, `yylex` has already read one further (spinlex.c:1954
/// `hold = lex(); /* look ahead */`), so `lineno` lands on the token AFTER the separator.
/// The port stamped the label's own line, which is right only when nothing follows on a
/// later line — so the two `bl_*_same_line`/`bl_no_semi` controls below must NOT move
/// while every other case must.
#[test]
fn bare_label_skip_line_matches_oracle() {
    assert_gen_txt(
        "bare_label_skip_line",
        &[
            // the separator's lookahead reaches the enclosing `}`
            (
                "bl_last_in_body",
                "active proctype P(){ byte x;\n x=1;\nL: ;\n\n\n}\n",
            ),
            // ... or the next statement, several lines down
            (
                "bl_before_next_stmt",
                "active proctype P(){ byte x;\nL: ;\n\n x=1\n}\n",
            ),
            (
                "bl_arrow_sep",
                "active proctype P(){ byte x;\n L: ->\n\n x=1\n}\n",
            ),
            (
                "bl_stacked",
                "active proctype P(){ byte x;\nA: B: ;\n\n x=1\n}\n",
            ),
            // the same rule inside each nesting that resets the lookahead
            (
                "bl_in_if_option",
                "active proctype P(){ byte x;\n if\n :: L: ;\n\n :: x=1\n fi\n}\n",
            ),
            (
                "bl_in_do_option",
                "active proctype P(){ byte x;\n do\n :: x=1;\n    L: ;\n\n od\n}\n",
            ),
            (
                "bl_in_atomic",
                "active proctype P(){ byte x;\n atomic { x=1;\n  L: ;\n\n }\n}\n",
            ),
            // controls, which must stay put: no separator at all, and everything on one
            // line. Both were already byte-exact, so a fix that moved them would be wrong.
            (
                "bl_no_semi",
                "active proctype P(){ byte x;\n x=1;\nL:\n\n}\n",
            ),
            (
                "bl_same_line",
                "active proctype P(){ byte x;\n x=1;\nL: ; x=2\n}\n",
            ),
        ],
    );
}

/// `do_unless` (flow.c:229-270) builds BOTH operands' elements itself, while `lineno` is
/// parked at the ESCAPE's end: `stmnt UNLESS @3 stmnt .` is the only item in its state, so
/// bison reduces it by default action, without reading past the escape's last token. Any
/// `nn(ZN, …, ZN, ZN)` those `add_seq` calls make therefore takes THAT line — not the line
/// after the whole `unless`, which is what the port's `next_line` holds.
///
/// Two `.` join targets are affected, and they are separate code paths:
///  * `add_seq(Es)` on a bare `if…fi`/`do…od` ESCAPE runs `if_seq`, whose join is built
///    here (only the escape's OPTIONS were numbered during `IF options FI`);
///  * `add_seq(No)` on a direct `if…fi`/`do…od` NORMAL (flow.c:269, incl. the labelled
///    form) does the same on the normal side, and additionally makes the `do`'s loop-back
///    target — the shape the `s23_unless_do` probe reduced to.
#[test]
fn unless_operand_joins_take_escape_lineno() {
    assert_gen_txt(
        "unless_operand_joins",
        &[
            // escape side: `if_seq` for the escape runs inside `do_unless`
            (
                "uj_if_escape_multiline",
                "active proctype P(){ byte x;\n { x=1 } unless if\n :: x==2\n fi\n}\n",
            ),
            (
                "uj_do_escape_multiline",
                "active proctype P(){ byte x;\n { x=1 } unless do\n :: x==2\n od\n}\n",
            ),
            // normal side: the `if`/`do` element is created after the escape
            (
                "uj_if_normal_block_escape",
                "active proctype P(){ byte x;\n if\n :: x==1\n fi unless { x==2;\n  x=3\n }\n}\n",
            ),
            (
                "uj_do_normal_block_escape",
                "active proctype P(){ byte x;\n do\n :: x<3 -> x++\n :: else -> break\n \
                 od unless { x==2;\n  x=9\n }\n}\n",
            ),
            (
                "uj_labelled_do_block_escape",
                "active proctype P(){ byte x;\n L: do\n :: break\n od unless { x==2;\n  x=3\n }\n}\n",
            ),
        ],
    );
}

/// A BARE (non-block) normal operand's element is made by `add_seq(No)` inside
/// `do_unless` (flow.c:268-270) from the NORMAL's own Lextok — `new_el(No)` sets
/// `m->n = n` (flow.c:296), so it keeps `No->ln`, the `unless` step's own line. That is
/// the same `No->ln` flow.c:233 gives the UNLESS node, so the two always agree.
///
/// C builds the ESCAPE first (flow.c:236-238), and the port let that leave `cur_line` on
/// the escape's last element, so a bare normal whose escape ended on a LATER line was
/// stamped with the escape's line instead of its own.
#[test]
fn unless_bare_normal_keeps_its_own_line() {
    assert_gen_txt(
        "unless_bare_normal_line",
        &[
            (
                "uj_bare_normal_block_escape",
                "active proctype P(){ byte x;\n x=1 unless { x=2;\n  x=3\n }\n}\n",
            ),
            (
                "uj_bare_normal_atomic_escape",
                "active proctype P(){ byte x;\n x=1 unless atomic { x==2;\n  x=3\n }\n}\n",
            ),
            (
                "uj_bare_normal_dstep_escape",
                "active proctype P(){ byte x;\n x=1 unless d_step { x==2;\n  x=3\n }\n}\n",
            ),
            (
                "uj_bare_normal_if_escape",
                "active proctype P(){ byte x;\n x=1 unless if\n :: x=2\n :: x=3\n fi\n}\n",
            ),
            // control: escape entirely on the normal's line, so both rules agree
            (
                "uj_bare_normal_same_line",
                "active proctype P(){ byte x;\n x=1 unless { x=2 }\n\n}\n",
            ),
        ],
    );
}

/// C3 — the two `d_step` jump mechanisms, which report DIFFERENT errors and fire at
/// different times, so a single blanket "is this goto inside a d_step?" test cannot
/// reproduce either. Both are driven by `indstep`, the `DstepStart` value `nn` stamps on
/// every node (main.c:1360); `rem_Seq`/`unrem_Seq` (flow.c:52-62) set it from spin.y:723/730.
///
///  * `Rjumpslocal` (flow.c:64-84) runs inside `close_seq(4)` and reports `non_local jump
///    in d_step sequence`. It scans the body `frst`..`last` EXCLUSIVE and recurses through
///    `f->sub` only (`if`/`do` options, `unless` operands) — never into a nested wrapper's
///    `n->sl`.
///  * `cross_dsteps` (flow.c:86-96) reports `jump into d_step sequence` and is only ever
///    called from inside `huntele` (pangen1.c:1246), so it sees a goto only when some
///    `huntele` walk LANDS on it.
///
/// Those two narrownesses are what make the accept cases below accept. In particular a
/// `goto` that OPENS a `{…}`/`atomic` nested in a `d_step` is invisible to both: nothing
/// hunts onto it (it is a sequence's first element), so `spin -a` emits a full verifier —
/// even though simulating the same model hits `eval_sub`'s own `cross_dsteps` (run.c:76)
/// and dies. Verified against the oracle in both directions.
#[test]
fn dstep_jump_fatals_match_oracle() {
    assert_rejects(
        "dstep_jumps",
        &[
            // Goto is the d_step's LAST element -> Rjumpslocal's `f != stop` skips it,
            // and `huntele` from the preceding `skip`'s successor lands on it.
            (
                "cross_fwd_last",
                "active proctype P(){ d_step { skip; goto L }; L: skip }\n",
                "jump into d_step sequence",
            ),
            (
                "cross_bwd_last",
                "active proctype P(){ L: skip; d_step { skip; goto L } }\n",
                "jump into d_step sequence",
            ),
            // `break` is a GOTO to the enclosing loop's `:bN` target (spin.y:625).
            (
                "cross_break_last",
                "active proctype P(){ do :: d_step { skip; break } od }\n",
                "jump into d_step sequence",
            ),
            // ...and with special labels, which `add_el` splices a `(1)` skip in front of
            // (flow.c:559) — the goto is still last.
            (
                "cross_break_labelled",
                "active proctype P(){do :: d_step { skip; acceptA: progressB: break } od}\n",
                "jump into d_step sequence",
            ),
            // A d_step nested in an atomic/block: the d_step is still its own scope.
            (
                "cross_dstep_in_atomic",
                "active proctype P(){ atomic { d_step { skip; goto L } }; L: skip }\n",
                "jump into d_step sequence",
            ),
            (
                "cross_dstep_in_block",
                "active proctype P(){ { d_step { skip; goto L } }; L: skip }\n",
                "jump into d_step sequence",
            ),
            // Two sibling d_steps get distinct identities, so jumping from one INTO the
            // other crosses a boundary just as leaving does.
            (
                "cross_sibling_dsteps",
                "active proctype P(){ d_step { skip; L: skip }; d_step { skip; goto L } }\n",
                "jump into d_step sequence",
            ),
            // A nested d_step's trailing goto: `unrem_Seq` has already reset the OUTER
            // scope to -1, so the goto carries the INNER identity and still crosses.
            (
                "cross_nested_inner",
                "active proctype P(){ d_step { skip; d_step { skip; goto L }; skip }; L: skip }\n",
                "jump into d_step sequence",
            ),
            // Goto is NOT last -> Rjumpslocal catches it first, with its own message.
            (
                "local_fwd_notlast",
                "active proctype P(){ d_step { goto L; skip }; L: skip }\n",
                "non_local jump in d_step sequence",
            ),
            (
                "local_bwd_notlast",
                "active proctype P(){ L: skip; d_step { goto L; skip } }\n",
                "non_local jump in d_step sequence",
            ),
            (
                "local_break_notlast",
                "active proctype P(){ do :: d_step { break; skip } od }\n",
                "non_local jump in d_step sequence",
            ),
            // Rjumpslocal DOES recurse through `f->sub`: if/do options and unless operands.
            (
                "local_in_if_option",
                "active proctype P(){ d_step { if :: goto L; skip :: skip fi; skip }; L: skip }\n",
                "non_local jump in d_step sequence",
            ),
            (
                "local_in_do_option",
                "active proctype P(){ d_step { do :: goto L :: break od; skip }; L: skip }\n",
                "non_local jump in d_step sequence",
            ),
            (
                "local_in_unless_escape",
                "active proctype P(){ d_step { skip unless goto L; skip }; L: skip }\n",
                "non_local jump in d_step sequence",
            ),
            // Two faults: Rjumpslocal fires at parse, well before any goto analysis.
            (
                "local_wins_over_cross",
                "active proctype P(){ d_step { goto L; goto M }; L: skip; M: skip }\n",
                "non_local jump in d_step sequence",
            ),
            // `huntele` tests the self-loop BEFORE `cross_dsteps` (pangen1.c:1244 vs 1246).
            (
                "selfloop_beats_cross",
                "active proctype P(){ d_step { skip; Z: goto Z } }\n",
                "infinite goto loop",
            ),
        ],
    );
    assert_all(
        "dstep_jumps_ok",
        &[
            // A goto that OPENS a nested wrapper inside a d_step: Rjumpslocal does not
            // descend into `n->sl`, and no `huntele` starts on a sequence's first element,
            // so the oracle generates a verifier for it.
            (
                "goto_opens_block_in_dstep",
                "active proctype P(){ d_step { { goto L; skip }; skip }; L: skip }\n",
            ),
            (
                "goto_opens_atomic_in_dstep",
                "active proctype P(){ d_step { atomic { goto L; skip }; skip }; L: skip }\n",
            ),
            (
                "goto_opens_block_in_if_in_dstep",
                "active proctype P(){ d_step { if :: { goto L; skip } :: skip fi; skip }; L: skip }\n",
            ),
            // After a nested d_step closes, `unrem_Seq` leaves the OUTER tail at -1, so a
            // goto there matches an outside target and is legal.
            (
                "tail_after_nested_dstep",
                "active proctype P(){ d_step { skip; d_step { skip }; goto L }; L: skip }\n",
            ),
            // Wholly-internal jumps, and jumps with no d_step in sight.
            (
                "goto_within_dstep",
                "active proctype P(){ d_step { goto M; M: skip } }\n",
            ),
            (
                "goto_outside_any_dstep",
                "active proctype P(){ d_step { skip; skip }; L: skip; goto L }\n",
            ),
            ("goto_opens_block", "active proctype P(){ { goto L; skip }; L: skip }\n"),
            (
                "goto_opens_atomic",
                "active proctype P(){ atomic { goto L; skip }; L: skip }\n",
            ),
        ],
    );
}

/// Codex review #6 — C writes ONE stdout stream, so a `close_seq(6)` label-on-option
/// warning (flow.c:196) and a `set_lab` `label X redeclared` (flow.c:619) interleave by
/// source position; the port decides the first only after the option SEQUENCE is built,
/// so it collects them in two passes and merges (`spin_ast::in_source_order`).
///
/// RESIDUAL: the merge key is the reported LINE, which cannot separate two diagnostics
/// written on one physical line. `set_lab`'s message reports the LOOKAHEAD's line
/// (main.c:1236), not the label's, so on a one-liner both read the same line and the port
/// keeps parser-before-flow — the reverse of C's order for
/// `if :: L: skip fi; X: skip; X: skip`. Closing it needs a byte offset threaded from
/// `Step` onto the diagnostic. Every multi-line shape (below) is exact.
#[test]
fn diagnostic_stream_is_source_ordered_matches_oracle() {
    assert_gen_txt(
        "diag_order",
        &[
            // Option warning on line 2, redeclaration reported on line 5: the port used
            // to print the redeclaration FIRST, because it emitted all of `program.2`
            // before any flow diagnostic.
            (
                "option_then_redecl",
                "active proctype P(){\n if :: L: skip fi;\n X: skip;\n X: skip;\n skip\n}\n",
            ),
            // The other order, to prove the merge is not just "flow diagnostics first".
            (
                "redecl_then_option",
                "active proctype P(){\n X: skip;\n X: skip;\n skip;\n if :: L: skip fi\n}\n",
            ),
            // Each kind alone, to pin that the merge did not disturb the single-group case.
            (
                "redecl_only",
                "active proctype P(){\n X: skip;\n X: skip\n}\n",
            ),
            (
                "option_only",
                "active proctype P(){\n if :: L: skip :: skip fi\n}\n",
            ),
        ],
    );
    // ...and the same two groups when a LATER fatal aborts the run: C has already printed
    // both, so the port must prepend the whole stream to the fatal rather than the flow
    // half only (the 414-vs-302-byte gap codex measured).
    assert_rejects(
        "diag_order_fatal",
        &[(
            "both_then_undefined_goto",
            "active proctype P(){\n if :: L: skip fi;\n X: skip;\n X: skip;\n goto nowhere\n}\n",
            "label X redeclared",
        )],
    );
}

/// Codex review #2/#3 — `for_index` (flow.c:965) resolves BOTH its operands through the
/// symbol table, so the port must too. The discriminator is the INDEX variable's type
/// (`a3->sym->type == STRUCT`, flow.c:980), and the non-struct branch descends the
/// source's `.field` chain to a leaf that must be an array (flow.c:1023-1038).
///
/// The two cases an earlier whole-program name-keyed implementation got wrong are
/// `shadowed_struct_field` (two proctypes each declaring `s` — it picked the other's
/// bound, silently generating a verifier with the wrong loop count) and
/// `struct_in_inline` (a struct declared inside an inline was invisible — a FALSE
/// REJECT). Both are accepts here, checked byte-for-byte.
#[test]
fn for_in_array_source_matches_oracle() {
    assert_all(
        "for_in_ok",
        &[
            ("plain_local_array", "active proctype P(){ byte a[3]; byte i; for (i in a) { skip } }\n"),
            ("global_array", "byte a[4];\nactive proctype P(){ byte i; for (i in a) { skip } }\n"),
            // The source is a struct's array FIELD — formerly misclassified as a channel
            // rotation, which emitted a `len()`-driven do-loop instead of `0 .. nel-1`.
            (
                "struct_array_field",
                "typedef T{byte a[2]};\nactive proctype P(){ T s; byte i; for (i in s.a) { skip } }\n",
            ),
            // Same field NAME, different bound, in a sibling proctype.
            (
                "shadowed_struct_field",
                "typedef A{byte a[2]};\ntypedef B{byte a[3]};\nactive proctype P(){ A s; byte i; for (i in s.a) { skip } }\nactive proctype Q(){ B s; byte j; j = 0 }\n",
            ),
            // Declared inside an inline: only scope resolution sees it.
            (
                "struct_in_inline",
                "typedef T{byte a[2]};\ninline f(){ T s; byte i; for (i in s.a) { skip } }\nactive proctype P(){ f() }\n",
            ),
            // A STRUCT index rotates the channel instead (the other `for_index` branch).
            (
                "struct_index_rotates_chan",
                "typedef T{byte a};\nchan c = [2] of {T};\nactive proctype P(){ T s; for (s in c) { skip } }\n",
            ),
        ],
    );
    assert_rejects(
        "for_in_bad",
        &[
            // Not an array at all.
            (
                "scalar_source",
                "active proctype P(){ byte b; byte i; for (i in b) { skip } }\n",
                "bad arrayname b",
            ),
            // A channel with a NON-struct index: C requires an array here, so `for (i in c)`
            // is a fatal, not a rotation — the port used to rotate it silently.
            (
                "chan_source_scalar_index",
                "chan c = [1] of {byte};\nactive proctype P(){ byte i; for (i in c) { skip } }\n",
                "bad arrayname c",
            ),
            // A struct field that is not an array.
            (
                "scalar_struct_field",
                "typedef T{byte a};\nactive proctype P(){ T s; byte i; for (i in s.a) { skip } }\n",
                "bad arrayname a",
            ),
            // ONE field deep: the leaf of `t.in1.arr` is `in1`, not `arr`.
            (
                "nested_field_leaf_is_first",
                "typedef I{byte arr[2]};\ntypedef T{I in1};\nactive proctype P(){ T t; byte i; for (i in t.in1.arr) { skip } }\n",
                "bad arrayname in1",
            ),
            // A bare struct source has no leaf at all (C's `!leaf`).
            (
                "bare_struct_source",
                "typedef T{byte a[2]};\nactive proctype P(){ T s; byte i; for (i in s) { skip } }\n",
                "unexpected type of for-loop",
            ),
            // A struct index REQUIRES a channel source (flow.c:981).
            (
                "struct_index_non_chan",
                "typedef T{byte a[2]};\nactive proctype P(){ T s; byte q[2]; for (s in q) { skip } }\n",
                "for ( s in .channel_name ) { ... }",
            ),
        ],
    );
}

/// Codex review #4 — an `ltl {}` formula the translator refuses.
///
/// C reaches `tl_main` only on the paths `ltl_list` guards — `s_trail || analyze ||
/// dumptab` (main.c:1205) — and there a rejected formula prints `tl_non_fatal`'s
/// three-line banner (tl_main.c:254-278) and `alldone(1)`s with no artifacts. The port
/// used to `continue` past the failure: six pan.* and exit 0.
///
/// The shapes below all fail for the same reason, and it is not the out-of-range literal
/// itself: C's tl lexer reads `<-` greedily as the start of `<->` (tl_lex.c:207-213), so
/// ANY formula whose ECHO contains `<` immediately followed by `-` fails to re-parse —
/// including `x < (-1)`, where the parentheses do not help because the echo drops them.
///
/// The claims already translated are echoed first, the failing one last, and the ones
/// after it never at all — C translates them one at a time in source order.
#[test]
fn ltl_translate_failure_rejects_matches_oracle() {
    assert_rejects(
        "ltl_reject",
        &[
            (
                "out_of_range_clamps_to_minus_one",
                "byte x;\nltl p { x < 99999999999999999999 }\ninit { skip }\n",
                "tl_spin: expected '<->', saw 'predicate'",
            ),
            (
                "plain_negative_literal",
                "int x;\nltl p { x < -1 }\ninit { skip }\n",
                "tl_spin: expected '<->', saw 'predicate'",
            ),
            // Parenthesised: the echo is still `(x<-1)`, so it fails identically.
            (
                "parenthesised_negative",
                "int x;\nltl p { x < (-1) }\ninit { skip }\n",
                "tl_spin: expected '<->', saw 'predicate'",
            ),
            // Earlier claims are echoed, later ones are not.
            (
                "second_of_three_fails",
                "byte x;\nltl a { [] x }\nltl p { x < 99999999999999999999 }\nltl b { <> x }\ninit { skip }\n",
                "ltl a: [] (x)",
            ),
        ],
    );
}
