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

	case 4: // STATE 2
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 5: // STATE 3
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 6: // STATE 5
		;
		_m = unsend(((P2 *)_this)->AtoB);
		;
		goto R999;

	case 7: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC channel */

	case 8: // STATE 1
		;
		XX = 1;
		unrecv(((P1 *)_this)->inp, XX-1, 0, ((int)((P1 *)_this)->mt), 1);
		unrecv(((P1 *)_this)->inp, XX-1, 1, ((int)((P1 *)_this)->md), 0);
		((P1 *)_this)->mt = trpt->bup.ovals[0];
		((P1 *)_this)->md = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 9: // STATE 2
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 10: // STATE 3
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 11: // STATE 9
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC transfer */

	case 12: // STATE 1
		;
		((P0 *)_this)->o = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 2
		;
		XX = 1;
		unrecv(((P0 *)_this)->chin, XX-1, 0, 2, 1);
		unrecv(((P0 *)_this)->chin, XX-1, 1, ((int)((P0 *)_this)->i), 0);
		((P0 *)_this)->i = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 15: // STATE 4
		;
		_m = unsend(((P0 *)_this)->chout);
		;
		goto R999;

	case 16: // STATE 5
		;
	/* 0 */	((P0 *)_this)->i = trpt->bup.ovals[1];
		XX = 1;
		unrecv(((P0 *)_this)->chin, XX-1, 0, 3, 1);
		unrecv(((P0 *)_this)->chin, XX-1, 1, ((int)((P0 *)_this)->i), 0);
		((P0 *)_this)->i = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 17: // STATE 7
		;
		((P0 *)_this)->o = trpt->bup.oval;
		;
		goto R999;

	case 18: // STATE 9
		;
		((P0 *)_this)->o = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->o = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 19: // STATE 12
		;
		_m = unsend(((P0 *)_this)->chout);
		;
		goto R999;

	case 20: // STATE 13
		;
	/* 0 */	((P0 *)_this)->i = trpt->bup.ovals[1];
		XX = 1;
		unrecv(((P0 *)_this)->chin, XX-1, 0, 1, 1);
		unrecv(((P0 *)_this)->chin, XX-1, 1, ((int)((P0 *)_this)->i), 0);
		((P0 *)_this)->i = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 21: // STATE 14
		;
		_m = unsend(((P0 *)_this)->chout);
		;
		goto R999;

	case 22: // STATE 18
		;
		p_restor(II);
		;
		;
		goto R999;
	}

