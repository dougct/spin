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

	case 4: // STATE 4
		;
		((P1 *)_this)->package = trpt->bup.ovals[2];
		((P1 *)_this)->snack = trpt->bup.ovals[1];
		((P1 *)_this)->numbers = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 5: // STATE 9
		;
		_m = unsend(now.q);
		;
		goto R999;
;
		;
		
	case 7: // STATE 11
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC recipient */
;
		
	case 8: // STATE 1
		goto R999;

	case 9: // STATE 8
		;
		XX = 1;
		unrecv(now.q, XX-1, 0, ((P0 *)_this)->a, 1);
		unrecv(now.q, XX-1, 1, ((P0 *)_this)->b, 0);
		unrecv(now.q, XX-1, 2, ((P0 *)_this)->c, 0);
		unrecv(now.q, XX-1, 3, trpt->bup.ovals[3], 0);
		((P0 *)_this)->a = trpt->bup.ovals[0];
		((P0 *)_this)->b = trpt->bup.ovals[1];
		((P0 *)_this)->c = trpt->bup.ovals[2];
		;
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;
;
		
	case 10: // STATE 9
		goto R999;

	case 11: // STATE 14
		;
		XX = 1;
		unrecv(now.q, XX-1, 0, ((P0 *)_this)->c, 1);
		unrecv(now.q, XX-1, 1, ((P0 *)_this)->a, 0);
		unrecv(now.q, XX-1, 2, ((P0 *)_this)->b, 0);
		unrecv(now.q, XX-1, 3, trpt->bup.ovals[3], 0);
		((P0 *)_this)->c = trpt->bup.ovals[0];
		((P0 *)_this)->a = trpt->bup.ovals[1];
		((P0 *)_this)->b = trpt->bup.ovals[2];
		;
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;
;
		
	case 12: // STATE 15
		goto R999;

	case 13: // STATE 20
		;
		p_restor(II);
		;
		;
		goto R999;
	}

