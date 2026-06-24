# Found divergences (spin-rs port vs C oracle)

Cases where `spin_sim::simulate` (or another port component) diverges from the
frozen C oracle (`tools/oracle/spin-oracle`). These are recorded for maintainer
follow-up — per the test-suite constraints, no failing/red test is committed for
them. Each entry has the minimal model, the oracle output, and the port output.

---

## D1: `printf("%c", v)` emits UTF-8 bytes for values >= 128 (should emit the raw byte)

**Component:** `spin_sim` printf `%c` handling.

**Summary:** For a character value `v` in the range 128..=255, the C oracle writes
the single raw byte `v` (matching C `putchar`), but the port writes the UTF-8
encoding of the Unicode scalar `U+00vv` — i.e. two bytes `0xC2/0xC3 0x..`. Values
0..=127 are identical between the two. This is almost certainly a
`char`-as-`char` / `String::push` vs raw-byte-write issue in the printf renderer.

**Minimal repro:**

```promela
init { printf("%c\n", 200) }
```

**Oracle (`spin -n1 -u200`), hex of stdout:**

```
20 20 20 20 20 20 c8 0a 31 ...     # "      " then byte 0xC8 then "\n1 process created\n"
```

i.e. the character byte is the single byte `0xC8` (200).

**Port (`spin_sim::simulate`), hex of stdout:**

```
20 20 20 20 20 20 c3 88 0a 31 ...  # "      " then bytes 0xC3 0x88 then "\n..."
```

i.e. the character is rendered as the two UTF-8 bytes `0xC3 0x88` (U+00C8).

**Verified across values** 128, 144, 200, 255:

| value | oracle byte(s) | port byte(s) |
|-------|----------------|--------------|
| 128   | `80`           | `c2 80`      |
| 144   | `90`           | `c2 90`      |
| 200   | `c8`           | `c3 88`      |
| 255   | `ff`           | `c3 bf`      |

**Suggested fix direction:** render `%c` by writing the raw `u8` byte (e.g. push
`val as u8` into a `Vec<u8>` / write a single byte), not by constructing a Rust
`char` (`char::from_u32`) and pushing it to a `String`, which UTF-8-encodes it.

**Note:** the model-level fuzzer (`tools/oracle/sim_fuzz.sh`) constrains `%c`
arguments to printable ASCII (33..=126) so this single known bug does not mask
other divergences; widening that range reproduces this divergence en masse.

---

## D2: `%x` / `%o` of a negative integer print 64-bit-wide (should be 32-bit)

**Component:** `spin_sim` printf `%x` / `%o` (and any unsigned hex/octal render)
for negative operands.

**Summary:** For a negative integer value, the C oracle formats `%x`/`%o` using a
32-bit `unsigned` view (C `int` is 32-bit), so e.g. `-14` prints as `fffffff2`
(8 hex digits). The port prints `fffffffffffffff2` (16 hex digits) — a 64-bit
view — so it appears to widen the value to `i64`/`u64` before formatting. `%u`
and `%d` are correct (`%u` of `-14` is `4294967282`, matching).

**Minimal repro:**

```promela
init { int v = -14; printf("%x\n", v) }
```

| spec | oracle              | port                        |
|------|---------------------|-----------------------------|
| `%x` | `fffffff2`          | `fffffffffffffff2`          |
| `%o` | `37777777762`       | `1777777777777777777762`    |
| `%u` | `4294967282`        | `4294967282` (matches)      |
| `%d` | `-14`               | `-14` (matches)             |

**Suggested fix direction:** mask the value to 32 bits (`v as u32`) before
formatting `%x`/`%o`, matching C's `%x`/`%o` on a 32-bit `int`.

---

## D3: depth-limit dump after a channel receive: wrong parked `(state N)` / line and an extra step

**Component:** `spin_sim` step accounting / "current element" tracking, around a
channel receive (`ch?rv`) that precedes a long-running loop.

**Summary:** When a channel receive executes before an unbounded loop that hits
the `-u200` depth limit, the port (a) runs **one more** loop iteration than the
oracle before stopping, and (b) reports a **different** parked element in the
`#processes` dump — both the source line and the `(state N)` number differ. The
warning-line count and final variable value differ by one as a result. Without
the preceding `ch?rv` the dumps agree, so the receive is the trigger (it appears
to be counted/positioned differently in the flow walk).

**Minimal repro:**

```promela
bit g0;
chan ch = [1] of { byte };
init {
  ch!22;
  byte rv;
  ch?rv;
  do
  :: g0 < 4 -> g0++
  :: else -> break
  od
}
```

**Oracle (`spin -n1 -u200`), tail:**

```
... (32 "value (2->0 (1)) truncated" warnings) ...
-------------
depth-limit (-u200 steps) reached
#processes: 1
		g0 = 1
		queue 1 (ch):
200:	proc  0 (:init::1) m.pml:8 (state 5)
1 process created
```

**Port (`spin_sim::simulate`), tail:**

```
... (33 "value (2->0 (1)) truncated" warnings) ...
-------------
depth-limit (-u200 steps) reached
#processes: 1
		g0 = 0
		queue 1 (ch):
200:	proc  0 (:init::1) m.pml:11 (state 8)
1 process created
```

Differences: 33 vs 32 warnings; `g0 = 0` vs `g0 = 1`; parked at
`m.pml:11 (state 8)` vs `m.pml:8 (state 5)`.

**Note:** the same shape surfaces from the channel-drain `do`-loop the fuzzer
emits when it precedes a wrapping `bit`/`byte` counting loop; this minimal model
isolates it to a single `ch?rv` + loop.

---

## D4: missing "dubious use of 'else' combined with i/o" diagnostic

**Component:** `spin_parser` / semantic checks (the warning is emitted at
parse/precompile time in C, `spin.y`).

**Summary:** When an `if`/`do` option mixes an `else` guard with an i/o guard
(a channel send/receive or poll like `c?v`, `nfull(c)`) in the same selection,
the C oracle prints a `dubious use of 'else' combined with i/o` diagnostic. The
port omits this warning entirely; the simulation result is otherwise identical.

**Minimal repro:**

```promela
chan c = [2] of { byte };
init {
  byte v;
  if :: c?v -> printf("got %d\n", v) :: else -> printf("none\n") fi
}
```

**Oracle (`spin -n1 -u200`):**

```
spin: t.pml:5, Error: dubious use of 'else' combined with i/o,	saw ''}' = 125'
      none
1 process created
```

**Port (`spin_sim::simulate`):**

```
      none
1 process created
```

The port is missing the leading `spin: ...: dubious use of 'else' combined with
i/o, ...` line. (The trailing `saw ''}' = 125'` text comes from C's lookahead
token at the point of the check.)

**Suggested fix direction:** port the `else`-with-i/o check from `spin.y` (the
`any_undo` / `Strict`-adjacent diagnostic that fires when a selection option list
contains both an `else` and a channel-op guard).
