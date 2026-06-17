	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */

	case 3: // STATE 1
		;
		;
		delproc(0, now._nr_pr-1);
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
		((P3 *)_this)->proc = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 5
		;
	/* 0 */	((P3 *)_this)->proc = trpt->bup.oval;
		;
		;
		goto R999;

	case 8: // STATE 10
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 9: // STATE 12
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC right */

	case 10: // STATE 1
		;
	/* 0 */	((P2 *)_this)->biggest = trpt->bup.ovals[1];
		XX = 1;
		unrecv(((P2 *)_this)->inp, XX-1, 0, ((int)((P2 *)_this)->biggest), 1);
		((P2 *)_this)->biggest = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 11: // STATE 2
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC middle */

	case 12: // STATE 1
		;
		((P1 *)_this)->counter = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 2
		;
		XX = 1;
		unrecv(((P1 *)_this)->inp, XX-1, 0, ((int)((P1 *)_this)->myval), 1);
		((P1 *)_this)->myval = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 15: // STATE 4
		;
		XX = 1;
		unrecv(((P1 *)_this)->inp, XX-1, 0, ((int)((P1 *)_this)->nextval), 1);
		((P1 *)_this)->nextval = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 17: // STATE 12
		;
		((P1 *)_this)->counter = trpt->bup.oval;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;
;
		;
		
	case 19: // STATE 12
		;
		((P1 *)_this)->counter = trpt->bup.ovals[1];
		((P1 *)_this)->myval = trpt->bup.ovals[0];
		_m = unsend(((P1 *)_this)->out);
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 20: // STATE 12
		;
		((P1 *)_this)->counter = trpt->bup.oval;
		;
		goto R999;

	case 21: // STATE 13
		;
	/* 0 */	((P1 *)_this)->counter = trpt->bup.oval;
		;
		;
		goto R999;

	case 22: // STATE 18
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC left */

	case 23: // STATE 2
		;
		((P0 *)_this)->seed = trpt->bup.ovals[1];
		((P0 *)_this)->counter = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 24: // STATE 4
		;
		((P0 *)_this)->counter = trpt->bup.oval;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 25: // STATE 5
		;
	/* 0 */	((P0 *)_this)->counter = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 27: // STATE 11
		;
		((P0 *)_this)->seed = trpt->bup.oval;
		;
		goto R999;

	case 28: // STATE 11
		;
		((P0 *)_this)->seed = trpt->bup.oval;
		;
		goto R999;

	case 29: // STATE 15
		;
		p_restor(II);
		;
		;
		goto R999;
	}

