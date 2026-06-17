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

	case 11: // STATE 10
		;
		now.flow_to_ses[1] = trpt->bup.ovals[1];
		now.flow_to_ses[0] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 12: // STATE 12
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC fserver */

	case 13: // STATE 1
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 10, 1);
		;
		;
		goto R999;

	case 14: // STATE 2
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 15: // STATE 3
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 16: // STATE 4
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 17: // STATE 5
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 18: // STATE 7
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 12, 1);
		;
		;
		goto R999;

	case 19: // STATE 14
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 7, 1);
		;
		;
		goto R999;

	case 20: // STATE 15
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 21: // STATE 16
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 22: // STATE 17
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 23: // STATE 19
		;
		XX = 1;
		unrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 12, 1);
		;
		;
		goto R999;

	case 24: // STATE 21
		;
		_m = unsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		;
		goto R999;

	case 25: // STATE 31
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC session */

	case 26: // STATE 1
		;
		XX = 1;
		unrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, ((int)((P2 *)_this)->type), 1);
		((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 27: // STATE 2
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 28: // STATE 4
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 29: // STATE 7
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, ((int)((P2 *)_this)->type), 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 30: // STATE 8
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 31: // STATE 10
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 32: // STATE 16
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 33: // STATE 17
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 34: // STATE 18
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 35: // STATE 20
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		;
		;
		goto R999;

	case 36: // STATE 21
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 37: // STATE 26
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 9, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 38: // STATE 27
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 39: // STATE 28
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 8, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 40: // STATE 29
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 41: // STATE 31
		;
		XX = 1;
		unrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 42: // STATE 32
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 43: // STATE 33
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 12, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 44: // STATE 34
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;
;
		;
		
	case 46: // STATE 37
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 47: // STATE 42
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 48: // STATE 44
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 49: // STATE 45
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 50: // STATE 46
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 51: // STATE 48
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		;
		;
		goto R999;

	case 52: // STATE 52
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 53: // STATE 53
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 54: // STATE 54
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 55: // STATE 55
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 56: // STATE 57
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 11, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 57: // STATE 58
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 58: // STATE 59
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 59: // STATE 61
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;
;
		;
		
	case 61: // STATE 64
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 62: // STATE 65
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 63: // STATE 69
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 64: // STATE 70
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 65: // STATE 71
		;
		XX = 1;
		unrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 66: // STATE 72
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 67: // STATE 73
		;
		((P2 *)_this)->status = trpt->bup.oval;
		;
		goto R999;

	case 68: // STATE 75
		;
		XX = 1;
		unrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 16, 1);
		;
		;
		goto R999;

	case 69: // STATE 76
		;
		_m = unsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 70: // STATE 77
		;
		_m = unsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

	case 71: // STATE 78
		;
		((P2 *)_this)->status = trpt->bup.oval;
		;
		goto R999;

	case 72: // STATE 83
		;
		XX = 1;
		unrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 16, 1);
		;
		;
		goto R999;

	case 73: // STATE 84
		;
		XX = 1;
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 12, 1);
		unrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 74: // STATE 85
		;
	/* 0 */	((P2 *)_this)->status = trpt->bup.oval;
		;
		;
		goto R999;

	case 75: // STATE 86
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;
;
		;
		
	case 77: // STATE 88
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;
;
		;
		
	case 79: // STATE 93
		;
		_m = unsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		;
		goto R999;

		 /* PROC present */

	case 80: // STATE 1
		;
		XX = 1;
		unrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 81: // STATE 2
		;
		((P1 *)_this)->uabort = trpt->bup.oval;
		;
		goto R999;

	case 82: // STATE 4
		;
		XX = 1;
		unrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 16, 1);
		;
		;
		goto R999;

	case 83: // STATE 9
		;
		_m = unsend(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]);
		;
		goto R999;

	case 84: // STATE 10
		;
		XX = 1;
		unrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 16, 1);
		;
		;
		goto R999;

	case 85: // STATE 12
		;
		((P1 *)_this)->uabort = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->uabort = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 86: // STATE 13
		;
		_m = unsend(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]);
		;
		goto R999;
;
		
	case 87: // STATE 14
		goto R999;

	case 88: // STATE 18
		;
		XX = 1;
		unrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		unrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 1, 0, 0);
		;
		;
		goto R999;

	case 89: // STATE 20
		;
		XX = 1;
		unrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		unrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 1, ((int)((P1 *)_this)->status), 0);
		((P1 *)_this)->status = trpt->bup.oval;
		;
		;
		goto R999;

	case 90: // STATE 21
		;
	/* 1 */	((P1 *)_this)->uabort = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->status = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 91: // STATE 23
		;
	/* 0 */	((P1 *)_this)->status = trpt->bup.oval;
		;
		;
		goto R999;

	case 92: // STATE 31
		;
		_m = unsend(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]);
		;
		goto R999;

	case 93: // STATE 33
		;
		_m = unsend(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]);
		;
		goto R999;

		 /* PROC userprc */

	case 94: // STATE 1
		;
		_m = unsend(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 95: // STATE 2
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		XX = 1;
		unrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		;
		;
		goto R999;

	case 96: // STATE 4
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		XX = 1;
		unrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 97: // STATE 6
		;
		_m = unsend(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]);
		;
		goto R999;

	case 98: // STATE 10
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		XX = 1;
		unrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 15, 1);
		;
		;
		goto R999;

	case 99: // STATE 12
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		XX = 1;
		unrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 100: // STATE 17
		;
		p_restor(II);
		;
		;
		goto R999;
	}

