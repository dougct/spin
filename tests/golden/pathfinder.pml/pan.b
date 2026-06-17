	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC low */

	case 3: // STATE 1
		;
		l_state = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 5: // STATE 3
		;
		now.mutex = trpt->bup.oval;
		;
		goto R999;

	case 6: // STATE 5
		;
		l_state = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 6
		;
		l_state = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 7
		;
		now.mutex = trpt->bup.oval;
		;
		goto R999;

	case 9: // STATE 12
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC high */

	case 10: // STATE 1
		;
		now.h_state = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 12: // STATE 3
		;
		now.mutex = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 5
		;
		now.h_state = trpt->bup.oval;
		;
		goto R999;

	case 14: // STATE 6
		;
		now.h_state = trpt->bup.oval;
		;
		goto R999;

	case 15: // STATE 7
		;
		now.mutex = trpt->bup.oval;
		;
		goto R999;

	case 16: // STATE 12
		;
		p_restor(II);
		;
		;
		goto R999;
	}

