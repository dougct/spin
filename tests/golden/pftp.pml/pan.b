	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM p3 */
;
		;
		
	case 4: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM p2 */
;
		;
		;
		
	case 6: // STATE 3
		goto R999;

	case 7: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM p1 */
;
		;
		;
		
	case 9: // STATE 3
		goto R999;

	case 10: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC :init: */

	case 11: // STATE 1
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 12: // STATE 2
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 13: // STATE 3
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 14: // STATE 4
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 15: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC upper_r */

	case 16: // STATE 1
		;
		XX = 1;
		unrecv(((P2 *)_this)->f2s1, XX-1, 0, 18, 1);
		unrecv(((P2 *)_this)->f2s1, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 17: // STATE 2
		;
		XX = 1;
		unrecv(((P2 *)_this)->f2s1, XX-1, 0, 19, 1);
		unrecv(((P2 *)_this)->f2s1, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 18: // STATE 4
		;
		XX = 1;
		unrecv(((P2 *)_this)->f2s1, XX-1, 0, 17, 1);
		unrecv(((P2 *)_this)->f2s1, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 19: // STATE 9
		;
		XX = 1;
		unrecv(((P2 *)_this)->f2s1, XX-1, 0, 18, 1);
		unrecv(((P2 *)_this)->f2s1, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 20: // STATE 10
		;
		XX = 1;
		unrecv(((P2 *)_this)->f2s1, XX-1, 0, 19, 1);
		unrecv(((P2 *)_this)->f2s1, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 21: // STATE 12
		;
		XX = 1;
		unrecv(((P2 *)_this)->f2s1, XX-1, 0, 17, 1);
		unrecv(((P2 *)_this)->f2s1, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 22: // STATE 17
		;
		XX = 1;
		unrecv(((P2 *)_this)->f2s1, XX-1, 0, 18, 1);
		unrecv(((P2 *)_this)->f2s1, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 23: // STATE 18
		;
		XX = 1;
		unrecv(((P2 *)_this)->f2s1, XX-1, 0, 19, 1);
		unrecv(((P2 *)_this)->f2s1, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 24: // STATE 20
		;
		XX = 1;
		unrecv(((P2 *)_this)->f2s1, XX-1, 0, 17, 1);
		unrecv(((P2 *)_this)->f2s1, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 25: // STATE 25
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC upper_s */

	case 26: // STATE 1
		;
		_m = unsend(((P1 *)_this)->s2f);
		;
		goto R999;

	case 27: // STATE 2
		;
		XX = 1;
		unrecv(((P1 *)_this)->f2s0, XX-1, 0, 13, 1);
		unrecv(((P1 *)_this)->f2s0, XX-1, 1, ((int)((P1 *)_this)->type), 0);
		((P1 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 28: // STATE 3
		;
	/* 0 */	((P1 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 29: // STATE 13
		;
		((P1 *)_this)->toggle = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;
;
		;
		
	case 31: // STATE 9
		;
		_m = unsend(((P1 *)_this)->s2f);
		;
		goto R999;

	case 32: // STATE 13
		;
		((P1 *)_this)->toggle = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 33: // STATE 14
		;
		_m = unsend(((P1 *)_this)->s2f);
		;
		goto R999;

	case 34: // STATE 15
		;
	/* 0 */	((P1 *)_this)->s_state = trpt->bup.oval;
		;
		;
		goto R999;

	case 35: // STATE 17
		;
		((P1 *)_this)->s_state = trpt->bup.oval;
		_m = unsend(((P1 *)_this)->s2f);
		;
		goto R999;

	case 36: // STATE 19
		;
	/* 0 */	((P1 *)_this)->s_state = trpt->bup.oval;
		;
		;
		goto R999;

	case 37: // STATE 21
		;
		((P1 *)_this)->s_state = trpt->bup.oval;
		_m = unsend(((P1 *)_this)->s2f);
		;
		goto R999;

	case 38: // STATE 26
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC fc */
;
		;
		
	case 40: // STATE 5
		;
		((P0 *)_this)->O_buf[ Index(((P0 *)_this)->s, 4) ] = trpt->bup.ovals[5];
		((P0 *)_this)->busy[ Index(((P0 *)_this)->s, 4) ] = trpt->bup.ovals[4];
		((P0 *)_this)->window = trpt->bup.ovals[3];
	/* 0 */	((P0 *)_this)->x = trpt->bup.ovals[2];
		XX = 1;
		unrecv(((P0 *)_this)->s2f, XX-1, 0, ((int)((P0 *)_this)->type), 1);
		unrecv(((P0 *)_this)->s2f, XX-1, 1, ((int)((P0 *)_this)->x), 0);
		((P0 *)_this)->type = trpt->bup.ovals[0];
		((P0 *)_this)->x = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 6);
		goto R999;

	case 41: // STATE 6
		;
		_m = unsend(((P0 *)_this)->f2d);
		;
		goto R999;

	case 42: // STATE 8
		;
		((P0 *)_this)->s = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		
	case 43: // STATE 21
		goto R999;

	case 44: // STATE 11
		;
		((P0 *)_this)->s = trpt->bup.ovals[2];
		((P0 *)_this)->window = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 45: // STATE 14
		;
		((P0 *)_this)->busy[ Index(((P0 *)_this)->s, 4) ] = trpt->bup.ovals[1];
		((P0 *)_this)->s = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 47: // STATE 25
		;
		((P0 *)_this)->q = trpt->bup.ovals[1];
		((P0 *)_this)->window = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 49: // STATE 28
		;
		_m = unsend(((P0 *)_this)->f2d);
		;
		goto R999;

	case 50: // STATE 30
		;
	/* 1 */	((P0 *)_this)->m = trpt->bup.ovals[3];
	/* 0 */	((P0 *)_this)->type = trpt->bup.ovals[2];
		XX = 1;
		unrecv(((P0 *)_this)->d2f, XX-1, 0, ((int)((P0 *)_this)->type), 1);
		unrecv(((P0 *)_this)->d2f, XX-1, 1, ((int)((P0 *)_this)->m), 0);
		((P0 *)_this)->type = trpt->bup.ovals[0];
		((P0 *)_this)->m = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;

	case 51: // STATE 31
		;
		XX = 1;
		unrecv(((P0 *)_this)->d2f, XX-1, 0, ((int)((P0 *)_this)->type), 1);
		unrecv(((P0 *)_this)->d2f, XX-1, 1, ((int)((P0 *)_this)->m), 0);
		((P0 *)_this)->type = trpt->bup.ovals[0];
		((P0 *)_this)->m = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 52: // STATE 33
		;
		((P0 *)_this)->busy[ Index(((P0 *)_this)->m, 4) ] = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 53: // STATE 36
		;
		((P0 *)_this)->m = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 54: // STATE 39
		;
		((P0 *)_this)->m = trpt->bup.ovals[1];
		((P0 *)_this)->received[ Index(((P0 *)_this)->m, 4) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 55: // STATE 40
		;
	/* 0 */	((P0 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 56: // STATE 46
		;
		_m = unsend(((P0 *)_this)->f2d);
		;
		goto R999;

	case 57: // STATE 47
		;
	/* 0 */	((P0 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 58: // STATE 48
		;
		_m = unsend(((P0 *)_this)->f2s);
		;
		goto R999;
;
		;
		
	case 60: // STATE 51
		;
		((P0 *)_this)->x = trpt->bup.oval;
		;
		goto R999;

	case 61: // STATE 53
		;
	/* 0 */	((P0 *)_this)->x = trpt->bup.oval;
		;
		;
		goto R999;

	case 62: // STATE 54
		;
		_m = unsend(((P0 *)_this)->f2d);
		;
		goto R999;

	case 63: // STATE 55
		;
	/* 0 */	((P0 *)_this)->x = trpt->bup.oval;
		;
		;
		goto R999;

	case 64: // STATE 61
		;
		((P0 *)_this)->received[ Index((((((P0 *)_this)->m-2)+4)%4), 4) ] = trpt->bup.ovals[2];
		((P0 *)_this)->received[ Index(((P0 *)_this)->m, 4) ] = trpt->bup.ovals[1];
		((P0 *)_this)->I_buf[ Index(((P0 *)_this)->m, 4) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;
;
		;
		
	case 66: // STATE 68
		;
		_m = unsend(((P0 *)_this)->f2s);
		;
		goto R999;

	case 67: // STATE 70
		;
		((P0 *)_this)->p = trpt->bup.oval;
		_m = unsend(((P0 *)_this)->f2d);
		;
		goto R999;

	case 68: // STATE 74
		;
		p_restor(II);
		;
		;
		goto R999;
	}

