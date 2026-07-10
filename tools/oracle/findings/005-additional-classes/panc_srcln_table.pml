mtype = { E0, E1 };
typedef T0 {
	short f0;
	byte f1[2];
	mtype f2;
}
T0 g0;
active proctype P0(int p0) {
	byte l0;
	byte l1;
	g0.f0 = (0 ^ (g0.f1[0] << 3));
	atomic {
		skip;
		g0.f0 = ((l1 - 3) & (l1 + l1));
	}
	if
	:: (p0 > 8) ->
		skip;
	:: ((g0.f1[0] * 9) >= 11) ->
		assert(((7 >> 0) <= 2));
	:: else ->
		skip;
	fi;
	if
	:: ((l0 & g0.f0) <= 11) ->
		g0.f2 = E1;
	:: ((0 - 6) > 8) ->
		if
		:: (6 <= 9) ->
			do
			:: ((p0 * 1) != 3) ->
				g0.f2 = E0;
				break;
			:: (l0 >= 7) ->
				skip;
				break;
			:: else ->
				break;
			od;
		:: (p0 > 1) ->
			printf("%d %d\n", 6, (4 * l1));
		:: ((g0.f1[0] - g0.f0) > 3) ->
			skip;
		:: else ->
			skip;
		fi;
	:: ((0 ^ l1) >= 5) ->
		for (l0 : 2 .. 6) {
			do
			:: (g0.f0 == 12) ->
				if
				:: (12 != 4) ->
					assert(((l0 << 1) >= 1));
				:: else ->
					skip;
				fi;
				break;
			:: (g0.f1[0] == 12) ->
				g0.f2 = E0;
				break;
			:: (4 < 6) ->
				l0 = ((8 >> 0) ^ (1 << 4));
			:: else ->
				break;
			od;
		}
	:: else ->
		skip;
	fi;
}
proctype P1(byte p1; mtype p2) {
	byte l2;
	byte l3;
	printf("%d %d\n", 0, g0.f1[0]);
	p2 = E0;
	g0.f1[0] = (l2 * 2);
	skip;
}
proctype P2(mtype p3; short p4) {
	byte l4;
	byte l5;
	bool l6;
	byte l7;
	for (p4 : 0 .. 1) {
		p3 = E0;
	}
	do
	:: (P1[0]:l3 == 12) ->
		assert((P0[0]:l1 == 12));
		break;
	:: ((0 << 0) < 9) ->
		select(l5 : 2 .. 4);
	:: (P1[0]:l3 == 8) ->
		assert((g0.f1[0] == 11));
	:: else ->
		break;
	od;
	printm(p3);
	printf("%d\n", 12);
}
init {
	byte l8;
	atomic {
		run P1(6, E1);
		run P2(E1, 2);
	}
	do
	:: ((10 * g0.f1[0]) > 5) ->
		for (l8 : 1 .. 3) {
			g0.f1[0] = (g0.f0 & (1 - g0.f0));
		}
		break;
	:: (3 != 5) ->
		assert(((g0.f1[0] * g0.f0) > 1));
	:: else ->
		break;
	od;
	if
	:: (P1[0]:l3 == 10) ->
		printf("%d %d\n", 7, (g0.f1[0] << 4));
	:: else ->
		skip;
	fi;
}
