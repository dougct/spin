"""The scope-out registry (FUZZ-V2-PLAN Sec 9).

Loads `data/scope.toml`, enforces its schema rules, and provides the three
suppression *mechanisms* the plan keeps deliberately distinct:

    steering  (pre-generation)   a feature/pair is dropped from the swarm draw
    filtering (post-generation)  a built model is detected and discarded
    absorbing (post-comparison)  a normalizer or a `known` entry reclassifies a diff

All three increment a named counter that the footer prints unconditionally.
"""

from __future__ import annotations

import dataclasses
import datetime
import re
import tomllib
from collections import Counter

from . import DATA_DIR

VALID_KINDS = ("cli", "feature", "shape", "normalizer", "known")


@dataclasses.dataclass(frozen=True)
class ScopeOut:
    id: str
    kind: str
    match: dict
    reason: str
    evidence: str = ""
    owner: str = ""
    expires: str = ""
    probe: str = ""
    action: str = ""


class Registry:
    def __init__(self, path=None):
        raw = tomllib.loads((path or (DATA_DIR / "scope.toml")).read_text())
        self.entries: list[ScopeOut] = []
        errors: list[str] = []
        seen: set[str] = set()
        for e in raw.get("scope_out", []):
            so = ScopeOut(
                e["id"],
                e["kind"],
                e.get("match", {}),
                e.get("reason", ""),
                e.get("evidence", ""),
                e.get("owner", ""),
                str(e.get("expires", "")),
                e.get("probe", ""),
                e.get("action", ""),
            )
            if so.kind not in VALID_KINDS:
                errors.append(f"{so.id}: unknown kind {so.kind!r}")
            if so.id in seen:
                errors.append(f"{so.id}: duplicate id")
            seen.add(so.id)
            if not so.reason:
                errors.append(f"{so.id}: missing `reason`")
            # A normalizer without a probe is a silent cap; the loader rejects it.
            if so.kind in ("normalizer", "known") and not so.probe:
                errors.append(f"{so.id}: kind={so.kind} requires a `probe` reference")
            self.entries.append(so)
        if errors:
            raise ValueError("scope.toml: " + "; ".join(errors))

        self.steered: Counter[str] = Counter()
        self.filtered: Counter[str] = Counter()
        self.absorbed: Counter[str] = Counter()

    # -- steering ---------------------------------------------------------
    def blocked_features(self) -> dict[str, str]:
        out: dict[str, str] = {}
        for e in self.entries:
            if e.kind == "feature":
                for fid in e.match.get("features", []):
                    out[fid] = e.id
        return out

    def blocked_flags(self) -> dict[str, str]:
        out: dict[str, str] = {}
        for e in self.entries:
            if e.kind == "cli":
                out[e.match["flag"]] = e.id

        return out

    def lane_blocked(self, flags) -> str | None:
        bf = self.blocked_flags()
        for f in flags:
            if f in bf:
                self.steered[bf[f]] += 1
                return bf[f]
        return None

    # -- filtering --------------------------------------------------------
    def shape_predicates(self) -> list[tuple[str, str]]:
        return [
            (e.id, e.match.get("predicate", ""))
            for e in self.entries
            if e.kind == "shape"
        ]

    def note_filtered(self, sid: str) -> None:
        self.filtered[sid] += 1

    # -- absorbing --------------------------------------------------------
    def normalizers(self) -> list[ScopeOut]:
        return [e for e in self.entries if e.kind == "normalizer"]

    def match_known(self, sig: str, detail: str) -> str | None:
        for e in self.entries:
            if e.kind != "known":
                continue
            want_sig = e.match.get("signature")
            if want_sig and want_sig != sig:
                continue
            rx = e.match.get("detail_regex")
            if rx and not re.search(rx, detail):
                continue
            if not want_sig and not rx:  # pragma: no cover - loader-guarded
                continue
            self.absorbed[e.id] += 1
            return e.id
        return None

    # -- reporting --------------------------------------------------------
    def due_for_review(self, today: datetime.date | None = None) -> list[str]:
        today = today or datetime.date.today()
        out = []
        for e in self.entries:
            if not e.expires:
                continue
            try:
                d = datetime.date.fromisoformat(e.expires[:10])
            except ValueError:  # pragma: no cover - schema-checked upstream
                continue
            if d <= today:
                out.append(e.id)
        return out

    def summary_lines(self) -> list[str]:
        def fmt(name: str, c: Counter) -> str:
            total = sum(c.values())
            detail = ", ".join(f"{k} {v}" for k, v in sorted(c.items(), key=lambda kv: -kv[1]))
            return f"  {name:<14}: {total:>6}" + (f"  ({detail})" if detail else "")

        return [
            fmt("steered", self.steered),
            fmt("filtered", self.filtered),
            fmt("absorbed", self.absorbed),
        ]
