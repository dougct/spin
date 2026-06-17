	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM ltl_0 */
;
		;
		;
		;
		;
		;
		;
		;
		;
		;
		;
		;
		;
		;
		;
		;
		
	case 11: // STATE 31
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC Out */

	case 12: // STATE 1
		;
		XX = 1;
		unrecv(now.out, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 13: // STATE 2
		;
		XX = 1;
		unrecv(now.out, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 14: // STATE 3
		;
		XX = 1;
		unrecv(now.out, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 15: // STATE 7
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC System */

	case 16: // STATE 1
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 17: // STATE 2
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 18: // STATE 4
		;
		now.a_id = trpt->bup.ovals[1];
		delproc(0, now._nr_pr-1);
		now.p_id = trpt->bup.ovals[0];
		delproc(0, now._nr_pr-1);
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 19: // STATE 5
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 20: // STATE 7
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 21: // STATE 8
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 22: // STATE 9
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 23: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC MS */

	case 24: // STATE 1
		;
		XX = 1;
		unrecv(((P3 *)_this)->m, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 25: // STATE 2
		;
		XX = 1;
		unrecv(((P3 *)_this)->m, XX-1, 0, ((P3 *)_this)->v, 1);
		((P3 *)_this)->v = trpt->bup.oval;
		;
		;
		goto R999;

	case 26: // STATE 3
		;
		_m = unsend(now.out);
		;
		goto R999;

	case 27: // STATE 4
		;
		XX = 1;
		unrecv(((P3 *)_this)->m, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 28: // STATE 5
		;
		XX = 1;
		unrecv(((P3 *)_this)->m, XX-1, 0, ((P3 *)_this)->m_new, 1);
		((P3 *)_this)->m_new = trpt->bup.oval;
		;
		;
		goto R999;

	case 29: // STATE 6
		;
		_m = unsend(((P3 *)_this)->m_new);
		;
		goto R999;

	case 30: // STATE 7
		;
		((P3 *)_this)->m = trpt->bup.oval;
		;
		goto R999;

	case 31: // STATE 8
		;
		_m = unsend(((P3 *)_this)->m);
		;
		goto R999;

	case 32: // STATE 14
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC BS */

	case 33: // STATE 1
		;
	/* 0 */	((P2 *)_this)->how = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 35: // STATE 8
		;
		XX = 1;
		unrecv(((P2 *)_this)->f, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 36: // STATE 9
		;
		XX = 1;
		unrecv(((P2 *)_this)->f, XX-1, 0, ((P2 *)_this)->v, 1);
		((P2 *)_this)->v = trpt->bup.oval;
		;
		;
		goto R999;

	case 37: // STATE 10
		;
		_m = unsend(((P2 *)_this)->m);
		;
		goto R999;

	case 38: // STATE 11
		;
		_m = unsend(((P2 *)_this)->m);
		;
		goto R999;

	case 39: // STATE 12
		;
		XX = 1;
		unrecv(((P2 *)_this)->f, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 40: // STATE 13
		;
		XX = 1;
		unrecv(((P2 *)_this)->f, XX-1, 0, ((P2 *)_this)->v, 1);
		((P2 *)_this)->v = trpt->bup.oval;
		;
		;
		goto R999;

	case 41: // STATE 14
		;
		_m = unsend(((P2 *)_this)->m);
		;
		goto R999;

	case 42: // STATE 15
		;
		_m = unsend(((P2 *)_this)->m);
		;
		goto R999;

	case 43: // STATE 16
		;
		XX = 1;
		unrecv(((P2 *)_this)->f, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 44: // STATE 17
		;
		_m = unsend(((P2 *)_this)->f);
		;
		goto R999;

	case 45: // STATE 19
		;
		XX = 1;
		unrecv(((P2 *)_this)->m, XX-1, 0, 5, 1);
		;
		;
		goto R999;
;
		;
		
	case 47: // STATE 21
		;
		_m = unsend(((P2 *)_this)->f);
		;
		goto R999;
;
		;
		
	case 49: // STATE 28
		;
		XX = 1;
		unrecv(((P2 *)_this)->m, XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 50: // STATE 29
		;
		_m = unsend(((P2 *)_this)->f);
		;
		goto R999;

		 /* PROC HC */

	case 51: // STATE 1
		;
		_m = unsend(now.l);
		;
		goto R999;

	case 52: // STATE 2
		;
		XX = 1;
		unrecv(now.l, XX-1, 0, ((P1 *)_this)->m, 1);
		((P1 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 53: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC CC */

	case 54: // STATE 1
		;
		XX = 1;
		unrecv(now.inp, XX-1, 0, ((P0 *)_this)->v, 1);
		((P0 *)_this)->v = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 56: // STATE 3
		;
		_m = unsend(now.fa);
		;
		goto R999;

	case 57: // STATE 4
		;
		_m = unsend(now.fa);
		;
		goto R999;

	case 58: // STATE 5
		;
		XX = 1;
		unrecv(now.l, XX-1, 0, ((P0 *)_this)->m_new, 1);
		((P0 *)_this)->m_new = trpt->bup.oval;
		;
		;
		goto R999;

	case 59: // STATE 6
		;
		_m = unsend(now.fa);
		;
		goto R999;

	case 60: // STATE 7
		;
		_m = unsend(now.fa);
		;
		goto R999;
;
		;
		
	case 62: // STATE 9
		;
		XX = 1;
		unrecv(now.fp, XX-1, 0, 7, 1);
		;
		;
		goto R999;
;
		;
		
	case 64: // STATE 11
		;
		_m = unsend(now.fa);
		;
		goto R999;

	case 65: // STATE 12
		;
		XX = 1;
		unrecv(now.fa, XX-1, 0, ((P0 *)_this)->m_old, 1);
		((P0 *)_this)->m_old = trpt->bup.oval;
		;
		;
		goto R999;

	case 66: // STATE 13
		;
		_m = unsend(now.l);
		;
		goto R999;

	case 67: // STATE 14
		;
		((P0 *)_this)->x = trpt->bup.oval;
		;
		goto R999;

	case 68: // STATE 15
		;
		now.fa = trpt->bup.oval;
		;
		goto R999;

	case 69: // STATE 16
		;
		now.fp = trpt->bup.oval;
		;
		goto R999;

	case 70: // STATE 17
		;
		XX = 1;
		unrecv(now.fa, XX-1, 0, 5, 1);
		;
		;
		goto R999;
;
		;
		
	case 72: // STATE 19
		;
		_m = unsend(now.l);
		;
		goto R999;

	case 73: // STATE 25
		;
		p_restor(II);
		;
		;
		goto R999;
	}

