	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */

	case 3: // STATE 2
		;
		now.flow_to_dll[1] = trpt->bup.ovals[1];
		now.flow_to_dll[0] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 4: // STATE 3
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 5: // STATE 4
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 6: // STATE 5
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 7: // STATE 7
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC upper */

	case 8: // STATE 1
		;
		_m = unsend(now.ses_to_flow[0]);
		;
		goto R999;

	case 9: // STATE 2
		;
		XX = 1;
		unrecv(now.flow_to_ses[0], XX-1, 0, 13, 1);
		unrecv(now.flow_to_ses[0], XX-1, 1, ((int)((P1 *)_this)->type), 0);
		((P1 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 10: // STATE 3
		;
	/* 0 */	((P1 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 11: // STATE 13
		;
		((P1 *)_this)->toggle = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;
;
		;
		
	case 13: // STATE 9
		;
		_m = unsend(now.ses_to_flow[0]);
		;
		goto R999;

	case 14: // STATE 13
		;
		((P1 *)_this)->toggle = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 15: // STATE 14
		;
		_m = unsend(now.ses_to_flow[0]);
		;
		goto R999;

	case 16: // STATE 15
		;
	/* 0 */	((P1 *)_this)->s_state = trpt->bup.oval;
		;
		;
		goto R999;

	case 17: // STATE 17
		;
		((P1 *)_this)->s_state = trpt->bup.oval;
		_m = unsend(now.ses_to_flow[0]);
		;
		goto R999;

	case 18: // STATE 19
		;
	/* 0 */	((P1 *)_this)->s_state = trpt->bup.oval;
		;
		;
		goto R999;

	case 19: // STATE 21
		;
		((P1 *)_this)->s_state = trpt->bup.oval;
		_m = unsend(now.ses_to_flow[0]);
		;
		goto R999;

	case 20: // STATE 23
		;
		XX = 1;
		unrecv(now.flow_to_ses[1], XX-1, 0, 18, 1);
		unrecv(now.flow_to_ses[1], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 21: // STATE 24
		;
	/* 0 */	((P1 *)_this)->r_state = trpt->bup.oval;
		;
		;
		goto R999;

	case 22: // STATE 26
		;
		((P1 *)_this)->r_state = trpt->bup.oval;
		XX = 1;
		unrecv(now.flow_to_ses[1], XX-1, 0, 19, 1);
		unrecv(now.flow_to_ses[1], XX-1, 1, 0, 0);
		;
		;
		goto R999;
;
		
	case 23: // STATE 28
		goto R999;

	case 24: // STATE 31
		;
	/* 0 */	((P1 *)_this)->r_state = trpt->bup.oval;
		;
		;
		goto R999;

	case 25: // STATE 32
		;
		XX = 1;
		unrecv(now.flow_to_ses[1], XX-1, 0, 17, 1);
		unrecv(now.flow_to_ses[1], XX-1, 1, 0, 0);
		;
		;
		goto R999;
;
		
	case 26: // STATE 35
		goto R999;

	case 27: // STATE 41
		;
		XX = 1;
		unrecv(now.flow_to_ses[1], XX-1, 0, 18, 1);
		unrecv(now.flow_to_ses[1], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 28: // STATE 42
		;
		XX = 1;
		unrecv(now.flow_to_ses[1], XX-1, 0, 19, 1);
		unrecv(now.flow_to_ses[1], XX-1, 1, 0, 0);
		;
		;
		goto R999;
;
		;
		
	case 30: // STATE 44
		;
		XX = 1;
		unrecv(now.flow_to_ses[1], XX-1, 0, 17, 1);
		unrecv(now.flow_to_ses[1], XX-1, 1, 0, 0);
		;
		;
		goto R999;
;
		;
		
	case 32: // STATE 49
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC fc */
;
		;
		
	case 34: // STATE 5
		;
		((P0 *)_this)->O_buf[ Index(((P0 *)_this)->s, 4) ] = trpt->bup.ovals[5];
		((P0 *)_this)->busy[ Index(((P0 *)_this)->s, 4) ] = trpt->bup.ovals[4];
		((P0 *)_this)->window = trpt->bup.ovals[3];
	/* 0 */	((P0 *)_this)->x = trpt->bup.ovals[2];
		XX = 1;
		unrecv(now.ses_to_flow[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, ((int)((P0 *)_this)->type), 1);
		unrecv(now.ses_to_flow[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 1, ((int)((P0 *)_this)->x), 0);
		((P0 *)_this)->type = trpt->bup.ovals[0];
		((P0 *)_this)->x = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 6);
		goto R999;

	case 35: // STATE 6
		;
		_m = unsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 36: // STATE 8
		;
		((P0 *)_this)->s = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		
	case 37: // STATE 21
		goto R999;

	case 38: // STATE 11
		;
		((P0 *)_this)->s = trpt->bup.ovals[2];
		((P0 *)_this)->window = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 39: // STATE 14
		;
		((P0 *)_this)->busy[ Index(((P0 *)_this)->s, 4) ] = trpt->bup.ovals[1];
		((P0 *)_this)->s = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 41: // STATE 25
		;
		((P0 *)_this)->q = trpt->bup.ovals[1];
		((P0 *)_this)->window = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 43: // STATE 28
		;
		_m = unsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 44: // STATE 30
		;
		XX = 1;
		unrecv(now.dll_to_flow[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, ((int)((P0 *)_this)->type), 1);
		unrecv(now.dll_to_flow[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 1, ((int)((P0 *)_this)->m), 0);
		((P0 *)_this)->type = trpt->bup.ovals[0];
		((P0 *)_this)->m = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 45: // STATE 32
		;
		((P0 *)_this)->busy[ Index(((P0 *)_this)->m, 4) ] = trpt->bup.ovals[1];
	/* 0 */	((P0 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 46: // STATE 34
		;
	/* 0 */	((P0 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 47: // STATE 36
		;
		((P0 *)_this)->m = trpt->bup.oval;
		_m = unsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 48: // STATE 39
		;
		((P0 *)_this)->m = trpt->bup.ovals[1];
		((P0 *)_this)->received[ Index(((P0 *)_this)->m, 4) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 49: // STATE 40
		;
	/* 0 */	((P0 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 50: // STATE 46
		;
	/* 0 */	((P0 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 51: // STATE 47
		;
		_m = unsend(now.flow_to_ses[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;
;
		;
		
	case 53: // STATE 50
		;
		((P0 *)_this)->x = trpt->bup.oval;
		;
		goto R999;

	case 54: // STATE 52
		;
	/* 0 */	((P0 *)_this)->x = trpt->bup.oval;
		;
		;
		goto R999;

	case 55: // STATE 53
		;
		_m = unsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 56: // STATE 54
		;
	/* 0 */	((P0 *)_this)->x = trpt->bup.oval;
		;
		;
		goto R999;

	case 57: // STATE 60
		;
		((P0 *)_this)->received[ Index((((((P0 *)_this)->m-2)+4)%4), 4) ] = trpt->bup.ovals[2];
		((P0 *)_this)->received[ Index(((P0 *)_this)->m, 4) ] = trpt->bup.ovals[1];
		((P0 *)_this)->I_buf[ Index(((P0 *)_this)->m, 4) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;
;
		;
		
	case 59: // STATE 67
		;
		_m = unsend(now.flow_to_ses[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 60: // STATE 68
		;
		_m = unsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 61: // STATE 69
		;
		((P0 *)_this)->p = trpt->bup.oval;
		;
		goto R999;

	case 62: // STATE 73
		;
		p_restor(II);
		;
		;
		goto R999;
	}

