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
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC C */

	case 7: // STATE 1
		;
		XX = 1;
		unrecv(now.ch, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 8: // STATE 2
		;
		XX = 1;
		unrecv(now.ch, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 9: // STATE 5
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC B */

	case 10: // STATE 1
		;
		_m = unsend(now.ch);
		;
		goto R999;

	case 11: // STATE 2
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC A */

	case 12: // STATE 1
		;
		_m = unsend(now.ch);
		;
		goto R999;

	case 13: // STATE 2
		;
		p_restor(II);
		;
		;
		goto R999;
	}

