chan c0 = [0] of { byte };
short g0 = 6;
active [2] proctype P0(short p0) {
	byte l0;
	bool l1;
	byte l2;
	byte l3;
	RL0: skip;
	c0 ! (g0 & l3);
	{
		select(l3 : 2 .. 6);
	}
	unless
	{ ((10 + l0) != 12) -> skip }
	p0 = (1 + l3);
	printf("%d %d\n", l3, (l3 - l0));
	{
		c0 ?? eval(l0);
	}
	unless
	{ nfull(c0) -> skip }
}
init {
	byte l4;
	printf("%d %d\n", g0, l4);
}
ltl q0 { (g0 >= 4) }
notrace {
	do
	:: c0 ! g0
	od
}
