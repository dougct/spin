	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM p1 */
;
		;
		;
		;
		
	case 5: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC :init: */

	case 6: // STATE 1
		;
		_m = unsend(now.q);
		;
		goto R999;

	case 7: // STATE 2
		;
		_m = unsend(now.q);
		;
		goto R999;

	case 8: // STATE 3
		;
		_m = unsend(now.q);
		;
		goto R999;

	case 9: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC zune */

	case 10: // STATE 1
		;
		XX = 1;
		unrecv(now.q, XX-1, 0, ((P0 *)_this)->days, 1);
		((P0 *)_this)->days = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		;
		;
		
	case 13: // STATE 6
		;
		((P0 *)_this)->year = trpt->bup.ovals[1];
		((P0 *)_this)->days = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 14: // STATE 12
		;
		((P0 *)_this)->year = trpt->bup.ovals[1];
		((P0 *)_this)->days = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		
	case 16: // STATE 24
		goto R999;

	case 17: // STATE 26
		;
		p_restor(II);
		;
		;
		goto R999;
	}

