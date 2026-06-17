	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM p */
;
		
	case 3: // STATE 1
		goto R999;

	case 4: // STATE 10
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC :init: */

	case 5: // STATE 1
		;
		now.distance[ Index(((0*4)+1), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 6: // STATE 2
		;
		now.distance[ Index(((1*4)+0), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 7: // STATE 3
		;
		now.distance[ Index(((0*4)+2), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 4
		;
		now.distance[ Index(((1*4)+2), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 9: // STATE 5
		;
		now.distance[ Index(((0*4)+3), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 10: // STATE 6
		;
		now.distance[ Index(((1*4)+3), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 11: // STATE 7
		;
		now.distance[ Index(((2*4)+0), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 12: // STATE 8
		;
		now.distance[ Index(((3*4)+0), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 9
		;
		now.distance[ Index(((2*4)+1), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 14: // STATE 10
		;
		now.distance[ Index(((3*4)+1), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 15: // STATE 11
		;
		now.distance[ Index(((2*4)+3), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 16: // STATE 12
		;
		now.distance[ Index(((3*4)+2), 16) ] = trpt->bup.oval;
		;
		goto R999;

	case 17: // STATE 13
		;
		now.dest = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 19: // STATE 15
		;
		now.dest = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 21: // STATE 21
		;
		now.tour = trpt->bup.oval;
		;
		goto R999;

	case 22: // STATE 22
		;
		now.city = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 24: // STATE 24
		;
		now.visited[ Index(now.city, 4) ] = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 26: // STATE 26
		;
		now.seen = trpt->bup.oval;
		;
		goto R999;

	case 27: // STATE 34
		;
		p_restor(II);
		;
		;
		goto R999;
	}

