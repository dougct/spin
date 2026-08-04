"""fuzz2 -- differential fuzzing framework for the SPIN 6.5.2 -> Rust port.

Implements `plans/FUZZ-V2-PLAN.md`.  Deliberately isolated from the existing gate:
nothing in here imports from, or is imported by, `tools/oracle/` or `crates/`.

Python 3.11+ stdlib only (uses `tomllib`).  No third-party dependencies -- the
generator must be independent of the implementation under test, so reusing
`spin_ast` (or anything else from the port) is disqualified.
"""

from __future__ import annotations

import os
import pathlib

# Bumping this invalidates the coverage ratchet; the driver prints a warning when
# the ratchet's recorded version differs (see campaign.py).
GENERATOR_VERSION = "fuzz2.1"

# `tools/fuzz2/fz/__init__.py` -> `tools/fuzz2` -> `tools` -> repo root
PKG_DIR = pathlib.Path(__file__).resolve().parent
FUZZ2_DIR = PKG_DIR.parent
REPO_ROOT = FUZZ2_DIR.parent.parent

DATA_DIR = FUZZ2_DIR / "data"
PROBES_DIR = FUZZ2_DIR / "probes"

# The two differential subjects.  BOTH are the shipped product surface: the frozen
# C oracle binary and the port's shipped CLI.  Test-helper binaries
# (`target/*/examples/*`) are BANNED from every lane -- that was fuzz_v2's F1.
DEFAULT_ORACLE = REPO_ROOT / "tools" / "oracle" / "spin-oracle"
DEFAULT_PORT = REPO_ROOT / "target" / "release" / "spin"

# The six pan.* files.  Used only for *ordering* diffs in reports -- the comparison
# itself is over the union of whatever each side actually wrote (see runner.compare).
PAN_ARTIFACTS = ("pan.c", "pan.h", "pan.t", "pan.m", "pan.b", "pan.p")


def scratch_root() -> pathlib.Path:
    """Where per-case scratch dirs live.  /dev/shm when available (fast + tmpfs)."""
    env = os.environ.get("FUZZ2_SCRATCH")
    if env:
        return pathlib.Path(env)
    shm = pathlib.Path("/dev/shm")
    if shm.is_dir() and os.access(shm, os.W_OK):
        return shm / f"fuzz2-{os.getuid()}"
    return pathlib.Path(os.environ.get("TMPDIR", "/tmp")) / f"fuzz2-{os.getuid()}"
