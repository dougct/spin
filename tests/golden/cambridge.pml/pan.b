	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC Receiver */

	case 3: // STATE 1
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, trpt->bup.ovals[0], 1);
		unrecv(now.recv, XX-1, 1, trpt->bup.ovals[1], 0);
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 4: // STATE 3
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, 1, 1);
		unrecv(now.recv, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 5: // STATE 6
		;
		((P1 *)_this)->Nexp = trpt->bup.ovals[1];
		((P1 *)_this)->n = trpt->bup.ovals[0];
		_m = unsend(now.sender);
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 6: // STATE 8
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, 3, 1);
		unrecv(now.recv, XX-1, 1, ((int)((P1 *)_this)->m), 0);
		((P1 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 8: // STATE 13
		;
		((P1 *)_this)->Nexp = trpt->bup.ovals[1];
		((P1 *)_this)->n = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 9: // STATE 14
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 10: // STATE 16
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 11: // STATE 21
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, 2, 1);
		unrecv(now.recv, XX-1, 1, ((int)((P1 *)_this)->m), 0);
		((P1 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 13: // STATE 24
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 14: // STATE 30
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, trpt->bup.ovals[0], 1);
		unrecv(now.recv, XX-1, 1, trpt->bup.ovals[1], 0);
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 15: // STATE 32
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, 1, 1);
		unrecv(now.recv, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 16: // STATE 34
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, 3, 1);
		unrecv(now.recv, XX-1, 1, ((int)((P1 *)_this)->m), 0);
		((P1 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 17: // STATE 35
		;
	/* 0 */	((P1 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 19: // STATE 43
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, 2, 1);
		unrecv(now.recv, XX-1, 1, ((int)((P1 *)_this)->m), 0);
		((P1 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;
;
		
	case 20: // STATE 46
		goto R999;

	case 21: // STATE 48
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 22: // STATE 54
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, trpt->bup.ovals[0], 1);
		unrecv(now.recv, XX-1, 1, trpt->bup.ovals[1], 0);
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 23: // STATE 56
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, 1, 1);
		unrecv(now.recv, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 24: // STATE 58
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, 3, 1);
		unrecv(now.recv, XX-1, 1, ((int)((P1 *)_this)->m), 0);
		((P1 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 25: // STATE 61
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 26: // STATE 62
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 27: // STATE 68
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 28: // STATE 69
		;
		XX = 1;
		unrecv(now.recv, XX-1, 0, trpt->bup.ovals[0], 1);
		unrecv(now.recv, XX-1, 1, trpt->bup.ovals[1], 0);
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 29: // STATE 71
		;
	/* 0 */	((P1 *)_this)->m = trpt->bup.ovals[2];
		XX = 1;
		unrecv(now.recv, XX-1, 0, ((int)((P1 *)_this)->t), 1);
		unrecv(now.recv, XX-1, 1, ((int)((P1 *)_this)->m), 0);
		((P1 *)_this)->t = trpt->bup.ovals[0];
		((P1 *)_this)->m = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 30: // STATE 74
		;
		((P1 *)_this)->Nexp = trpt->bup.ovals[2];
		((P1 *)_this)->n = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->t = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;
;
		;
		
	case 32: // STATE 84
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC Sender */

	case 33: // STATE 1
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, trpt->bup.ovals[0], 1);
		unrecv(now.sender, XX-1, 1, trpt->bup.ovals[1], 0);
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 34: // STATE 3
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 1, 1);
		unrecv(now.sender, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 35: // STATE 5
		;
		((P0 *)_this)->n = trpt->bup.oval;
		_m = unsend(now.recv);
		;
		goto R999;

	case 36: // STATE 7
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 5, 1);
		unrecv(now.sender, XX-1, 1, ((int)((P0 *)_this)->m), 0);
		((P0 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 37: // STATE 9
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 39: // STATE 11
		;
		_m = unsend(now.recv);
		;
		goto R999;

	case 40: // STATE 14
		;
		_m = unsend(now.recv);
		;
		goto R999;

	case 41: // STATE 18
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 4, 1);
		unrecv(now.sender, XX-1, 1, ((int)((P0 *)_this)->m), 0);
		((P0 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 43: // STATE 25
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, trpt->bup.ovals[0], 1);
		unrecv(now.sender, XX-1, 1, trpt->bup.ovals[1], 0);
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 44: // STATE 27
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 1, 1);
		unrecv(now.sender, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 45: // STATE 29
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 5, 1);
		unrecv(now.sender, XX-1, 1, ((int)((P0 *)_this)->m), 0);
		((P0 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 46: // STATE 30
		;
	/* 0 */	((P0 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 47: // STATE 32
		;
	/* 0 */	((P0 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 48: // STATE 36
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 4, 1);
		unrecv(now.sender, XX-1, 1, ((int)((P0 *)_this)->m), 0);
		((P0 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;
;
		
	case 49: // STATE 38
		goto R999;

	case 50: // STATE 40
		;
		_m = unsend(now.recv);
		;
		goto R999;

	case 51: // STATE 45
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, trpt->bup.ovals[0], 1);
		unrecv(now.sender, XX-1, 1, trpt->bup.ovals[1], 0);
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 52: // STATE 47
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 1, 1);
		unrecv(now.sender, XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 53: // STATE 49
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 5, 1);
		unrecv(now.sender, XX-1, 1, ((int)((P0 *)_this)->m), 0);
		((P0 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 54: // STATE 51
		;
		_m = unsend(now.recv);
		;
		goto R999;

	case 55: // STATE 52
		;
		_m = unsend(now.recv);
		;
		goto R999;

	case 56: // STATE 58
		;
		_m = unsend(now.recv);
		;
		goto R999;

	case 57: // STATE 59
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, trpt->bup.ovals[0], 1);
		unrecv(now.sender, XX-1, 1, trpt->bup.ovals[1], 0);
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 58: // STATE 61
		;
	/* 0 */	((P0 *)_this)->m = trpt->bup.ovals[2];
		XX = 1;
		unrecv(now.sender, XX-1, 0, ((int)((P0 *)_this)->t), 1);
		unrecv(now.sender, XX-1, 1, ((int)((P0 *)_this)->m), 0);
		((P0 *)_this)->t = trpt->bup.ovals[0];
		((P0 *)_this)->m = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 59: // STATE 63
		;
		((P0 *)_this)->n = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->t = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 61: // STATE 73
		;
		p_restor(II);
		;
		;
		goto R999;
	}

