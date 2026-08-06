"""Feature catalog + swarm configuration (FUZZ-V2-PLAN Sec 4.3a, Sec 5.3).

Swarm testing is the single highest-leverage diversity mechanism in the plan: for
each model, first draw a random *feature subset* (typically 30-60 % of the catalog),
then generate under it.  Fixed-distribution random generation converges on "every
model contains a bit of everything"; swarm draws produce models that are
individually lopsided (one is all channels, the next all control flow, the next
goto-dense) and collectively far more diverse.

`SwarmConfig.on(id)` is also the *accounting* point: every query is recorded, so the
run can report

  * `unknown`     -- the builder asked about an id the catalog does not declare
                     (a loader error; keeps catalog and builder from drifting)
  * `unrealised`  -- a catalog id that no model ever realised
  * `steered[id]` -- a draw suppressed by scope.toml, counted and printed
"""

from __future__ import annotations

import dataclasses
import math
import random
import tomllib
from collections import Counter

from . import DATA_DIR


@dataclasses.dataclass(frozen=True)
class Feature:
    id: str
    weight: int
    requires: tuple[str, ...] = ()
    conflicts: tuple[str, ...] = ()
    grammar: str = ""


class Catalog:
    def __init__(self, path=None):
        raw = tomllib.loads((path or (DATA_DIR / "features.toml")).read_text())
        feats: dict[str, Feature] = {}
        for fam, spec in raw.get("families", {}).items():
            w = int(spec.get("weight", 5))
            for short in spec["ids"]:
                fid = f"{fam}.{short}"
                feats[fid] = Feature(fid, w)
        for entry in raw.get("feature", []):
            fid = entry["id"]
            feats[fid] = Feature(
                fid,
                int(entry.get("weight", 5)),
                tuple(entry.get("requires", ())),
                tuple(entry.get("conflicts", ())),
                entry.get("grammar", ""),
            )
        self.features = feats
        bad = [
            f"{f.id} requires unknown {r}"
            for f in feats.values()
            for r in f.requires
            if r not in feats
        ]
        bad += [
            f"{f.id} conflicts with unknown {c}"
            for f in feats.values()
            for c in f.conflicts
            if c not in feats
        ]
        if bad:
            raise ValueError("features.toml: " + "; ".join(bad))

    def __contains__(self, fid: str) -> bool:
        return fid in self.features

    def ids(self) -> list[str]:
        return sorted(self.features)


class ScopeSteer:
    """Adapter so the builder never imports the scope registry directly."""

    def __init__(self, blocked: dict[str, str] | None = None):
        # feature id -> scope-out id
        self.blocked = blocked or {}
        self.steered: Counter[str] = Counter()

    def allows(self, fid: str) -> bool:
        sid = self.blocked.get(fid)
        if sid is None:
            return True
        self.steered[sid] += 1
        return False


@dataclasses.dataclass
class SwarmConfig:
    enabled: frozenset[str]
    size_class: str  # "tiny" | "small" | "medium" | "large"
    catalog: Catalog
    steer: ScopeSteer
    queried: set[str] = dataclasses.field(default_factory=set)
    unknown: set[str] = dataclasses.field(default_factory=set)
    realised: set[str] = dataclasses.field(default_factory=set)

    def on(self, fid: str) -> bool:
        self.queried.add(fid)
        if fid not in self.catalog:
            self.unknown.add(fid)
            return False
        if not self.steer.allows(fid):
            return False
        return fid in self.enabled

    def mark(self, fid: str) -> None:
        self.realised.add(fid)


# Sec 4.3(d): bug density per byte falls fast with model size and shrink cost rises,
# so the size draw is weighted hard toward small.
SIZE_CLASSES = (("tiny", 0.30), ("small", 0.40), ("medium", 0.24), ("large", 0.06))
SIZE_BUDGET = {"tiny": 4, "small": 10, "medium": 26, "large": 70}


def draw_swarm(
    rng: random.Random,
    catalog: Catalog,
    steer: ScopeSteer,
    coverage: dict[str, int] | None = None,
    bias: float = 0.0,
) -> SwarmConfig:
    """Draw a lopsided feature subset.

    `coverage` + `bias` implement Sec 4.3(c): softmax over 1/(1+count) pushes the
    draw toward the least-covered features, so "100 000 more models" becomes
    "100 000 models that reach the parts the last 100 000 didn't".
    """
    frac = rng.uniform(0.25, 0.65)
    chosen: set[str] = set()
    for fid, f in catalog.features.items():
        w = f.weight
        if coverage is not None and bias > 0:
            w *= 1.0 + bias * (1.0 / (1.0 + math.log1p(coverage.get(fid, 0))))
        p = frac * (w / 10.0)
        if rng.random() < min(p, 0.95):
            chosen.add(fid)

    # `conflicts` prunes the swarm config UP FRONT (Sec 5.3), never by post-filtering.
    for fid in sorted(chosen):
        f = catalog.features.get(fid)
        if f is None:
            continue
        for c in f.conflicts:
            if c in chosen and c != fid:
                chosen.discard(rng.choice(sorted((fid, c))))

    # `requires` is a hard structural dependency: drop anything unsatisfied, to a
    # fixpoint (a feature may require something that was itself just dropped).
    changed = True
    while changed:
        changed = False
        for fid in sorted(chosen):
            f = catalog.features.get(fid)
            if f and any(r not in chosen for r in f.requires):
                chosen.discard(fid)
                changed = True

    r = rng.random()
    acc = 0.0
    size = "small"
    for name, p in SIZE_CLASSES:
        acc += p
        if r <= acc:
            size = name
            break
    return SwarmConfig(frozenset(chosen), size, catalog, steer)
