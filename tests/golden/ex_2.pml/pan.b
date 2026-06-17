	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC B */

	case 3: // STATE 2
		;
		_m = unsend(now.b2a);
		;
		goto R999;

	case 4: // STATE 3
		;
		XX = 1;
		unrecv(now.a2b, XX-1, 0, 5, 1);
		;
		;
		goto R999;

	case 5: // STATE 5
		;
		XX = 1;
		unrecv(now.a2b, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 6: // STATE 7
		;
		XX = 1;
		unrecv(now.a2b, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 7: // STATE 11
		;
		_m = unsend(now.b2a);
		;
		goto R999;

	case 8: // STATE 13
		;
		XX = 1;
		unrecv(now.a2b, XX-1, 0, trpt->bup.oval, 1);
		;
		;
		goto R999;

	case 9: // STATE 15
		;
		_m = unsend(now.a2b);
		;
		goto R999;

		 /* PROC A */

	case 10: // STATE 1
		;
		_m = unsend(now.a2b);
		;
		goto R999;

	case 11: // STATE 2
		;
		XX = 1;
		unrecv(now.b2a, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 12: // STATE 4
		;
		XX = 1;
		unrecv(now.b2a, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 13: // STATE 6
		;
		XX = 1;
		unrecv(now.b2a, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 14: // STATE 10
		;
		_m = unsend(now.a2b);
		;
		goto R999;

	case 15: // STATE 12
		;
		XX = 1;
		unrecv(now.b2a, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 16: // STATE 14
		;
		_m = unsend(now.a2b);
		;
		goto R999;
	}

