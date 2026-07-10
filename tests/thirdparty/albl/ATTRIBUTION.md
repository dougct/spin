# Third-party Promela models — attribution

These 35 models are the **HSF-SPIN** benchmark set, obtained from
<https://www.imm.dtu.dk/~albl/promela-models.zip>. Per the bundled `README`, most
were taken from the Freiburg Promela models database
(`http://www.informatik.uni-freiburg.de/~lafuente/models/models.html`); some were
modified to seed errors. Many are parametrized via cpp `-DN=`/`-DM=` (see
`manifest.tsv` for the defines used per model).

They are included here **only as differential test inputs** — the C oracle
(`Src/spin` / `tools/oracle/spin-oracle`, Spin 6.5.2) is the source of truth, and
each model's `spin -a` output is compared byte-for-byte against the Rust port
(`tools/oracle/thirdparty_diff.sh`, `crates/spin-pangen/tests/thirdparty_gen.rs`).
Original authors retain all rights; see the bundled `README`.
