	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */

	case 3: // STATE 1
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 4: // STATE 2
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 5: // STATE 3
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 6: // STATE 4
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 7: // STATE 5
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 8: // STATE 6
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 9: // STATE 7
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 10: // STATE 8
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 11: // STATE 9
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 12: // STATE 10
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 13: // STATE 11
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 14: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC data_link */

	case 15: // STATE 1
		;
		XX = 1;
		unrecv(now.flow_to_dll[0], XX-1, 0, ((int)((P5 *)_this)->type), 1);
		unrecv(now.flow_to_dll[0], XX-1, 1, ((int)((P5 *)_this)->seq), 0);
		((P5 *)_this)->type = trpt->bup.ovals[0];
		((P5 *)_this)->seq = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 16: // STATE 2
		;
		_m = unsend(now.dll_to_flow[1]);
		;
		goto R999;

	case 17: // STATE 6
		;
		XX = 1;
		unrecv(now.flow_to_dll[1], XX-1, 0, ((int)((P5 *)_this)->type), 1);
		unrecv(now.flow_to_dll[1], XX-1, 1, ((int)((P5 *)_this)->seq), 0);
		((P5 *)_this)->type = trpt->bup.ovals[0];
		((P5 *)_this)->seq = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 18: // STATE 7
		;
		_m = unsend(now.dll_to_flow[0]);
		;
		goto R999;

	case 19: // STATE 14
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC fc */
;
		;
		
	case 21: // STATE 5
		;
		((P4 *)_this)->O_buf[ Index(((P4 *)_this)->s, 4) ] = trpt->bup.ovals[5];
		((P4 *)_this)->busy[ Index(((P4 *)_this)->s, 4) ] = trpt->bup.ovals[4];
		((P4 *)_this)->window = trpt->bup.ovals[3];
	/* 0 */	((P4 *)_this)->x = trpt->bup.ovals[2];
		XX = 1;
		unrecv(now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ], XX-1, 0, ((int)((P4 *)_this)->type), 1);
		unrecv(now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ], XX-1, 1, ((int)((P4 *)_this)->x), 0);
		((P4 *)_this)->type = trpt->bup.ovals[0];
		((P4 *)_this)->x = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 6);
		goto R999;

	case 22: // STATE 6
		;
		_m = unsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		;
		goto R999;

	case 23: // STATE 8
		;
		((P4 *)_this)->s = trpt->bup.ovals[1];
	/* 0 */	((P4 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		
	case 24: // STATE 21
		goto R999;

	case 25: // STATE 11
		;
		((P4 *)_this)->s = trpt->bup.ovals[2];
		((P4 *)_this)->window = trpt->bup.ovals[1];
	/* 0 */	((P4 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 26: // STATE 14
		;
		((P4 *)_this)->busy[ Index(((P4 *)_this)->s, 4) ] = trpt->bup.ovals[1];
		((P4 *)_this)->s = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 28: // STATE 25
		;
		((P4 *)_this)->q = trpt->bup.ovals[1];
		((P4 *)_this)->window = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 30: // STATE 28
		;
		_m = unsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		;
		goto R999;

	case 31: // STATE 30
		;
		XX = 1;
		unrecv(now.dll_to_flow[ Index(((int)((P4 *)_this)->n), 2) ], XX-1, 0, ((int)((P4 *)_this)->type), 1);
		unrecv(now.dll_to_flow[ Index(((int)((P4 *)_this)->n), 2) ], XX-1, 1, ((int)((P4 *)_this)->m), 0);
		((P4 *)_this)->type = trpt->bup.ovals[0];
		((P4 *)_this)->m = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 32: // STATE 32
		;
		((P4 *)_this)->busy[ Index(((P4 *)_this)->m, 4) ] = trpt->bup.ovals[1];
	/* 0 */	((P4 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 33: // STATE 34
		;
	/* 0 */	((P4 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 34: // STATE 35
		;
		_m = unsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		;
		goto R999;

	case 35: // STATE 36
		;
		((P4 *)_this)->m = trpt->bup.oval;
		;
		goto R999;

	case 36: // STATE 39
		;
		((P4 *)_this)->m = trpt->bup.ovals[1];
		((P4 *)_this)->received[ Index(((P4 *)_this)->m, 4) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 37: // STATE 40
		;
	/* 0 */	((P4 *)_this)->m = trpt->bup.oval;
		;
		;
		goto R999;

	case 38: // STATE 46
		;
	/* 0 */	((P4 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 39: // STATE 47
		;
		_m = unsend(now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ]);
		;
		goto R999;
;
		;
		
	case 41: // STATE 50
		;
		((P4 *)_this)->x = trpt->bup.oval;
		;
		goto R999;

	case 42: // STATE 52
		;
	/* 0 */	((P4 *)_this)->x = trpt->bup.oval;
		;
		;
		goto R999;

	case 43: // STATE 53
		;
		_m = unsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		;
		goto R999;

	case 44: // STATE 54
		;
	/* 0 */	((P4 *)_this)->x = trpt->bup.oval;
		;
		;
		goto R999;

	case 45: // STATE 60
		;
		((P4 *)_this)->received[ Index((((((P4 *)_this)->m-2)+4)%4), 4) ] = trpt->bup.ovals[2];
		((P4 *)_this)->received[ Index(((P4 *)_this)->m, 4) ] = trpt->bup.ovals[1];
		((P4 *)_this)->I_buf[ Index(((P4 *)_this)->m, 4) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;
;
		;
		
	case 47: // STATE 67
		;
		_m = unsend(now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ]);
		;
		goto R999;

	case 48: // STATE 68
		;
		_m = unsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		;
		goto R999;

	case 49: // STATE 69
		;
		((P4 *)_this)->p = trpt->bup.oval;
		;
		goto R999;

	case 50: // STATE 73
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC fserver */

	case 51: // STATE 1
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 10, 1);
		;
		;
		goto R999;

	case 52: // STATE 2
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 53: // STATE 3
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 54: // STATE 4
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 55: // STATE 5
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 56: // STATE 7
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 12, 1);
		;
		;
		goto R999;

	case 57: // STATE 14
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 7, 1);
		;
		;
		goto R999;

	case 58: // STATE 15
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 59: // STATE 16
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 60: // STATE 17
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 61: // STATE 19
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 12, 1);
		;
		;
		goto R999;

	case 62: // STATE 21
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 63: // STATE 31
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC session */

	case 64: // STATE 1
		;
		XX = 1;
		unrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, ((int)((P2 *)_this)->type), 1);
		((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 65: // STATE 2
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 66: // STATE 4
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 67: // STATE 7
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, ((int)((P2 *)_this)->type), 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 68: // STATE 8
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 69: // STATE 10
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 70: // STATE 16
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 71: // STATE 17
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 72: // STATE 18
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 73: // STATE 20
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		;
		;
		goto R999;

	case 74: // STATE 21
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 75: // STATE 26
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 9, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 76: // STATE 27
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 77: // STATE 28
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 8, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 78: // STATE 29
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 79: // STATE 31
		;
		XX = 1;
		unrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 80: // STATE 32
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 81: // STATE 33
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 12, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 82: // STATE 34
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;
;
		;
		
	case 84: // STATE 37
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 85: // STATE 42
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 86: // STATE 44
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 87: // STATE 45
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 88: // STATE 46
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 89: // STATE 48
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		;
		;
		goto R999;

	case 90: // STATE 52
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 91: // STATE 53
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 13, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, ((int)((P2 *)_this)->type), 0);
		((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 92: // STATE 54
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 93: // STATE 55
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		
	case 95: // STATE 61
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 96: // STATE 62
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 97: // STATE 67
		;
		((P2 *)_this)->toggle = trpt->bup.oval;
		;
		goto R999;

	case 98: // STATE 68
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 99: // STATE 69
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 100: // STATE 70
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 101: // STATE 71
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 102: // STATE 73
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 11, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 103: // STATE 74
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 104: // STATE 75
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 105: // STATE 77
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;
;
		;
		
	case 107: // STATE 80
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 108: // STATE 81
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 109: // STATE 85
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 110: // STATE 86
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 111: // STATE 87
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 112: // STATE 88
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 113: // STATE 89
		;
		((P2 *)_this)->status = trpt->bup.oval;
		;
		goto R999;

	case 114: // STATE 91
		;
		XX = 1;
		unrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 16, 1);
		;
		;
		goto R999;

	case 115: // STATE 92
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 116: // STATE 93
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 117: // STATE 94
		;
		((P2 *)_this)->status = trpt->bup.oval;
		;
		goto R999;

	case 118: // STATE 99
		;
		XX = 1;
		unrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 16, 1);
		;
		;
		goto R999;

	case 119: // STATE 100
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 12, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 120: // STATE 101
		;
	/* 0 */	((P2 *)_this)->status = trpt->bup.oval;
		;
		;
		goto R999;

	case 121: // STATE 102
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;
;
		;
		
	case 123: // STATE 104
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;
;
		;
		
	case 125: // STATE 109
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

		 /* PROC present */

	case 126: // STATE 1
		;
		XX = 1;
		unrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 127: // STATE 2
		;
		((P1 *)_this)->uabort = trpt->bup.oval;
		;
		goto R999;

	case 128: // STATE 4
		;
		XX = 1;
		unrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 16, 1);
		;
		;
		goto R999;

	case 129: // STATE 9
		;
		_m = unsend(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]);
		;
		goto R999;

	case 130: // STATE 10
		;
		XX = 1;
		unrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 16, 1);
		;
		;
		goto R999;

	case 131: // STATE 12
		;
		((P1 *)_this)->uabort = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->uabort = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 132: // STATE 13
		;
		_m = unsend(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]);
		;
		goto R999;
;
		
	case 133: // STATE 14
		goto R999;

	case 134: // STATE 18
		;
		XX = 1;
		unrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		unrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 135: // STATE 20
		;
		XX = 1;
		unrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		unrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 1, ((int)((P1 *)_this)->status), 0);
		((P1 *)_this)->status = trpt->bup.oval;
		;
		;
		goto R999;

	case 136: // STATE 21
		;
	/* 1 */	((P1 *)_this)->uabort = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->status = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 137: // STATE 23
		;
	/* 0 */	((P1 *)_this)->status = trpt->bup.oval;
		;
		;
		goto R999;

	case 138: // STATE 31
		;
		_m = unsend(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]);
		;
		goto R999;

	case 139: // STATE 33
		;
		_m = unsend(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]);
		;
		goto R999;

		 /* PROC userprc */

	case 140: // STATE 1
		;
		_m = unsend(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 141: // STATE 2
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		XX = 1;
		unrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		;
		;
		goto R999;

	case 142: // STATE 4
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		XX = 1;
		unrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 143: // STATE 6
		;
		_m = unsend(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 144: // STATE 10
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		XX = 1;
		unrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		;
		;
		goto R999;

	case 145: // STATE 12
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		XX = 1;
		unrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 146: // STATE 17
		;
		p_restor(II);
		;
		;
		goto R999;
	}

