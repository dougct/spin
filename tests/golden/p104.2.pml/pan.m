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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:31 - [inp!345] (0:0:0 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		if (q_full(now.inp))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.inp);
		sprintf(simtmp, "%d", 345); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.inp, 0, 345, 1);
		_m = 2; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:31 - [inp!12] (0:0:0 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (q_full(now.inp))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.inp);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.inp, 0, 12, 1);
		_m = 2; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:31 - [inp!6777] (0:0:0 - 1)
		IfNotBlocked
		reached[2][3] = 1;
		if (q_full(now.inp))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.inp);
		sprintf(simtmp, "%d", 6777); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.inp, 0, 6777, 1);
		_m = 2; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:31 - [inp!32] (0:0:0 - 1)
		IfNotBlocked
		reached[2][4] = 1;
		if (q_full(now.inp))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.inp);
		sprintf(simtmp, "%d", 32); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.inp, 0, 32, 1);
		_m = 2; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:31 - [inp!0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][5] = 1;
		if (q_full(now.inp))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.inp);
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.inp, 0, 0, 1);
		_m = 2; goto P999; /* 0 */
	case 8: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:32 - [(run split())] (0:0:0 - 1)
		IfNotBlocked
		reached[2][6] = 1;
		if (!(addproc(II, 1, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:32 - [(run merge())] (0:0:0 - 1)
		IfNotBlocked
		reached[2][7] = 1;
		if (!(addproc(II, 1, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:33 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][8] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC merge */
	case 11: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:24 - [large?cargo] (0:0:1 - 1)
		reached[1][1] = 1;
		if (q_len(now.large) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P1 *)_this)->cargo;
		;
		((P1 *)_this)->cargo = qrecv(now.large, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("merge:cargo", ((P1 *)_this)->cargo);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.large);
			sprintf(simtmp, "%d", ((P1 *)_this)->cargo); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 12: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:25 - [small?cargo] (0:0:1 - 1)
		reached[1][2] = 1;
		if (q_len(now.small) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P1 *)_this)->cargo;
		;
		((P1 *)_this)->cargo = qrecv(now.small, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("merge:cargo", ((P1 *)_this)->cargo);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.small);
			sprintf(simtmp, "%d", ((P1 *)_this)->cargo); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 13: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:27 - [inp!cargo] (0:0:0 - 3)
		IfNotBlocked
		reached[1][5] = 1;
		if (q_full(now.inp))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.inp);
		sprintf(simtmp, "%d", ((P1 *)_this)->cargo); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.inp, 0, ((P1 *)_this)->cargo, 1);
		_m = 2; goto P999; /* 0 */
	case 14: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:29 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC split */
	case 15: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:12 - [inp?cargo] (0:0:1 - 1)
		reached[0][1] = 1;
		if (q_len(now.inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->cargo;
		;
		((P0 *)_this)->cargo = qrecv(now.inp, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("split:cargo", ((P0 *)_this)->cargo);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.inp);
			sprintf(simtmp, "%d", ((P0 *)_this)->cargo); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 16: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:14 - [((cargo>=128))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!((((P0 *)_this)->cargo>=128)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:14 - [large!cargo] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (q_full(now.large))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.large);
		sprintf(simtmp, "%d", ((P0 *)_this)->cargo); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.large, 0, ((P0 *)_this)->cargo, 1);
		_m = 2; goto P999; /* 0 */
	case 18: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:15 - [((cargo<128))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!((((P0 *)_this)->cargo<128)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:15 - [small!cargo] (0:0:0 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		if (q_full(now.small))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.small);
		sprintf(simtmp, "%d", ((P0 *)_this)->cargo); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.small, 0, ((P0 *)_this)->cargo, 1);
		_m = 2; goto P999; /* 0 */
	case 20: // STATE 11 - /home/dougct/Spin/Examples/Book_1991/p104.2.pml:18 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][11] = 1;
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

