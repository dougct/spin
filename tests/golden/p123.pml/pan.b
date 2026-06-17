	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM never_0 */
;
		;
		;
		;
		;
		;
		;
		;
		
	case 7: // STATE 17
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC :init: */

	case 8: // STATE 1
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 9: // STATE 2
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 10: // STATE 4
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC Receiver */

	case 11: // STATE 1
		;
		XX = 1;
		unrecv(now.receiver, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 12: // STATE 2
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 13: // STATE 4
		;
		XX = 1;
		unrecv(now.receiver, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 14: // STATE 5
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 15: // STATE 6
		;
	/* 0 */	((P1 *)_this)->any = trpt->bup.ovals[1];
		XX = 1;
		unrecv(now.receiver, XX-1, 0, ((int)((P1 *)_this)->any), 1);
		((P1 *)_this)->any = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 16: // STATE 10
		;
		XX = 1;
		unrecv(now.receiver, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 17: // STATE 11
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 18: // STATE 13
		;
		XX = 1;
		unrecv(now.receiver, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 19: // STATE 14
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 20: // STATE 15
		;
	/* 0 */	((P1 *)_this)->any = trpt->bup.ovals[1];
		XX = 1;
		unrecv(now.receiver, XX-1, 0, ((int)((P1 *)_this)->any), 1);
		((P1 *)_this)->any = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

		 /* PROC Sender */

	case 21: // STATE 1
		;
		_m = unsend(now.receiver);
		;
		goto R999;

	case 22: // STATE 2
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 23: // STATE 4
		;
	/* 0 */	((P0 *)_this)->any = trpt->bup.ovals[1];
		XX = 1;
		unrecv(now.sender, XX-1, 0, ((int)((P0 *)_this)->any), 1);
		((P0 *)_this)->any = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 25: // STATE 11
		;
		_m = unsend(now.receiver);
		;
		goto R999;

	case 26: // STATE 12
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 27: // STATE 14
		;
	/* 0 */	((P0 *)_this)->any = trpt->bup.ovals[1];
		XX = 1;
		unrecv(now.sender, XX-1, 0, ((int)((P0 *)_this)->any), 1);
		((P0 *)_this)->any = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
			}

