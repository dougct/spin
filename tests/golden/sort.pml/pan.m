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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/sort.pml:66 - [(run left(q[0]))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][1] = 1;
		if (!(addproc(II, 1, 0, now.q[0], 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/sort.pml:68 - [((proc<7))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][2] = 1;
		if (!((((int)((P3 *)_this)->proc)<7)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/sort.pml:69 - [(run middle(q[(proc-1)],q[proc],proc))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][3] = 1;
		if (!(addproc(II, 1, 1, now.q[ Index((((int)((P3 *)_this)->proc)-1), 7) ], now.q[ Index(((int)((P3 *)_this)->proc), 7) ], ((int)((P3 *)_this)->proc))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/sort.pml:70 - [proc = (proc+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[3][4] = 1;
		(trpt+1)->bup.oval = ((int)((P3 *)_this)->proc);
		((P3 *)_this)->proc = (((int)((P3 *)_this)->proc)+1);
#ifdef VAR_RANGES
		logval(":init::proc", ((int)((P3 *)_this)->proc));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/sort.pml:71 - [((proc==7))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][5] = 1;
		if (!((((int)((P3 *)_this)->proc)==7)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: proc */  (trpt+1)->bup.oval = ((P3 *)_this)->proc;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->proc = 0;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 10 - /home/dougct/Spin/Examples/sort.pml:73 - [(run right(q[(7-1)]))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][10] = 1;
		if (!(addproc(II, 1, 2, now.q[ Index((7-1), 7) ], 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 12 - /home/dougct/Spin/Examples/sort.pml:75 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[3][12] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC right */
	case 10: // STATE 1 - /home/dougct/Spin/Examples/sort.pml:59 - [inp?biggest] (0:0:2 - 1)
		reached[2][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->inp]&1)
		{	q_R_check(((P2 *)_this)->inp, II);
		}
#endif
		if (q_len(((P2 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P2 *)_this)->biggest);
		;
		((P2 *)_this)->biggest = qrecv(((P2 *)_this)->inp, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("right:biggest", ((int)((P2 *)_this)->biggest));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->inp);
			sprintf(simtmp, "%d", ((int)((P2 *)_this)->biggest)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: biggest */  (trpt+1)->bup.ovals[1] = ((P2 *)_this)->biggest;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->biggest = 0;
		_m = 4; goto P999; /* 0 */
	case 11: // STATE 2 - /home/dougct/Spin/Examples/sort.pml:60 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC middle */
	case 12: // STATE 1 - /home/dougct/Spin/Examples/sort.pml:38 - [counter = (7-procnum)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->counter);
		((P1 *)_this)->counter = (7-((int)((P1 *)_this)->procnum));
#ifdef VAR_RANGES
		logval("middle:counter", ((int)((P1 *)_this)->counter));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 2 - /home/dougct/Spin/Examples/sort.pml:39 - [inp?myval] (0:0:1 - 1)
		reached[1][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->inp]&1)
		{	q_R_check(((P1 *)_this)->inp, II);
		}
#endif
		if (q_len(((P1 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->myval);
		;
		((P1 *)_this)->myval = qrecv(((P1 *)_this)->inp, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("middle:myval", ((int)((P1 *)_this)->myval));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->inp);
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->myval)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 14: // STATE 3 - /home/dougct/Spin/Examples/sort.pml:41 - [((counter>0))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (!((((int)((P1 *)_this)->counter)>0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 4 - /home/dougct/Spin/Examples/sort.pml:42 - [inp?nextval] (0:0:1 - 1)
		reached[1][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->inp]&1)
		{	q_R_check(((P1 *)_this)->inp, II);
		}
#endif
		if (q_len(((P1 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->nextval);
		;
		((P1 *)_this)->nextval = qrecv(((P1 *)_this)->inp, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("middle:nextval", ((int)((P1 *)_this)->nextval));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->inp);
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->nextval)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 16: // STATE 5 - /home/dougct/Spin/Examples/sort.pml:44 - [((nextval>=myval))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		if (!((((int)((P1 *)_this)->nextval)>=((int)((P1 *)_this)->myval))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 6 - /home/dougct/Spin/Examples/sort.pml:44 - [out!nextval] (15:0:1 - 1)
		IfNotBlocked
		reached[1][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->out]&2)
		{	q_S_check(((P1 *)_this)->out, II);
		}
#endif
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->nextval)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, ((int)((P1 *)_this)->nextval), 1);
		/* merge: .(goto)(15, 11, 15) */
		reached[1][11] = 1;
		;
		/* merge: counter = (counter-1)(15, 12, 15) */
		reached[1][12] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->counter);
		((P1 *)_this)->counter = (((int)((P1 *)_this)->counter)-1);
#ifdef VAR_RANGES
		logval("middle:counter", ((int)((P1 *)_this)->counter));
#endif
		;
		/* merge: .(goto)(0, 16, 15) */
		reached[1][16] = 1;
		;
		_m = 2; goto P999; /* 3 */
	case 18: // STATE 7 - /home/dougct/Spin/Examples/sort.pml:45 - [((nextval<myval))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][7] = 1;
		if (!((((int)((P1 *)_this)->nextval)<((int)((P1 *)_this)->myval))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 8 - /home/dougct/Spin/Examples/sort.pml:46 - [out!myval] (15:0:2 - 1)
		IfNotBlocked
		reached[1][8] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->out]&2)
		{	q_S_check(((P1 *)_this)->out, II);
		}
#endif
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->myval)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, ((int)((P1 *)_this)->myval), 1);
		/* merge: myval = nextval(15, 9, 15) */
		reached[1][9] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->myval);
		((P1 *)_this)->myval = ((int)((P1 *)_this)->nextval);
#ifdef VAR_RANGES
		logval("middle:myval", ((int)((P1 *)_this)->myval));
#endif
		;
		/* merge: .(goto)(15, 11, 15) */
		reached[1][11] = 1;
		;
		/* merge: counter = (counter-1)(15, 12, 15) */
		reached[1][12] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->counter);
		((P1 *)_this)->counter = (((int)((P1 *)_this)->counter)-1);
#ifdef VAR_RANGES
		logval("middle:counter", ((int)((P1 *)_this)->counter));
#endif
		;
		/* merge: .(goto)(0, 16, 15) */
		reached[1][16] = 1;
		;
		_m = 2; goto P999; /* 4 */
	case 20: // STATE 12 - /home/dougct/Spin/Examples/sort.pml:49 - [counter = (counter-1)] (0:15:1 - 3)
		IfNotBlocked
		reached[1][12] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->counter);
		((P1 *)_this)->counter = (((int)((P1 *)_this)->counter)-1);
#ifdef VAR_RANGES
		logval("middle:counter", ((int)((P1 *)_this)->counter));
#endif
		;
		/* merge: .(goto)(0, 16, 15) */
		reached[1][16] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 21: // STATE 13 - /home/dougct/Spin/Examples/sort.pml:50 - [((counter==0))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][13] = 1;
		if (!((((int)((P1 *)_this)->counter)==0)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: counter */  (trpt+1)->bup.oval = ((P1 *)_this)->counter;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->counter = 0;
		_m = 3; goto P999; /* 0 */
	case 22: // STATE 18 - /home/dougct/Spin/Examples/sort.pml:52 - [-end-] (0:0:0 - 3)
		IfNotBlocked
		reached[1][18] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC left */
	case 23: // STATE 1 - /home/dougct/Spin/Examples/sort.pml:20 - [counter = 0] (0:12:2 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->counter);
		((P0 *)_this)->counter = 0;
#ifdef VAR_RANGES
		logval("left:counter", ((int)((P0 *)_this)->counter));
#endif
		;
		/* merge: seed = 15(12, 2, 12) */
		reached[0][2] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->seed);
		((P0 *)_this)->seed = 15;
#ifdef VAR_RANGES
		logval("left:seed", ((int)((P0 *)_this)->seed));
#endif
		;
		/* merge: .(goto)(0, 13, 12) */
		reached[0][13] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 24: // STATE 3 - /home/dougct/Spin/Examples/sort.pml:22 - [out!seed] (9:0:1 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->out]&2)
		{	q_S_check(((P0 *)_this)->out, II);
		}
#endif
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->seed)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, ((int)((P0 *)_this)->seed), 1);
		/* merge: counter = (counter+1)(0, 4, 9) */
		reached[0][4] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->counter);
		((P0 *)_this)->counter = (((int)((P0 *)_this)->counter)+1);
#ifdef VAR_RANGES
		logval("left:counter", ((int)((P0 *)_this)->counter));
#endif
		;
		_m = 2; goto P999; /* 1 */
	case 25: // STATE 5 - /home/dougct/Spin/Examples/sort.pml:25 - [((counter==7))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		if (!((((int)((P0 *)_this)->counter)==7)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: counter */  (trpt+1)->bup.oval = ((P0 *)_this)->counter;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->counter = 0;
		_m = 3; goto P999; /* 0 */
	case 26: // STATE 7 - /home/dougct/Spin/Examples/sort.pml:26 - [((counter!=7))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		if (!((((int)((P0 *)_this)->counter)!=7)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 27: // STATE 8 - /home/dougct/Spin/Examples/sort.pml:26 - [(1)] (12:0:1 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		if (!(1))
			continue;
		/* merge: .(goto)(12, 10, 12) */
		reached[0][10] = 1;
		;
		/* merge: seed = (((seed*3)+14)%100)(12, 11, 12) */
		reached[0][11] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->seed);
		((P0 *)_this)->seed = (((((int)((P0 *)_this)->seed)*3)+14)%100);
#ifdef VAR_RANGES
		logval("left:seed", ((int)((P0 *)_this)->seed));
#endif
		;
		/* merge: .(goto)(0, 13, 12) */
		reached[0][13] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 28: // STATE 11 - /home/dougct/Spin/Examples/sort.pml:28 - [seed = (((seed*3)+14)%100)] (0:12:1 - 2)
		IfNotBlocked
		reached[0][11] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->seed);
		((P0 *)_this)->seed = (((((int)((P0 *)_this)->seed)*3)+14)%100);
#ifdef VAR_RANGES
		logval("left:seed", ((int)((P0 *)_this)->seed));
#endif
		;
		/* merge: .(goto)(0, 13, 12) */
		reached[0][13] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 29: // STATE 15 - /home/dougct/Spin/Examples/sort.pml:30 - [-end-] (0:0:0 - 3)
		IfNotBlocked
		reached[0][15] = 1;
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

