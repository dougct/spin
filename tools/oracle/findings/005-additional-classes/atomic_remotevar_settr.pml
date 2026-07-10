mtype = { E0, E1 };
typedef T0 {
	int f0[3];
}
typedef T1 {
	mtype f1;
	int f2[3];
	byte f3;
}
byte g0;
bit g1;
byte g2[2];
int g3;
proctype P0(mtype p0; byte p1) {
	byte l0;
	byte l1;
	{
		if
		:: ((p1 + g3) > 2) ->
			l1 = p1;
		:: (6 > 1) ->
			for (l0 : 0 .. 3) {
				assert(((8 & 0) > 11));
			}
		:: (p1 != 9) ->
			g0 = (4 >> 3);
		:: else ->
			skip;
		fi;
	}
	l0 = (12 >> 5);
	l0 = 2;
	printf("%d\n", (l0 | 4));
}
active proctype P1(byte p2) {
	byte l2;
	assert(((g2[1] - p2) > 10));
	do
	:: (P0[1]:l1 == 12) ->
		printf("%d\n", (g3 * g2[0]));
	:: ((p2 & 8) <= 9) ->
		atomic {
			select(l2 : 1 .. 2);
		}
		break;
	:: (P0[1]:l1 == 5) ->
		atomic {
			printf("%d %d\n", (11 << 1), (p2 * g0));
			{
				atomic {
					printf("%d\n", (l2 >> 3));
					printf("%d %d\n", (12 | l2), (l2 ^ 6));
				}
				skip;
			}
		}
		break;
	:: else ->
		break;
	od;
	assert(((g2[0] ^ g0) > 2));
	skip;
}
active proctype P2() {
	byte l3;
	bit l4;
	int l5;
	byte l6;
	for (l6 : 1 .. 2) {
		assert(((4 - g2[0]) > 2));
	}
	do
	:: (P0[0]:l1 == 6) ->
		do
		:: (P0[1]:l1 == 7) ->
			do
			:: (7 < 6) ->
				{
					select(l3 : 0 .. 3);
				}
				break;
			:: ((l5 * l6) >= 8) ->
				printf("%d\n", 2);
				break;
			:: else ->
				break;
			od;
			break;
		:: (P0[0]:l1 == 12) ->
			if
			:: ((g2[0] << 0) <= 12) ->
				for (l6 : 2 .. 3) {
					g2[1] = ((8 | l3) >> 2);
				}
			:: else ->
				skip;
			fi;
		:: else ->
			break;
		od;
	:: ((l4 * 12) < 4) ->
		assert((P0[1]:l1 == 11));
		break;
	:: else ->
		break;
	od;
}
init {
	byte l7;
	atomic {
		run P2();
	}
	d_step {
		g2[0] = 4;
		printf("%d\n", (g3 << 4));
	}
}
ltl q0 { (((g2[1] < 6) || (g1 > 12)) V ((g0 == 0) == (g2[0] < 0))) }
