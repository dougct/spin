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
		unrecv(((P1 *)_this)->child, XX-1, 0, ((P1 *)_this)->result, 1);
		((P1 *)_this)->result = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 6: // STATE 4
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC fact */

	case 7: // STATE 1
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 8: // STATE 2
		;
		_m = unsend(((P0 *)_this)->p);
		;
		goto R999;
;
		;
		
	case 10: // STATE 4
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 11: // STATE 5
		;
		XX = 1;
		unrecv(((P0 *)_this)->child, XX-1, 0, ((P0 *)_this)->result, 1);
		((P0 *)_this)->result = trpt->bup.oval;
		;
		;
		goto R999;

	case 12: // STATE 6
		;
		_m = unsend(((P0 *)_this)->p);
		;
		goto R999;

	case 13: // STATE 9
		;
		p_restor(II);
		;
		;
		goto R999;
	}

