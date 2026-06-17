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

		 /* PROC B */

	case 6: // STATE 1
		;
	/* 0 */	((P1 *)_this)->state = trpt->bup.ovals[1];
		XX = 1;
		unrecv(now.name, XX-1, 0, 33, 1);
		unrecv(now.name, XX-1, 1, ((int)((P1 *)_this)->state), 0);
		((P1 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 7: // STATE 2
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC A */

	case 8: // STATE 1
		;
		_m = unsend(now.name);
		;
		goto R999;

	case 9: // STATE 2
		;
		_m = unsend(now.name);
		;
		goto R999;

	case 10: // STATE 3
		;
		p_restor(II);
		;
		;
		goto R999;
	}

