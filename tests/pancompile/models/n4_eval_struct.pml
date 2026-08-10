/*
 * N4 (roadmap Stage P step 1.2) -- `q??eval(<struct>)` emits a pan.m that no C
 * compiler accepts.
 *
 * C expands a struct-typed `eval` operand into one `, 1, <field>` pair per leaf
 * field (Src/pangen2.c:2822-2829, the `usertype2` comma-list), padding to Mpars,
 * so the oracle emits
 *     Q_has(now.q, 1, ((int)((P0 *)_this)->t.a), 1, ((int)((P0 *)_this)->t.b))
 * The port emits a single pair for the whole struct
 *     Q_has(now.q, 1, ((P0 *)_this)->t, 0, 0)
 * which passes a `struct T` where `Q_has` declares an `int`.
 *
 * This model exists so the compile lane can prove that; it is expected to FAIL
 * until 1.2 lands, and is registered in this test's scope-out table.
 */
typedef T { byte a; byte b };

chan q = [2] of { T };

active proctype P()
{
	T t;
	t.a = 1;
	t.b = 2;
	q!t;
	if
	:: q??eval(t) -> skip
	:: else -> skip
	fi
}
