#define rand	pan_rand
#define pthread_equal(a,b)	((a)==(b))
#if defined(HAS_CODE) && defined(VERBOSE)
	#ifdef BFS_PAR
		bfs_printf("Pr: %d Tr: %d\n", II, t->forw);
	#else
		cpu_printf("Pr: %d Tr: %d\n", II, t->forw);
	#endif
#endif
	switch (t->forw) {
	default: Uerror("bad forward move");
	case 0:	/* if without executable clauses */
		continue;
	case 1: /* generic 'goto' or 'skip' */
		IfNotBlocked
		_m = 3; goto P999;
	case 2: /* generic 'else' */
		IfNotBlocked
		if (trpt->o_pm&1) continue;
		_m = 3; goto P999;

		 /* PROC :init: */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p319.pml:36 - [(run station(0,up[2],down[2]))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!(addproc(II, 1, 0, 0, now.up[2], now.down[2])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p319.pml:37 - [(run station(1,up[0],down[0]))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!(addproc(II, 1, 0, 1, now.up[0], now.down[0])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p319.pml:38 - [(run station(2,up[1],down[1]))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (!(addproc(II, 1, 0, 2, now.up[1], now.down[1])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p319.pml:40 - [(run station(0,down[0],up[0]))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (!(addproc(II, 1, 0, 0, now.down[0], now.up[0])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p319.pml:41 - [(run station(1,down[1],up[1]))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		if (!(addproc(II, 1, 0, 1, now.down[1], now.up[1])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p319.pml:42 - [(run station(2,down[2],up[2]))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][6] = 1;
		if (!(addproc(II, 1, 0, 2, now.down[2], now.up[2])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/p319.pml:44 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][8] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC station */
	case 10: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p319.pml:13 - [inp?start] (0:0:0 - 1)
		reached[0][1] = 1;
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (4 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P0 *)_this)->inp-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P0 *)_this)->inp, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 11: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p319.pml:14 - [(!(busy[id]))] (5:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!( !(((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]))))
			continue;
		/* merge: busy[id] = 1(0, 3, 5) */
		reached[0][3] = 1;
		(trpt+1)->bup.oval = ((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]);
		now.busy[ Index(((P0 *)_this)->id, 3) ] = 1;
#ifdef VAR_RANGES
		logval("busy[station:id]", ((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 12: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p319.pml:15 - [out!attention] (0:0:0 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 3, 1);
		_m = 2; goto P999; /* 0 */
	case 13: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p319.pml:17 - [inp?data] (0:0:0 - 1)
		reached[0][6] = 1;
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (2 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P0 *)_this)->inp-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P0 *)_this)->inp, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 14: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/p319.pml:17 - [out!data] (0:0:0 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 2, 1);
		_m = 2; goto P999; /* 0 */
	case 15: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/p319.pml:18 - [inp?stop] (0:0:0 - 1)
		reached[0][8] = 1;
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (1 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P0 *)_this)->inp-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P0 *)_this)->inp, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 16: // STATE 13 - /home/dougct/Spin/Examples/Book_1991/p319.pml:20 - [out!stop] (0:0:0 - 3)
		IfNotBlocked
		reached[0][13] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 17: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/p319.pml:21 - [busy[id] = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		(trpt+1)->bup.oval = ((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]);
		now.busy[ Index(((P0 *)_this)->id, 3) ] = 0;
#ifdef VAR_RANGES
		logval("busy[station:id]", ((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 15 - /home/dougct/Spin/Examples/Book_1991/p319.pml:22 - [(!(busy[id]))] (18:0:1 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		if (!( !(((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]))))
			continue;
		/* merge: busy[id] = 1(0, 16, 18) */
		reached[0][16] = 1;
		(trpt+1)->bup.oval = ((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]);
		now.busy[ Index(((P0 *)_this)->id, 3) ] = 1;
#ifdef VAR_RANGES
		logval("busy[station:id]", ((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 19: // STATE 18 - /home/dougct/Spin/Examples/Book_1991/p319.pml:23 - [out!start] (0:0:0 - 1)
		IfNotBlocked
		reached[0][18] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 20: // STATE 19 - /home/dougct/Spin/Examples/Book_1991/p319.pml:24 - [inp?attention] (0:0:0 - 1)
		reached[0][19] = 1;
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (3 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P0 *)_this)->inp-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P0 *)_this)->inp, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 21: // STATE 20 - /home/dougct/Spin/Examples/Book_1991/p319.pml:26 - [out!data] (0:0:0 - 1)
		IfNotBlocked
		reached[0][20] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 2, 1);
		_m = 2; goto P999; /* 0 */
	case 22: // STATE 21 - /home/dougct/Spin/Examples/Book_1991/p319.pml:26 - [inp?data] (0:0:0 - 1)
		reached[0][21] = 1;
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (2 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P0 *)_this)->inp-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P0 *)_this)->inp, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 23: // STATE 22 - /home/dougct/Spin/Examples/Book_1991/p319.pml:27 - [out!stop] (0:0:0 - 1)
		IfNotBlocked
		reached[0][22] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 24: // STATE 27 - /home/dougct/Spin/Examples/Book_1991/p319.pml:29 - [inp?stop] (0:0:0 - 3)
		reached[0][27] = 1;
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (1 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P0 *)_this)->inp-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P0 *)_this)->inp, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 25: // STATE 28 - /home/dougct/Spin/Examples/Book_1991/p319.pml:30 - [busy[id] = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][28] = 1;
		(trpt+1)->bup.oval = ((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]);
		now.busy[ Index(((P0 *)_this)->id, 3) ] = 0;
#ifdef VAR_RANGES
		logval("busy[station:id]", ((int)now.busy[ Index(((int)((P0 *)_this)->id), 3) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 26: // STATE 32 - /home/dougct/Spin/Examples/Book_1991/p319.pml:32 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][32] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */
	case  _T5:	/* np_ */
		if (!((!(trpt->o_pm&4) && !(trpt->tau&128))))
			continue;
		/* else fall through */
	case  _T2:	/* true */
		_m = 3; goto P999;
#undef rand
	}

