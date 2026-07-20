# Phase 8 inline-mtype-by-number (8.E15) review — adversarial correctness + faithfulness

Reviewer pass over the last two commits on `spin-rs-migration`:

- `b3876c9` [spin-rs] Phase 8 (Stage E): inline-substituted mtype args render by number (8.E15) — the logic.
- `2f9d099` [spin-rs] Phase 8: raise pan.t 53->54, pan.m 39->40 (inline mtype-by-number) — floor only.

Method: read C's `comwork`/`symbolic` (`Src/pangen3.c:266-445`), `sr_mesg`/`sr_buf`
(`Src/mesg.c:707-735`), `setmtype`/`ismtype`/`find_mtype_list` (`Src/sym.c:388-495`), and
the lexer's inline token-substitution path (`Src/spinlex.c:1806-1901`, the `check_name`
`ismtype` classification at `:1837` plus the `Inlining/ReDiRect` param block at `:1851`).
Then drove the frozen C oracle (`Src/spin -a`, Spin 6.5.2) on ~10 hand-built adversarial
models in `mktemp -d` sandboxes and byte-compared the settr `"txt"` render against the Rust
generator via a throwaway `spin-pangen` integration probe (since deleted). Ran the full
workspace suite (all green) and the corpus ratchet at the raised floors. Independent second
opinion from codex (`/usr/local/bin/codex`, `codex exec`) — REACHABLE, corroborated,
verdict recorded below. `Src/` verified clean; working tree clean; no stray files.

The change: the inline expander (`crates/spin-parser/src/inline.rs`) applies
`declassify_mtype_arg` to each actual argument as it enters the param map, converting a
**bare** top-level `Expr::Mtype(name)` to `Expr::Const(value_of(name))`. The pure mtype
numbering (`MtypeTable`/`MtypeList`) moved from spin-sym to spin-ast
(`crates/spin-ast/src/mtype.rs`, with a `from_program` builder); spin-sym `pub use`s the
type and builds its table via `from_program` (single source of truth). A parser unit test
locks the bare-arg vs body-literal distinction. The floor commit raises pan.t 53→54 and
pan.m 39→40 (abp closes both).

---

## Area 1 — Faithfulness of the declassification rule — VERDICT: MOSTLY FAITHFUL (one real gap: compound call-site args)

### The three baseline cases — all confirmed against the oracle

| case | model | oracle settr | Rust | verdict |
|---|---|---|---|---|
| (a) bare mtype arg through inline | `inline snd(x){ch!x} … snd(msg1)` | `"ch!3"` | `"ch!3"` | MATCH — by NUMBER |
| (b) literal mtype in inline body | `ch!msg0` (body/direct) | `"ch!msg0"` | `"ch!msg0"` | MATCH — by NAME |
| (c) direct (non-inline) send/recv | `ch!msg1; ch?msg0` | `"ch!msg1"`, `"ch?msg0"` | same | MATCH — by NAME |
| recv MATCH arg `ch?param` | `inline rcv(x){ch?x} … rcv(msg1)` | `"ch?3"` | `"ch?3"` | MATCH — by NUMBER |
| body compound use `ch!(x+0)` | `inline snd(x){ch!(x+0)} snd(msg1)` | `"ch!(3+0)"` | `"ch!(3+0)"` | MATCH — arg pre-declassified |
| assign RHS `g = x` | `inline snd(x){g=x} snd(msg1)` | `"g = 3"` | `"g = 3"` | MATCH |
| nested inline | `outer(msg1)→inner(x)→ch!y` | `"ch!1"` (msg1=1 in `{msg0,msg1}`) | `"ch!1"` | MATCH |

The core premise of the fix is correct and confirmed empirically: C's inline substitution
drops the `ismtyp` bit, so a mtype constant arriving through a substituted parameter renders
by NUMBER in `comwork`'s `CONST` case (`sr_mesg(fd, val, ismtyp=0, s)` → the `%d` branch of
`sr_buf`), while a literal mtype token elsewhere keeps `ismtyp=1` and renders by NAME. The
Rust reproduces this structurally by declassifying the arg (Mtype→Const) *before*
substitution, so the numeric value flows to *every* body use of the param — bare, compound
(`x+0`), or as an assignment RHS all render numerically, matching the oracle exactly.

### The real gap — an mtype nested inside a COMPOUND CALL-SITE arg (severity: LOW–MEDIUM, corpus-unreached)

`declassify_mtype_arg` only converts a **bare** top-level `Expr::Mtype`; a compound
argument (an mtype below the arg's root) is passed through untouched. The oracle declassifies
those too:

```
inline snd(x){ ch!x }
init: snd(msg1+0)
  oracle  pan.t:  trans[0][1] = settr(...,"ch!(3+0)", ...)   <-- NUMBER
  Rust    pan.t:  trans[0][1] = settr(...,"ch!(msg1+0)", ...) <-- NAME  (DIVERGENT)
```

Confirmed via the throwaway Rust probe (`ch!(msg1+0)`) side-by-side with the oracle
(`ch!(3+0)`). A second instance — a ternary call-site arg:

```
inline snd(x){ ch!x }
… snd((c -> msg1 : msg0))
  oracle  pan.t:  "ch!( (c) -> (1) : (2) )"     <-- both branches NUMBER
  Rust  (bare-only):  "ch!( (c) -> (msg1) : (msg0) )"   <-- both NAME  (DIVERGENT)
```

C's actual rule is broader than "bare arg": **any mtype token that arrives in the inline
body via a substituted actual loses its name for rendering**, regardless of how deeply it is
nested in the call-site argument expression. The Rust models a narrower rule ("declassify the
arg only if the whole arg is a single bare mtype"). Same class of escape positions (all
`comwork`-reachable, all confirmed reasoning, ternary confirmed by oracle): binary/unary
(`msg1+0`, `!msg1`, `msg1==msg0`), ternary/`Cond`, `run P(msg1+0)` args, receive `eval(...)`
args, array indices, `len`/probe varref indices, remote-label indices, priority expressions.

**Severity is LOW–MEDIUM because it is corpus-unreached.** The corpus has exactly one model
that both declares mtype and passes mtype args to inlines — `abp` — and every one of its
inline actuals is a *bare* mtype (`phase(msg1, ack1, ack0)`, `recv(msg1, ack1, msg0, ack0)`).
No corpus model passes a compound mtype argument. So the gap does not affect any current
corpus floor, but per the "port C's mechanism, not its output on today's corpus" pillar it is
a genuine faithfulness gap: a future model with `snd(msg1+0)` would silently diverge.

## Area 2 — The MtypeTable move to spin-ast — VERDICT: BYTE-IDENTICAL (no behavior change)

The pure numbering type moved verbatim from `spin-sym` to `spin-ast/src/mtype.rs`; spin-sym
`pub use`s it. `spin-sym::build` pass 1 changed from an inline `for unit … { mtypes.add(…) }`
loop to `table.mtypes = MtypeTable::from_program(prog)` — and `from_program` *is* exactly that
loop, in the same source order (`sym.c` pass-1 order). All `value_of`/`name_of`/`list_of`
bodies are the same code reached through the re-export, so type identity and behavior are
preserved:

- Multiple groups: `{a,b,c}` then `{d,e}` concatenate within `_unnamed_` → `[c,b,a,e,d]`
  (a=3, d=5), confirmed byte-exact against the oracle (`ch!3`, `ch!5`).
- Named groups: `mtype:named={p,q,r}` → `[r,q,p]` (q=2), confirmed (`ch!2`).
- Duplicate names / newest-first `value_of`: the spin-sym B4/B6 tests
  (`crates/spin-sym/src/lib.rs:593-661`, `tests/sym_public.rs`) all still pass through the
  re-exported type.
- The 255 `debug_assert` moved unchanged.

The only source-level difference is `UNNAMED` widened from `pub(crate)` (in spin-sym) to
`pub` (in spin-ast). This is **required** — spin-sym:221 (`mtype_list_of`) references
`MtypeTable::UNNAMED`, and a `pub(crate)` const in the *other* crate would be invisible. Not
gratuitous; correct.

**No observable change to executable mtype rendering.** The only executable-path consumer is
`putstmnt.rs:320` (`self.syms.mtypes.value_of(name)`), which reads the same `syms.mtypes`
table built the same way — unchanged. Full workspace suite green; corpus ratchet green.

## Area 3 — Value correctness — VERDICT: CORRECT

`value_of(name) as i64` into `Const` produces the exact oracle numbering. For abp
(`mtype = {msg0, msg1, ack0, ack1}`, reversed to `[ack1, ack0, msg1, msg0]`): ack1=1, ack0=2,
msg1=3, msg0=4 — matches the task's stated values and the golden pan.t/pan.m verbatim
(`receiver?3` for msg1, `sender!1` for ack1, `receiver?4` for msg0, `sender!2` for ack0). The
multi-group model (a=3, d=5, q=2) confirms cross-group concatenation and named-group scoping
of the numbering. All verified byte-for-byte.

## Area 4 — Corpus — VERDICT: abp CLOSED (t+m), NO REGRESSION

- **abp**: pan.t AND pan.m are byte-exact (the corpus ratchet at floors 54/40 is green; the
  golden `abp.pml/pan.t` settr comments and `abp.pml/pan.m` `//STATE` comments both render
  inline mtype args by number). Its executable pan.m body already numbered mtypes, so only the
  comment text changed — consistent with the commit message.
- **No other model regressed**: the corpus_gen ratchet fails on *any* per-file byte
  regression across all 78 models, and it is green. The MtypeTable move is byte-identical, so
  no mtype model shifted.
- **leader/leader0/leader_trait/snoopy spot-check**: literal (direct, non-inline) mtype
  sends still render by NAME (`out!one`, `out!two`, `out!winner`, `tobus0?CtoB`,
  `frombus1!BtoC`, `tobus0?done`) — untouched by the fix (they are not inline args). Part of
  the passing ratchet, so byte-exact.

## Area 5 — Simplicity / elegance / hacks — VERDICT: CLEAN (within its stated scope)

Declassify-at-map-build is the *right* place and a clean design: doing it once as the arg
enters the substitution map means every body use of the param (bare, compound, RHS) inherits
the numeric value — which is exactly why the body-compound case (`ch!(x+0)`) already matches.
It is NOT a hack: it mirrors C's post-substitution `ismtyp=0` node faithfully, and converting
`Expr::Mtype → Expr::Const(value)` is the correct semantic marker in this AST (the executable
value is identical; only the source/comment rendering differs, and after substitution C
renders numerically — codex independently confirmed no context keeps the name for a
substituted mtype). The MtypeTable-to-spin-ast move is a genuine de-duplication (one numbering
source shared by the symbol table and the expander), not a shortcut.

The only blemish is the **bare-only** scope (Area 1): the transformation is elegant but
applied at too shallow a depth. The faithful form is a *recursive* declassification of the
arg expression (convert every nested `Expr::Mtype`, recursing through `Bin/Un/Cond/Run/Recv`,
varref indices, and `RecvArg` inner exprs) — still applied only to inline actuals as they
enter the map, so direct literals and inline-body literals keep their names. This is a small,
low-risk change with no downside (an mtype anywhere in a substituted actual always renders
numerically in C).

## Area 6 — codex second opinion — REACHABLE, CORROBORATED

`codex exec` was given `comwork`/`symbolic`/`sr_buf`, the empirical oracle facts, and the
`declassify_mtype_arg` diff. It **corroborated** every point of this review with no divergence:

1. The bare-only declassification is "not faithful for compound call-site args" — C's rule is
   "any mtype token that enters the inline body through a substituted actual loses the ismtyp
   bit for comment rendering." It independently enumerated the same escape positions
   (Bin/Un/Cond, ternary, `run` args, `eval` recv args, assign RHS, array/varref/remote-label
   indices, priority exprs).
2. `Expr::Mtype → Expr::Const(value)` "is the right semantic marker … I do not see a context
   where C keeps the mtype name after it arrived via inline substitution."
3. Agreed on severity (real but corpus-unreached) and the fix: recursive declassification of
   each actual, scoped to inline actuals as they enter the param map. "Downside is low."

No gap found by codex that this review did not also find; no false positive.

---

## Summary verdicts

| Area | Verdict | Note |
|---|---|---|
| 1. Declassification rule | MOSTLY FAITHFUL | (a)/(b)/(c) + recv-match + body-compound + nested all byte-exact; **gap:** compound CALL-SITE arg (`snd(msg1+0)`, ternary arg) diverges — bare-only, C declassifies recursively |
| 2. MtypeTable move | BYTE-IDENTICAL | `from_program` = the old pass-1 loop; re-export preserves type; `UNNAMED` `pub` widening required; no executable change |
| 3. Value correctness | CORRECT | abp (msg0=4,msg1=3,ack0=2,ack1=1) + multi/named group all match oracle |
| 4. Corpus | CLOSED / NO REGRESSION | abp pan.t+pan.m byte-exact; ratchet green; leader/snoopy literals still by name |
| 5. Simplicity/hacks | CLEAN (in scope) | declassify-at-map-build is correct & elegant; Mtype→Const faithful; only the bare-only DEPTH is too shallow |
| 6. codex | REACHABLE / CORROBORATED | agrees on the gap, the fix, and the severity; no new findings |

## One real faithfulness gap; no hacks; no corpus regression

The fix is correct and honest for everything the corpus exercises (all bare mtype inline
args), and the design (declassify-at-map-build, Mtype→Const, shared spin-ast numbering) is
clean and faithful to C's mechanism. The single substantive finding is a **depth** gap: the
declassification is bare-only, but C declassifies an mtype nested anywhere inside a
substituted actual (`snd(msg1+0)` → `ch!(3+0)`, `snd((c->msg1:msg0))` → `ch!( (c)->(1):(2) )`).
Real, oracle-confirmed, corroborated by codex, but corpus-unreached today.

## Recommended follow-ups (no fix applied — review only)

1. (faithfulness — RECOMMENDED) Make `declassify_mtype_arg` **recursive**: walk the actual
   argument expression converting every `Expr::Mtype` → `Expr::Const(value_of)`, recursing
   through `Bin`/`Un`/`Cond`/`Run`/`Recv` children, `VarRef` indices, and `RecvArg::Eval`/
   inner exprs — still applied only to inline actuals as they enter the param map. This closes
   the `snd(msg1+0)` / ternary-arg gap and the whole escape class in one place. Low risk, no
   downside (a substituted mtype always renders numerically in C). Add oracle-verified tests
   for `snd(msg1+0)` (→ `ch!(3+0)`) and a ternary/`run` compound arg.
2. (coverage) The committed parser test locks bare-arg vs body-literal. Add a test asserting a
   compound call-site arg declassifies (currently the gap is silent) once follow-up 1 lands;
   until then, a documented `#[ignore]`/known-gap note would make the limitation explicit.
3. (doc, optional) Tighten the `declassify_mtype_arg` doc comment to state the *current* scope
   is bare-only and that C's actual rule is "any mtype in a substituted actual" — so the
   limitation is discoverable at the call site rather than only in this review.
