"""The scope-out registry (FUZZ-V2-PLAN Sec 9).

Loads `data/scope.toml`, enforces its schema rules, and provides the suppression
*mechanisms* that are actually wired:

    steering  (pre-generation)   a feature or CLI flag is dropped from the draw
    absorbing (post-comparison)  a `known` entry reclassifies a diff

All of them increment a named counter that the footer prints unconditionally.

The plan also describes `filtering` (build a model, detect it, discard it) via a
`shape` kind, and a `normalizer` kind.  Neither was ever wired -- `shape_predicates`,
`note_filtered` and `normalizers` had zero callers anywhere in the tree -- while the
loader happily ACCEPTED entries of both kinds.  A `shape` matching every model and a
`normalizer` matching every line both loaded clean and then did nothing, with the
footer reporting `filtered: 0` over 684 comparisons.  A registry whose whole thesis
is "nothing is suppressed without a counter" cannot ship kinds that suppress nothing
and say nothing, so the kinds are REJECTED rather than silently ignored.  Implement
one and re-admit it in the same commit; do not re-admit it first.
"""

from __future__ import annotations

import dataclasses
import datetime
import re
import tomllib
from collections import Counter

from . import DATA_DIR

VALID_KINDS = ("cli", "feature", "known")
# Kinds the plan describes but nothing implements.  Named separately so the loader can
# say WHY rather than "unknown kind", which would read like a typo.
UNIMPLEMENTED_KINDS = ("shape", "normalizer")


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
    #: For `cli`: the invocation whose refusal the cross-check must probe, with
    #: `@MODEL@` standing in for the model path.  Defaults to `("-a", flag,
    #: "@MODEL@")`.  A flag is not refused uniformly across dispatches -- C reads
    #: each verbose bit in only some of them (`-l`/`-w` only in `sched()`,
    #: sched.c:717) and ROADMAP 6.2 bounded the port's refusals to match -- so a
    #: probe fixed on `-a` asserts the refusal of a flag `-a` no longer sees.
    probe_args: tuple = ()


def _unresolvable_probes(entries: list[ScopeOut]) -> list[str]:
    """Every probe reference -- `probe` and `match.probes` -- must name a real probe.

    The loader demanded that a `known` entry CITE a probe but never checked the name
    resolved, so `probe = "typo_here"` satisfied the rule while reproducing nothing --
    the citation requirement enforced a string, not a repro.  Imported lazily: the
    probe corpus is ~1200 lines of data and nothing needs it when no entry cites one.
    """
    cited: list[tuple[str, str]] = []
    for e in entries:
        if e.probe:
            cited.append((e.id, e.probe))
        cited += [(e.id, p) for p in e.match.get("probes", [])]
    if not cited:
        return []
    from .probe_corpus import PROBES

    names = {p.name for p in PROBES}
    return [
        f"{sid}: probe {probe!r} does not exist in the probe corpus"
        for sid, probe in sorted(set(cited))
        if probe not in names
    ]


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
                tuple(e.get("probe_args", ())),
            )
            # An override that does not exercise its own flag, or has nowhere to put
            # the model, probes something other than what the entry claims.
            if so.probe_args and so.kind == "cli":
                if so.match.get("flag") not in so.probe_args:
                    errors.append(
                        f"{so.id}: probe_args {list(so.probe_args)} does not contain the "
                        f"flag {so.match.get('flag')!r} it is supposed to probe"
                    )
                if "@MODEL@" not in so.probe_args:
                    errors.append(f"{so.id}: probe_args must contain `@MODEL@`")
            if so.probe_args and so.kind != "cli":
                errors.append(f"{so.id}: probe_args is only meaningful for kind=cli")
            if so.kind in UNIMPLEMENTED_KINDS:
                errors.append(
                    f"{so.id}: kind={so.kind!r} is declared by the plan but NOTHING "
                    "consumes it -- this entry would suppress nothing and count "
                    "nothing.  Wire the mechanism first, then re-admit the kind"
                )
            elif so.kind not in VALID_KINDS:
                errors.append(f"{so.id}: unknown kind {so.kind!r}")
            if so.id in seen:
                errors.append(f"{so.id}: duplicate id")
            seen.add(so.id)
            if not so.reason:
                errors.append(f"{so.id}: missing `reason`")
            # A `known` entry without a probe is a silent cap; the loader rejects it.
            if so.kind == "known" and not so.probe:
                errors.append(f"{so.id}: kind={so.kind} requires a `probe` reference")
            # `probe` is the ONE repro a human should run; `match.probes` is the set
            # the entry is allowed to absorb.  Keeping the citation inside the set
            # stops an entry from citing a repro it does not actually cover.
            covers = so.match.get("probes", [])
            if covers and so.probe and so.probe not in covers:
                errors.append(
                    f"{so.id}: probe {so.probe!r} is not in match.probes -- the cited "
                    "repro must be one of the cases the entry absorbs"
                )
            self.entries.append(so)
        errors += _unresolvable_probes(self.entries)
        if errors:
            raise ValueError("scope.toml: " + "; ".join(errors))

        self.steered: Counter[str] = Counter()
        self.absorbed: Counter[str] = Counter()

    def note_steered(self, counts: Counter[str]) -> None:
        """Fold in steering tallied elsewhere.

        `kind = "feature"` steering happens in `catalog.ScopeSteer`, an adapter that
        exists so the builder never imports this module.  Its counter was never folded
        back, so a feature scope-out that fired five times still printed
        `steered: 0` -- the registry's one rule, broken by its own indirection.
        """
        self.steered.update(counts)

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

    def cli_probe_args(self) -> dict[str, tuple]:
        """Per-`cli`-entry invocation for the still-refused cross-check, by id."""
        return {
            e.id: (e.probe_args or ("-a", e.match["flag"], "@MODEL@"))
            for e in self.entries
            if e.kind == "cli"
        }

    def lane_blocked(self, flags) -> str | None:
        bf = self.blocked_flags()
        for f in flags:
            if f in bf:
                self.steered[bf[f]] += 1
                return bf[f]
        return None

    # -- absorbing --------------------------------------------------------
    def known_entries(self) -> list[ScopeOut]:
        return [e for e in self.entries if e.kind == "known"]

    @staticmethod
    def known_probes(entry: ScopeOut) -> list[str]:
        """Every probe the entry claims still diverges -- all of them get checked.

        Not just the cited representative: if a gap closes for 9 of the 10 probes an
        entry covers, the entry is now wrong about 9 of them, and saying so is the
        information a reader wants.  Removing the fixed rows is the fix.
        """
        return list(entry.match.get("probes") or ([entry.probe] if entry.probe else []))

    @staticmethod
    def known_lane(entry: ScopeOut) -> str | None:
        """The lane id an entry's signature pins it to, if any.

        A signature is `lane|kinds|first|line_kind` (runner.signature), so its lane
        is recoverable -- which is what lets a cross-check know WHICH cell has to
        still diverge.  An entry keyed only on `detail_regex` pins no lane and is
        cross-checked against every cell of its probe.
        """
        sig = entry.match.get("signature")
        return sig.split("|")[0] if sig else None

    def match_known(self, sig: str, detail: str, probe: str | None = None) -> str | None:
        """Which `known` entry accounts for this divergence, if any.

        `probe` narrows an entry that declares `match.probes`.  A signature is COARSE
        by design -- `L1.generation|stdout|stdout|spin:` is a whole class -- so
        without the narrowing, absorbing 4 probes' worth of a known gap would also
        swallow the next unrelated regression that happened to land in the same
        class.  That is tolerable while the lane is report-only and NOT tolerable
        once it is hard, which is why the narrowing landed with the flip.

        A probe-restricted entry therefore does not absorb where the probe is
        unknown -- i.e. in the campaign, whose models have no probe name.  Those
        findings keep being reported, which is the safe direction: the campaign is
        report-only, so the cost is noise rather than a blind spot.
        """
        for e in self.entries:
            if e.kind != "known":
                continue
            want_sig = e.match.get("signature")
            if want_sig and want_sig != sig:
                continue
            rx = e.match.get("detail_regex")
            if rx and not re.search(rx, detail):
                continue
            covers = e.match.get("probes")
            if covers and probe not in covers:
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

    def summary_lines(self, names: tuple[str, ...] = ("steered", "absorbed")) -> list[str]:
        """The mandatory accounting, for the mechanisms the CALLER can actually use.

        `names` is not a filter for brevity: the `probes` lane does no steering at
        all, so printing `steered: 0` there would be a counter that cannot move --
        the same shape as the checks the Stage F review found.  A lane prints the
        counters whose mechanism it runs, and all of them.
        """
        counters = {"steered": self.steered, "absorbed": self.absorbed}

        def fmt(name: str) -> str:
            c = counters[name]
            total = sum(c.values())
            detail = ", ".join(f"{k} {v}" for k, v in sorted(c.items(), key=lambda kv: -kv[1]))
            return f"  {name:<14}: {total:>6}" + (f"  ({detail})" if detail else "")

        return [fmt(n) for n in names]
