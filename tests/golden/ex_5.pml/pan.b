	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC server */

	case 3: // STATE 1
		;
		now.r_lock = trpt->bup.oval;
		;
		goto R999;
;
		;
		;
		;
		
	case 6: // STATE 5
		;
		now.sleep_q = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 7
		;
		now.r_want = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 9: // STATE 9
		;
		now.State = trpt->bup.oval;
		;
		goto R999;

	case 10: // STATE 13
		;
		now.sleep_q = trpt->bup.oval;
		;
		goto R999;

		 /* PROC client */

	case 11: // STATE 2
		;
		now.lk = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 13: // STATE 5
		;
		now.r_want = trpt->bup.oval;
		;
		goto R999;

	case 14: // STATE 6
		;
		now.State = trpt->bup.oval;
		;
		goto R999;

	case 15: // STATE 7
		;
		now.lk = trpt->bup.oval;
		;
		goto R999;
;
		;
		;
		;
		
	case 18: // STATE 15
		;
		now.r_lock = trpt->bup.oval;
		;
		goto R999;

	case 19: // STATE 16
		;
		now.lk = trpt->bup.oval;
		;
		goto R999;
	}

