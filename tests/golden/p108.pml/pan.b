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
		XX = 1;
		unrecv(((P1 *)_this)->ch, XX-1, 0, ((P1 *)_this)->ans, 1);
		((P1 *)_this)->ans = trpt->bup.oval;
		;
		;
		goto R999;
;
		
	case 5: // STATE 3
		goto R999;

	case 6: // STATE 5
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC ack */

	case 7: // STATE 2
		;
		((P0 *)_this)->ans = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->a = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 9: // STATE 4
		;
	/* 0 */	((P0 *)_this)->b = trpt->bup.oval;
		;
		;
		goto R999;

	case 10: // STATE 5
		;
	/* 0 */	((P0 *)_this)->a = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;
;
		;
		
	case 12: // STATE 7
		;
	/* 0 */	((P0 *)_this)->b = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 13: // STATE 8
		;
		XX = 1;
		unrecv(((P0 *)_this)->ch2, XX-1, 0, ((P0 *)_this)->ans, 1);
		((P0 *)_this)->ans = trpt->bup.oval;
		;
		;
		goto R999;

	case 14: // STATE 9
		;
	/* 1 */	((P0 *)_this)->ans = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->a = trpt->bup.ovals[0];
		;
		delproc(0, now._nr_pr-1);
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 15: // STATE 12
		;
		XX = 1;
		unrecv(((P0 *)_this)->ch2, XX-1, 0, ((P0 *)_this)->ans, 1);
		((P0 *)_this)->ans = trpt->bup.oval;
		;
		;
		goto R999;

	case 16: // STATE 15
		;
		_m = unsend(((P0 *)_this)->ch1);
		;
		goto R999;

	case 17: // STATE 16
		;
		p_restor(II);
		;
		;
		goto R999;
	}

