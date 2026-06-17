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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p312.pml:42 - [(run transfer(AtoB,BtoC))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		if (!(addproc(II, 1, 0, ((P2 *)_this)->AtoB, ((P2 *)_this)->BtoC)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p312.pml:43 - [(run channel(BtoC,CtoA))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (!(addproc(II, 1, 1, ((P2 *)_this)->BtoC, ((P2 *)_this)->CtoA)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p312.pml:44 - [(run transfer(CtoA,AtoB))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][3] = 1;
		if (!(addproc(II, 1, 0, ((P2 *)_this)->CtoA, ((P2 *)_this)->AtoB)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p312.pml:46 - [AtoB!err,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][5] = 1;
		if (q_full(((P2 *)_this)->AtoB))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->AtoB);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->AtoB, 0, 1, 0, 2);
		_m = 2; goto P999; /* 0 */
	case 7: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p312.pml:47 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][6] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC channel */
	case 8: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p312.pml:29 - [inp?mt,md] (0:0:2 - 1)
		reached[1][1] = 1;
		if (q_len(((P1 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->mt);
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->md);
		;
		((P1 *)_this)->mt = qrecv(((P1 *)_this)->inp, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("channel:mt", ((int)((P1 *)_this)->mt));
#endif
		;
		((P1 *)_this)->md = qrecv(((P1 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("channel:md", ((int)((P1 *)_this)->md));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->inp);
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->mt)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->md)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 9: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p312.pml:31 - [out!mt,md] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->mt)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->md)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, ((int)((P1 *)_this)->mt), ((int)((P1 *)_this)->md), 2);
		_m = 2; goto P999; /* 0 */
	case 10: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p312.pml:32 - [out!err,0] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, 1, 0, 2);
		_m = 2; goto P999; /* 0 */
	case 11: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/p312.pml:35 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC transfer */
	case 12: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p312.pml:10 - [o = (9+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->o);
		((P0 *)_this)->o = (9+1);
#ifdef VAR_RANGES
		logval("transfer:o", ((int)((P0 *)_this)->o));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p312.pml:12 - [chin?nak,i] (0:0:1 - 1)
		reached[0][2] = 1;
		if (q_len(((P0 *)_this)->chin) == 0) continue;

		XX=1;
		if (2 != qrecv(((P0 *)_this)->chin, 0, 0, 0)) continue;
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
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->i)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 14: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p312.pml:13 - [assert((i==(last_i+1)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		spin_assert((((int)((P0 *)_this)->i)==(((int)((P0 *)_this)->last_i)+1)), "(i==(last_i+1))", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p312.pml:14 - [chout!ack,o] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (q_full(((P0 *)_this)->chout))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->chout);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->o)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->chout, 0, 3, ((int)((P0 *)_this)->o), 2);
		_m = 2; goto P999; /* 0 */
	case 16: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p312.pml:15 - [chin?ack,i] (0:0:2 - 1)
		reached[0][5] = 1;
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
	case 17: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p312.pml:17 - [((o<12))] (12:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		if (!((((int)((P0 *)_this)->o)<12)))
			continue;
		/* merge: o = (o+1)(0, 7, 12) */
		reached[0][7] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->o);
		((P0 *)_this)->o = (((int)((P0 *)_this)->o)+1);
#ifdef VAR_RANGES
		logval("transfer:o", ((int)((P0 *)_this)->o));
#endif
		;
		/* merge: .(goto)(0, 11, 12) */
		reached[0][11] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 18: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/p312.pml:18 - [((o>=12))] (12:0:2 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		if (!((((int)((P0 *)_this)->o)>=12)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: o */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->o;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->o = 0;
		/* merge: o = 99(0, 9, 12) */
		reached[0][9] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->o);
		((P0 *)_this)->o = 99;
#ifdef VAR_RANGES
		logval("transfer:o", ((int)((P0 *)_this)->o));
#endif
		;
		/* merge: .(goto)(0, 11, 12) */
		reached[0][11] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 19: // STATE 12 - /home/dougct/Spin/Examples/Book_1991/p312.pml:20 - [chout!ack,o] (0:0:0 - 3)
		IfNotBlocked
		reached[0][12] = 1;
		if (q_full(((P0 *)_this)->chout))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->chout);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->o)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->chout, 0, 3, ((int)((P0 *)_this)->o), 2);
		_m = 2; goto P999; /* 0 */
	case 20: // STATE 13 - /home/dougct/Spin/Examples/Book_1991/p312.pml:21 - [chin?err,i] (0:0:2 - 1)
		reached[0][13] = 1;
		if (q_len(((P0 *)_this)->chin) == 0) continue;

		XX=1;
		if (1 != qrecv(((P0 *)_this)->chin, 0, 0, 0)) continue;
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
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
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
	case 21: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/p312.pml:22 - [chout!nak,o] (0:0:0 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		if (q_full(((P0 *)_this)->chout))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->chout);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->o)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->chout, 0, 2, ((int)((P0 *)_this)->o), 2);
		_m = 2; goto P999; /* 0 */
	case 22: // STATE 18 - /home/dougct/Spin/Examples/Book_1991/p312.pml:24 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][18] = 1;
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

