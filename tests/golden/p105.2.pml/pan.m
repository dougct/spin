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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:17 - [(run fact(7,child))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!(addproc(II, 1, 0, 7, ((P1 *)_this)->child)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:18 - [child?result] (0:0:1 - 1)
		reached[1][2] = 1;
		if (q_len(((P1 *)_this)->child) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P1 *)_this)->result;
		;
		((P1 *)_this)->result = qrecv(((P1 *)_this)->child, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval(":init::result", ((P1 *)_this)->result);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->child);
			sprintf(simtmp, "%d", ((P1 *)_this)->result); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:19 - [printf('result: %d\\n',result)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		Printf("result: %d\n", ((P1 *)_this)->result);
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:20 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC fact */
	case 7: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:6 - [((n<=1))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((((P0 *)_this)->n<=1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:6 - [p!1] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (q_full(((P0 *)_this)->p))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->p);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->p, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 9: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:7 - [((n>=2))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (!((((P0 *)_this)->n>=2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:8 - [(run fact((n-1),child))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!(addproc(II, 1, 0, (((P0 *)_this)->n-1), ((P0 *)_this)->child)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:9 - [child?result] (0:0:1 - 1)
		reached[0][5] = 1;
		if (q_len(((P0 *)_this)->child) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->result;
		;
		((P0 *)_this)->result = qrecv(((P0 *)_this)->child, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("fact:result", ((P0 *)_this)->result);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->child);
			sprintf(simtmp, "%d", ((P0 *)_this)->result); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 12: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:10 - [p!(n*result)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		if (q_full(((P0 *)_this)->p))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->p);
		sprintf(simtmp, "%d", (((P0 *)_this)->n*((P0 *)_this)->result)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->p, 0, (((P0 *)_this)->n*((P0 *)_this)->result), 1);
		_m = 2; goto P999; /* 0 */
	case 13: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/p105.2.pml:12 - [-end-] (0:0:0 - 3)
		IfNotBlocked
		reached[0][9] = 1;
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

