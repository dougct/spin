# Found Divergences

Verified against `tools/oracle/spin-oracle -n1 -u200` with `cat -A`. These are
not added as tests because they currently fail in Rust.

## `enabled(pid)` outside never claim

```promela
proctype W() { skip }
init { int p; p = run W(); printf("en=%d\n", enabled(p)) }
```

Oracle:

```text
spin: Warning, using enabled() outside never claim
      en=1
2 processes created
```

Current Rust:

```text
      en=0
2 processes created
```

## `pc_value(pid)` outside never claim

```promela
proctype W() { skip }
init { int p; p = run W(); printf("pc=%d\n", pc_value(p)) }
```

Oracle:

```text
spin: Warning, using pc_value() outside never claim
      pc=2
2 processes created
```

Current Rust:

```text
      pc=0
2 processes created
```
