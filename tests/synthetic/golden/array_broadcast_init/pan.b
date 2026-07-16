	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC P */

	case 3: // STATE 1
		;
		((P0 *)_this)->_1_1_a[0] = trpt->bup.oval;
		;
		goto R999;

	case 4: // STATE 3
		;
		p_restor(II);
		;
		;
		goto R999;
	}

