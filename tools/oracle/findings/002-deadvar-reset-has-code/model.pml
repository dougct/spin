/* Any embedded C sets has_code, which (C: pangen2.c:1537 `deadvar && !has_code`)
   suppresses ALL dead-variable resets model-wide. Here `p` is dead-after-write. */
proctype P(byte p) {
	byte l;
	c_expr { 1 };
	l = 7;
	p = l
}
init { run P(0) }
