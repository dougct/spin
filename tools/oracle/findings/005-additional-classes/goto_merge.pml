typedef T0 {
	int f0;
}
chan c0[3] = [3] of { byte, short, byte };
byte g0[4];
active [2] proctype P0(int p0; short p1) {
	byte l0;
	bool l1;
	byte l2;
	printf("%d %d\n", 0, (8 >> 5));
	do
	:: (g0[1] <= 8) ->
		p1 = ((5 >> 4) ^ (len(c0[2]) - g0[1]));
		break;
	:: ((p1 * 7) >= 2) ->
		{
			printf("%d\n", 12);
			d_step {
				p0 = l1;
				skip;
			}
		}
	:: ((p1 - p1) <= 0) ->
		assert((l2 <= 8));
	:: else ->
		break;
	od;
	atomic {
		printf("%d\n", 7);
	}
}
active proctype P1(int p2; byte p3) {
	byte l3;
	int l4;
	int l5;
	RL0: skip;
	p2 = (g0[1] - (l4 + 6));
	d_step {
		l4 = (len(c0[0]) * p2);
		l5 = g0[1];
		printf("%d\n", (0 - p2));
	}
	c0[2] ?? 1, _, _;
	do
	:: ((g0[0] & p2) < 6) ->
		skip;
	:: ((len(c0[2]) * l5) < 11) ->
		assert((l3 == 10));
		break;
	:: ((len(c0[1]) << 4) >= 7) ->
		printf("%d %d\n", len(c0[1]), len(c0[0]));
		break;
	:: else ->
		break;
	od;
	do
	:: ((len(c0[2]) ^ l5) >= 11) ->
		printf("%d %d\n", l5, 5);
	:: (l3 != 2) ->
		printf("%d %d\n", l3, (p3 << 3));
	:: else ->
		break;
	od;
}
init {
	byte l6;
	atomic {
		run P0(7, 1);
	}
	do
	:: full(c0[2]) ->
		if
		:: ((g0[1] + g0[0]) > 4) ->
			c0[0] ?? _, l6, eval(g0[0]);
		:: full(c0[1]) ->
			assert((g0[1] == 7));
		:: ((g0[1] + 6) > 2) ->
			printf("%d %d\n", (3 | g0[0]), (len(c0[0]) & l6));
		:: else ->
			skip;
		fi;
	:: ((g0[0] - 9) >= 10) ->
		c0[1] ? l6, _, 12;
	:: else ->
		break;
	od;
}
ltl q0 { ((g0[1] >= 5) ^ (P0[0]:l2 == 4)) }
ltl q1 { [] (g0[0] < 8) }
