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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p104.1.pml:19 - [(run split())] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!(addproc(II, 1, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p104.1.pml:19 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC split */
	case 5: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p104.1.pml:12 - [inp?cargo] (0:0:1 - 1)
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
	case 6: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p104.1.pml:14 - [((cargo>=128))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!((((P0 *)_this)->cargo>=128)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p104.1.pml:14 - [large!cargo] (0:0:0 - 1)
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
	case 8: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p104.1.pml:15 - [((cargo<128))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!((((P0 *)_this)->cargo<128)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p104.1.pml:15 - [small!cargo] (0:0:0 - 1)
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
	case 10: // STATE 11 - /home/dougct/Spin/Examples/Book_1991/p104.1.pml:18 - [-end-] (0:0:0 - 1)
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

