#!/usr/bin/env python3
"""Independent check of the `accept` claim, with a STRICTER definition.

fz/accept.py calls a model "accepted" iff pan.c is non-empty.  That merges SPIN's
`accept` (exit 0) and `non_fatal` (exit != 0 + diagnostics on stdout) buckets.
This re-measures with all three buckets separated, and also verifies determinism
over the FULL sample rather than accept.py's hard-wired seeds=(1,2), n=40.
"""
import collections, concurrent.futures, hashlib, json, os, pathlib, shutil
import subprocess, sys, tempfile

# .parent.parent: `fz` lives in tools/fuzz2/, this script in tools/fuzz2/validation/.
# Inserting our own directory imported nothing and the script died on `import fz`.
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
from fz.build import generate
from fz.runner import scrubbed_env

ORACLE = sys.argv[1]
N = int(sys.argv[2]) if len(sys.argv) > 2 else 1000
SEEDS = [int(x) for x in (sys.argv[3] if len(sys.argv) > 3 else "1,2,3,4").split(",")]


def one(si):
    s, i = si
    g = generate(s, i)
    d = pathlib.Path(tempfile.mkdtemp(prefix="sacc-", dir="/dev/shm"))
    try:
        md = d / "model"; md.mkdir()
        m = md / "m.pml"; m.write_text(g.text)
        for rel, t in g.aux.items():
            (md / rel).write_text(t)
        w = d / "w"; w.mkdir()
        p = subprocess.run([ORACLE, "-a", str(m)], cwd=str(w), stdout=subprocess.PIPE,
                           stderr=subprocess.PIPE, env=scrubbed_env(), timeout=60, check=False)
        panc = w / "pan.c"
        has = panc.exists() and panc.stat().st_size > 0
        if not has:
            cls = "reject"
        elif p.returncode == 0:
            cls = "accept"
        else:
            cls = "non_fatal"
        first = ""
        if cls != "accept":
            for line in (p.stdout + p.stderr).decode("utf-8", "replace").splitlines():
                if "rror" in line or "arning" in line:
                    first = line.strip()[:110]; break
        return cls, first, g.case_id, hashlib.sha256(g.text.encode()).hexdigest()[:12]
    finally:
        shutil.rmtree(d, ignore_errors=True)


work = [(s, i) for s in SEEDS for i in range(N)]
cnt = collections.Counter()
msgs = collections.Counter()
hashes = {}
with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
    for cls, first, cid, h in pool.map(one, work):
        cnt[cls] += 1
        if first:
            msgs[first] += 1
        hashes[cid] = h
tot = sum(cnt.values())
print(f"total {tot}")
for k in ("accept", "non_fatal", "reject"):
    print(f"  {k:<10} {cnt[k]:>6}  ({cnt[k]/tot:.2%})")
print("  top non-accept messages:")
for m, n in msgs.most_common(12):
    print(f"    {n:>5}  {m}")
json.dump(hashes, open("/tmp/fz-hashes-%s.json" % os.environ.get("PYTHONHASHSEED", "x"), "w"))
print("wrote /tmp/fz-hashes-%s.json" % os.environ.get("PYTHONHASHSEED", "x"))
