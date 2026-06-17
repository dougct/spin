	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC low */
;
		;
		;
		;
		
	case 5: // STATE 3
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC high */

	case 6: // STATE 1
		;
		((P1 *)_this)->_priority = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 3
		;
		now.cnt = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 4
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC medium */

	case 9: // STATE 1
		;
		((P0 *)pptr((trpt->o_priority >> 8)))->_priority = trpt->o_priority & 255;
		;
		goto R999;
;
		;
		
	case 11: // STATE 3
		;
		now.cnt = trpt->bup.oval;
		;
		goto R999;

	case 12: // STATE 4
		;
		p_restor(II);
		;
		;
		goto R999;
	}

