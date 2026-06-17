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
		;
		;
		
	case 20: // STATE 55
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC bot */

	case 21: // STATE 1
		;
		XX = 1;
		unrecv(now.out, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 22: // STATE 2
		;
		XX = 1;
		unrecv(now.out, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 23: // STATE 3
		;
		XX = 1;
		unrecv(now.out, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 24: // STATE 7
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC top */

	case 25: // STATE 1
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 26: // STATE 2
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 27: // STATE 3
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 28: // STATE 7
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC System */

	case 29: // STATE 1
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 30: // STATE 2
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 31: // STATE 4
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC Q */

	case 32: // STATE 1
		;
		now.a_id = trpt->bup.oval;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 33: // STATE 2
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 34: // STATE 4
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC P */

	case 35: // STATE 1
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 36: // STATE 2
		;
		now.p_id = trpt->bup.oval;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 37: // STATE 4
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC MS */

	case 38: // STATE 1
		;
		XX = 1;
		unrecv(((P4 *)_this)->m, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 39: // STATE 2
		;
		XX = 1;
		unrecv(((P4 *)_this)->m, XX-1, 0, ((P4 *)_this)->v, 1);
		((P4 *)_this)->v = trpt->bup.oval;
		;
		;
		goto R999;

	case 40: // STATE 3
		;
		_m = unsend(now.out);
		;
		goto R999;

	case 41: // STATE 4
		;
		XX = 1;
		unrecv(((P4 *)_this)->m, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 42: // STATE 5
		;
		XX = 1;
		unrecv(((P4 *)_this)->m, XX-1, 0, ((P4 *)_this)->m_new, 1);
		((P4 *)_this)->m_new = trpt->bup.oval;
		;
		;
		goto R999;

	case 43: // STATE 6
		;
		_m = unsend(((P4 *)_this)->m_new);
		;
		goto R999;

	case 44: // STATE 7
		;
		((P4 *)_this)->m = trpt->bup.oval;
		;
		goto R999;

	case 45: // STATE 8
		;
		_m = unsend(((P4 *)_this)->m);
		;
		goto R999;

	case 46: // STATE 14
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC BS */

	case 47: // STATE 1
		;
	/* 0 */	((P3 *)_this)->how = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 49: // STATE 8
		;
		XX = 1;
		unrecv(((P3 *)_this)->f, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 50: // STATE 9
		;
		XX = 1;
		unrecv(((P3 *)_this)->f, XX-1, 0, ((P3 *)_this)->v, 1);
		((P3 *)_this)->v = trpt->bup.oval;
		;
		;
		goto R999;

	case 51: // STATE 10
		;
		_m = unsend(((P3 *)_this)->m);
		;
		goto R999;

	case 52: // STATE 11
		;
		_m = unsend(((P3 *)_this)->m);
		;
		goto R999;

	case 53: // STATE 12
		;
		XX = 1;
		unrecv(((P3 *)_this)->f, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 54: // STATE 13
		;
		XX = 1;
		unrecv(((P3 *)_this)->f, XX-1, 0, ((P3 *)_this)->v, 1);
		((P3 *)_this)->v = trpt->bup.oval;
		;
		;
		goto R999;

	case 55: // STATE 14
		;
		_m = unsend(((P3 *)_this)->m);
		;
		goto R999;

	case 56: // STATE 15
		;
		_m = unsend(((P3 *)_this)->m);
		;
		goto R999;

	case 57: // STATE 16
		;
		XX = 1;
		unrecv(((P3 *)_this)->f, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 58: // STATE 17
		;
		_m = unsend(((P3 *)_this)->f);
		;
		goto R999;

	case 59: // STATE 19
		;
		XX = 1;
		unrecv(((P3 *)_this)->m, XX-1, 0, 5, 1);
		;
		;
		goto R999;
;
		;
		
	case 61: // STATE 21
		;
		_m = unsend(((P3 *)_this)->f);
		;
		goto R999;
;
		;
		
	case 63: // STATE 28
		;
		XX = 1;
		unrecv(((P3 *)_this)->m, XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 64: // STATE 29
		;
		_m = unsend(((P3 *)_this)->f);
		;
		goto R999;

		 /* PROC MSC */

	case 65: // STATE 1
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 66: // STATE 2
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 67: // STATE 4
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC HC */

	case 68: // STATE 1
		;
		_m = unsend(((P1 *)_this)->l);
		;
		goto R999;

	case 69: // STATE 2
		;
		XX = 1;
		unrecv(((P1 *)_this)->l, XX-1, 0, ((P1 *)_this)->m, 1);
		((P1 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 70: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC CC */

	case 71: // STATE 1
		;
		XX = 1;
		unrecv(now.inp, XX-1, 0, ((P0 *)_this)->v, 1);
		((P0 *)_this)->v = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 73: // STATE 3
		;
		_m = unsend(((P0 *)_this)->fa);
		;
		goto R999;

	case 74: // STATE 4
		;
		_m = unsend(((P0 *)_this)->fa);
		;
		goto R999;

	case 75: // STATE 5
		;
		XX = 1;
		unrecv(((P0 *)_this)->l, XX-1, 0, ((P0 *)_this)->m_new, 1);
		((P0 *)_this)->m_new = trpt->bup.oval;
		;
		;
		goto R999;

	case 76: // STATE 6
		;
		_m = unsend(((P0 *)_this)->fa);
		;
		goto R999;

	case 77: // STATE 7
		;
		_m = unsend(((P0 *)_this)->fa);
		;
		goto R999;
;
		;
		
	case 79: // STATE 9
		;
		XX = 1;
		unrecv(((P0 *)_this)->fp, XX-1, 0, 7, 1);
		;
		;
		goto R999;
;
		;
		
	case 81: // STATE 11
		;
		_m = unsend(((P0 *)_this)->fa);
		;
		goto R999;

	case 82: // STATE 12
		;
		XX = 1;
		unrecv(((P0 *)_this)->fa, XX-1, 0, ((P0 *)_this)->m_old, 1);
		((P0 *)_this)->m_old = trpt->bup.oval;
		;
		;
		goto R999;

	case 83: // STATE 13
		;
		_m = unsend(((P0 *)_this)->l);
		;
		goto R999;

	case 84: // STATE 16
		;
		((P0 *)_this)->fp = trpt->bup.ovals[2];
		((P0 *)_this)->fa = trpt->bup.ovals[1];
		((P0 *)_this)->x = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 85: // STATE 17
		;
		XX = 1;
		unrecv(((P0 *)_this)->fa, XX-1, 0, 5, 1);
		;
		;
		goto R999;
;
		;
		
	case 87: // STATE 19
		;
		_m = unsend(((P0 *)_this)->l);
		;
		goto R999;

	case 88: // STATE 25
		;
		p_restor(II);
		;
		;
		goto R999;
	}

