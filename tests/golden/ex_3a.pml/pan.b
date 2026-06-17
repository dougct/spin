	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM invariant */
;
		
	case 3: // STATE 1
		goto R999;

	case 4: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC p */

	case 5: // STATE 1
		;
		now.b[ Index(((P0 *)_this)->i, 2) ] = trpt->bup.oval;
		;
		goto R999;

	case 6: // STATE 2
		;
	/* 0 */	((P0 *)_this)->k = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 8: // STATE 6
		;
		((P0 *)_this)->k = trpt->bup.oval;
		;
		goto R999;

	case 9: // STATE 14
		;
		now.b[ Index(((P0 *)_this)->i, 2) ] = trpt->bup.oval;
		;
		goto R999;
	}

