//! **Reject-parity lane** (ROADMAP Stage P, step 0a).
//!
//! The port's dominant unfixed defect class is *accept/reject* divergence on INVALID
//! input: `spin -a bad.pml` writes six `pan.*` and exits 0 where the oracle rejects
//! with nothing on disk (PD-N), or exits 1 where the oracle exits 0 (the B22/PD-A
//! false rejects), or routes the diagnostic to the wrong stream (N1/PD-Q). None of
//! that is visible to the golden-corpus lanes, which only ever run VALID models and
//! only ever compare a fixed six-file set.
//!
//! So this lane is a **live oracle differential**, never a golden comparison. For every
//! row of `tests/reject/MANIFEST.txt` it runs the oracle and the port **each in its own
//! fresh empty scratch directory** and compares a 4-tuple:
//!
//!   1. the exit status (`exit N`, or `signal N` when the process died on a signal —
//!      two corpus models genuinely crash the oracle, see "Explicitly DO NOT DO" #7/#9)
//!   2. **the set of files written into the CWD** — computed as (entries after) minus
//!      (entries before), plus any entry the run *removed*. This is the whole point of
//!      the lane: "six `pan.*` where the oracle wrote nothing" is invisible to every
//!      other comparison in the tree, as is `_spin_nvr.tmp`/`pan.pre` (PD-1/PD-2).
//!   3. the first line of **stdout**
//!   4. the first line of **stderr**
//!
//! stdout and stderr are captured **separately and never merged**: which stream a
//! diagnostic goes to is itself one of the tracked findings (N1/PD-Q, ROADMAP 1.3).
//!
//! ## Why the two scratch dirs are not optional
//!
//! `spin -a` writes `pan.*` and `pan.pre` into the CWD, and on the `-I`/`-C`/ltl paths
//! it also writes — and then READS BACK — `_spin_nvr.tmp`. Two `spin` processes sharing
//! a CWD silently produce wrong output. Each side of each row therefore gets its own
//! `mkdir`ed directory under the system temp dir, keyed by pid + a monotonic counter,
//! and it is removed afterwards.
//!
//! ## Why this lane cannot go quiet
//!
//! The repo's recurring failure is *a check that cannot fail* — a 166→11 probe collapse
//! that stayed green because every count was derived from the corpus itself. Every
//! guard below is therefore anchored to something outside the manifest:
//!
//! * `MANIFEST_ROWS` is a **literal**, not `rows.len()`.
//! * every `.pml` under `tests/reject/models/` must be cited by at least one row, so
//!   deleting a row does not shrink the expectation with it;
//! * every row's model must exist, so deleting a model does not either;
//! * the comparison count must equal the row count, so a `continue` cannot skip work;
//! * a row's declared divergence field-set must match the OBSERVED set **exactly** —
//!   an `EXPECT_DIVERGE` row that stopped diverging is a stale scope-out and FAILS the
//!   lane rather than passing it. This mirrors what `3ad8248` did for the fuzz `known`
//!   registry: "the entry absorbed something" is not evidence that its citation is live.
//! * at least one `EXPECT_DIVERGE` row must actually diverge, so a tree in which the
//!   differential silently compared nothing at all cannot report success;
//! * a missing oracle binary is a hard FAILURE, not a skip (ROADMAP 0e made `gcc` and
//!   the tracked goldens hard requirements for exactly this reason).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The manifest size, as a LITERAL. `total == manifest length` alone is vacuous — it
/// holds just as well for a manifest somebody truncated to one row.
///
/// This was a FLOOR of 30 against a 66-row manifest, which the adversarial review shot
/// down: 35 rows and their 35 fixtures could be deleted together and the lane still
/// passed, because deleting both sides also satisfies the orphan check. An exact count is
/// what the two sibling lanes already use (`CORPUS_MODELS = 78`, `EXPECT_PROBES = 166`),
/// and it costs one line to update when a row is legitimately added or retired.
const MANIFEST_ROWS: usize = 67;

/// The four comparison fields, in tuple order. A row's `fields` column is a subset of
/// these; the spelling is shared by the manifest, the failure report and the summary.
const FIELDS: [&str; 5] = ["exit", "fileset", "stdout", "stderr", "bytes"];

/// Repo root, from this crate's manifest dir (`crates/spin-cli`). Canonicalized so the
/// paths handed to the two binaries are identical strings.
fn repo_root() -> PathBuf {
    let raw = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::canonicalize(&raw).unwrap_or(raw)
}

// ---------------------------------------------------------------------------
// the manifest
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Expect {
    /// The 4-tuple must be identical. A regression lock.
    Match,
    /// The 4-tuple must differ on EXACTLY these fields, and no others.
    Diverge(BTreeSet<String>),
}

#[derive(Debug, Clone)]
struct Row {
    id: String,
    model: String,
    args: Vec<String>,
    expect: Expect,
    /// The ROADMAP step that closes this row, or `PERMANENT` / `UNFILED`.
    owner: String,
    reason: String,
    /// 1-based line in MANIFEST.txt, for the failure report.
    line: usize,
}

fn parse_manifest(text: &str, path: &Path) -> Vec<Row> {
    let mut rows = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = raw.split('|').map(str::trim).collect();
        assert_eq!(
            cols.len(),
            7,
            "{}:{line}: expected 7 `|`-separated columns \
             (id|model|args|expect|fields|owner|reason), got {}: {raw:?}",
            path.display(),
            cols.len()
        );
        let (id, model, args, expect_kw, fields, owner, reason) = (
            cols[0], cols[1], cols[2], cols[3], cols[4], cols[5], cols[6],
        );
        assert!(!id.is_empty(), "{}:{line}: empty id", path.display());
        assert!(
            !reason.is_empty(),
            "{}:{line}: row {id} has no reason. Every scope-out records WHY next to \
             itself (tools/fuzz/data/scope.toml's rule).",
            path.display()
        );
        assert!(
            !owner.is_empty(),
            "{}:{line}: row {id} has no owner. Name the ROADMAP step that closes it.",
            path.display()
        );
        let declared: BTreeSet<String> = if fields == "-" {
            BTreeSet::new()
        } else {
            fields.split(',').map(|f| f.trim().to_string()).collect()
        };
        for f in &declared {
            assert!(
                FIELDS.contains(&f.as_str()),
                "{}:{line}: row {id} names unknown field {f:?}; known: {FIELDS:?}",
                path.display()
            );
        }
        let expect = match expect_kw {
            "MATCH" => {
                assert!(
                    declared.is_empty(),
                    "{}:{line}: row {id} is MATCH but declares fields {declared:?}; \
                     use `-`",
                    path.display()
                );
                Expect::Match
            }
            "EXPECT_DIVERGE" => {
                assert!(
                    !declared.is_empty(),
                    "{}:{line}: row {id} is EXPECT_DIVERGE but declares no fields. An \
                     expectation that names nothing cannot go stale, which is the one \
                     thing this column exists to make impossible.",
                    path.display()
                );
                Expect::Diverge(declared)
            }
            other => panic!(
                "{}:{line}: row {id} has expectation {other:?}; \
                 expected MATCH or EXPECT_DIVERGE",
                path.display()
            ),
        };
        rows.push(Row {
            id: id.to_string(),
            model: model.to_string(),
            args: args
                .split_whitespace()
                .map(std::string::ToString::to_string)
                .collect(),
            expect,
            owner: owner.to_string(),
            reason: reason.to_string(),
            line,
        });
    }
    rows
}

// ---------------------------------------------------------------------------
// running one side
// ---------------------------------------------------------------------------

static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The measured tuple. Field order matches `FIELDS`.
///
/// `stdout`/`stderr` are the WHOLE streams. They were first-line-only when this lane
/// landed, which the adversarial review shot down: a first line that agrees says
/// nothing about line five, and measuring the difference turned up real divergences
/// hiding behind agreeing first lines. `stdout1`/`stderr1` survive only as the compact
/// label in the failure report.
///
/// `bytes` is the third thing the review found missing: `fileset` compares file NAMES,
/// so two runs that write the same six `pan.*` with different CONTENTS compared equal.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Tuple {
    exit: String,
    fileset: String,
    stdout1: String,
    stderr1: String,
    stdout_full: String,
    stderr_full: String,
    /// `name -> content digest` for every file the run wrote. Compared only over the
    /// names present on BOTH sides, so `bytes` is ORTHOGONAL to `fileset`: a row where
    /// one side writes nothing already says that under `fileset`, and repeating it here
    /// would be noise on twenty rows. What `bytes` is for is the case `fileset` cannot
    /// see -- both sides write the same six `pan.*` and the CONTENTS differ.
    digests: BTreeMap<String, u64>,
}

impl Tuple {
    fn field(&self, name: &str) -> &str {
        match name {
            "exit" => &self.exit,
            "fileset" => &self.fileset,
            "stdout" => &self.stdout_full,
            "stderr" => &self.stderr_full,
            // `bytes` needs BOTH sides to know which names are common; see
            // `byte_diffs`.
            _ => unreachable!("field {name} is not a plain string field"),
        }
    }
}

/// The files both sides wrote whose CONTENTS differ. Empty means the `bytes` axis
/// agrees. Restricted to the common names on purpose -- a name only one side wrote is
/// `fileset`'s business, and counting it twice would make `bytes` a shadow of `fileset`
/// on every silent-accept row instead of an independent measurement.
fn byte_diffs(o: &Tuple, p: &Tuple) -> Vec<String> {
    o.digests
        .iter()
        .filter(|(n, d)| p.digests.get(*n).is_some_and(|q| q != *d))
        .map(|(n, _)| n.clone())
        .collect()
}

fn exit_repr(status: &std::process::ExitStatus) -> String {
    match status.code() {
        Some(c) => format!("exit {c}"),
        None => {
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                format!("signal {}", status.signal().unwrap_or(-1))
            }
            #[cfg(not(unix))]
            {
                "signal ?".to_string()
            }
        }
    }
}

/// Shallow listing of `dir`; directories get a trailing `/` so a stray subdirectory is
/// not mistaken for a file.
fn entries(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display())) {
        let e = e.expect("dir entry");
        let mut name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            name.push('/');
        }
        out.insert(name);
    }
    out
}

fn first_line(bytes: &[u8]) -> String {
    let s = String::from_utf8_lossy(bytes);
    s.lines().next().unwrap_or("").to_string()
}

/// FNV-1a, so an artifact's CONTENTS are part of the tuple without carrying megabytes
/// of `pan.c` around. A digest is enough: the lane only ever asks "same or not", and
/// the failure report prints the streams, which is where a human looks first.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h
}

/// Run one binary on one model in a **fresh, private** scratch dir, and measure the
/// 4-tuple. `bin` is invoked as `<bin> <args…> m.pml` with the scratch dir as CWD, so
/// both sides see the identical relative model path (the path is echoed verbatim into
/// diagnostics — `9512133` — so an absolute path would make the two sides
/// incomparable for no reason).
fn measure(bin: &Path, args: &[String], model_src: &Path, tag: &str) -> Tuple {
    // Checked before the scratch dir exists, so a manifest row citing a deleted model
    // fails without leaving a directory behind in the system temp dir.
    assert!(
        model_src.is_file(),
        "row {tag}: model {} does not exist",
        model_src.display()
    );
    let dir = std::env::temp_dir().join(format!(
        "spin-reject-{}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        tag
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    let model = dir.join("m.pml");
    std::fs::copy(model_src, &model)
        .unwrap_or_else(|e| panic!("copy {} -> {}: {e}", model_src.display(), model.display()));

    let before = entries(&dir);

    let mut cmd = assert_cmd::Command::new(bin);
    cmd.current_dir(&dir);
    for a in args {
        cmd.arg(a);
    }
    cmd.arg("m.pml");
    // A hang here would wedge the whole gate; the reject corpus is parse/generate-only
    // and every row finishes in milliseconds, so 60 s is a backstop, not a budget.
    cmd.timeout(std::time::Duration::from_secs(60));
    let out = cmd
        .output()
        .unwrap_or_else(|e| panic!("run {} in {}: {e}", bin.display(), dir.display()));

    let after = entries(&dir);
    let mut fileset: Vec<String> = after.difference(&before).cloned().collect();
    // A run that REMOVES something (the port unlinking `pan.pre` where C leaves it,
    // PD-2) is just as much a CWD-state divergence as one that adds something.
    fileset.extend(before.difference(&after).map(|n| format!("-{n}")));
    fileset.sort();

    // `fileset` says WHICH files; this says what is in them. Every file written by the
    // run, in name order, with a digest of its contents -- so `pan.c` differing by one
    // byte is a `bytes` divergence even though both sides wrote a file called `pan.c`.
    let mut digests: BTreeMap<String, u64> = BTreeMap::new();
    for name in after.difference(&before) {
        if name.ends_with('/') {
            continue;
        }
        let content = std::fs::read(dir.join(name)).unwrap_or_default();
        digests.insert(name.clone(), fnv1a(&content));
    }

    let t = Tuple {
        exit: exit_repr(&out.status),
        fileset: if fileset.is_empty() {
            "<none>".to_string()
        } else {
            fileset.join(" ")
        },
        stdout1: first_line(&out.stdout),
        stderr1: first_line(&out.stderr),
        stdout_full: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr_full: String::from_utf8_lossy(&out.stderr).into_owned(),
        digests,
    };
    let _ = std::fs::remove_dir_all(&dir);
    t
}

// ---------------------------------------------------------------------------
// the lane
// ---------------------------------------------------------------------------

fn manifest_dir(root: &Path) -> PathBuf {
    root.join("tests/reject")
}

fn load_rows(root: &Path) -> (PathBuf, Vec<Row>) {
    let path = manifest_dir(root).join("MANIFEST.txt");
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let rows = parse_manifest(&text, &path);
    (path, rows)
}

/// Manifest hygiene, on its own so it fails fast and names the problem precisely.
/// Every assertion here is anchored OUTSIDE the manifest — on the literal floor or on
/// the model directory — because a manifest that only checks itself always agrees.
#[test]
fn manifest_is_complete_and_consistent() {
    let root = repo_root();
    let (path, rows) = load_rows(&root);

    assert_eq!(
        rows.len(),
        MANIFEST_ROWS,
        "{} has {} rows, expected exactly {MANIFEST_ROWS}. Shrinking the manifest must \
         not shrink the expectation with it — deleting a row AND its fixture together \
         satisfies the orphan check, so only an exact count catches it. If a row was \
         legitimately added or retired, update MANIFEST_ROWS in the same commit.",
        path.display(),
        rows.len()
    );

    let mut ids = BTreeSet::new();
    for r in &rows {
        assert!(
            ids.insert(r.id.clone()),
            "{}:{}: duplicate row id {}",
            path.display(),
            r.line,
            r.id
        );
    }

    // Every cited model exists...
    let models = manifest_dir(&root).join("models");
    let mut cited: BTreeSet<String> = BTreeSet::new();
    for r in &rows {
        let p = models.join(&r.model);
        assert!(
            p.is_file(),
            "{}:{}: row {} cites {} which does not exist",
            path.display(),
            r.line,
            r.id,
            p.display()
        );
        cited.insert(r.model.clone());
    }
    // ...and every model on disk is cited. Without this, deleting a manifest row is a
    // silent coverage loss that `total == rows.len()` reports as a clean run.
    let mut on_disk: BTreeSet<String> = BTreeSet::new();
    for e in
        std::fs::read_dir(&models).unwrap_or_else(|e| panic!("read_dir {}: {e}", models.display()))
    {
        let name = e
            .expect("dir entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".pml") {
            on_disk.insert(name);
        }
    }
    let orphans: Vec<&String> = on_disk.difference(&cited).collect();
    assert!(
        orphans.is_empty(),
        "{} models exist under {} but are cited by no manifest row: {orphans:?}. \
         Either add a row or delete the model — an uncited fixture is coverage nobody \
         is measuring.",
        orphans.len(),
        models.display()
    );

    // The lane is pointless if nothing is expected to diverge yet: ROADMAP 0a says it
    // "must FAIL today for the known rows".
    let diverging = rows
        .iter()
        .filter(|r| matches!(r.expect, Expect::Diverge(_)))
        .count();
    assert!(
        diverging > 0,
        "no EXPECT_DIVERGE rows: this lane was seeded from findings that are all still \
         open, so an all-MATCH manifest means the rows were removed, not fixed."
    );
}

/// The differential itself.
#[test]
fn reject_parity() {
    let root = repo_root();
    let (path, rows) = load_rows(&root);

    let oracle = root.join("tools/oracle/spin-oracle");
    assert!(
        oracle.is_file(),
        "oracle binary missing at {}. This lane is a LIVE differential — without the \
         oracle it can only compare the port against itself, so it FAILS rather than \
         skipping (ROADMAP 0e).",
        oracle.display()
    );
    let port = assert_cmd::cargo::cargo_bin("spin");
    assert!(
        port.is_file(),
        "port binary missing at {}; build spin-cli first",
        port.display()
    );
    // Pointing both sides at the same binary would make every row trivially MATCH.
    assert_ne!(
        std::fs::canonicalize(&oracle).unwrap(),
        std::fs::canonicalize(&port).unwrap(),
        "oracle and port resolve to the same file"
    );

    let models = manifest_dir(&root).join("models");
    let mut total = 0usize;
    let mut observed_diverging = 0usize;
    let mut failures: Vec<String> = Vec::new();
    // Reported on every run, pass or fail: a lane that says nothing about what it
    // scoped out reads as full coverage.
    let mut by_owner: BTreeMap<String, usize> = BTreeMap::new();

    for r in &rows {
        let src = models.join(&r.model);
        let o = measure(&oracle, &r.args, &src, &format!("o-{}", r.id));
        let p = measure(&port, &r.args, &src, &format!("p-{}", r.id));

        let differing_bytes = byte_diffs(&o, &p);
        let seen: BTreeSet<String> = FIELDS
            .iter()
            .filter(|f| {
                if **f == "bytes" {
                    !differing_bytes.is_empty()
                } else {
                    o.field(f) != p.field(f)
                }
            })
            .map(|f| (*f).to_string())
            .collect();
        if !seen.is_empty() {
            observed_diverging += 1;
        }

        let want: BTreeSet<String> = match &r.expect {
            Expect::Match => BTreeSet::new(),
            Expect::Diverge(f) => {
                *by_owner.entry(r.owner.clone()).or_default() += 1;
                f.clone()
            }
        };

        if seen != want {
            let newly: Vec<&String> = seen.difference(&want).collect();
            let stale: Vec<&String> = want.difference(&seen).collect();
            let mut msg = format!(
                "\n=== {}:{}  row {}\n    model  {}\n    args   spin {} m.pml\n    \
                 owner  {}\n    reason {}\n    expected divergence on {:?}\n    \
                 observed divergence on {:?}\n",
                path.display(),
                r.line,
                r.id,
                r.model,
                r.args.join(" "),
                r.owner,
                r.reason,
                want,
                seen
            );
            if !newly.is_empty() {
                msg.push_str(&format!(
                    "    !! NEW divergence on {newly:?} — a regression, or a field the \
                     row never declared\n"
                ));
            }
            if !stale.is_empty() {
                msg.push_str(&format!(
                    "    !! STALE expectation on {stale:?} — these fields agree now. \
                     If the fix landed, retire the field (and the row, once its last \
                     field goes); a scope-out that has gone stale is a hole, not \
                     coverage.\n"
                ));
            }
            for f in FIELDS {
                if f == "bytes" {
                    let mark = if differing_bytes.is_empty() {
                        "  "
                    } else {
                        "!!"
                    };
                    msg.push_str(&format!(
                        "  {mark} {f:<8} files written by BOTH whose contents differ: {:?}\n",
                        differing_bytes
                    ));
                    continue;
                }
                let mark = if o.field(f) == p.field(f) { "  " } else { "!!" };
                // The compact label is the FIRST line; the whole stream is printed
                // below, and is what the comparison actually used.
                let (ov, pv) = match f {
                    "stdout" => (o.stdout1.as_str(), p.stdout1.as_str()),
                    "stderr" => (o.stderr1.as_str(), p.stderr1.as_str()),
                    _ => (o.field(f), p.field(f)),
                };
                msg.push_str(&format!(
                    "  {mark} {f:<8} oracle {ov:?}\n     {:<8} port   {pv:?}\n",
                    ""
                ));
            }
            msg.push_str(&format!(
                "     full oracle stdout {:?}\n     full port   stdout {:?}\n     \
                 full oracle stderr {:?}\n     full port   stderr {:?}\n",
                o.stdout_full, p.stdout_full, o.stderr_full, p.stderr_full
            ));
            failures.push(msg);
        }
        total += 1;
    }

    // A `continue` or an early `break` above must not read as a clean run.
    assert_eq!(
        total,
        rows.len(),
        "compared {total} rows but the manifest has {}",
        rows.len()
    );
    // ...and neither must a tree where the differential compares nothing at all: every
    // seeded row is an OPEN finding, so at least one of them must still diverge. This
    // is the reverse cross-check `3ad8248` added to the fuzz `known` registry.
    assert!(
        observed_diverging > 0,
        "not one of the {total} rows diverged. Every EXPECT_DIVERGE row was seeded from \
         a finding that is still open, so a fully-clean run means the comparison is \
         broken (both sides pointed at the same binary, empty output captured, …), not \
         that the port reached parity."
    );

    eprintln!("reject-parity: {total} rows, {observed_diverging} diverging today");
    for (owner, n) in &by_owner {
        eprintln!("  EXPECT_DIVERGE {n:>2} row(s) -> closed by {owner}");
    }

    assert!(
        failures.is_empty(),
        "{} of {total} reject-parity rows do not match their manifest expectation:\n{}",
        failures.len(),
        failures.join("")
    );
}
