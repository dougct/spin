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
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC B */

	case 6: // STATE 1
		;
		now.y = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 2
		;
		now.t = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 9: // STATE 4
		;
		now.bin = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 11: // STATE 6
		;
		now.bin = trpt->bup.oval;
		;
		goto R999;

	case 12: // STATE 7
		;
		now.y = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 8
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC A */

	case 14: // STATE 1
		;
		now.x = trpt->bup.oval;
		;
		goto R999;

	case 15: // STATE 2
		;
		now.t = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 17: // STATE 4
		;
		now.ain = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 19: // STATE 6
		;
		now.ain = trpt->bup.oval;
		;
		goto R999;

	case 20: // STATE 7
		;
		now.x = trpt->bup.oval;
		;
		goto R999;

	case 21: // STATE 8
		;
		p_restor(II);
		;
		;
		goto R999;
	}

