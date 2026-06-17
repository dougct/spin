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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p99.pml:19 - [(run A(qname[0]))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		if (!(addproc(II, 1, 0, ((P2 *)_this)->qname[0])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p99.pml:20 - [(run B(qforb))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (!(addproc(II, 1, 1, ((P2 *)_this)->qforb)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p99.pml:22 - [qname[0]!qforb] (0:0:0 - 1)
		IfNotBlocked
		reached[2][3] = 1;
		if (q_full(((P2 *)_this)->qname[0]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->qname[0]);
		sprintf(simtmp, "%d", ((P2 *)_this)->qforb); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->qname[0], 0, ((P2 *)_this)->qforb, 1);
		_m = 2; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p99.pml:23 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][4] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC B */
	case 7: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p99.pml:11 - [qforb?x] (0:0:1 - 1)
		reached[1][1] = 1;
		if (q_len(((P1 *)_this)->qforb) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P1 *)_this)->x;
		;
		((P1 *)_this)->x = qrecv(((P1 *)_this)->qforb, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("B:x", ((P1 *)_this)->x);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->qforb);
			sprintf(simtmp, "%d", ((P1 *)_this)->x); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 8: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p99.pml:12 - [printf('x = %d\\n',x)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		Printf("x = %d\n", ((P1 *)_this)->x);
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p99.pml:13 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC A */
	case 10: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p99.pml:4 - [q1?q2] (0:0:1 - 1)
		reached[0][1] = 1;
		if (q_len(((P0 *)_this)->q1) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->q2;
		;
		((P0 *)_this)->q2 = qrecv(((P0 *)_this)->q1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->q1);
			sprintf(simtmp, "%d", ((P0 *)_this)->q2); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 11: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p99.pml:5 - [q2!123] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (q_full(((P0 *)_this)->q2))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->q2);
		sprintf(simtmp, "%d", 123); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->q2, 0, 123, 1);
		_m = 2; goto P999; /* 0 */
	case 12: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p99.pml:6 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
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

