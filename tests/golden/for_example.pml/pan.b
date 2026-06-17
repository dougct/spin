	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */

	case 3: // STATE 3
		;
		((P0 *)_this)->foo.c = trpt->bup.ovals[2];
		((P0 *)_this)->foo.i = trpt->bup.ovals[1];
		((P0 *)_this)->foo.b = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 4: // STATE 4
		;
		_m = unsend(((P0 *)_this)->x);
		;
		goto R999;

	case 5: // STATE 7
		;
		((P0 *)_this)->foo.c = trpt->bup.ovals[2];
		((P0 *)_this)->foo.i = trpt->bup.ovals[1];
		((P0 *)_this)->foo.b = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 6: // STATE 8
		;
		_m = unsend(((P0 *)_this)->x);
		;
		goto R999;

	case 7: // STATE 9
		;
		_m = unsend(((P0 *)_this)->x);
		;
		goto R999;

	case 8: // STATE 11
		;
		((P0 *)_this)->_f0r_t3mp_2_ = trpt->bup.ovals[1];
		((P0 *)_this)->i = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 10: // STATE 13
		;
		XX = 1;
		unrecv(((P0 *)_this)->x, XX-1, 0, ((int)((P0 *)_this)->foo.b), 1);
		unrecv(((P0 *)_this)->x, XX-1, 1, ((P0 *)_this)->foo.i, 0);
		unrecv(((P0 *)_this)->x, XX-1, 2, ((P0 *)_this)->foo.c, 0);
		((P0 *)_this)->foo.b = trpt->bup.ovals[0];
		((P0 *)_this)->foo.i = trpt->bup.ovals[1];
		((P0 *)_this)->foo.c = trpt->bup.ovals[2];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 11: // STATE 14
		;
		_m = unsend(((P0 *)_this)->x);
		;
		goto R999;
;
		;
		
	case 13: // STATE 17
		;
		((P0 *)_this)->_f0r_t3mp_2_ = trpt->bup.ovals[1];
		((P0 *)_this)->i = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 14: // STATE 23
		;
		p_restor(II);
		;
		;
		goto R999;
	}

