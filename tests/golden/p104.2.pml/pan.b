	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */

	case 3: // STATE 1
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 4: // STATE 2
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 5: // STATE 3
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 6: // STATE 4
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 7: // STATE 5
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 8: // STATE 6
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 9: // STATE 7
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 10: // STATE 8
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC merge */

	case 11: // STATE 1
		;
		XX = 1;
		unrecv(now.large, XX-1, 0, ((P1 *)_this)->cargo, 1);
		((P1 *)_this)->cargo = trpt->bup.oval;
		;
		;
		goto R999;

	case 12: // STATE 2
		;
		XX = 1;
		unrecv(now.small, XX-1, 0, ((P1 *)_this)->cargo, 1);
		((P1 *)_this)->cargo = trpt->bup.oval;
		;
		;
		goto R999;

	case 13: // STATE 5
		;
		_m = unsend(now.inp);
		;
		goto R999;

	case 14: // STATE 9
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC split */

	case 15: // STATE 1
		;
		XX = 1;
		unrecv(now.inp, XX-1, 0, ((P0 *)_this)->cargo, 1);
		((P0 *)_this)->cargo = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 17: // STATE 3
		;
		_m = unsend(now.large);
		;
		goto R999;
;
		;
		
	case 19: // STATE 5
		;
		_m = unsend(now.small);
		;
		goto R999;

	case 20: // STATE 11
		;
		p_restor(II);
		;
		;
		goto R999;
	}

