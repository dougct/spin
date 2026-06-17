	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC cr */

	case 3: // STATE 1
		;
		now.a[0] = trpt->bup.oval;
		;
		goto R999;

	case 4: // STATE 2
		;
		now.a[1] = trpt->bup.oval;
		;
		goto R999;

	case 5: // STATE 3
		;
		now.a[2] = trpt->bup.oval;
		;
		goto R999;

	case 6: // STATE 4
		;
		now.a[3] = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 5
		;
		now.a[4] = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 6
		;
		now.b[0] = trpt->bup.oval;
		;
		goto R999;

	case 9: // STATE 7
		;
		now.b[1] = trpt->bup.oval;
		;
		goto R999;

	case 10: // STATE 8
		;
		now.b[2] = trpt->bup.oval;
		;
		goto R999;

	case 11: // STATE 9
		;
		now.b[3] = trpt->bup.oval;
		;
		goto R999;

	case 12: // STATE 10
		;
		now.b[4] = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 11
		;
		now.c[0] = trpt->bup.oval;
		;
		goto R999;

	case 14: // STATE 12
		;
		now.c[1] = trpt->bup.oval;
		;
		goto R999;

	case 15: // STATE 13
		;
		now.c[2] = trpt->bup.oval;
		;
		goto R999;

	case 16: // STATE 14
		;
		now.c[3] = trpt->bup.oval;
		;
		goto R999;

	case 17: // STATE 15
		;
		now.c[4] = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 19: // STATE 17
		;
		((P0 *)_this)->i = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 21: // STATE 19
		;
		((P0 *)_this)->j = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 23: // STATE 21
		;
		((P0 *)_this)->k = trpt->bup.oval;
		;
		goto R999;
;
		;
		;
		;
		
	case 26: // STATE 29
		;
		p_restor(II);
		;
		;
		goto R999;
	}

