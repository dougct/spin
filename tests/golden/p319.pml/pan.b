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

	case 7: // STATE 5
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 8: // STATE 6
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 9: // STATE 8
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC station */

	case 10: // STATE 1
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 11: // STATE 3
		;
		now.busy[ Index(((P0 *)_this)->id, 3) ] = trpt->bup.oval;
		;
		goto R999;

	case 12: // STATE 5
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 13: // STATE 6
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 14: // STATE 7
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 15: // STATE 8
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 16: // STATE 13
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 17: // STATE 14
		;
		now.busy[ Index(((P0 *)_this)->id, 3) ] = trpt->bup.oval;
		;
		goto R999;

	case 18: // STATE 16
		;
		now.busy[ Index(((P0 *)_this)->id, 3) ] = trpt->bup.oval;
		;
		goto R999;

	case 19: // STATE 18
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 20: // STATE 19
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 21: // STATE 20
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 22: // STATE 21
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 23: // STATE 22
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 24: // STATE 27
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 25: // STATE 28
		;
		now.busy[ Index(((P0 *)_this)->id, 3) ] = trpt->bup.oval;
		;
		goto R999;

	case 26: // STATE 32
		;
		p_restor(II);
		;
		;
		goto R999;
	}

