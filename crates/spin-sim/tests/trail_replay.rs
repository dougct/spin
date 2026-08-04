//! Guided-trail replay (`-t`, T5.6) differential: the port's `simulate_with_opts(..,
//! s_trail=true)` vs the frozen oracle `Src/spin -t`, byte-for-byte.
//!
//! A `.trail` is produced by the *compiled verifier* (`pan`), not by `spin`, so each
//! probe runs the full Stage-J-style pipeline: `Src/spin -a m.pml` → `cc pan.c` →
//! `./pan` (writes `m.pml.trail` on the error it finds) → `Src/spin -t m.pml` (oracle
//! replay) vs the port. Both sides are invoked with the SAME absolute model path so the
//! `file:line (state N)` lines match.
//!
//! These tests compile C verifiers (slow) and need `Src/spin` + a C compiler, so they
//! are `#[ignore]` — opt in with `VERIFY_TRAIL=1 ./run-tests.sh` (or `cargo test -p
//! spin-sim --test trail_replay -- --ignored`). They SKIP gracefully when the oracle
//! binary is absent.
//!
//! Scope: models WITHOUT a never claim (the safety-property path) — this is the T5.6
//! exit criterion. Never-claim / acceptance-cycle trails (`-2`/`-1` records) and the
//! verbose (`-v`) per-step trace are documented scoped sub-cases (see `src/trail.rs`).

use std::path::Path;
use std::process::Command;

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

fn cc() -> String {
    std::env::var("CC").unwrap_or_else(|_| "cc".into())
}

fn oracle() -> Option<String> {
    let o = format!("{}/Src/spin", root());
    Path::new(&o).exists().then_some(o)
}

/// Run the full pipeline for one model and return `(oracle_stdout, port_stdout)`, or
/// `None` if the verifier found no error (no trail) so there is nothing to replay.
fn replay_pair(dir: &Path, model_abs: &str, spin: &str) -> Option<(Vec<u8>, Vec<u8>)> {
    // 1. generate + compile + run the verifier to produce the trail.
    let _ = Command::new(spin)
        .current_dir(dir)
        .args(["-a", model_abs])
        .output()
        .expect("spin -a");
    if !dir.join("pan.c").exists() {
        return None; // the oracle rejected the model / couldn't run here → nothing to replay
    }
    // Wrap `cc` in a timeout: gcc's optimizer is superlinear on SPIN's giant move-switch,
    // so a large model's `pan.c` can take minutes at -O1 (compile_verifier guards the same
    // way). Without this a single big corpus model wedges the whole gate. On timeout /
    // failure, skip the model (there is no error trail to replay through it anyway).
    let cc_timeout = std::env::var("VERIFY_CC_TIMEOUT").unwrap_or_else(|_| "60".into());
    let cc_ok = Command::new("timeout")
        .current_dir(dir)
        .args([
            &cc_timeout,
            &cc(),
            "-O1",
            "-DMEMLIM=1024",
            "-o",
            "pan",
            "pan.c",
        ])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !cc_ok {
        return None; // compiler missing / timed out / model too big for -O1 in the harness
    }
    let _ = Command::new("timeout")
        .current_dir(dir)
        .args(["40", "./pan"])
        .output();
    let trail = dir.join(format!(
        "{}.trail",
        Path::new(model_abs).file_name().unwrap().to_string_lossy()
    ));
    if !trail.exists() {
        return None; // no error found → no trail
    }

    // 2. oracle replay (run from `dir` so it locates the trail; abs path for file:line).
    let o = Command::new(spin)
        .current_dir(dir)
        .args(["-t", model_abs])
        .output()
        .expect("spin -t");
    let oracle_out = o.stdout;

    // 3. port replay.
    let pre = spin_lexer::preprocess(Path::new(model_abs), &[]).expect("preprocess");
    let prog = spin_parser::parse_program(&pre).expect("parse");
    let opts = spin_sim::SimOpts {
        s_trail: true,
        ..Default::default()
    };
    let port_out = spin_sim::simulate_with_opts(&prog, 1, 0, model_abs, &opts);

    Some((oracle_out, port_out))
}

fn first_diff(a: &[u8], b: &[u8]) -> String {
    let (a, b) = (String::from_utf8_lossy(a), String::from_utf8_lossy(b));
    let (av, bv): (Vec<_>, Vec<_>) = (a.lines().collect(), b.lines().collect());
    for i in 0..av.len().max(bv.len()) {
        let (x, y) = (
            av.get(i).copied().unwrap_or("<eof>"),
            bv.get(i).copied().unwrap_or("<eof>"),
        );
        if x != y {
            return format!("line {}:\n  oracle: {x}\n  spinrs: {y}", i + 1);
        }
    }
    "identical".into()
}

/// Hand-written probes, each exercising one facet of `match_trail`: straight-line,
/// `if`/`do`, `atomic`, `d_step`, a statement-merge chain, buffered + rendezvous
/// channels, a multi-process deadlock, timeout, process termination (`@`), recursive
/// `run` (LIFO create/terminate, 255-live cap), and embedded C.
fn probes() -> Vec<(&'static str, &'static str)> {
    vec![
        ("straight", "byte x=0;\nactive proctype P(){ x=1; x=2; assert(x==1) }\n"),
        (
            "ifsel",
            "byte x=0;\nactive proctype P(){ if :: x=1 :: x=2 :: x=3 fi; assert(x==99) }\n",
        ),
        (
            "doloop",
            "byte x=0;\nactive proctype P(){ do :: x<3 -> x++ :: x>=3 -> break od; assert(x==99) }\n",
        ),
        (
            "atomic",
            "byte x=0;\nactive proctype P(){ atomic{ x=1; x=2 }; assert(x==99) }\n",
        ),
        (
            "dstep",
            "byte x=0;\nactive proctype P(){ d_step{ x=1; x=2; x=3 }; assert(x==99) }\n",
        ),
        (
            "mergechain",
            "active proctype P(){ int a; a=1; a=2; a=3; assert(a==1) }\n",
        ),
        (
            "chanbuf",
            "chan c=[2] of {byte};\nactive proctype P(){ c!5; c!6; byte y; c?y; assert(y==99) }\n",
        ),
        (
            "deadlock",
            "byte x=0;\nactive proctype A(){ x=1; (x==5) }\nactive proctype B(){ x=2; (x==6) }\n",
        ),
        (
            "timeout",
            "chan c=[0] of {byte};\nactive proctype P(){ c?0 }\n",
        ),
        (
            "rendez",
            "chan c=[0] of {byte};\nactive proctype S(){ c!7 }\nactive proctype R(){ byte y; c?y; assert(y==99) }\n",
        ),
        (
            "terminate",
            "byte x=0;\nactive proctype A(){ x=1 }\nactive proctype B(){ (x==2) }\n",
        ),
        (
            "recurse",
            // dijkstra semaphore: rendezvous + `run` (send/recv as separate trail steps).
            "chan sema=[0] of {bit};\nproctype dijkstra(){ do :: sema!1 -> sema?0 od }\nproctype user(){ sema?1; sema!0 }\ninit{ atomic{ run dijkstra(); run user(); run user() } }\n",
        ),
        (
            "embeddedc",
            "int x;\nactive proctype P(){ c_code { now.x = 1; }; assert(x==99) }\n",
        ),
        (
            "cexpr",
            "active proctype P(){ c_expr { 1 } -> assert(false) }\n",
        ),
        (
            // `enabled()` must return 1 under `-t` (run.c:416) — the deadlock (Q blocked)
            // produces the trail; the assert would spuriously fail without the fix.
            "enabled",
            "byte x=0;\nactive proctype P(){ x=1; assert(enabled(0)) }\nactive proctype Q(){ (x==9) }\n",
        ),
        (
            // `timeout` in an initializer must read 0 (initializers run before Tval=1).
            "timeoutinit",
            "active proctype P(){ byte y = timeout; assert(y==0); assert(false) }\n",
        ),
    ]
}

#[test]
#[ignore = "T5.6: compiles C verifiers; opt in with VERIFY_TRAIL=1 / --ignored"]
fn trail_replay_matches_oracle() {
    let Some(spin) = oracle() else {
        eprintln!("trail_replay: SKIPPED (no Src/spin oracle)");
        return;
    };
    let tmp = std::env::temp_dir().join(format!("spinrs-trail-{}", std::process::id()));
    let mut ran = 0;
    let mut fails = vec![];
    for (name, src) in probes() {
        let dir = tmp.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("m.pml");
        std::fs::write(&model, src).unwrap();
        let model_abs = std::fs::canonicalize(&model)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        match replay_pair(&dir, &model_abs, &spin) {
            Some((o, p)) => {
                ran += 1;
                if o != p {
                    fails.push(format!("{name}: {}", first_diff(&o, &p)));
                }
            }
            None => fails.push(format!("{name}: no trail produced (expected an error)")),
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(
        fails.is_empty(),
        "trail replay diffs:\n{}",
        fails.join("\n\n")
    );
    assert!(
        ran >= 12,
        "expected all probes to produce trails, ran {ran}"
    );
    eprintln!("trail_replay probes: {ran}/{} match", probes().len());
}

/// The full corpus differential: every non-claim MANIFEST model that reaches an error
/// (assertion / invalid end state) is replayed byte-for-byte. Models with a `never`/`ltl`
/// claim are SKIPPED (the `-2 start_claim` path is a documented scoped sub-case).
#[test]
#[ignore = "T5.6: compiles ~78 C verifiers; opt in with VERIFY_TRAIL=1 / --ignored"]
fn trail_replay_corpus_matches_oracle() {
    let Some(spin) = oracle() else {
        eprintln!("trail_replay_corpus: SKIPPED (no Src/spin oracle)");
        return;
    };
    let root = root();
    let manifest = match std::fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")) {
        Ok(m) => m,
        Err(_) => {
            eprintln!("trail_replay_corpus: SKIPPED (no MANIFEST)");
            return;
        }
    };
    let tmp = std::env::temp_dir().join(format!("spinrs-trailc-{}", std::process::id()));
    let (mut trails, mut matched, mut skipped_claim) = (0, 0, 0);
    let mut fails = vec![];
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let src_path = {
            let p = format!("{root}/{line}");
            if Path::new(&p).exists() {
                p
            } else {
                format!(
                    "{root}/tests/golden/{}",
                    Path::new(line).file_name().unwrap().to_string_lossy()
                )
            }
        };
        let Ok(src) = std::fs::read_to_string(&src_path) else {
            continue;
        };
        // Never-claim / ltl / (n)trace trails are scoped (the `-2 start_claim` path); skip
        // them. Match a DECLARATION at a line start — not a mere mention in a comment or
        // string — so a genuine no-claim safety model that references these words in prose
        // is still exercised.
        if src.lines().any(|l| {
            let t = l.trim_start();
            t.starts_with("never")
                || t.starts_with("ltl ")
                || t.starts_with("trace")
                || t.starts_with("notrace")
        }) {
            skipped_claim += 1;
            continue;
        }
        let name = Path::new(line)
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let dir = tmp.join(&name);
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("m.pml");
        std::fs::write(&model, &src).unwrap();
        let model_abs = std::fs::canonicalize(&model)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        if let Some((o, p)) = replay_pair(&dir, &model_abs, &spin) {
            trails += 1;
            if o == p {
                matched += 1;
            } else {
                fails.push(format!("{name}: {}", first_diff(&o, &p)));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    eprintln!(
        "trail_replay_corpus: {matched}/{trails} match ({} claim models skipped)",
        skipped_claim
    );
    assert!(
        fails.is_empty(),
        "trail replay diffs:\n{}",
        fails.join("\n\n")
    );
    assert!(
        trails >= 5,
        "expected several corpus error trails, got {trails}"
    );
    assert_eq!(matched, trails, "corpus trail-replay regressed");
}
