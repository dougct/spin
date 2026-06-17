	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */

	case 3: // STATE 1
		;
		XX = 1;
		unrecv(now.STDIN, XX-1, 0, now.c, 1);
		now.c = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		;
		;
		
	case 6: // STATE 5
		;
		now.nc = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 6
		;
		now.nl = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 8
		;
		now.nc = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 10: // STATE 12
		;
		((P0 *)_this)->inword = trpt->bup.oval;
		;
		goto R999;

	case 11: // STATE 14
		;
	/* 0 */	((P0 *)_this)->inword = trpt->bup.oval;
		;
		;
		goto R999;

	case 12: // STATE 15
		;
		nw = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 16
		;
		((P0 *)_this)->inword = trpt->bup.oval;
		;
		goto R999;
;
		;
		;
		;
		
	case 16: // STATE 27
		;
		p_restor(II);
		;
		;
		goto R999;
	}

