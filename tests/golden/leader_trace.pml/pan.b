	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */

	case 3: // STATE 1
		;
		((P2 *)_this)->proc = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 5: // STATE 3
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 6: // STATE 4
		;
		((P2 *)_this)->proc = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 5
		;
	/* 0 */	((P2 *)_this)->proc = trpt->bup.oval;
		;
		;
		goto R999;

	case 8: // STATE 11
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC node */
;
		;
		
	case 10: // STATE 2
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 11: // STATE 3
		;
		XX = 1;
		unrecv(((P1 *)_this)->inp, XX-1, 0, 3, 1);
		unrecv(((P1 *)_this)->inp, XX-1, 1, ((int)((P1 *)_this)->nr), 0);
		((P1 *)_this)->nr = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		;
		;
		
	case 14: // STATE 7
		;
		((P1 *)_this)->neighbourR = trpt->bup.oval;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 15: // STATE 10
		;
		((P1 *)_this)->know_winner = trpt->bup.oval;
		;
		goto R999;

	case 16: // STATE 11
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 17: // STATE 15
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 18: // STATE 18
		;
		XX = 1;
		unrecv(((P1 *)_this)->inp, XX-1, 0, 2, 1);
		unrecv(((P1 *)_this)->inp, XX-1, 1, ((int)((P1 *)_this)->nr), 0);
		((P1 *)_this)->nr = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 20: // STATE 21
		;
		((P1 *)_this)->maximum = trpt->bup.ovals[2];
	/* 1 */	((P1 *)_this)->maximum = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->nr = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 21: // STATE 22
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 22: // STATE 24
		;
		((P1 *)_this)->Active = trpt->bup.oval;
		;
		goto R999;

	case 23: // STATE 28
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 24: // STATE 31
		;
		XX = 1;
		unrecv(((P1 *)_this)->inp, XX-1, 0, 1, 1);
		unrecv(((P1 *)_this)->inp, XX-1, 1, ((int)((P1 *)_this)->nr), 0);
		((P1 *)_this)->nr = trpt->bup.oval;
		;
		;
		goto R999;

	case 25: // STATE 32
		;
	/* 0 */	((P1 *)_this)->mynumber = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 27: // STATE 36
		;
		now.nr_leaders = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 29: // STATE 40
		;
	/* 0 */	((P1 *)_this)->know_winner = trpt->bup.oval;
		;
		;
		goto R999;

	case 30: // STATE 42
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 31: // STATE 49
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM :notrace: */

	case 32: // STATE 1
		;
		;
		;
		goto R999;

	case 33: // STATE 2
		;
		;
		;
		goto R999;

	case 34: // STATE 7
		;
		;
		;
		goto R999;

	case 35: // STATE 8
		;
		;
		;
		goto R999;

	case 36: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;
	}

