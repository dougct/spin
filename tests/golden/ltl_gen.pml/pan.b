	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* PROC :init: */
;
		;
		
	case 4: // STATE 2
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].op = trpt->bup.oval;
		;
		goto R999;

	case 5: // STATE 3
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].op = trpt->bup.oval;
		;
		goto R999;

	case 6: // STATE 4
		;
		((P1 *)_this)->next = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 5
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].f = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 6
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = trpt->bup.oval;
		;
		goto R999;

	case 9: // STATE 7
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = trpt->bup.oval;
		;
		goto R999;

	case 10: // STATE 8
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = trpt->bup.oval;
		;
		goto R999;

	case 11: // STATE 9
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = trpt->bup.oval;
		;
		goto R999;

	case 12: // STATE 12
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].op = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 13
		;
		((P1 *)_this)->next = trpt->bup.oval;
		;
		goto R999;

	case 14: // STATE 14
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].f = trpt->bup.oval;
		;
		goto R999;

	case 15: // STATE 15
		;
		((P1 *)_this)->next = trpt->bup.oval;
		;
		goto R999;

	case 16: // STATE 16
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].g = trpt->bup.oval;
		;
		goto R999;

	case 17: // STATE 17
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = trpt->bup.oval;
		;
		goto R999;

	case 18: // STATE 18
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = trpt->bup.oval;
		;
		goto R999;

	case 19: // STATE 19
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = trpt->bup.oval;
		;
		goto R999;

	case 20: // STATE 20
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = trpt->bup.oval;
		;
		goto R999;

	case 21: // STATE 21
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = trpt->bup.oval;
		;
		goto R999;
;
		
	case 22: // STATE 26
		goto R999;

	case 23: // STATE 37
		;
		((P1 *)_this)->this = trpt->bup.ovals[3];
		((P1 *)_this)->depth = trpt->bup.ovals[2];
		((P1 *)_this)->dpth = trpt->bup.ovals[1];
	/* 0 */	((P1 *)_this)->dpth = trpt->bup.ovals[0];
		;
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;

	case 24: // STATE 37
		;
		((P1 *)_this)->this = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 26: // STATE 40
		;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].op = trpt->bup.oval;
		;
		goto R999;

	case 27: // STATE 41
		;
		((P1 *)_this)->this = trpt->bup.oval;
		;
		goto R999;
;
		
	case 28: // STATE 51
		goto R999;

	case 29: // STATE 53
		;
	/* 0 */	((P1 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;
;
		;
		;
		;
		
	case 32: // STATE 56
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC view */
;
		;
		;
		;
		;
		;
		;
		
	case 36: // STATE 4
		goto R999;

	case 37: // STATE 6
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 38: // STATE 7
		;
	/* 0 */	((P0 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 39: // STATE 8
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 40: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		
	case 42: // STATE 11
		goto R999;

	case 43: // STATE 13
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 44: // STATE 14
		;
	/* 0 */	((P0 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 45: // STATE 15
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 46: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		
	case 48: // STATE 18
		goto R999;

	case 49: // STATE 20
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 50: // STATE 21
		;
	/* 0 */	((P0 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 51: // STATE 22
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 52: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		
	case 54: // STATE 25
		goto R999;

	case 55: // STATE 27
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 56: // STATE 28
		;
	/* 0 */	((P0 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 57: // STATE 29
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 58: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		;
		;
		;
		
	case 62: // STATE 36
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 63: // STATE 37
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 64: // STATE 38
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;
;
		
	case 65: // STATE 39
		goto R999;

	case 66: // STATE 42
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 67: // STATE 43
		;
	/* 0 */	((P0 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 68: // STATE 44
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 69: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		;
		
	case 72: // STATE 48
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 73: // STATE 49
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 74: // STATE 50
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;
;
		
	case 75: // STATE 51
		goto R999;

	case 76: // STATE 54
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 77: // STATE 55
		;
	/* 0 */	((P0 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 78: // STATE 56
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 79: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		;
		
	case 82: // STATE 60
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 83: // STATE 61
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 84: // STATE 62
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;
;
		
	case 85: // STATE 63
		goto R999;

	case 86: // STATE 66
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 87: // STATE 67
		;
	/* 0 */	((P0 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 88: // STATE 68
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 89: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		;
		
	case 92: // STATE 72
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 93: // STATE 73
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 94: // STATE 74
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;
;
		
	case 95: // STATE 75
		goto R999;

	case 96: // STATE 78
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 97: // STATE 79
		;
	/* 0 */	((P0 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 98: // STATE 80
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 99: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		;
		
	case 102: // STATE 84
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 103: // STATE 85
		;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 104: // STATE 86
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;
;
		
	case 105: // STATE 87
		goto R999;

	case 106: // STATE 90
		;
		((P0 *)_this)->n = trpt->bup.oval;
		;
		goto R999;

	case 107: // STATE 91
		;
	/* 0 */	((P0 *)_this)->next = trpt->bup.oval;
		;
		delproc(0, now._nr_pr-1);
		;
		goto R999;

	case 108: // STATE 92
		;
	/* 0 */	((P0 *)_this)->n = trpt->bup.oval;
		;
		;
		goto R999;

	case 109: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 111: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 112: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 113: // STATE 102
		;
		((P0 *)_this)->this = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 114: // STATE 106
		;
		p_restor(II);
		;
		;
		goto R999;
	}

