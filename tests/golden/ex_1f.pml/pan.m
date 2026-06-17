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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Exercises/ex_1f.pml:10 - [dummy!85] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (q_full(((P0 *)_this)->dummy))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->dummy);
		sprintf(simtmp, "%d", 85); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->dummy, 0, 85, 1);
		_m = 2; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Exercises/ex_1f.pml:11 - [dummy!170] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (q_full(((P0 *)_this)->dummy))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->dummy);
		sprintf(simtmp, "%d", 170); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->dummy, 0, 170, 1);
		_m = 2; goto P999; /* 0 */
	case 5: // STATE 6 - /home/dougct/Spin/Examples/Exercises/ex_1f.pml:13 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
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

