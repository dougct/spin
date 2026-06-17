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

	case 9: // STATE 8
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC bus */

	case 10: // STATE 1
		;
		XX = 1;
		unrecv(now.tobus0, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 11: // STATE 2
		;
		_m = unsend(now.frombus1);
		;
		goto R999;

	case 12: // STATE 3
		;
		XX = 1;
		unrecv(now.tobus1, XX-1, 0, 4, 1);
		;
		;
		goto R999;

	case 13: // STATE 4
		;
		_m = unsend(now.frombus0);
		;
		goto R999;

	case 14: // STATE 5
		;
		XX = 1;
		unrecv(now.tobus0, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 15: // STATE 6
		;
		_m = unsend(now.frombus1);
		;
		goto R999;

	case 16: // STATE 7
		;
		XX = 1;
		unrecv(now.tobus1, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 17: // STATE 8
		;
		_m = unsend(now.frombus0);
		;
		goto R999;

	case 18: // STATE 9
		;
		XX = 1;
		unrecv(now.tobus0, XX-1, 0, 7, 1);
		;
		;
		goto R999;

	case 19: // STATE 10
		;
		_m = unsend(now.frombus1);
		;
		goto R999;

	case 20: // STATE 11
		;
		XX = 1;
		unrecv(now.tobus1, XX-1, 0, 7, 1);
		;
		;
		goto R999;

	case 21: // STATE 12
		;
		_m = unsend(now.frombus0);
		;
		goto R999;

	case 22: // STATE 13
		;
		XX = 1;
		unrecv(now.tobus0, XX-1, 0, 11, 1);
		;
		;
		goto R999;

	case 23: // STATE 14
		;
		_m = unsend(now.frombus1);
		;
		goto R999;

	case 24: // STATE 15
		;
		XX = 1;
		unrecv(now.tobus1, XX-1, 0, 11, 1);
		;
		;
		goto R999;

	case 25: // STATE 16
		;
		_m = unsend(now.frombus0);
		;
		goto R999;

	case 26: // STATE 17
		;
		XX = 1;
		unrecv(now.tobus0, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 27: // STATE 18
		;
		_m = unsend(now.frombus1);
		;
		goto R999;

	case 28: // STATE 19
		;
		XX = 1;
		unrecv(now.tobus1, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 29: // STATE 20
		;
		_m = unsend(now.frombus0);
		;
		goto R999;

	case 30: // STATE 21
		;
		XX = 1;
		unrecv(now.tobus0, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 31: // STATE 22
		;
		_m = unsend(now.frombus1);
		;
		goto R999;

	case 32: // STATE 23
		;
		XX = 1;
		unrecv(now.tobus1, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 33: // STATE 24
		;
		_m = unsend(now.frombus0);
		;
		goto R999;

	case 34: // STATE 28
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC busarbiter */

	case 35: // STATE 1
		;
		XX = 1;
		unrecv(now.claim0, XX-1, 0, 6, 1);
		;
		;
		goto R999;

	case 36: // STATE 2
		;
		_m = unsend(now.grant0);
		;
		goto R999;

	case 37: // STATE 3
		;
		XX = 1;
		unrecv(now.release0, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 38: // STATE 4
		;
		XX = 1;
		unrecv(now.claim1, XX-1, 0, 5, 1);
		;
		;
		goto R999;

	case 39: // STATE 5
		;
		_m = unsend(now.grant1);
		;
		goto R999;

	case 40: // STATE 6
		;
		XX = 1;
		unrecv(now.release1, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 41: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC cache1 */

	case 42: // STATE 1
		;
		XX = 1;
		unrecv(now.frombus1, XX-1, 0, 11, 1);
		;
		;
		goto R999;

	case 43: // STATE 3
		;
		((P3 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 44: // STATE 4
		;
		_m = unsend(now.tobus1);
		;
		goto R999;
;
		;
		
	case 46: // STATE 6
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 47: // STATE 10
		;
		((P3 *)_this)->state = trpt->bup.oval;
		XX = 1;
		unrecv(now.frombus1, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 48: // STATE 11
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 49: // STATE 12
		;
		XX = 1;
		unrecv(now.frombus1, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 50: // STATE 14
		;
		((P3 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 51: // STATE 15
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 52: // STATE 17
		;
		((P3 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 53: // STATE 18
		;
		_m = unsend(now.tobus1);
		;
		goto R999;
;
		;
		
	case 55: // STATE 20
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 56: // STATE 23
		;
		XX = 1;
		unrecv(now.fromcpu1, XX-1, 0, 14, 1);
		;
		;
		goto R999;
;
		;
		
	case 58: // STATE 25
		;
		_m = unsend(now.tocpu1);
		;
		goto R999;

	case 59: // STATE 27
		;
		((P3 *)_this)->which = trpt->bup.oval;
		;
		goto R999;

	case 60: // STATE 31
		;
		XX = 1;
		unrecv(now.fromcpu1, XX-1, 0, 13, 1);
		;
		;
		goto R999;
;
		;
		
	case 62: // STATE 33
		;
		_m = unsend(now.tocpu1);
		;
		goto R999;

	case 63: // STATE 35
		;
		((P3 *)_this)->which = trpt->bup.oval;
		;
		goto R999;

	case 64: // STATE 39
		;
		XX = 1;
		unrecv(now.fromcpu1, XX-1, 0, 12, 1);
		;
		;
		goto R999;
;
		;
		
	case 66: // STATE 41
		;
		_m = unsend(now.tocpu1);
		;
		goto R999;

	case 67: // STATE 43
		;
		((P3 *)_this)->which = trpt->bup.oval;
		;
		goto R999;

	case 68: // STATE 50
		;
		_m = unsend(now.claim1);
		;
		goto R999;

	case 69: // STATE 51
		;
		XX = 1;
		unrecv(now.frombus1, XX-1, 0, 11, 1);
		;
		;
		goto R999;

	case 70: // STATE 53
		;
		((P3 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 71: // STATE 54
		;
		_m = unsend(now.tobus1);
		;
		goto R999;
;
		;
		
	case 73: // STATE 56
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 74: // STATE 60
		;
		((P3 *)_this)->state = trpt->bup.oval;
		XX = 1;
		unrecv(now.frombus1, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 75: // STATE 61
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 76: // STATE 62
		;
		XX = 1;
		unrecv(now.frombus1, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 77: // STATE 64
		;
		((P3 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 78: // STATE 65
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 79: // STATE 67
		;
		((P3 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P3 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 80: // STATE 68
		;
		_m = unsend(now.tobus1);
		;
		goto R999;
;
		;
		
	case 82: // STATE 70
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 83: // STATE 73
		;
		XX = 1;
		unrecv(now.grant1, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 84: // STATE 75
		;
		((P3 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 85: // STATE 77
		;
		((P3 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 86: // STATE 79
		;
		((P3 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 87: // STATE 82
		;
		_m = unsend(now.tocpu1);
		;
		goto R999;

	case 88: // STATE 87
		;
		_m = unsend(now.release1);
		;
		goto R999;

	case 89: // STATE 88
		;
	/* 0 */	((P3 *)_this)->which = trpt->bup.oval;
		;
		;
		goto R999;

	case 90: // STATE 89
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 91: // STATE 90
		;
		XX = 1;
		unrecv(now.frombus1, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 92: // STATE 91
		;
	/* 0 */	((P3 *)_this)->which = trpt->bup.oval;
		;
		;
		goto R999;

	case 93: // STATE 92
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 94: // STATE 93
		;
		XX = 1;
		unrecv(now.frombus1, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 95: // STATE 94
		;
	/* 0 */	((P3 *)_this)->which = trpt->bup.oval;
		;
		;
		goto R999;

	case 96: // STATE 95
		;
		_m = unsend(now.tobus1);
		;
		goto R999;

	case 97: // STATE 96
		;
		XX = 1;
		unrecv(now.frombus1, XX-1, 0, 3, 1);
		;
		;
		goto R999;

		 /* PROC cache0 */

	case 98: // STATE 1
		;
		XX = 1;
		unrecv(now.frombus0, XX-1, 0, 11, 1);
		;
		;
		goto R999;

	case 99: // STATE 3
		;
		((P2 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 100: // STATE 4
		;
		_m = unsend(now.tobus0);
		;
		goto R999;
;
		;
		
	case 102: // STATE 6
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 103: // STATE 10
		;
		((P2 *)_this)->state = trpt->bup.oval;
		XX = 1;
		unrecv(now.frombus0, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 104: // STATE 11
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 105: // STATE 12
		;
		XX = 1;
		unrecv(now.frombus0, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 106: // STATE 14
		;
		((P2 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 107: // STATE 15
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 108: // STATE 17
		;
		((P2 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 109: // STATE 18
		;
		_m = unsend(now.tobus0);
		;
		goto R999;
;
		;
		
	case 111: // STATE 20
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 112: // STATE 23
		;
		XX = 1;
		unrecv(now.fromcpu0, XX-1, 0, 14, 1);
		;
		;
		goto R999;
;
		;
		
	case 114: // STATE 25
		;
		_m = unsend(now.tocpu0);
		;
		goto R999;

	case 115: // STATE 27
		;
		((P2 *)_this)->which = trpt->bup.oval;
		;
		goto R999;

	case 116: // STATE 31
		;
		XX = 1;
		unrecv(now.fromcpu0, XX-1, 0, 13, 1);
		;
		;
		goto R999;
;
		;
		
	case 118: // STATE 33
		;
		_m = unsend(now.tocpu0);
		;
		goto R999;

	case 119: // STATE 35
		;
		((P2 *)_this)->which = trpt->bup.oval;
		;
		goto R999;

	case 120: // STATE 39
		;
		XX = 1;
		unrecv(now.fromcpu0, XX-1, 0, 12, 1);
		;
		;
		goto R999;
;
		;
		
	case 122: // STATE 41
		;
		_m = unsend(now.tocpu0);
		;
		goto R999;

	case 123: // STATE 43
		;
		((P2 *)_this)->which = trpt->bup.oval;
		;
		goto R999;

	case 124: // STATE 50
		;
		_m = unsend(now.claim0);
		;
		goto R999;

	case 125: // STATE 51
		;
		XX = 1;
		unrecv(now.frombus0, XX-1, 0, 11, 1);
		;
		;
		goto R999;

	case 126: // STATE 53
		;
		((P2 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 127: // STATE 54
		;
		_m = unsend(now.tobus0);
		;
		goto R999;
;
		;
		
	case 129: // STATE 56
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 130: // STATE 60
		;
		((P2 *)_this)->state = trpt->bup.oval;
		XX = 1;
		unrecv(now.frombus0, XX-1, 0, 8, 1);
		;
		;
		goto R999;

	case 131: // STATE 61
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 132: // STATE 62
		;
		XX = 1;
		unrecv(now.frombus0, XX-1, 0, 9, 1);
		;
		;
		goto R999;

	case 133: // STATE 64
		;
		((P2 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 134: // STATE 65
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 135: // STATE 67
		;
		((P2 *)_this)->state = trpt->bup.ovals[1];
	/* 0 */	((P2 *)_this)->state = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 136: // STATE 68
		;
		_m = unsend(now.tobus0);
		;
		goto R999;
;
		;
		
	case 138: // STATE 70
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 139: // STATE 73
		;
		XX = 1;
		unrecv(now.grant0, XX-1, 0, 2, 1);
		;
		;
		goto R999;

	case 140: // STATE 75
		;
		((P2 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 141: // STATE 77
		;
		((P2 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 142: // STATE 79
		;
		((P2 *)_this)->state = trpt->bup.oval;
		;
		goto R999;

	case 143: // STATE 82
		;
		_m = unsend(now.tocpu0);
		;
		goto R999;

	case 144: // STATE 87
		;
		_m = unsend(now.release0);
		;
		goto R999;

	case 145: // STATE 88
		;
	/* 0 */	((P2 *)_this)->which = trpt->bup.oval;
		;
		;
		goto R999;

	case 146: // STATE 89
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 147: // STATE 90
		;
		XX = 1;
		unrecv(now.frombus0, XX-1, 0, 3, 1);
		;
		;
		goto R999;

	case 148: // STATE 91
		;
	/* 0 */	((P2 *)_this)->which = trpt->bup.oval;
		;
		;
		goto R999;

	case 149: // STATE 92
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 150: // STATE 93
		;
		XX = 1;
		unrecv(now.frombus0, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 151: // STATE 94
		;
	/* 0 */	((P2 *)_this)->which = trpt->bup.oval;
		;
		;
		goto R999;

	case 152: // STATE 95
		;
		_m = unsend(now.tobus0);
		;
		goto R999;

	case 153: // STATE 96
		;
		XX = 1;
		unrecv(now.frombus0, XX-1, 0, 3, 1);
		;
		;
		goto R999;

		 /* PROC cpu1 */

	case 154: // STATE 1
		;
		_m = unsend(now.fromcpu1);
		;
		goto R999;

	case 155: // STATE 2
		;
		XX = 1;
		unrecv(now.tocpu1, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 156: // STATE 3
		;
		_m = unsend(now.fromcpu1);
		;
		goto R999;

	case 157: // STATE 4
		;
		XX = 1;
		unrecv(now.tocpu1, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 158: // STATE 5
		;
		_m = unsend(now.fromcpu1);
		;
		goto R999;

	case 159: // STATE 6
		;
		XX = 1;
		unrecv(now.tocpu1, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 160: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC cpu0 */

	case 161: // STATE 1
		;
		_m = unsend(now.fromcpu0);
		;
		goto R999;

	case 162: // STATE 2
		;
		XX = 1;
		unrecv(now.tocpu0, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 163: // STATE 3
		;
		_m = unsend(now.fromcpu0);
		;
		goto R999;

	case 164: // STATE 4
		;
		XX = 1;
		unrecv(now.tocpu0, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 165: // STATE 5
		;
		_m = unsend(now.fromcpu0);
		;
		goto R999;

	case 166: // STATE 6
		;
		XX = 1;
		unrecv(now.tocpu0, XX-1, 0, 1, 1);
		;
		;
		goto R999;

	case 167: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;
	}

