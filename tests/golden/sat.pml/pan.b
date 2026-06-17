	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC P */

	case 3: // STATE 1
		;
		((P0 *)_this)->a = trpt->bup.oval;
		;
		goto R999;

	case 4: // STATE 2
		;
		((P0 *)_this)->a = trpt->bup.oval;
		;
		goto R999;

	case 5: // STATE 5
		;
		((P0 *)_this)->b = trpt->bup.oval;
		;
		goto R999;

	case 6: // STATE 6
		;
		((P0 *)_this)->b = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 9
		;
		((P0 *)_this)->c = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 10
		;
		((P0 *)_this)->c = trpt->bup.oval;
		;
		goto R999;
;
		
	case 9: // STATE 13
		goto R999;

	case 10: // STATE 14
		;
		p_restor(II);
		;
		;
		goto R999;
	}

