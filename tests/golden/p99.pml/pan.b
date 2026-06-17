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
		_m = unsend(((P2 *)_this)->qname[0]);
		;
		goto R999;

	case 6: // STATE 4
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC B */

	case 7: // STATE 1
		;
		XX = 1;
		unrecv(((P1 *)_this)->qforb, XX-1, 0, ((P1 *)_this)->x, 1);
		((P1 *)_this)->x = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 9: // STATE 3
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC A */

	case 10: // STATE 1
		;
		XX = 1;
		unrecv(((P0 *)_this)->q1, XX-1, 0, ((P0 *)_this)->q2, 1);
		((P0 *)_this)->q2 = trpt->bup.oval;
		;
		;
		goto R999;

	case 11: // STATE 2
		;
		_m = unsend(((P0 *)_this)->q2);
		;
		goto R999;

	case 12: // STATE 3
		;
		p_restor(II);
		;
		;
		goto R999;
	}

