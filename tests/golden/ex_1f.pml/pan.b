	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */

	case 3: // STATE 1
		;
		_m = unsend(((P0 *)_this)->dummy);
		;
		goto R999;

	case 4: // STATE 2
		;
		_m = unsend(((P0 *)_this)->dummy);
		;
		goto R999;

	case 5: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;
	}

