	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC Receiver */

	case 3: // STATE 1
		;
		XX = 1;
		unrecv(now.receiver, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 4: // STATE 2
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 5: // STATE 4
		;
		XX = 1;
		unrecv(now.receiver, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 6: // STATE 5
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 7: // STATE 10
		;
		XX = 1;
		unrecv(now.receiver, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 8: // STATE 11
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 9: // STATE 13
		;
		XX = 1;
		unrecv(now.receiver, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 10: // STATE 14
		;
		_m = unsend(now.sender);
		;
		goto R999;

	case 11: // STATE 22
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC Sender */

	case 12: // STATE 1
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 13: // STATE 3
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 2, 1);
		;
		;
		goto R999;
;
		;
		
	case 15: // STATE 5
		;
		_m = unsend(now.receiver);
		;
		goto R999;

	case 16: // STATE 13
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 17: // STATE 15
		;
		XX = 1;
		unrecv(now.sender, XX-1, 0, 1, 1);
		;
		;
		goto R999;
;
		;
		
	case 19: // STATE 17
		;
		_m = unsend(now.receiver);
		;
		goto R999;

	case 20: // STATE 28
		;
		p_restor(II);
		;
		;
		goto R999;
	}

