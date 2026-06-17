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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p108.pml:53 - [(run ack(3,3,ch))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!(addproc(II, 1, 0, 3, 3, ((P1 *)_this)->ch)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p108.pml:54 - [ch?ans] (0:0:1 - 1)
		reached[1][2] = 1;
		if (q_len(((P1 *)_this)->ch) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P1 *)_this)->ans;
		;
		((P1 *)_this)->ans = qrecv(((P1 *)_this)->ch, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval(":init::ans", ((P1 *)_this)->ans);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->ch);
			sprintf(simtmp, "%d", ((P1 *)_this)->ans); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p108.pml:55 - [printf('ack(3,3) = %d\\n',ans)] (0:5:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		Printf("ack(3,3) = %d\n", ((P1 *)_this)->ans);
		/* merge: assert(0)(5, 4, 5) */
		reached[1][4] = 1;
		spin_assert(0, "0", II, tt, t);
		_m = 3; goto P999; /* 1 */
	case 6: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p108.pml:57 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC ack */
	case 7: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p108.pml:34 - [((a==0))] (15:0:2 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((((P0 *)_this)->a==0)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: a */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->a;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->a = 0;
		/* merge: ans = (b+1)(0, 2, 15) */
		reached[0][2] = 1;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->ans;
		((P0 *)_this)->ans = (((P0 *)_this)->b+1);
#ifdef VAR_RANGES
		logval("ack:ans", ((P0 *)_this)->ans);
#endif
		;
		/* merge: .(goto)(0, 14, 15) */
		reached[0][14] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 8: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p108.pml:36 - [((a!=0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (!((((P0 *)_this)->a!=0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p108.pml:38 - [((b==0))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!((((P0 *)_this)->b==0)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: b */  (trpt+1)->bup.oval = ((P0 *)_this)->b;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->b = 0;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p108.pml:39 - [(run ack((a-1),1,ch2))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		if (!(addproc(II, 1, 0, (((P0 *)_this)->a-1), 1, ((P0 *)_this)->ch2)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: a */  (trpt+1)->bup.oval = ((P0 *)_this)->a;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->a = 0;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p108.pml:40 - [((b!=0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		if (!((((P0 *)_this)->b!=0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/p108.pml:41 - [(run ack(a,(b-1),ch2))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		if (!(addproc(II, 1, 0, ((P0 *)_this)->a, (((P0 *)_this)->b-1), ((P0 *)_this)->ch2)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: b */  (trpt+1)->bup.oval = ((P0 *)_this)->b;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->b = 0;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/p108.pml:42 - [ch2?ans] (0:0:1 - 1)
		reached[0][8] = 1;
		if (q_len(((P0 *)_this)->ch2) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->ans;
		;
		((P0 *)_this)->ans = qrecv(((P0 *)_this)->ch2, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("ack:ans", ((P0 *)_this)->ans);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->ch2);
			sprintf(simtmp, "%d", ((P0 *)_this)->ans); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 14: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/p108.pml:43 - [(run ack((a-1),ans,ch2))] (0:0:2 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		if (!(addproc(II, 1, 0, (((P0 *)_this)->a-1), ((P0 *)_this)->ans, ((P0 *)_this)->ch2)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: a */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->a;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->a = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 1: ans */  (trpt+1)->bup.ovals[1] = ((P0 *)_this)->ans;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->ans = 0;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 12 - /home/dougct/Spin/Examples/Book_1991/p108.pml:45 - [ch2?ans] (0:0:1 - 3)
		reached[0][12] = 1;
		if (q_len(((P0 *)_this)->ch2) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->ans;
		;
		((P0 *)_this)->ans = qrecv(((P0 *)_this)->ch2, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("ack:ans", ((P0 *)_this)->ans);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->ch2);
			sprintf(simtmp, "%d", ((P0 *)_this)->ans); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 16: // STATE 15 - /home/dougct/Spin/Examples/Book_1991/p108.pml:47 - [ch1!ans] (0:0:0 - 3)
		IfNotBlocked
		reached[0][15] = 1;
		if (q_full(((P0 *)_this)->ch1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->ch1);
		sprintf(simtmp, "%d", ((P0 *)_this)->ans); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->ch1, 0, ((P0 *)_this)->ans, 1);
		_m = 2; goto P999; /* 0 */
	case 17: // STATE 16 - /home/dougct/Spin/Examples/Book_1991/p108.pml:48 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][16] = 1;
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

