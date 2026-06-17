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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p107.pml:22 - [(run transfer(Ain,Aout,AtoB,BtoA))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!(addproc(II, 1, 0, ((P1 *)_this)->Ain, ((P1 *)_this)->Aout, ((P1 *)_this)->AtoB, ((P1 *)_this)->BtoA)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p107.pml:23 - [(run transfer(Bin,Bout,BtoA,AtoB))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!(addproc(II, 1, 0, ((P1 *)_this)->Bin, ((P1 *)_this)->Bout, ((P1 *)_this)->BtoA, ((P1 *)_this)->AtoB)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p107.pml:25 - [AtoB!err,0] (0:0:0 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (q_full(((P1 *)_this)->AtoB))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->AtoB);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->AtoB, 0, 3, 0, 2);
		_m = 2; goto P999; /* 0 */
	case 6: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p107.pml:26 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC transfer */
	case 7: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p107.pml:6 - [inp?next,o] (0:0:1 - 1)
		reached[0][1] = 1;
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (2 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->o);
		;
		((P0 *)_this)->o = qrecv(((P0 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("transfer:o", ((int)((P0 *)_this)->o));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->o)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 8: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p107.pml:8 - [chin?nak,i] (0:0:1 - 1)
		reached[0][2] = 1;
		if (q_len(((P0 *)_this)->chin) == 0) continue;

		XX=1;
		if (4 != qrecv(((P0 *)_this)->chin, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->i);
		;
		((P0 *)_this)->i = qrecv(((P0 *)_this)->chin, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("transfer:i", ((int)((P0 *)_this)->i));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->chin);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->i)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 9: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p107.pml:8 - [out!accept,i] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->i)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 1, ((int)((P0 *)_this)->i), 2);
		_m = 2; goto P999; /* 0 */
	case 10: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p107.pml:8 - [chout!ack,o] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (q_full(((P0 *)_this)->chout))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->chout);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->o)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->chout, 0, 5, ((int)((P0 *)_this)->o), 2);
		_m = 2; goto P999; /* 0 */
	case 11: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p107.pml:9 - [chin?ack,i] (0:0:1 - 1)
		reached[0][5] = 1;
		if (q_len(((P0 *)_this)->chin) == 0) continue;

		XX=1;
		if (5 != qrecv(((P0 *)_this)->chin, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->i);
		;
		((P0 *)_this)->i = qrecv(((P0 *)_this)->chin, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("transfer:i", ((int)((P0 *)_this)->i));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->chin);
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->i)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 12: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p107.pml:9 - [out!accept,i] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->i)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 1, ((int)((P0 *)_this)->i), 2);
		_m = 2; goto P999; /* 0 */
	case 13: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/p107.pml:9 - [inp?next,o] (0:0:1 - 1)
		reached[0][7] = 1;
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (2 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->o);
		;
		((P0 *)_this)->o = qrecv(((P0 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("transfer:o", ((int)((P0 *)_this)->o));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->o)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 14: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/p107.pml:9 - [chout!ack,o] (0:0:0 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		if (q_full(((P0 *)_this)->chout))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->chout);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->o)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->chout, 0, 5, ((int)((P0 *)_this)->o), 2);
		_m = 2; goto P999; /* 0 */
	case 15: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/p107.pml:10 - [chin?err,i] (0:0:2 - 1)
		reached[0][9] = 1;
		if (q_len(((P0 *)_this)->chin) == 0) continue;

		XX=1;
		if (3 != qrecv(((P0 *)_this)->chin, 0, 0, 0)) continue;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->i);
		;
		((P0 *)_this)->i = qrecv(((P0 *)_this)->chin, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("transfer:i", ((int)((P0 *)_this)->i));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->chin);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->i)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: i */  (trpt+1)->bup.ovals[1] = ((P0 *)_this)->i;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->i = 0;
		_m = 4; goto P999; /* 0 */
	case 16: // STATE 10 - /home/dougct/Spin/Examples/Book_1991/p107.pml:10 - [chout!nak,o] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		if (q_full(((P0 *)_this)->chout))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->chout);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->o)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->chout, 0, 4, ((int)((P0 *)_this)->o), 2);
		_m = 2; goto P999; /* 0 */
	case 17: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/p107.pml:12 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][14] = 1;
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

