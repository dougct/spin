	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC client */
;
		;
		;
		;
		
	case 5: // STATE 3
		;
		now.request = trpt->bup.oval;
		;
		goto R999;

	case 6: // STATE 5
		;
		now.cnt = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 8: // STATE 7
		;
		now.cnt = trpt->bup.oval;
		;
		goto R999;

	case 9: // STATE 8
		;
		now.respond = trpt->bup.oval;
		;
		goto R999;

	case 10: // STATE 12
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC server */
;
		;
		
	case 12: // STATE 2
		;
		now.respond = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 14: // STATE 4
		;
		now.request = trpt->bup.oval;
		;
		goto R999;

	case 15: // STATE 8
		;
		p_restor(II);
		;
		;
		goto R999;
	}

