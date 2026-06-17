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
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC station */
;
		;
		
	case 7: // STATE 3
		;
		((P0 *)_this)->c = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 5
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, ((int)((P0 *)_this)->v), 1);
		unrecv(((P0 *)_this)->inp, XX-1, 1, ((int)((P0 *)_this)->din), 0);
		((P0 *)_this)->v = trpt->bup.ovals[0];
		((P0 *)_this)->din = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 9: // STATE 6
		;
		((P0 *)_this)->c = trpt->bup.oval;
		;
		goto R999;

	case 10: // STATE 7
		;
		((P0 *)_this)->c = trpt->bup.oval;
		;
		goto R999;

	case 11: // STATE 10
		;
	/* 0 */	((P0 *)_this)->c = trpt->bup.oval;
		;
		;
		goto R999;

	case 12: // STATE 12
		;
		((P0 *)_this)->gotack = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 16
		;
	/* 1 */	((P0 *)_this)->everaccepted = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->phased = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 14: // STATE 22
		;
		((P0 *)_this)->phase = trpt->bup.ovals[3];
		((P0 *)_this)->phased = trpt->bup.ovals[2];
		((P0 *)_this)->everaccepted = trpt->bup.ovals[1];
		((P0 *)_this)->prev_din = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;

	case 15: // STATE 26
		;
	/* 0 */	((P0 *)_this)->c = trpt->bup.oval;
		;
		;
		goto R999;

	case 16: // STATE 30
		;
	/* 0 */	((P0 *)_this)->gotack = trpt->bup.oval;
		;
		;
		goto R999;

	case 17: // STATE 31
		;
	/* 0 */	((P0 *)_this)->everfetched = trpt->bup.oval;
		;
		;
		goto R999;

	case 18: // STATE 37
		;
		((P0 *)_this)->everfetched = trpt->bup.ovals[1];
		((P0 *)_this)->dout = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 19: // STATE 37
		;
		((P0 *)_this)->everfetched = trpt->bup.oval;
		;
		goto R999;

	case 20: // STATE 41
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 21: // STATE 42
		;
		((P0 *)_this)->gotack = trpt->bup.oval;
		;
		goto R999;

	case 22: // STATE 46
		;
		p_restor(II);
		;
		;
		goto R999;
	}

