"""The generator self-test (FUZZ-V2-PLAN Sec 5.4 layer 2, Phase 2 verify gate 1).

Generate N models and assert the ORACLE accepts >= 99.5 % of them.  Any model the
oracle rejects is written out with its case id and the oracle's first diagnostic.

This is a TEST OF THE GENERATOR, not a gate on the port.  fuzz_v2 had no such test
and shipped a generator whose entire general lane was structurally doomed (F4): a
regex meant to strip array initialisers never matched, so every legacy model kept a
mid-body `= {1,2}` that SPIN `non_fatal`s on -- and the harness then classified that
as a port failure.

It also asserts DETERMINISM: the same (seed, index) must render the same bytes in a
fresh interpreter, so a reported repro is actually reproducible.
"""

from __future__ import annotations

import collections
import dataclasses
import concurrent.futures
import pathlib
import shutil
import subprocess
import tempfile

from . import scratch_root
from .build import generate
from .runner import scrubbed_env


@dataclasses.dataclass
class AcceptResult:
    total: int
    accepted: int
    rejected: list[tuple[str, str, str]]  # (case_id, reason, text)
    reasons: collections.Counter
    # Models on which the oracle ALSO exited 0, i.e. drew no diagnostic at all.
    # `accepted` is the right pass criterion -- SPIN emits a full pan.* and exits 1
    # on any non_fatal, so exit code is a compared field, not a validity classifier
    # -- but reporting only `accepted` let "100 % oracle-accepted" be read as "the
    # oracle was perfectly happy", which at 4 000 models was 99.45 % true.
    clean: int = 0

    @property
    def rate(self) -> float:
        return self.accepted / max(1, self.total)

    @property
    def clean_rate(self) -> float:
        return self.clean / max(1, self.total)


def _classify(oracle: str, text: str, aux: dict, timeout: float) -> tuple[bool, str, bool]:
    """(wrote a full artifact set, first diagnostic if not, also exited 0)."""
    d = pathlib.Path(tempfile.mkdtemp(prefix="fz-acc-"))
    try:
        mdir = d / "model"
        mdir.mkdir()
        m = mdir / "m.pml"
        m.write_text(text)
        for rel, t in aux.items():
            (mdir / rel).write_text(t)
        w = d / "w"
        w.mkdir()
        try:
            p = subprocess.run(
                [oracle, "-a", str(m)],
                cwd=str(w),
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                env=scrubbed_env(),
                timeout=timeout,
                check=False,
            )
        except subprocess.TimeoutExpired:
            return False, "TIMEOUT", False
        # `accepted` = the oracle wrote a complete artifact set, NEVER "exit 0":
        # SPIN emits a full pan.* and exits 1 on any non_fatal.
        if (w / "pan.c").exists() and (w / "pan.c").stat().st_size > 0:
            return True, "", p.returncode == 0
        blob = (p.stdout + p.stderr).decode("utf-8", "replace")
        reason = "silent"
        for line in blob.splitlines():
            if "Error" in line or "error" in line:
                reason = line.split(", ", 1)[-1].strip()[:80]
                break
        return False, reason, False
    finally:
        shutil.rmtree(d, ignore_errors=True)


def run_accept(
    oracle: str, n: int = 500, seeds=(1, 2, 3, 4), jobs: int = 8, timeout: float = 30.0,
    out: pathlib.Path | None = None,
) -> AcceptResult:
    work = [(s, i) for s in seeds for i in range(n)]

    def one(si):
        s, i = si
        g = generate(s, i)
        ok, reason, clean = _classify(oracle, g.text, g.aux, timeout)
        return g.case_id, ok, reason, g.text, clean

    rejected: list[tuple[str, str, str]] = []
    reasons: collections.Counter = collections.Counter()
    accepted = 0
    clean_n = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        for case_id, ok, reason, text, clean in pool.map(one, work):
            if ok:
                accepted += 1
                clean_n += bool(clean)
            else:
                rejected.append((case_id, reason, text))
                reasons[reason] += 1

    out = out or (scratch_root() / "rejects")
    if rejected:
        shutil.rmtree(out, ignore_errors=True)
        out.mkdir(parents=True, exist_ok=True)
        for case_id, reason, text in rejected[:200]:
            safe = case_id.replace(":", "_")
            (out / f"{safe}.pml").write_text(f"/* oracle: {reason} */\n{text}")
    return AcceptResult(len(work), accepted, rejected, reasons, clean_n)


def check_determinism(seeds=(1, 2), n: int = 40) -> list[str]:
    """The same (seed, index) must render identically in a FRESH interpreter."""
    import json
    import os
    import sys

    here = pathlib.Path(__file__).resolve().parent.parent
    code = (
        "import sys,hashlib,json;sys.path.insert(0,%r);"
        "from fz.build import generate;"
        "print(json.dumps({'%%d:%%d'%%(s,i):hashlib.sha256(generate(s,i).text.encode()).hexdigest()[:12]"
        " for s in %r for i in range(%d)}))" % (str(here), tuple(seeds), n)
    )
    env = dict(os.environ)
    outs = []
    for hs in ("0", "12345", "999"):
        env["PYTHONHASHSEED"] = hs
        r = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, env=env)
        if r.returncode != 0:  # pragma: no cover
            return [f"determinism check failed to run: {r.stderr[:300]}"]
        outs.append(json.loads(r.stdout))
    bad = [k for k in outs[0] if not all(o[k] == outs[0][k] for o in outs[1:])]
    return bad
