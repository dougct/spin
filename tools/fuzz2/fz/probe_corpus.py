"""Phase 0 -- the static feature-probe corpus (FUZZ-V2-PLAN Sec 10 Phase 0).

One minimal model per `NONE`/`THIN` row of the plan's Sec 3 coverage map.  This is a
permanent *grammar-coverage floor*: it is independent of any fuzzer, it doubles as
the acceptance test for the typed IR ("the IR must be able to express every probe"),
and it turns Sec 3's tables from analysis into an executable checklist.

WHY ONE MODULE INSTEAD OF ~130 `.pml` FILES: the driver feeds model *text* to
`runner.Invocation`, never a path, so files on disk are not needed for the run --
and `run.sh --materialize DIR` writes them out as `.pml` for hand repro whenever you
want them.  Keeping the source of truth in one reviewable file also keeps `expect`,
the Sec 3 row, and the model text adjacent, which is what makes a stale probe
visible.

`expect` is checked against the ORACLE's actual behaviour on every run:

    accept    oracle exit 0 and a non-empty pan.c
    nonfatal  oracle exit != 0 but a non-empty pan.c  (SPIN's `non_fatal()`)
    reject    oracle wrote no pan.c                   (SPIN's `fatal()` / syntax error)

A probe whose oracle behaviour drifts away from its declared `expect` is reported as
`PROBE-STALE` and fails the probe run.  That is the check that would have caught
fuzz_v2's F4 (a regex that never fired, silently producing structurally-doomed
models); a probe that has quietly become a no-op must not read as coverage.
"""

from __future__ import annotations

import dataclasses


@dataclasses.dataclass(frozen=True)
class Probe:
    name: str
    section: str  # the plan's Sec 3 row
    expect: str  # accept | nonfatal | reject
    desc: str
    text: str
    aux: tuple[tuple[str, str], ...] = ()  # files placed next to the model
    # A probe may be restricted to a lane subset (e.g. -Z-only preprocessor probes).
    lanes: tuple[str, ...] = ()

    @property
    def aux_files(self) -> dict[str, str]:
        return dict(self.aux)


_P: list[Probe] = []


def _p(name, section, expect, desc, text, aux=(), lanes=()):
    _P.append(Probe(name, section, expect, desc, text.lstrip("\n"), tuple(aux), tuple(lanes)))


# ===========================================================================
# Sec 3.1 -- unit (top level)
# ===========================================================================

_p("u01_active_name_count", "3.1", "accept", "active [NAME] proctype (const-var count)", """
byte n = 3;
active [n] proctype P() { skip }
""")

_p("u02_dproctype", "3.1", "accept", "D_proctype (plan Appendix A p07)", """
byte g;
D_proctype W() { g = 1; g = g + 1 }
init { run W() }
""")

_p("u03_proctype_priority", "3.1", "accept", "priority N on a proctype header", """
proctype P() priority 3 { skip }
init { run P() }
""")

_p("u04_provided_expr", "3.1", "accept", "provided(expr) with a compound expression", """
byte g;
active proctype P() provided (g < 5 && g >= 0) { g++ }
""")

_p("u05_init_priority", "3.1", "accept", "init + priority", """
byte g;
init priority 2 { g = 1 }
""")

_p("u06_never_plain", "3.1", "accept", "never {} with a do-loop body", """
byte x;
active proctype P() { x = 1; x = 2 }
never {
  do
  :: x < 3
  :: x >= 3 -> break
  od
}
""")

_p("u07_never_named", "3.1", "accept", "never with a NAME (optname)", """
byte x;
active proctype P() { x = 1 }
never nvr {
  do
  :: x == 0
  od
}
""")

_p("u08_ltl_unnamed", "3.1", "accept", "unnamed ltl {} -> _ltl_0", """
byte x;
active proctype P() { x = 1 }
ltl { [] (x < 2) }
""")

_p("u09_trace_body", "3.1", "accept", "trace {} with two options", """
chan q = [2] of { byte };
active proctype P() { q!1; q?_ }
trace {
  do
  :: q!1
  :: q?_
  od
}
""")

_p("u10_notrace_body", "3.1", "accept", "notrace {}", """
chan q = [2] of { byte };
active proctype P() { q!1; q?_ }
notrace {
  do
  :: q?_
  od
}
""")

_p("u11_typedef_nested", "3.1", "accept", "typedef nesting: struct field + scalar array field", """
typedef Inner { byte a; byte b[2] };
typedef Outer { Inner i; byte c };
Outer o;
active proctype P() { o.i.a = 1; o.i.b[1] = 2; o.c = 3 }
""")

_p("u12_inline_basic", "3.1", "accept", "inline definition + two calls", """
byte g;
inline bump(v) { v = v + 1 }
active proctype P() { bump(g); bump(g) }
""")

_p("u13_inline_rvalue_return", "3.1", "accept", "inline as an rvalue + return", """
byte g;
inline pick(a) { a = 7; return a }
active proctype P() { byte t; t = pick(g); printf("%d\\n", t) }
""")

_p("u14_ccode_toplevel", "3.1", "accept", "top-level c_code {} plus a c_code statement", """
c_code { int fuzz2_top = 1; };
byte g;
active proctype P() { g = 1; c_code { fuzz2_top = 2; } }
""")

_p("u15_cdecl", "3.1", "accept", "c_decl {}", """
c_decl { extern int fuzz2_ext; };
byte g;
active proctype P() { g = 1 }
""")

_p("u16_cstate2", "3.1", "accept", "c_state STRING STRING", """
c_state "int fuzz2_s" "Global";
byte g;
active proctype P() { g = 1 }
""")

_p("u17_cstate3", "3.1", "accept", "c_state STRING STRING STRING (with initialiser)", """
c_state "int fuzz2_s" "Global" "0";
byte g;
active proctype P() { g = 1 }
""")

_p("u18_ctrack2", "3.1", "accept", "c_track STRING STRING", """
c_code { int fuzz2_v; };
c_track "&fuzz2_v" "sizeof(int)";
byte g;
active proctype P() { g = 1 }
""")

_p("u19_ctrack3", "3.1", "accept", "c_track STRING STRING STRING (UnMatched)", """
c_code { int fuzz2_v; };
c_track "&fuzz2_v" "sizeof(int)" "UnMatched";
byte g;
active proctype P() { g = 1 }
""")

_p("u20_toplevel_semi", "3.1", "accept", "top-level ';' as a unit", """
byte g;
;
active proctype P() { g = 1 }
;
""")

_p("u21_run_outside_init", "3.1", "accept", "run from a non-init proctype", """
byte g;
proctype Q() { g = 1 }
active proctype P() { run Q(); run Q() }
""")

_p("u22_inline_nested_calls", "3.1", "accept", "inline calling an inline, two levels", """
byte g;
inline inner(x) { x = x + 1 }
inline outer(y) { inner(y); inner(y) }
active proctype P() { outer(g) }
""")

_p("u23_inline_no_args", "3.1", "accept", "inline with an empty formal list", """
byte g;
inline tick() { g++ }
active proctype P() { tick(); tick() }
""")

_p("u24_cexpr_guard", "3.1", "accept", "c_expr {} used as a guard", """
byte g;
active proctype P() {
  if
  :: c_expr { now.g < 3 } -> g = 1
  :: else -> g = 2
  fi
}
""")

# ===========================================================================
# Sec 3.2 -- declarations
# ===========================================================================

_p("d01_pid_type", "3.2", "accept", "the `pid` type (alias of byte)", """
pid who;
active proctype P() { who = _pid }
""")

_p("d02_unsigned_bitfield", "3.2", "accept", "unsigned N : k bitfield", """
unsigned u : 3;
unsigned v : 1 = 1;
active proctype P() { u = 5; v = 0 }
""")

_p("d03_mtype_named", "3.2", "accept", "named mtype lists only (plan Appendix A p08)", """
mtype:Colour = { red, green, blue };
mtype:Fruit  = { apple, pear };
mtype:Colour c = red;
mtype:Fruit  f = pear;
active proctype P() { c = blue; f = apple; printm(c) }
""")

_p("d04_mtype_two_unnamed", "3.2", "accept", "two unnamed mtype lists (appended)", """
mtype = { a1, a2 };
mtype = { b1, b2 };
mtype m;
active proctype P() { m = a1; m = b2; printm(m) }
""")

_p("d05_mtype_trailing_comma", "3.2", "accept", "mtype list with a trailing comma (nlst:1018)", """
mtype = { one, two, three, };
mtype m;
active proctype P() { m = two }
""")

_p("d06_array_name_bound", "3.2", "accept", "T n[NAME] -- const-var array bound (warning path)", """
byte k = 4;
byte a[k];
active proctype P() { a[0] = 1 }
""")

_p("d07_chan_of_chan", "3.2", "accept", "chan carrying a chan", """
chan inner = [1] of { byte };
chan outer = [1] of { chan };
active proctype P() { chan c; outer!inner; outer?c; c!3 }
""")

_p("d08_chan_of_struct", "3.2", "accept", "chan carrying a typedef'd struct", """
typedef Pair { byte a; byte b };
chan q = [2] of { Pair };
active proctype P() { Pair p; p.a = 1; q!p; q?p }
""")

_p("d09_hidden", "3.2", "accept", "hidden global", """
hidden byte h;
active proctype P() { h = 1 }
""")

_p("d10_show", "3.2", "accept", "show global", """
show byte s;
active proctype P() { s = 1 }
""")

_p("d11_local", "3.2", "accept", "`local` visibility keyword", """
local byte l;
active proctype P() { l = 1 }
""")

_p("d12_xr_xs", "3.2", "accept", "xr / xs channel assertions", """
chan q = [3] of { byte };
active proctype P() {
  byte v;
  xr q; xs q;
  q!1; q?v
}
""")

_p("d13_labelled_xu", "3.2", "reject", "NAME : XU -- fatal 'label preceding xr/xs claim' (step:376)", """
chan q = [3] of { byte };
active proctype P() {
  byte v;
  Lx: xr q;
  q!1; q?v
}
""")

_p("d14_labelled_decl", "3.2", "reject", "NAME : one_decl -- fatal 'label preceding declaration' (step:374)", """
active proctype P() {
  Ld: byte v;
  v = 1
}
""")

_p("d15_array_init_list", "3.2", "accept", "array = {c,c,c} initialiser", """
byte a[3] = { 1, 2, 3 };
active proctype P() { a[2] = a[0] }
""")

_p("d16_rendezvous", "3.2", "accept", "rendezvous chan [0]", """
chan r = [0] of { byte };
active proctype S() { r!7 }
active proctype R() { byte v; r?v }
""")

_p("d17_bit_bool", "3.2", "accept", "bit and bool", """
bit b1 = 1;
bool b2 = true;
active proctype P() { b1 = 0; b2 = false }
""")

_p("d18_short_int", "3.2", "accept", "short and int with negative initialisers", """
short s = -3;
int i = -70000;
active proctype P() { s = s - 1; i = i + 1 }
""")

_p("d19_const_expr_array_bound", "3.2", "accept", "const_expr arithmetic in an array bound", """
byte a[2 + 3];
byte b[(2 * 3) - 1];
active proctype P() { a[4] = 1; b[4] = 2 }
""")

_p("d20_multi_decl_one_line", "3.2", "accept", "several ivars in one declaration", """
byte a, b = 2, c[2], d = 3;
active proctype P() { a = b; c[1] = d }
""")

_p("d21_chan_array", "3.2", "accept", "array of channels", """
chan qs[2] = [1] of { byte };
active proctype P() { qs[0]!1; qs[1]!2 }
""")

_p("d22_typedef_chan_field", "3.2", "accept", "chan-typed field inside a typedef", """
typedef Box { chan c = [1] of { byte }; byte n };
Box bx;
active proctype P() { bx.n = 1; bx.c!2 }
""")

_p("d23_struct_array", "3.2", "accept", "array of structs", """
typedef Pt { byte x; byte y };
Pt ps[2];
active proctype P() { ps[0].x = 1; ps[1].y = 2 }
""")

_p("d24_unsigned_wide", "3.2", "reject", "unsigned width-field too large (two non_fatals, no pan.c)", """
unsigned w : 99;
active proctype P() { w = 1 }
""")

# ===========================================================================
# Sec 3.3 -- statements
# ===========================================================================

_p("s01_incr_decr", "3.3", "accept", "v++ / v--", """
byte g;
active proctype P() { g++; g--; g++ }
""")

_p("s02_priority_builtins", "3.3", "accept", "set_priority / get_priority", """
byte g;
active proctype P() { set_priority(_pid, 3); g = get_priority(_pid) }
""")

_p("s03_printf_conversions", "3.3", "accept", "printf %c %x %o %u %d %% %e", """
active proctype P() {
  byte b = 65;
  printf("%c|%x|%o|%u|%d|%%|%e\\n", b, b, b, b, b, b)
}
""")

_p("s04_printm_const", "3.3", "accept", "printm(CONST) and printm(varref)", """
mtype = { red, green };
mtype m = red;
active proctype P() { printm(m); printm(green) }
""")

_p("s05_random_recv", "3.3", "accept", "ch ?? args (random receive)", """
chan q = [3] of { byte };
active proctype P() { byte v; q!1; q!2; q??v }
""")

_p("s06_fifo_poll", "3.3", "accept", "ch ? <args> (fifo poll)", """
chan q = [3] of { byte };
active proctype P() { byte v; q!1; q?<v>; q?v }
""")

_p("s07_rrcv_poll", "3.3", "accept", "ch ?? <args> (random poll)", """
chan q = [3] of { byte };
active proctype P() { byte v; q!1; q??<v>; q?v }
""")

_p("s08_sidefree_poll", "3.3", "accept", "ch ? [args] (side-effect-free poll)", """
chan q = [3] of { byte };
active proctype P() {
  byte v;
  q!1;
  if
  :: q?[v] -> q?v
  :: empty(q) -> skip
  fi
}
""")

_p("s09_rsidefree_poll", "3.3", "accept", "ch ?? [args] (side-effect-free random poll)", """
chan q = [3] of { byte };
active proctype P() {
  byte v;
  q!1;
  if
  :: q??[v] -> q??v
  :: empty(q) -> skip
  fi
}
""")

_p("s10_sorted_send", "3.3", "accept", "ch !! args (sorted send)", """
chan q = [3] of { byte };
active proctype P() { byte v; q!!3; q!!1; q!!2; q?v }
""")

_p("s11_xr_poll_sorted", "3.3", "accept", "xr/xs + !! + both poll forms (plan Appendix A p03)", """
chan q = [3] of { byte };
active proctype P() {
  byte v;
  xr q; xs q;
  q!!3; q!!1; q!!2;
  if
  :: q?[v] -> q?v
  :: q??[v] -> q??v
  :: empty(q) -> skip
  fi
}
""")

_p("s12_dontcare_recv", "3.3", "accept", "_ as a receive argument", """
chan q = [2] of { byte, byte };
active proctype P() { byte v; q!1,2; q?_,v }
""")

_p("s13_eval_recv", "3.3", "accept", "eval(e) receive argument", """
chan q = [2] of { byte };
active proctype P() { byte v = 1; q!1; q?eval(v) }
""")

_p("s14_neg_const_recv", "3.3", "accept", "- CONST as a receive argument", """
chan q = [2] of { short };
active proctype P() { q!-1; q?-1 }
""")

_p("s15_paren_rargs", "3.3", "accept", "parenthesised rargs: q?(a,b) and q?a(b)", """
chan q = [2] of { byte, byte };
active proctype P() { byte a, b; q!1,2; q?(a,b); q!3,4; q?a(b) }
""")

_p("s16_margs_expr_paren", "3.3", "accept", "margs expr(arg) send form", """
chan q = [2] of { byte, byte };
active proctype P() { byte a, b; q!1(2); q?a,b }
""")

_p("s17_goto_fwd_back", "3.3", "accept", "goto forward and a back-edge", """
byte g;
active proctype P() {
  goto fwd;
back:
  g = 2;
  goto done;
fwd:
  g = 1;
  goto back;
done:
  skip
}
""")

_p("s18_bare_label", "3.3", "accept", "bare `L:` (implicit skip)", """
byte g;
active proctype P() {
  g = 1;
L:
  g = 2
}
""")

_p("s19_accept_label", "3.3", "accept", "accept_ label", """
byte g;
active proctype P() {
  do
  :: accept_here: g++
  od
}
""")

_p("s20_end_label", "3.3", "accept", "end_ label", """
byte g;
active proctype P() {
  g = 1;
end_ok:
  skip
}
""")

_p("s21_progress_label", "3.3", "accept", "progress_ label", """
byte g;
active proctype P() {
  do
  :: progress_step: g++
  od
}
""")

_p("s22_unless", "3.3", "accept", "stmnt unless stmnt", """
byte g;
active proctype P() {
  { g = 1; g = 2 } unless { g > 0 -> g = 3 }
}
""")

_p("s23_unless_do", "3.3", "accept", "do-loop as the normal part of an unless", """
byte g;
active proctype P() {
  do
  :: g < 3 -> g++
  :: else -> break
  od unless { g == 2 -> g = 9 }
}
""")

_p("s24_for_range", "3.3", "accept", "for (v : lo .. hi)", """
byte g;
active proctype P() { byte i; for (i : 1 .. 3) { g = g + i } }
""")

_p("s25_for_in_array", "3.3", "accept", "for (v in arr)", """
byte a[3];
active proctype P() { byte i; for (i in a) { a[i] = i } }
""")

_p("s26_for_post_semi", "3.3", "accept", "for_post with a leading ';' (for_post:585)", """
byte g;
active proctype P() { byte i; for (i : 1 .. 2) ; { g = g + i } }
""")

_p("s27_select", "3.3", "accept", "select (v : lo .. hi)", """
active proctype P() { byte i; select (i : 1 .. 4); printf("%d\\n", i) }
""")

_p("s28_timeout", "3.3", "accept", "timeout", """
chan q = [1] of { byte };
active proctype P() {
  byte v;
  do
  :: q?v
  :: timeout -> break
  od
}
""")

_p("s29_arrow_separators", "3.3", "accept", "'->' used as a statement separator throughout", """
byte g;
active proctype P() { g = 1 -> g = 2 -> g = 3 }
""")

_p("s30_dstep", "3.3", "accept", "d_step with an if inside", """
byte g;
active proctype P() {
  d_step {
    g = 1;
    if
    :: g == 1 -> g = 2
    :: else -> g = 3
    fi
  }
}
""")

_p("s31_atomic_nested", "3.3", "accept", "atomic containing a d_step containing a block", """
byte g;
active proctype P() {
  atomic { g = 1; d_step { g = 2; { g = 3 } } }
}
""")

_p("s32_bare_block", "3.3", "accept", "bare { } block as a statement", """
byte g;
active proctype P() { { g = 1; g = 2 }; g = 3 }
""")

_p("s33_break_nested", "3.3", "accept", "break in a nested do inside an if", """
byte g;
active proctype P() {
  do
  :: g < 5 ->
     if
     :: g == 3 -> break
     :: else -> g++
     fi
  :: else -> break
  od
}
""")

_p("s34_assert_forms", "3.3", "accept", "assert over several expression shapes", """
byte g = 1;
active proctype P() {
  assert(g == 1);
  assert(g);
  assert(!(g > 5) && (g < 5 || g == 1))
}
""")

_p("s35_ccode_stmt", "3.3", "accept", "c_code {} as a statement", """
byte g;
active proctype P() { g = 1; c_code { now.g = 2; }; g = g + 1 }
""")

_p("s36_printf_escapes", "3.3", "accept", "printf escapes and a literal-only format", """
active proctype P() { printf("tab\\there\\nquote\\"q\\" back\\\\slash\\n") }
""")

_p("s37_labelled_block", "3.3", "accept", "a label on a block and on an atomic", """
byte g;
active proctype P() {
  L1: { g = 1; g = 2 };
  L2: atomic { g = 3 }
}
""")

_p("s38_if_no_else_deadlock", "3.3", "accept", "if with only guards (blocking)", """
byte g;
active proctype P() {
  if
  :: g == 0 -> g = 1
  :: g == 1 -> g = 2
  fi
}
""")

_p("s39_nested_unless_atomic", "3.3", "accept", "unless whose escape is an atomic", """
byte g;
active proctype P() {
  { g = 1 } unless atomic { g == 0 -> g = 5 }
}
""")

_p("s40_skip_true_false", "3.3", "accept", "skip / true / false as statements", """
byte g;
active proctype P() {
  skip;
  true;
  if
  :: false -> g = 1
  :: true  -> g = 2
  fi
}
""")

# ===========================================================================
# Sec 3.4 -- expressions
# ===========================================================================

_p("e01_div_mod", "3.4", "accept", "/ and % operators", """
byte g = 7;
active proctype P() { g = g / 2; g = g % 3 }
""")

_p("e02_bitnot", "3.4", "accept", "~ (bitwise complement)", """
byte g = 1;
active proctype P() { g = ~g }
""")

_p("e03_shifts", "3.4", "accept", "<< and >>", """
byte g = 1;
active proctype P() { g = g << 2; g = g >> 1 }
""")

_p("e04_unary_minus", "3.4", "accept", "unary minus", """
short g = 1;
active proctype P() { g = -g; g = -(g + 2) }
""")

_p("e05_logical_not", "3.4", "accept", "! as logical negation in an expression", """
byte g = 1;
bool b;
active proctype P() { b = !g; b = !(g > 2) }
""")

_p("e06_ternary", "3.4", "accept", "ternary (c -> a : b)", """
byte g = 1;
byte h;
active proctype P() { h = (g > 0 -> 10 : 20) }
""")

_p("e07_run_as_expr", "3.4", "accept", "run used as an expression value", """
byte g;
proctype Q() { g = 1 }
active proctype P() { byte p; p = run Q(); assert(p >= 0) }
""")

_p("e08_run_priority", "3.4", "accept", "run ... priority N", """
byte g;
proctype Q() { g = 1 }
active proctype P() { run Q() priority 2 }
""")

_p("e09_len", "3.4", "accept", "len(ch)", """
chan q = [3] of { byte };
active proctype P() { byte n; q!1; n = len(q) }
""")

_p("e10_enabled", "3.4", "accept", "enabled(e) inside a never claim", """
byte x;
active proctype P() { x = 1 }
never {
  do
  :: enabled(0) -> break
  :: !enabled(0)
  od
}
""")

_p("e11_pc_value", "3.4", "accept", "pc_value(e) inside a never claim", """
byte x;
active proctype P() { x = 1; x = 2 }
never {
  do
  :: pc_value(0) < 3
  :: pc_value(0) >= 3 -> break
  od
}
""")

_p("e12_np_", "3.4", "accept", "np_ inside a never claim", """
byte x;
active proctype P() { x = 1 }
never {
  do
  :: np_
  :: !np_ -> break
  od
}
""")

_p("e13_remote_label_noidx", "3.4", "accept", "P@L with no index", """
byte g;
proctype Q() { L: g = 1 }
active proctype P() { run Q(); (Q@L) -> g = 2 }
""")

_p("e14_remote_var_noidx", "3.4", "accept", "P:v with no index", """
byte g;
proctype Q() { byte v = 3; L: v = 4 }
active proctype P() { run Q(); g = Q:v }
""")

_p("e15_remote_indexed", "3.4", "accept", "P[e]@L and P[e]:v", """
byte g;
proctype Q() { byte v; L: v = 1 }
active proctype P() { run Q(); (Q[0]@L) -> g = Q[0]:v }
""")

_p("e16_cexpr_value", "3.4", "accept", "c_expr {} used as a value", """
byte g;
active proctype P() { g = c_expr { 1 + 1 } }
""")

_p("e17_probes", "3.4", "accept", "full/nfull/empty/nempty", """
chan q = [2] of { byte };
active proctype P() {
  if
  :: full(q) -> skip
  :: nfull(q) -> q!1
  fi;
  if
  :: empty(q) -> skip
  :: nempty(q) -> q?_
  fi
}
""")

_p("e18_expr_probe_and_or", "3.4", "accept", "Expr AND/OR over channel probes", """
chan q = [2] of { byte };
chan r = [2] of { byte };
active proctype P() {
  if
  :: nfull(q) && nfull(r) -> q!1
  :: empty(q) || empty(r) -> skip
  fi
}
""")

_p("e19_char_literal", "3.4", "accept", "char literals", """
byte c = 'A';
active proctype P() { c = 'z'; printf("%c\\n", c) }
""")

_p("e20_pid", "3.4", "accept", "_pid", """
byte g;
active proctype P() { g = _pid }
""")

_p("e21_nr_pr", "3.4", "accept", "_nr_pr", """
byte g;
active proctype P() { g = _nr_pr }
""")

_p("e22_last", "3.4", "accept", "_last", """
byte g;
active proctype P() { g = 1 }
never { do :: _last == 0 :: _last != 0 -> break od }
""")

_p("e23_priority_var", "3.4", "accept", "_priority", """
byte g;
active proctype P() { g = _priority }
""")

_p("e24_underscore_write", "3.4", "accept", "_ as a write-only global", """
active proctype P() { _ = 42 }
""")

_p("e25_const_expr_active", "3.4", "accept", "const_expr arithmetic in active[...]", """
active [1 + 1] proctype P() { skip }
""")

_p("e26_bitwise", "3.4", "accept", "& ^ | over variables", """
byte g = 6;
active proctype P() { g = g & 3; g = g ^ 1; g = g | 8 }
""")

_p("e27_and_or_not_model", "3.4", "accept", "&& || ! in a model (not just in LTL)", """
byte a = 1, b = 0;
bool r;
active proctype P() { r = (a && b) || !(a || b) }
""")

_p("e28_comparisons", "3.4", "accept", "all six comparison operators", """
byte a = 1, b = 2;
bool r;
active proctype P() { r = a < b; r = a > b; r = a <= b; r = a >= b; r = a == b; r = a != b }
""")

_p("e29_deep_paren", "3.4", "accept", "deeply parenthesised arithmetic", """
byte g;
active proctype P() { g = ((((1 + 2) * 3) - 4) / 5) % 6 }
""")

_p("e30_run_in_expr_context", "3.4", "accept", "run inside a guard expression", """
byte g;
proctype Q() { g = 1 }
active proctype P() {
  if
  :: run Q() -> g = 2
  :: else -> g = 3
  fi
}
""")

# ===========================================================================
# Sec 3.5 -- LTL sub-language
# ===========================================================================

_p("l01_weak_until", "3.5", "accept", "W (weak until) -- no LTL fuzzer emits it", """
byte x;
active proctype P() { x = 1 }
ltl w { (x == 0) W (x == 1) }
""")

_p("l02_ltl_remote", "3.5", "accept", "ltl referencing a remote label", """
byte g;
proctype Q() { L: g = 1 }
active proctype P() { run Q() }
ltl r { [] !(Q[1]@L) }
""")

_p("l03_never_accept_end", "3.5", "accept", "never claim with accept/end labels", """
byte x;
active proctype P() { x = 1; x = 2 }
never {
T0_init:
  if
  :: (x < 2) -> goto accept_S1
  :: (1) -> goto T0_init
  fi;
accept_S1:
  if
  :: (x >= 2) -> goto T0_init
  fi;
end_e:
  skip
}
""")

_p("l04_ltl_len", "3.5", "accept", "ltl over len()", """
chan q = [2] of { byte };
active proctype P() { q!1; q?_ }
ltl c { [] (len(q) <= 2) }
""")

_p("l07_ltl_chan_probe", "3.5", "nonfatal", "ltl over a channel probe -- oracle syntax-errors on empty()", """
chan q = [2] of { byte };
active proctype P() { q!1; q?_ }
ltl c { [] (len(q) <= 2) && <> empty(q) }
""")

_p("l05_ltl_all_operators", "3.5", "accept", "ltl exercising [] <> X U V -> <-> ! && ||", """
byte x;
active proctype P() { x = 1 }
ltl a { ([] (x < 3)) && (<> (x == 1)) && (X (x >= 0)) }
ltl b { ((x == 0) U (x == 1)) && ((x < 9) V (x >= 0)) }
ltl c { ((x == 1) -> (x != 2)) && ((x == 1) <-> !(x == 2)) }
""")

_p("l06_two_named_ltl", "3.5", "accept", "two named ltl claims in one model", """
byte x;
active proctype P() { x = 1 }
ltl one { [] (x < 5) }
ltl two { <> (x == 1) }
""")

# ===========================================================================
# Sec 3.6 -- preprocessor and lexical surface
# ===========================================================================

_p("c01_define_object", "3.6", "accept", "#define object-like", """
#define LIMIT 4
byte g;
active proctype P() { g = LIMIT }
""")

_p("c02_define_function", "3.6", "accept", "#define function-like with arguments", """
#define MAX(a,b) ((a) > (b) -> (a) : (b))
byte g;
active proctype P() { g = MAX(3, 5) }
""")

_p("c03_include", "3.6", "accept", "#include of a sibling file", """
#include "fuzz2_inc.pml"
active proctype P() { g = 1 }
""", aux=[("fuzz2_inc.pml", "byte g;\n")])

_p("c04_ifdef", "3.6", "accept", "#ifdef / #else / #endif", """
#define ON 1
byte g;
active proctype P() {
#ifdef ON
  g = 1
#else
  g = 2
#endif
}
""")

_p("c05_ifndef", "3.6", "accept", "#ifndef / #else / #endif", """
byte g;
active proctype P() {
#ifndef OFF
  g = 1
#else
  g = 2
#endif
}
""")

_p("c06_undef", "3.6", "accept", "#undef", """
#define K 3
#undef K
#define K 5
byte g;
active proctype P() { g = K }
""")

_p("c07_if_arith", "3.6", "accept", "#if with arithmetic", """
#define N 3
byte g;
active proctype P() {
#if N > 2
  g = 1
#else
  g = 2
#endif
}
""")

_p("c08_comments", "3.6", "accept", "// and /* */ comments in odd places", """
// leading line comment
byte g; /* trailing block comment */
/* multi
   line */
active proctype P() { g = /* inline */ 1; // eol
  g = 2 }
""")

_p("c09_tabs_trailing_ws", "3.6", "accept", "tabs and trailing whitespace", """
byte\tg;\t
active\tproctype\tP()\t{\tg\t=\t1\t}\t
""")

_p("c10_line_directive", "3.6", "accept", "#line directive in the input", """
byte g;
#line 100 "synthetic.pml"
active proctype P() { g = 1 }
""")

_p("c11_long_identifier", "3.6", "accept", "a very long identifier", """
byte %s;
active proctype P() { %s = 1 }
""" % ("v" + "x" * 120, "v" + "x" * 120))

_p("c12_deep_nesting", "3.6", "accept", "deeply nested blocks", """
byte g;
active proctype P() {
%s
  g = 1
%s
}
""" % ("\n".join("  " * (i + 1) + "{" for i in range(24)),
       "\n".join("  " * (24 - i) + "}" for i in range(24))))

_p("c13_string_specials", "3.6", "accept", "printf format with punctuation and braces", """
active proctype P() { printf("a{b}c;d->e::f od fi #x@y\\n") }
""")

_p("c14_line_continuation", "3.6", "accept", "backslash-newline line continuation in a #define", """
#define TWO \\
  2
byte g;
active proctype P() { g = TWO }
""")

_p("c15_crlf", "3.6", "accept", "CRLF line endings", "byte g;\r\nactive proctype P() { g = 1 }\r\n")

_p("c16_no_trailing_newline", "3.6", "accept", "no trailing newline at EOF",
   "byte g;\nactive proctype P() { g = 1 }")

_p("c17_blank_and_semis", "3.6", "accept", "blank lines and a trailing semicolon before '}'", """
byte g;


active proctype P() {
  g = 1;
  g = 2;
}
""")

_p("c18_leading_semi_in_body", "3.6", "reject", "a leading ';' inside a body is a syntax error", """
byte g;
active proctype P() {
  ;
  g = 1
}
""")

# ===========================================================================
# Known-divergence probes from the plan's Appendix A, plus reject-fidelity probes
# ===========================================================================

_p("x01_printf_string_arg", "A.p09", "reject", "printf with a string argument (message + stream)", """
active proctype P() {
  byte b = 65;
  printf("%c|%x|%o|%u|%d|%%|%s\\n", b, b, b, b, b, "str")
}
""")

_p("x02_stdin_recv", "A.p17", "reject", "STDIN?v -- oracle rejects, port accepted it", """
active proctype P() { byte v; STDIN?v; printf("%d\\n", v) }
""")

_p("x03_ltl_nvr_tmp", "A.p19", "accept", "any ltl claim -- oracle leaves _spin_nvr.tmp behind", """
byte x;
active proctype P() { x = 1 }
ltl a { [] (x < 2) }
""")

_p("r01_redeclare_global", "1.4", "reject", "duplicate global declaration", """
byte x;
byte x;
active proctype P() { skip }
""")

_p("r02_undeclared_var", "1.4", "reject", "assignment to an undeclared variable", """
active proctype P() { missing_name = 1 }
""")

_p("r03_undefined_goto", "8.2", "reject", "goto to a label that does not exist", """
active proctype P() { goto nowhere }
""")

_p("r04_arith_on_chan", "8.2", "reject", "ch++ -- arithmetic on chan", """
chan q = [1] of { byte };
active proctype P() { q++ }
""")

_p("r05_empty_block", "8.2", "reject", "empty { } block", """
active proctype P() { }
""")

_p("r06_break_outside_loop", "8.2", "reject", "break outside any loop", """
active proctype P() { break }
""")

_p("r07_mtype_in_proctype", "8.2", "reject", "mtype declaration inside a proctype", """
active proctype P() { mtype = { a, b }; skip }
""")

_p("r08_active_too_many", "8.2", "nonfatal", "active[300] -- max nr of processes is 255", """
active [300] proctype P() { skip }
""")

_p("r09_unterminated_string", "8.2", "reject", "unterminated string literal", """
active proctype P() { printf("oops
 ) }
""")

_p("r10_syntax_garbage", "8.2", "reject", "plain syntax error deep in a body", """
byte g;
active proctype P() { g = 1; g = = 2; g = 3 }
""")

_p("r11_typedef_in_proctype", "8.2", "reject", "typedef inside a proctype must be global", """
active proctype P() { typedef T { byte a }; skip }
""")

_p("r12_else_with_io", "8.2", "accept", "dubious use of else combined with i/o (message, exit 0)", """
chan q = [1] of { byte };
active proctype P() {
  byte v;
  if
  :: q?v
  :: else -> skip
  fi
}
""")

_p("r13_array_list_late", "8.2", "nonfatal", "array list initialiser after the first statement", """
active proctype P() {
  byte first = 0;
  first = 1;
  byte l0[3] = { 1, 2, 3 };
  l0[0] = 2
}
""")

_p("r14_remote_bad_label", "8.2", "reject", "remote reference to a nonexistent label", """
byte g;
proctype Q() { g = 1 }
active proctype P() { run Q(); (Q[0]@NOSUCH) -> skip }
""")

_p("r15_hidden_chan", "8.2", "reject", "hidden chan declaration", """
hidden chan q = [1] of { byte };
active proctype P() { q!1 }
""")

_p("r16_inline_arity", "8.2", "reject", "inline called with the wrong number of actuals", """
byte g;
inline two(a, b) { a = b }
active proctype P() { two(g) }
""")

_p("r17_nul_and_high_bytes", "8.2", "accept", "high-bit bytes inside a printf string",
   'active proctype P() { printf("\\xc3\\xa9 caf\\xc3\\xa9\\n") }\n')

_p("r18_dstep_remote", "8.2", "reject", "remote reference inside a d_step", """
byte g;
proctype Q() { L: g = 1 }
active proctype P() { run Q(); d_step { (Q[1]@L) -> g = 2 } }
""")

_p("r19_label_redeclared", "8.2", "nonfatal", "the same label twice in one proctype", """
byte g;
active proctype P() {
L: g = 1;
L: g = 2
}
""")

_p("r20_proctype_array_param", "8.2", "reject", "array-typed proctype parameter", """
proctype Q(byte a[2]) { a[0] = 1 }
init { skip }
""")

PROBES: tuple[Probe, ...] = tuple(_P)

# A COVERAGE FLOOR, in the sense ROADMAP 0e means it ("give each a processed-count
# floor like corpus_gen.rs:316").  Every other count in this harness is derived from
# `PROBES`, which means a bug that DROPS probes shrinks the expectation with it and
# reports a clean run over whatever survived: deleting all but one probe per section
# left 11 of 166, and both the lane and the unit tests stayed green -- the matrix had
# quietly stopped testing 93 % of what it claims to.
#
# Raise this when you add probes.  That is a deliberate act and the point: the number
# is not fitted to today's run, it is the contract the corpus is asserted against.
MIN_PROBES = 166
if len(PROBES) < MIN_PROBES:  # pragma: no cover - import-time contract
    raise AssertionError(
        f"probe corpus shrank: {len(PROBES)} probes, floor is {MIN_PROBES}. "
        "If probes were removed on purpose, lower MIN_PROBES in the same commit "
        "and say why."
    )


def by_name(name: str) -> Probe:
    for p in PROBES:
        if p.name == name:
            return p
    raise KeyError(name)


def sections() -> dict[str, int]:
    out: dict[str, int] = {}
    for p in PROBES:
        out[p.section] = out.get(p.section, 0) + 1
    return out
