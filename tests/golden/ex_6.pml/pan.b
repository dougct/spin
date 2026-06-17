	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM p1 */
;
		;
		;
		;
		;
		;
		
	case 6: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC Source */

	case 7: // STATE 1
		;
		_m = unsend(now.source);
		;
		goto R999;

	case 8: // STATE 2
		;
		_m = unsend(now.source);
		;
		goto R999;

	case 9: // STATE 3
		;
		now.sent_r = trpt->bup.oval;
		;
		goto R999;

	case 10: // STATE 8
		;
		_m = unsend(now.source);
		;
		goto R999;

	case 11: // STATE 9
		;
		_m = unsend(now.source);
		;
		goto R999;

	case 12: // STATE 10
		;
		sent_b = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 15
		;
		_m = unsend(now.source);
		;
		goto R999;

	case 14: // STATE 19
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC p5 */

	case 15: // STATE 1
		;
		((P0 *)_this)->inp = trpt->bup.oval;
		;
		goto R999;

	case 16: // STATE 2
		;
		((P0 *)_this)->out = trpt->bup.oval;
		;
		goto R999;

	case 17: // STATE 4
		;
		((P0 *)_this)->nbuf = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 19: // STATE 6
		;
		XX = 1;
		unrecv(now.source, XX-1, 0, ((P0 *)_this)->ball, 1);
		((P0 *)_this)->ball = trpt->bup.oval;
		;
		;
		goto R999;

	case 20: // STATE 10
		;
		((P0 *)_this)->frames[ Index(((P0 *)_this)->NextFrame, 4) ] = trpt->bup.oval;
		;
		goto R999;

	case 21: // STATE 11
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 22: // STATE 13
		;
		((P0 *)_this)->NextFrame = trpt->bup.oval;
		;
		goto R999;

	case 23: // STATE 14
		;
		XX = 1;
		unrecv(((P0 *)_this)->inp, XX-1, 0, ((P0 *)_this)->ball, 1);
		unrecv(((P0 *)_this)->inp, XX-1, 1, ((int)((P0 *)_this)->r), 0);
		unrecv(((P0 *)_this)->inp, XX-1, 2, ((int)((P0 *)_this)->s), 0);
		((P0 *)_this)->ball = trpt->bup.ovals[0];
		((P0 *)_this)->r = trpt->bup.ovals[1];
		((P0 *)_this)->s = trpt->bup.ovals[2];
		;
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;
;
		
	case 24: // STATE 15
		goto R999;
;
		;
		
	case 26: // STATE 18
		;
		now.received_r = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 28: // STATE 20
		;
		now.received_b = trpt->bup.oval;
		;
		goto R999;

	case 29: // STATE 24
		;
		((P0 *)_this)->FrameExp = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 31: // STATE 32
		;
		((P0 *)_this)->AckExp = trpt->bup.ovals[1];
		((P0 *)_this)->nbuf = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		;
		;
		
	case 34: // STATE 42
		;
		((P0 *)_this)->i = trpt->bup.ovals[1];
		((P0 *)_this)->NextFrame = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;
;
		;
		
	case 36: // STATE 45
		;
		((P0 *)_this)->ball = trpt->bup.oval;
		;
		goto R999;

	case 37: // STATE 49
		;
		_m = unsend(((P0 *)_this)->out);
		;
		goto R999;

	case 38: // STATE 51
		;
		((P0 *)_this)->i = trpt->bup.ovals[1];
		((P0 *)_this)->NextFrame = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 2);
		goto R999;

	case 39: // STATE 60
		;
		p_restor(II);
		;
		;
		goto R999;
	}

