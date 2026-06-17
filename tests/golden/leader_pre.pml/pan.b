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
;
		;
		;
		
	case 8: // STATE 13
		goto R999;

	case 9: // STATE 20
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM p1 */
;
		;
		
	case 11: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM p0 */
;
		;
		
	case 13: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC :init: */

	case 14: // STATE 1
		;
		now.I = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 16: // STATE 17
		;
		now.I = trpt->bup.ovals[1];
		((P1 *)_this)->Ini[0] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 17: // STATE 17
		;
		now.I = trpt->bup.ovals[1];
		((P1 *)_this)->Ini[1] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 18: // STATE 17
		;
		now.I = trpt->bup.ovals[1];
		((P1 *)_this)->Ini[2] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 19: // STATE 17
		;
		now.I = trpt->bup.ovals[1];
		((P1 *)_this)->Ini[3] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 20: // STATE 17
		;
		now.I = trpt->bup.ovals[1];
		((P1 *)_this)->Ini[4] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 21: // STATE 17
		;
		now.I = trpt->bup.ovals[1];
		((P1 *)_this)->Ini[5] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 22: // STATE 17
		;
		now.I = trpt->bup.oval;
		;
		goto R999;

	case 23: // STATE 23
		;
		((P1 *)_this)->proc = trpt->bup.oval;
		;
		goto R999;

	case 24: // STATE 23
		;
		((P1 *)_this)->proc = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 26: // STATE 25
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 27: // STATE 26
		;
		((P1 *)_this)->proc = trpt->bup.oval;
		;
		goto R999;

	case 28: // STATE 27
		;
	/* 0 */	((P1 *)_this)->proc = trpt->bup.oval;
		;
		;
		goto R999;

	case 29: // STATE 33
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC nnode */
;
		;
		
	case 31: // STATE 2
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 32: // STATE 3
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 3, 1);
		unrecv(((P0 *)_this)->inp, XX-1, 1, ((int)((P0 *)_this)->nr), 0);
		((P0 *)_this)->nr = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		;
		;
		
	case 35: // STATE 7
		;
		((P0 *)_this)->neighbourR = trpt->bup.oval;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 36: // STATE 9
		;
		((P0 *)_this)->know_winner = trpt->bup.oval;
		;
		goto R999;

	case 37: // STATE 10
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 38: // STATE 14
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 39: // STATE 17
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 2, 1);
		unrecv(((P0 *)_this)->inp, XX-1, 1, ((int)((P0 *)_this)->nr), 0);
		((P0 *)_this)->nr = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 41: // STATE 20
		;
		((P0 *)_this)->maximum = trpt->bup.ovals[2];
	/* 1 */	((P0 *)_this)->maximum = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->nr = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 42: // STATE 21
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 43: // STATE 23
		;
		((P0 *)_this)->Active = trpt->bup.oval;
		;
		goto R999;

	case 44: // STATE 27
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 45: // STATE 30
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 1, 1);
		unrecv(((P0 *)_this)->inp, XX-1, 1, ((int)((P0 *)_this)->nr), 0);
		((P0 *)_this)->nr = trpt->bup.oval;
		;
		;
		goto R999;

	case 46: // STATE 31
		;
	/* 0 */	((P0 *)_this)->mynumber = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 48: // STATE 35
		;
		now.nr_leaders = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 50: // STATE 39
		;
	/* 0 */	((P0 *)_this)->know_winner = trpt->bup.oval;
		;
		;
		goto R999;

	case 51: // STATE 41
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 52: // STATE 48
		;
		p_restor(II);
		;
		;
		goto R999;
	}

