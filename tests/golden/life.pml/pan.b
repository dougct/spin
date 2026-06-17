	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */

	case 3: // STATE 1
		;
		now.board[ Index((((((1-now.which)*5)*5)+(2*5))+1), 72) ] = trpt->bup.oval;
		;
		goto R999;

	case 4: // STATE 2
		;
		now.board[ Index((((((1-now.which)*5)*5)+(2*5))+2), 72) ] = trpt->bup.oval;
		;
		goto R999;

	case 5: // STATE 3
		;
		now.board[ Index((((((1-now.which)*5)*5)+(2*5))+3), 72) ] = trpt->bup.oval;
		;
		goto R999;

	case 6: // STATE 4
		;
		((P1 *)_this)->x = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 6
		;
		((P1 *)_this)->y = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 9: // STATE 8
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 10: // STATE 9
		;
		((P1 *)_this)->y = trpt->bup.oval;
		;
		goto R999;

	case 11: // STATE 15
		;
		((P1 *)_this)->x = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 13: // STATE 23
		;
		now.which = trpt->bup.oval;
		;
		goto R999;

	case 14: // STATE 24
		;
		((P1 *)_this)->x = trpt->bup.oval;
		;
		goto R999;

	case 15: // STATE 26
		;
		((P1 *)_this)->y = trpt->bup.oval;
		;
		goto R999;
;
		;
		;
		;
		
	case 18: // STATE 35
		;
		((P1 *)_this)->y = trpt->bup.oval;
		;
		goto R999;

	case 19: // STATE 35
		;
		((P1 *)_this)->y = trpt->bup.oval;
		;
		goto R999;

	case 20: // STATE 35
		;
		((P1 *)_this)->y = trpt->bup.oval;
		;
		goto R999;

	case 21: // STATE 42
		;
		((P1 *)_this)->x = trpt->bup.oval;
		;
		goto R999;

	case 22: // STATE 42
		;
		((P1 *)_this)->x = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 24: // STATE 50
		;
		now.moveall = trpt->bup.oval;
		;
		goto R999;

	case 25: // STATE 54
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC cell */
	case 26: // STATE 40
		sv_restor();
		goto R999;
;
		;
		
	case 28: // STATE 45
		;
		p_restor(II);
		;
		;
		goto R999;
	}

