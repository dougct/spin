# fuzz2/validation — ad-hoc differential scratch tools

**Not part of the harness.** `tools/fuzz2/run.sh` never calls anything in here, and nothing in
here is run by `run-tests.sh`. These are the hand tools written during the independent audit of
fuzz2 (`plans/FUZZ-V2-VALIDATION.md`); they are kept because triaging a fuzz2 finding by hand
almost always starts with one of them.

| Script | What it does |
|---|---|
| `dif.sh <tag> <model> [args…]` | Runs the oracle and the port side by side in two scratch dirs under `/tmp/dif-<tag>` and diffs **everything** — stdout, stderr, exit code and the whole CWD tree. `@M@` in the args is replaced by the absolute model path. |
| `matrix.sh <model>…` | Fileset/exit/stdout/stderr comparison across the seven artifact-writing modes (`-Z -a -d -C "-C -g" -I -pp`). The quickest way to see a G10-class fileset divergence. |
| `strict_accept.py` | Re-measures `accept`'s oracle-acceptance rate as **exit 0** rather than `accept.py:68`'s *"pan.c non-empty"*. This is where the 99.45 % figure comes from. |
| `triage.py` | Groups a findings directory by root-cause signature. |

Both shell scripts locate the repo from their own path, so they work from any checkout or
worktree. Override the port with `FUZZ2_PORT=…`; the oracle is always
`tools/oracle/spin-oracle`, which is **tracked in git and must never be modified**.

Never run either of them with the CWD inside the repo — `-a`/`-Z`/`-C`/`-I` write `pan.*`,
`pan.pre` and `_spin_nvr.tmp` into the CWD. They already `cd` into `/tmp` scratch dirs for the
runs themselves; the caveat is about anything you do around them.
