	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC receiver */

	case 3: // STATE 7
		;
		((P3 *)_this)->readStat = trpt->bup.ovals[6];
		((P3 *)_this)->rtype = trpt->bup.ovals[5];
		((P3 *)_this)->lastack = trpt->bup.ovals[4];
		((P3 *)_this)->retries = trpt->bup.ovals[3];
		((P3 *)_this)->lasttyp = trpt->bup.ovals[2];
		((P3 *)_this)->state = trpt->bup.ovals[1];
		((P3 *)_this)->offset = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 7);
		goto R999;

	case 4: // STATE 10
		;
	/* 0 */	((P3 *)_this)->readStat = trpt->bup.oval;
		;
		;
		goto R999;

	case 5: // STATE 12
		;
	/* 0 */	((P3 *)_this)->readStat = trpt->bup.oval;
		;
		;
		goto R999;

	case 6: // STATE 14
		;
	/* 0 */	((P3 *)_this)->readStat = trpt->bup.oval;
		;
		;
		goto R999;

	case 7: // STATE 21
		;
		((P3 *)_this)->retries = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 23
		;
	/* 0 */	((P3 *)_this)->retries = trpt->bup.oval;
		;
		;
		goto R999;

	case 9: // STATE 24
		;
		_m = unsend(((P3 *)_this)->out);
		;
		goto R999;
;
		;
		
	case 11: // STATE 31
		;
		((P3 *)_this)->state = trpt->bup.oval;
		;
		goto R999;
;
		
	case 12: // STATE 35
		goto R999;

	case 13: // STATE 33
		;
		((P3 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 14: // STATE 38
		;
	/* 0 */	((P3 *)_this)->state = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		;
		;
		
	case 17: // STATE 44
		;
	/* 0 */	((P3 *)_this)->state = trpt->bup.oval;
		;
		;
		goto R999;

	case 18: // STATE 48
		;
		_m = unsend(((P3 *)_this)->out);
		;
		goto R999;

	case 19: // STATE 49
		;
		((P3 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 20: // STATE 53
		;
		((P3 *)_this)->typ = trpt->bup.ovals[3];
		((P3 *)_this)->rtype = trpt->bup.ovals[2];
		XX = 1;
		unrecv(((P3 *)_this)->inp, XX-1, 0, ((P3 *)_this)->type, 1);
		unrecv(((P3 *)_this)->inp, XX-1, 1, ((P3 *)_this)->seqno, 0);
		((P3 *)_this)->type = trpt->bup.ovals[0];
		((P3 *)_this)->seqno = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;
;
		
	case 21: // STATE 54
		goto R999;

	case 22: // STATE 56
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 23: // STATE 58
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 24: // STATE 60
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 25: // STATE 62
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 26: // STATE 64
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 27: // STATE 66
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 28: // STATE 71
		;
		((P3 *)_this)->readStat = trpt->bup.oval;
		;
		goto R999;

	case 29: // STATE 74
		;
		((P3 *)_this)->state = trpt->bup.ovals[1];
		((P3 *)_this)->typ = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 30: // STATE 78
		;
		((P3 *)_this)->respreq = trpt->bup.ovals[1];
		((P3 *)_this)->rtype = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 31: // STATE 81
		;
	/* 0 */	((P3 *)_this)->seqno = trpt->bup.oval;
		;
		;
		goto R999;

	case 32: // STATE 84
		;
		((P3 *)_this)->cnt = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->seqno = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 33: // STATE 86
		;
		((P3 *)_this)->cnt = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->seqno = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 34: // STATE 90
		;
		((P3 *)_this)->readStat = trpt->bup.oval;
		;
		goto R999;

	case 35: // STATE 96
		;
		((P3 *)_this)->offset = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 37: // STATE 96
		;
		((P3 *)_this)->offset = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 39: // STATE 99
		;
		_m = unsend(((P3 *)_this)->out);
		;
		goto R999;

	case 40: // STATE 101
		;
		((P3 *)_this)->lasttyp = trpt->bup.ovals[1];
		((P3 *)_this)->lastack = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 42: // STATE 107
		;
		((P3 *)_this)->retries = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->typ = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		
	case 43: // STATE 111
		goto R999;

	case 44: // STATE 109
		;
		((P3 *)_this)->retries = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->typ = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 45: // STATE 114
		;
		_m = unsend(((P3 *)_this)->out);
		;
		goto R999;

	case 46: // STATE 116
		;
	/* 0 */	((P3 *)_this)->seqno = trpt->bup.ovals[2];
		XX = 1;
		unrecv(((P3 *)_this)->inp, XX-1, 0, ((P3 *)_this)->type, 1);
		unrecv(((P3 *)_this)->inp, XX-1, 1, ((P3 *)_this)->seqno, 0);
		((P3 *)_this)->type = trpt->bup.ovals[0];
		((P3 *)_this)->seqno = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;
;
		
	case 47: // STATE 117
		goto R999;
;
		
	case 48: // STATE 119
		goto R999;

	case 49: // STATE 121
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 50: // STATE 123
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 51: // STATE 125
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 52: // STATE 127
		;
	/* 0 */	((P3 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 53: // STATE 132
		;
		((P3 *)_this)->readStat = trpt->bup.oval;
		;
		goto R999;

	case 54: // STATE 134
		;
		_m = unsend(((P3 *)_this)->out);
		;
		goto R999;

	case 55: // STATE 135
		;
		((P3 *)_this)->retries = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 57: // STATE 139
		;
	/* 1 */	((P3 *)_this)->seqno = trpt->bup.ovals[3];
	/* 0 */	((P3 *)_this)->type = trpt->bup.ovals[2];
		XX = 1;
		unrecv(((P3 *)_this)->inp, XX-1, 0, ((P3 *)_this)->type, 1);
		unrecv(((P3 *)_this)->inp, XX-1, 1, ((P3 *)_this)->seqno, 0);
		((P3 *)_this)->type = trpt->bup.ovals[0];
		((P3 *)_this)->seqno = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;

	case 58: // STATE 143
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC sender */

	case 59: // STATE 8
		;
		((P2 *)_this)->lastt = trpt->bup.ovals[7];
		((P2 *)_this)->queryt = trpt->bup.ovals[6];
		((P2 *)_this)->datat = trpt->bup.ovals[5];
		((P2 *)_this)->state = trpt->bup.ovals[4];
		((P2 *)_this)->rcvrrdy = trpt->bup.ovals[3];
		((P2 *)_this)->maxretries = trpt->bup.ovals[2];
		((P2 *)_this)->retries = trpt->bup.ovals[1];
		((P2 *)_this)->offset = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 8);
		goto R999;
;
		;
		
	case 61: // STATE 12
		;
		((P2 *)_this)->state = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 63: // STATE 17
		;
	/* 0 */	((P2 *)_this)->state = trpt->bup.oval;
		;
		;
		goto R999;
;
		;
		;
		;
		;
		;
		
	case 67: // STATE 28
		;
		((P2 *)_this)->state = trpt->bup.oval;
		_m = unsend(((P2 *)_this)->out);
		;
		goto R999;

	case 68: // STATE 31
		;
		((P2 *)_this)->type = trpt->bup.oval;
		;
		goto R999;

	case 69: // STATE 33
		;
		((P2 *)_this)->type = trpt->bup.oval;
		;
		goto R999;

	case 70: // STATE 37
		;
		((P2 *)_this)->type = trpt->bup.oval;
		;
		goto R999;
;
		
	case 71: // STATE 40
		goto R999;
;
		
	case 72: // STATE 38
		goto R999;

	case 73: // STATE 42
		;
		_m = unsend(((P2 *)_this)->out);
		;
		goto R999;

	case 74: // STATE 44
		;
		_m = unsend(((P2 *)_this)->out);
		;
		goto R999;

	case 75: // STATE 46
		;
		((P2 *)_this)->offset = trpt->bup.oval;
		;
		goto R999;

	case 76: // STATE 48
		;
		((P2 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->type = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		
	case 77: // STATE 51
		goto R999;

	case 78: // STATE 49
		;
	/* 0 */	((P2 *)_this)->type = trpt->bup.oval;
		;
		;
		goto R999;

	case 79: // STATE 54
		;
		XX = 1;
		unrecv(((P2 *)_this)->inp, XX-1, 0, ((P2 *)_this)->t, 1);
		unrecv(((P2 *)_this)->inp, XX-1, 1, ((P2 *)_this)->seqno, 0);
		((P2 *)_this)->t = trpt->bup.ovals[0];
		((P2 *)_this)->seqno = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 80: // STATE 55
		;
	/* 0 */	((P2 *)_this)->t = trpt->bup.oval;
		;
		;
		goto R999;

	case 81: // STATE 57
		;
	/* 0 */	((P2 *)_this)->t = trpt->bup.oval;
		;
		;
		goto R999;

	case 82: // STATE 59
		;
	/* 0 */	((P2 *)_this)->t = trpt->bup.oval;
		;
		;
		goto R999;

	case 83: // STATE 61
		;
	/* 0 */	((P2 *)_this)->t = trpt->bup.oval;
		;
		;
		goto R999;

	case 84: // STATE 63
		;
	/* 0 */	((P2 *)_this)->t = trpt->bup.oval;
		;
		;
		goto R999;

	case 85: // STATE 65
		;
	/* 0 */	((P2 *)_this)->t = trpt->bup.oval;
		;
		;
		goto R999;

	case 86: // STATE 67
		;
	/* 0 */	((P2 *)_this)->t = trpt->bup.oval;
		;
		;
		goto R999;

	case 87: // STATE 72
		;
		((P2 *)_this)->offset = trpt->bup.oval;
		;
		goto R999;

	case 88: // STATE 73
		;
		_m = unsend(((P2 *)_this)->out);
		;
		goto R999;

	case 89: // STATE 75
		;
		((P2 *)_this)->toff = trpt->bup.oval;
		;
		goto R999;

	case 90: // STATE 77
		;
		((P2 *)_this)->retries = trpt->bup.oval;
		;
		goto R999;

	case 91: // STATE 78
		;
	/* 0 */	((P2 *)_this)->toff = trpt->bup.oval;
		;
		;
		goto R999;

	case 92: // STATE 81
		;
		((P2 *)_this)->offset = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->offset = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 93: // STATE 94
		;
		((P2 *)_this)->state = trpt->bup.ovals[4];
		((P2 *)_this)->retries = trpt->bup.ovals[3];
		((P2 *)_this)->maxretries = trpt->bup.ovals[2];
		((P2 *)_this)->rcvrrdy = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->rcvrrdy = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 5);
		goto R999;
;
		;
		
	case 95: // STATE 94
		;
		((P2 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 96: // STATE 94
		;
		((P2 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 97: // STATE 97
		;
		((P2 *)_this)->toff = trpt->bup.oval;
		;
		goto R999;
;
		
	case 98: // STATE 98
		goto R999;

	case 99: // STATE 103
		;
		((P2 *)_this)->retries = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->offset = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 100: // STATE 103
		;
		((P2 *)_this)->retries = trpt->bup.oval;
		;
		goto R999;

	case 101: // STATE 104
		;
	/* 1 */	((P2 *)_this)->maxretries = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->retries = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 102: // STATE 109
		;
		((P2 *)_this)->offset = trpt->bup.oval;
		;
		goto R999;

	case 103: // STATE 109
		;
		((P2 *)_this)->offset = trpt->bup.oval;
		;
		goto R999;

	case 104: // STATE 112
		;
	/* 1 */	((P2 *)_this)->maxretries = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->retries = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 106: // STATE 116
		;
		((P2 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 107: // STATE 118
		;
		((P2 *)_this)->state = trpt->bup.oval;
		;
		goto R999;
;
		
	case 108: // STATE 121
		goto R999;
;
		;
		
	case 110: // STATE 127
		;
	/* 1 */	((P2 *)_this)->seqno = trpt->bup.ovals[3];
	/* 0 */	((P2 *)_this)->t = trpt->bup.ovals[2];
		XX = 1;
		unrecv(((P2 *)_this)->inp, XX-1, 0, ((P2 *)_this)->t, 1);
		unrecv(((P2 *)_this)->inp, XX-1, 1, ((P2 *)_this)->seqno, 0);
		((P2 *)_this)->t = trpt->bup.ovals[0];
		((P2 *)_this)->seqno = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;

	case 111: // STATE 131
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC channel */

	case 112: // STATE 1
		;
		XX = 1;
		unrecv(((P1 *)_this)->inp, XX-1, 0, ((P1 *)_this)->a, 1);
		unrecv(((P1 *)_this)->inp, XX-1, 1, ((P1 *)_this)->b, 0);
		((P1 *)_this)->a = trpt->bup.ovals[0];
		((P1 *)_this)->b = trpt->bup.ovals[1];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 113: // STATE 2
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 114: // STATE 4
		;
		((P1 *)_this)->cnt = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->a = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 115: // STATE 5
		;
		_m = unsend(((P1 *)_this)->out);
		;
		goto R999;

	case 116: // STATE 11
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC :init: */

	case 117: // STATE 1
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 118: // STATE 2
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 119: // STATE 3
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 120: // STATE 5
		;
		p_restor(II);
		;
		;
		goto R999;
	}

