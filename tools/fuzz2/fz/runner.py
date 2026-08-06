"""The universal comparison record (FUZZ-V2-PLAN Sec 6.0).

Every invocation, in every lane, on both sides, produces the same `Run` record:

    exit code + signal + stdout + stderr (SEPARATELY) + the ENTIRE CWD file set
    + the contents of every file in the union, under an explicit `path_mode` axis.

That closes all four audit blind spots by construction:

  1. relative model paths  -> the `path_mode` axis
  2. the CWD artifact set  -> `Run.files` is a walk of the whole CWD, not a fixed
                              list of seven names
  3. exit codes            -> a compared field, never a classifier
  4. stderr                -> captured and compared separately from stdout

CORRECTNESS PROPERTY (the single most important one in the harness): the oracle and
the port both write `pan.*` / `pan.pre` / `_spin_nvr.tmp` into their *current working
directory*.  Every invocation therefore runs in its own freshly-created scratch dir
and never in a shared one, or concurrent runs corrupt each other.  `run_one` creates
that dir; there is no code path that runs a subject in a caller-supplied CWD.
"""

from __future__ import annotations

import dataclasses
import difflib
import hashlib
import os
import pathlib
import shutil
import subprocess
import time

# Files bigger than this are compared by digest only (keeps a mismatch bundle sane).
_BIG_FILE = 8 << 20

PATH_MODES = ("absolute", "relative", "deep_relative")

# Same *length* as well as the same depth, so that even a subject which printed its
# own CWD would produce byte-identical output.  (SPIN does not, but the invariant is
# free and removes a whole class of "is this a harness artefact?" triage.)
SIDE_DIRS = {"oracle": "run-o", "port": "run-r"}

# The env both sides get.  PATH is inherited because SPIN shells out to `cpp`.
_ENV_KEEP = ("PATH", "HOME", "TMPDIR")
_ENV_FORCE = {"LC_ALL": "C", "LANG": "C", "TZ": "UTC"}


def scrubbed_env() -> dict[str, str]:
    env = {k: os.environ[k] for k in _ENV_KEEP if k in os.environ}
    env.setdefault("PATH", "/usr/bin:/bin")
    env.update(_ENV_FORCE)
    return env


@dataclasses.dataclass
class Run:
    """One subject invocation.  Sec 6.0."""

    side: str  # "oracle" | "port"
    argv: tuple[str, ...]  # identical *shape* on both sides
    cwd: str  # the scratch dir it ran in
    exit_code: int | None  # None iff it timed out
    signal: int | None
    stdout: bytes
    stderr: bytes
    files: dict[str, bytes]  # the ENTIRE cwd tree afterwards, relpath -> bytes
    duration: float
    timed_out: bool = False

    def digest(self, name: str) -> str:
        return hashlib.sha256(self.files[name]).hexdigest()[:16]


@dataclasses.dataclass
class Diff:
    kind: str  # "exit" | "signal" | "stdout" | "stderr" | "fileset" | "file:NAME"
    detail: str  # human-readable, already capped

    def __str__(self) -> str:  # pragma: no cover - trivial
        return f"{self.kind}: {self.detail}"


def _walk_files(root: pathlib.Path) -> dict[str, bytes]:
    """Every file under `root`, INCLUDING the ones we planted there.

    There used to be a `skip` set holding exactly the planted inputs, which meant the
    module docstring's "the ENTIRE CWD file set" excluded the files most likely to
    reveal a badly behaved subject: one that rewrites or deletes its own input
    compared as `matched`.
    """
    out: dict[str, bytes] = {}
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames.sort()
        for fn in sorted(filenames):
            p = pathlib.Path(dirpath) / fn
            rel = str(p.relative_to(root))
            try:
                if p.is_symlink() or not p.is_file():
                    out[rel] = b"<not-a-regular-file>"
                    continue
                sz = p.stat().st_size
                if sz > _BIG_FILE:
                    h = hashlib.sha256(p.read_bytes()).hexdigest()
                    out[rel] = f"<{sz} bytes, sha256 {h}>".encode()
                else:
                    out[rel] = p.read_bytes()
            except OSError as exc:  # pragma: no cover - defensive
                out[rel] = f"<unreadable: {exc}>".encode()
    return out


def _normalise(blob: bytes, cwd: str) -> tuple[bytes, int]:
    """Replace this side's own scratch prefix with a fixed token.

    Applied IDENTICALLY on both sides (each with its own prefix), never as a regex
    over "something that looks like a path" (Sec 8.3).  Returns the hit count so the
    campaign can report that it fired -- a normaliser that fires silently is a cap.
    """
    needle = cwd.encode()
    n = blob.count(needle)
    if n:
        blob = blob.replace(needle, b"<CWD>")
    return blob, n


@dataclasses.dataclass
class Invocation:
    """What to run, independent of which side runs it."""

    # argv AFTER the binary; the literal string "@MODEL@" is replaced by the model
    # path rendered according to `path_mode`.
    args: tuple[str, ...]
    model_text: str
    path_mode: str = "absolute"
    stdin_model: bool = False  # feed the model on stdin (the `-pp` lane)
    # Extra files planted in the CWD before the run: relpath -> contents.  Used by
    # the stale-artifact-cleanup case shape (Sec 8.1) and the `-N claim` lane.
    plant: dict[str, str] = dataclasses.field(default_factory=dict)
    # Extra files placed NEXT TO the model (not in the CWD): `#include` targets.
    aux: dict[str, str] = dataclasses.field(default_factory=dict)
    model_name: str = "m.pml"


def run_one(
    inv: Invocation,
    side: str,
    binary: str,
    case_dir: pathlib.Path,
    timeout: float = 30.0,
    cpu_limit: int | None = None,
) -> tuple[Run, int]:
    """Run one subject in a private scratch dir.  Returns (record, normaliser hits)."""
    side_dir = case_dir / SIDE_DIRS[side]
    if side_dir.exists():
        shutil.rmtree(side_dir)
    side_dir.mkdir(parents=True)

    for rel, text in inv.plant.items():
        p = side_dir / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)

    # The model.  In `absolute` mode there is ONE copy, shared by both sides, so the
    # path string in `#line` directives and diagnostics is literally identical.  In
    # the relative modes each side gets its own copy at the same relative path.
    if inv.path_mode == "absolute":
        shared = case_dir / "model"
        shared.mkdir(exist_ok=True)
        model_path = shared / inv.model_name
        if not model_path.exists():
            model_path.write_text(inv.model_text)
        for rel, text in inv.aux.items():
            (shared / rel).write_text(text)
        model_arg = str(model_path)
    elif inv.path_mode in ("relative", "deep_relative"):
        sub = side_dir
        prefix = pathlib.Path(".")
        if inv.path_mode == "deep_relative":
            sub = side_dir / "sub" / "dir"
            sub.mkdir(parents=True)
            prefix = pathlib.Path("sub") / "dir"
        (sub / inv.model_name).write_text(inv.model_text)
        for rel, text in inv.aux.items():
            (sub / rel).write_text(text)
        model_arg = str(prefix / inv.model_name)
    else:  # pragma: no cover - guarded by the CLI
        raise ValueError(f"unknown path_mode {inv.path_mode!r}")

    argv = [binary] + [model_arg if a == "@MODEL@" else a for a in inv.args]

    # Resource limits via a shell wrapper, NOT preexec_fn (fuzz_v2 F9).  RLIMIT_FSIZE
    # is left alone: a legitimate large pan.c must not be turned into a fake crash.
    if cpu_limit:
        argv = ["/bin/sh", "-c", f'ulimit -t {cpu_limit}; exec "$@"', "fuzz2"] + argv

    stdin_data = inv.model_text.encode() if inv.stdin_model else b""
    t0 = time.monotonic()
    timed_out = False
    try:
        cp = subprocess.run(
            argv,
            cwd=str(side_dir),
            input=stdin_data,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            env=scrubbed_env(),
            timeout=timeout,
            check=False,
        )
        rc, out, err = cp.returncode, cp.stdout, cp.stderr
    except subprocess.TimeoutExpired as exc:
        timed_out = True
        rc, out, err = None, exc.stdout or b"", exc.stderr or b""
    dur = time.monotonic() - t0

    sig = None
    if rc is not None and rc < 0:
        sig, rc = -rc, None
    elif rc is not None and rc > 128:
        # `sh -c` reports a signalled child as 128+N; only meaningful with the wrapper.
        pass

    cwd_str = str(side_dir)
    out, n1 = _normalise(out, cwd_str)
    err, n2 = _normalise(err, cwd_str)
    # The inputs are walked TOO.  They used to be skipped -- the set was built purely
    # to exclude them -- which made "we compare the whole CWD" untrue in the one
    # direction nobody would think to check: a subject that MODIFIED or DELETED its
    # own input was invisible, and two runs where one side rewrote m.pml compared as
    # `matched`.  Both sides plant byte-identical content, so an untouched input
    # contributes no diff; only a subject that touched it does, which is the point.
    files = _walk_files(side_dir)
    hits = n1 + n2
    for k, v in files.items():
        files[k], n = _normalise(v, cwd_str)
        hits += n

    return (
        Run(
            side=side,
            argv=tuple(argv[1:]) if not cpu_limit else tuple(argv[5:]),
            cwd=cwd_str,
            exit_code=rc,
            signal=sig,
            stdout=out,
            stderr=err,
            files=files,
            duration=dur,
            timed_out=timed_out,
        ),
        hits,
    )


def _text_diff(a: bytes, b: bytes, name: str, cap: int = 60) -> str:
    try:
        al = a.decode("utf-8", "replace").splitlines(keepends=True)
        bl = b.decode("utf-8", "replace").splitlines(keepends=True)
    except Exception:  # pragma: no cover - decode with replace cannot raise
        return f"binary difference ({len(a)} vs {len(b)} bytes)"
    lines = list(
        difflib.unified_diff(al, bl, fromfile=f"oracle/{name}", tofile=f"port/{name}", n=1)
    )
    if not lines:
        return f"identical text but differing bytes ({len(a)} vs {len(b)})"
    if len(lines) > cap:
        lines = lines[:cap] + [f"... ({len(lines) - cap} more diff lines)\n"]
    return "".join(lines).rstrip("\n")


def compare(o: Run, r: Run, file_order: tuple[str, ...] = ()) -> list[Diff]:
    """Sec 6.0.  The union of whatever each side wrote -- not a fixed name list."""
    diffs: list[Diff] = []

    if o.timed_out or r.timed_out:
        if o.timed_out and r.timed_out:
            return []  # both-timeout: inconclusive, classified by the caller
        who = "oracle" if o.timed_out else "port"
        return [Diff("timeout", f"{who} timed out, the other did not")]

    if o.exit_code != r.exit_code:
        diffs.append(Diff("exit", f"oracle={o.exit_code} port={r.exit_code}"))
    if o.signal != r.signal:
        diffs.append(Diff("signal", f"oracle={o.signal} port={r.signal}"))
    if o.stdout != r.stdout:
        diffs.append(Diff("stdout", _text_diff(o.stdout, r.stdout, "stdout")))
    if o.stderr != r.stderr:
        diffs.append(Diff("stderr", _text_diff(o.stderr, r.stderr, "stderr")))

    on, rn = set(o.files), set(r.files)
    if on != rn:
        only_o = sorted(on - rn)
        only_r = sorted(rn - on)
        diffs.append(
            Diff(
                "fileset",
                f"oracle-only={only_o or '[]'} port-only={only_r or '[]'}",
            )
        )

    common = on & rn
    ordered = [n for n in file_order if n in common] + sorted(common - set(file_order))
    for name in ordered:
        if o.files[name] != r.files[name]:
            diffs.append(Diff(f"file:{name}", _text_diff(o.files[name], r.files[name], name)))
    return diffs


_LINE_KINDS = (
    "uerror",
    "Printf",
    "printf",
    "case ",
    "#define",
    "#line",
    "static ",
    "if (",
    "goto ",
    "Error:",
    "warning:",
    "spin:",
)


def _line_kind(detail: str) -> str:
    """The leading token class of the first differing hunk line (Sec 7.1)."""
    for line in detail.splitlines():
        if not line or line[0] not in "+-":
            continue
        if line.startswith(("+++", "---")):
            continue
        body = line[1:].strip()
        for k in _LINE_KINDS:
            if body.startswith(k):
                return k.strip()
        return (body.split("(")[0].split()[0][:24] if body else "<blank>")
    return "<none>"


def signature(lane: str, diffs: list[Diff]) -> str:
    """A COARSE fingerprint (Sec 7.1).

    Deliberately NOT the byte diff: using the exact diff text as the shrinker's
    predicate stalls it immediately (every reduction moves line numbers), while
    using "some difference exists" lets it drift onto a different, usually already
    known, bug.
    """
    kinds = sorted({d.kind for d in diffs})
    first_file = next((d for d in diffs if d.kind.startswith("file:")), None)
    first = first_file or (diffs[0] if diffs else None)
    lk = _line_kind(first.detail) if first else "<none>"
    raw = f"{lane}|{','.join(kinds)}|{first.kind if first else '-'}|{lk}"
    return raw


def signature_hash(sig: str) -> str:
    return hashlib.sha256(sig.encode()).hexdigest()[:8]
