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
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC split */

	case 5: // STATE 1
		;
		XX = 1;
		unrecv(now.inp, XX-1, 0, ((P0 *)_this)->cargo, 1);
		((P0 *)_this)->cargo = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 7: // STATE 3
		;
		_m = unsend(now.large);
		;
		goto R999;
;
		;
		
	case 9: // STATE 5
		;
		_m = unsend(now.small);
		;
		goto R999;

	case 10: // STATE 11
		;
		p_restor(II);
		;
		;
		goto R999;
	}

