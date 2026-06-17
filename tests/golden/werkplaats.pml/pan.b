	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM never_0 */
;
		;
		
	case 4: // STATE 5
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC j3 */
;
		;
		
	case 6: // STATE 5
		;
		((P2 *)_this)->i = trpt->bup.ovals[2];
		now.m2[ Index((((P2 *)_this)->i+1), 9) ] = trpt->bup.ovals[1];
		now.m2[ Index(((P2 *)_this)->i, 9) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 7: // STATE 9
		;
		((P2 *)_this)->i = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 9: // STATE 20
		;
		((P2 *)_this)->i = trpt->bup.ovals[3];
		now.m1[ Index((((P2 *)_this)->i+2), 9) ] = trpt->bup.ovals[2];
		now.m1[ Index((((P2 *)_this)->i+1), 9) ] = trpt->bup.ovals[1];
		now.m1[ Index(((P2 *)_this)->i, 9) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;

	case 10: // STATE 24
		;
		((P2 *)_this)->i = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 12: // STATE 34
		;
		((P2 *)_this)->i = trpt->bup.ovals[2];
		now.m3[ Index((((P2 *)_this)->i+1), 9) ] = trpt->bup.ovals[1];
		now.m3[ Index(((P2 *)_this)->i, 9) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;

	case 13: // STATE 38
		;
		((P2 *)_this)->i = trpt->bup.oval;
		;
		goto R999;

	case 14: // STATE 44
		;
		now.j3_done = trpt->bup.oval;
		;
		goto R999;

	case 15: // STATE 45
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC j2 */
;
		;
		
	case 17: // STATE 6
		;
		((P1 *)_this)->i = trpt->bup.ovals[3];
		now.m2[ Index((((P1 *)_this)->i+2), 9) ] = trpt->bup.ovals[2];
		now.m2[ Index((((P1 *)_this)->i+1), 9) ] = trpt->bup.ovals[1];
		now.m2[ Index(((P1 *)_this)->i, 9) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 4);
		goto R999;

	case 18: // STATE 10
		;
		((P1 *)_this)->i = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 20: // STATE 19
		;
		((P1 *)_this)->i = trpt->bup.ovals[1];
		now.m3[ Index(((P1 *)_this)->i, 9) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 21: // STATE 23
		;
		((P1 *)_this)->i = trpt->bup.oval;
		;
		goto R999;

	case 22: // STATE 29
		;
		now.j2_done = trpt->bup.oval;
		;
		goto R999;

	case 23: // STATE 30
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC j1 */
;
		;
		
	case 25: // STATE 5
		;
		((P0 *)_this)->i = trpt->bup.ovals[2];
		now.m3[ Index((((P0 *)_this)->i+1), 9) ] = trpt->bup.ovals[1];
		now.m3[ Index(((P0 *)_this)->i, 9) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 26: // STATE 9
		;
		((P0 *)_this)->i = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 28: // STATE 19
		;
		((P0 *)_this)->i = trpt->bup.ovals[2];
		now.m2[ Index((((P0 *)_this)->i+1), 9) ] = trpt->bup.ovals[1];
		now.m2[ Index(((P0 *)_this)->i, 9) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 3);
		goto R999;

	case 29: // STATE 23
		;
		((P0 *)_this)->i = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 31: // STATE 35
		;
		((P0 *)_this)->i = trpt->bup.ovals[4];
		now.m1[ Index((((P0 *)_this)->i+3), 9) ] = trpt->bup.ovals[3];
		now.m1[ Index((((P0 *)_this)->i+2), 9) ] = trpt->bup.ovals[2];
		now.m1[ Index((((P0 *)_this)->i+1), 9) ] = trpt->bup.ovals[1];
		now.m1[ Index(((P0 *)_this)->i, 9) ] = trpt->bup.ovals[0];
		;
		ungrab_ints(trpt->bup.ovals, 6);
		goto R999;

	case 32: // STATE 39
		;
		((P0 *)_this)->i = trpt->bup.oval;
		;
		goto R999;

	case 33: // STATE 47
		;
		now.j1_done = trpt->bup.oval;
		;
		goto R999;

	case 34: // STATE 48
		;
		p_restor(II);
		;
		;
		goto R999;
	}

