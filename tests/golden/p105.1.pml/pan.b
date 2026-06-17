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

	case 6: // STATE 4
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 7: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC user */

	case 8: // STATE 1
		;
		XX = 1;
		unrecv(now.sema, XX-1, 0, 0, 1);
		;
		;
		goto R999;

	case 9: // STATE 2
		;
		_m = unsend(now.sema);
		;
		goto R999;

	case 10: // STATE 3
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC dijkstra */

	case 11: // STATE 1
		;
		_m = unsend(now.sema);
		;
		goto R999;

	case 12: // STATE 2
		;
		XX = 1;
		unrecv(now.sema, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 13: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;
	}

