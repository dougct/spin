#!/usr/bin/env python3
"""Run the full probe matrix and emit a machine-readable triage table."""
import collections, json, pathlib, sys

# .parent.parent: `fz` lives in tools/fuzz2/, this script in tools/fuzz2/validation/.
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
from fz.lanes import Subjects
from fz.probes import run_probes
from fz.probe_corpus import PROBES

ORACLE = sys.argv[1]
PORT = sys.argv[2]
LANES = tuple((sys.argv[3] if len(sys.argv) > 3 else "gen,inspect,pp,sim").split(","))
MODES = tuple((sys.argv[4] if len(sys.argv) > 4 else "absolute,relative").split(","))
OUT = sys.argv[5] if len(sys.argv) > 5 else "/tmp/triage.json"

subj = Subjects(ORACLE, PORT, timeout=30.0)
res = list(run_probes(subj, lane_groups=LANES, path_modes=MODES, jobs=8))

by = collections.defaultdict(list)
for r in res:
    if r.diffs:
        by[r.sig].append(r)

rows = []
for sig, group in sorted(by.items(), key=lambda kv: -len(kv[1])):
    probes = sorted({g.probe for g in group})
    lanes = sorted({g.lane for g in group})
    modes = sorted({g.path_mode for g in group})
    head = group[0]
    rows.append({
        "sig": sig, "sig8": head.sig8, "n": len(group),
        "probes": probes, "n_probes": len(probes),
        "lanes": lanes, "modes": modes,
        "diff_kinds": sorted({d.kind for d in head.diffs}),
        "detail": [f"{d.kind}: {d.detail[:900]}" for d in head.diffs[:4]],
    })
json.dump({"total": len(res), "diverged": sum(len(v) for v in by.values()),
           "sigs": len(by), "rows": rows,
           "stale": [r.probe for r in res if r.stale]}, open(OUT, "w"), indent=1)
print(f"total={len(res)} diverged={sum(len(v) for v in by.values())} sigs={len(by)} "
      f"stale={len([r for r in res if r.stale])}")
for r in rows:
    print(f"\n[{r['sig8']}] n={r['n']} probes={r['n_probes']} lanes={','.join(r['lanes'])[:80]}")
    print(f"    sig     : {r['sig']}")
    print(f"    probes  : {', '.join(r['probes'][:12])}{' ...' if len(r['probes'])>12 else ''}")
    for d in r["detail"]:
        for ln in d.splitlines()[:9]:
            print(f"      | {ln[:160]}")
print(f"\nwrote {OUT}")
