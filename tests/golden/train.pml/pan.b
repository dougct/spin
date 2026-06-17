	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM c8 */
;
		;
		
	case 4: // STATE 6
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM c7 */
;
		
	case 5: // STATE 1
		goto R999;

	case 6: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM c6 */
;
		
	case 7: // STATE 1
		goto R999;

	case 8: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM c5 */
;
		
	case 9: // STATE 1
		goto R999;

	case 10: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM c4 */
;
		;
		;
		;
		
	case 13: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM c3 */
;
		;
		;
		;
		
	case 16: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM c2 */
;
		;
		;
		;
		
	case 19: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* CLAIM c1 */
;
		;
		;
		;
		
	case 22: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC queue */
;
		;
		
	case 24: // STATE 2
		;
		XX = 1;
		((P2 *)_this)->who = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 25: // STATE 3
		;
		_m = unsend(now.qg);
		;
		goto R999;
;
		;
		
	case 27: // STATE 5
		;
		_m = unsend(now.qg);
		;
		goto R999;

	case 28: // STATE 8
		;
		XX = 1;
		unrecv(now.q, XX-1, 0, 3, 1);
		unrecv(now.q, XX-1, 1, ((int)((P2 *)_this)->who), 0);
		((P2 *)_this)->who = trpt->bup.oval;
		;
		;
		goto R999;

	case 29: // STATE 9
		;
		_m = unsend(now.list);
		;
		goto R999;

	case 30: // STATE 10
		;
		XX = 1;
		unrecv(now.q, XX-1, 0, 2, 1);
		unrecv(now.q, XX-1, 1, ((int)((P2 *)_this)->who), 0);
		((P2 *)_this)->who = trpt->bup.oval;
		;
		;
		goto R999;

	case 31: // STATE 11
		;
		XX = 1;
		unrecv(now.list, XX-1, 0, ((int)((P2 *)_this)->x), 1);
		((P2 *)_this)->x = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 33: // STATE 17
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC gate */

	case 34: // STATE 1
		;
		XX = 1;
		unrecv(now.qg, XX-1, 0, 5, 1);
		unrecv(now.qg, XX-1, 1, trpt->bup.oval, 0);
		;
		;
		goto R999;

	case 35: // STATE 2
		;
		XX = 1;
		unrecv(now.g, XX-1, 0, 9, 1);
		unrecv(now.g, XX-1, 1, ((int)((P1 *)_this)->who), 0);
		((P1 *)_this)->who = trpt->bup.oval;
		;
		;
		goto R999;

	case 36: // STATE 3
		;
		_m = unsend(now.q);
		;
		goto R999;

	case 37: // STATE 4
		;
		XX = 1;
		unrecv(now.qg, XX-1, 0, 4, 1);
		unrecv(now.qg, XX-1, 1, ((int)((P1 *)_this)->who), 0);
		((P1 *)_this)->who = trpt->bup.oval;
		;
		;
		goto R999;

	case 38: // STATE 7
		;
		_m = unsend(now.t[ Index(((int)((P1 *)_this)->who), 4) ]);
		;
		goto R999;

	case 39: // STATE 8
		;
		XX = 1;
		unrecv(now.g, XX-1, 0, 9, 1);
		unrecv(now.g, XX-1, 1, ((int)((P1 *)_this)->who), 0);
		((P1 *)_this)->who = trpt->bup.oval;
		;
		;
		goto R999;

	case 40: // STATE 9
		;
		_m = unsend(now.t[ Index(((int)((P1 *)_this)->who), 4) ]);
		;
		goto R999;

	case 41: // STATE 10
		;
		_m = unsend(now.q);
		;
		goto R999;

	case 42: // STATE 11
		;
		XX = 1;
		unrecv(now.g, XX-1, 0, 8, 1);
		unrecv(now.g, XX-1, 1, ((int)((P1 *)_this)->who), 0);
		((P1 *)_this)->who = trpt->bup.oval;
		;
		;
		goto R999;

	case 43: // STATE 12
		;
		_m = unsend(now.q);
		;
		goto R999;

	case 44: // STATE 17
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC train */
;
		;
		
	case 46: // STATE 2
		;
		_m = unsend(now.g);
		;
		goto R999;

	case 47: // STATE 3
		;
		XX = 1;
		unrecv(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ], XX-1, 0, 7, 1);
		;
		;
		goto R999;

	case 48: // STATE 5
		;
		XX = 1;
		unrecv(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ], XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 49: // STATE 8
		;
		XX = 1;
		unrecv(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ], XX-1, 0, 7, 1);
		;
		;
		goto R999;

	case 50: // STATE 10
		;
		_m = unsend(now.g);
		;
		goto R999;

	case 51: // STATE 14
		;
		p_restor(II);
		;
		;
		goto R999;
	}

