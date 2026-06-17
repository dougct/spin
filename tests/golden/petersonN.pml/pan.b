	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM bounded_bypass */
;
		;
		;
		;
		
	case 5: // STATE 11
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC user */

	case 6: // STATE 1
		;
		((P0 *)_this)->k = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 8: // STATE 3
		;
		now.flag[ Index(((P0 *)_this)->_pid, 5) ] = trpt->bup.oval;
		;
		goto R999;

	case 9: // STATE 4
		;
		now.turn[ Index(((P0 *)_this)->k, 5) ] = trpt->bup.oval;
		;
		goto R999;

	case 10: // STATE 5
		;
		((P0 *)_this)->j = trpt->bup.oval;
		;
		goto R999;

	case 11: // STATE 7
		;
		((P0 *)_this)->j = trpt->bup.oval;
		;
		goto R999;
;
		;
		;
		;
		;
		;
		
	case 15: // STATE 11
		;
		((P0 *)_this)->j = trpt->bup.oval;
		;
		goto R999;

	case 16: // STATE 19
		;
		((P0 *)_this)->k = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->j = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 17: // STATE 19
		;
		((P0 *)_this)->k = trpt->bup.oval;
		;
		goto R999;

	case 18: // STATE 25
		;
		now.ncrit = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 20: // STATE 27
		;
		now.ncrit = trpt->bup.oval;
		;
		goto R999;

	case 21: // STATE 28
		;
		now.flag[ Index(((P0 *)_this)->_pid, 5) ] = trpt->bup.oval;
		;
		goto R999;
	}

