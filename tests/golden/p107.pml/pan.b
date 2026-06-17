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

	case 5: // STATE 4
		;
		_m = unsend(((P1 *)_this)->AtoB);
		;
		goto R999;

	case 6: // STATE 5
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC transfer */

	case 7: // STATE 1
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 2, 1);
		unrecv(((P0 *)_this)->inp, XX-1, 1, ((int)((P0 *)_this)->o), 0);
		((P0 *)_this)->o = trpt->bup.oval;
		;
		;
		goto R999;

	case 8: // STATE 2
		;
		XX = 1;
		unrecv(((P0 *)_this)->chin, XX-1, 0, 4, 1);
		unrecv(((P0 *)_this)->chin, XX-1, 1, ((int)((P0 *)_this)->i), 0);
		((P0 *)_this)->i = trpt->bup.oval;
		;
		;
		goto R999;

	case 9: // STATE 3
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 10: // STATE 4
		;
		_m = unsend(((P0 *)_this)->chout);
		;
		goto R999;

	case 11: // STATE 5
		;
		XX = 1;
		unrecv(((P0 *)_this)->chin, XX-1, 0, 5, 1);
		unrecv(((P0 *)_this)->chin, XX-1, 1, ((int)((P0 *)_this)->i), 0);
		((P0 *)_this)->i = trpt->bup.oval;
		;
		;
		goto R999;

	case 12: // STATE 6
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 13: // STATE 7
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 2, 1);
		unrecv(((P0 *)_this)->inp, XX-1, 1, ((int)((P0 *)_this)->o), 0);
		((P0 *)_this)->o = trpt->bup.oval;
		;
		;
		goto R999;

	case 14: // STATE 8
		;
		_m = unsend(((P0 *)_this)->chout);
		;
		goto R999;

	case 15: // STATE 9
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

	case 16: // STATE 10
		;
		_m = unsend(((P0 *)_this)->chout);
		;
		goto R999;

	case 17: // STATE 14
		;
		p_restor(II);
		;
		;
		goto R999;
	}

