	switch (t->back) {
	default: Uerror("bad return move");
	case  0: goto R999; /* nothing to undo */

		 /* CLAIM p */
;
		;
		;
		;
		
	case 5: // STATE 13
		;
		p_restor(II);
		;
		;
		goto R999;

		 /* PROC disk_sched */
;
		;
		
	case 7: // STATE 2
		;
		now.client_busy[0] = trpt->bup.oval;
		;
		goto R999;

	case 8: // STATE 3
		;
		((P0 *)_this)->curproc = trpt->bup.oval;
		;
		goto R999;

	case 9: // STATE 4
		;
	/* 0 */	((P0 *)_this)->disk_busy = trpt->bup.oval;
		;
		;
		goto R999;

	case 10: // STATE 5
		;
		((P0 *)_this)->disk_busy = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 12: // STATE 7
		;
		now.Interrupt_set = trpt->bup.oval;
		;
		goto R999;

	case 13: // STATE 10
		;
		_m = unsend(((P0 *)_this)->req_q);
		;
		goto R999;
;
		;
		
	case 15: // STATE 15
		;
		now.client_busy[1] = trpt->bup.oval;
		;
		goto R999;

	case 16: // STATE 16
		;
		((P0 *)_this)->curproc = trpt->bup.oval;
		;
		goto R999;

	case 17: // STATE 17
		;
	/* 0 */	((P0 *)_this)->disk_busy = trpt->bup.oval;
		;
		;
		goto R999;

	case 18: // STATE 18
		;
		((P0 *)_this)->disk_busy = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 20: // STATE 20
		;
		now.Interrupt_set = trpt->bup.oval;
		;
		goto R999;

	case 21: // STATE 23
		;
		_m = unsend(((P0 *)_this)->req_q);
		;
		goto R999;
;
		;
		
	case 23: // STATE 28
		;
		now.client_busy[2] = trpt->bup.oval;
		;
		goto R999;

	case 24: // STATE 29
		;
		((P0 *)_this)->curproc = trpt->bup.oval;
		;
		goto R999;

	case 25: // STATE 30
		;
	/* 0 */	((P0 *)_this)->disk_busy = trpt->bup.oval;
		;
		;
		goto R999;

	case 26: // STATE 31
		;
		((P0 *)_this)->disk_busy = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 28: // STATE 33
		;
		now.Interrupt_set = trpt->bup.oval;
		;
		goto R999;

	case 29: // STATE 36
		;
		_m = unsend(((P0 *)_this)->req_q);
		;
		goto R999;
;
		;
		
	case 31: // STATE 41
		;
		now.Interrupt_set = trpt->bup.oval;
		;
		goto R999;

	case 32: // STATE 42
		;
		now.client_busy[ Index((((P0 *)_this)->disk_busy-1), 3) ] = trpt->bup.oval;
		;
		goto R999;

	case 33: // STATE 43
		;
		XX = 1;
		unrecv(((P0 *)_this)->req_q, XX-1, 0, ((int)((P0 *)_this)->curproc), 1);
		((P0 *)_this)->curproc = trpt->bup.oval;
		;
		;
		goto R999;

	case 34: // STATE 44
		;
		((P0 *)_this)->disk_busy = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 36: // STATE 46
		;
		now.Interrupt_set = trpt->bup.oval;
		;
		goto R999;
;
		;
		
	case 38: // STATE 49
		;
		((P0 *)_this)->disk_busy = trpt->bup.oval;
		;
		goto R999;

	case 39: // STATE 56
		;
		p_restor(II);
		;
		;
		goto R999;
	}

