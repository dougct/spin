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

		 /* PROC server */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:33 - [r_lock = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		(trpt+1)->bup.oval = ((int)now.r_lock);
		now.r_lock = 0;
#ifdef VAR_RANGES
		logval("r_lock", ((int)now.r_lock));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:34 - [((lk==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!((((int)now.lk)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:36 - [(r_want)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (!(((int)now.r_want)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:38 - [((sleep_q==0))] (7:0:1 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (!((((int)now.sleep_q)==0)))
			continue;
		/* merge: sleep_q = 1(0, 5, 7) */
		reached[1][5] = 1;
		(trpt+1)->bup.oval = ((int)now.sleep_q);
		now.sleep_q = 1;
#ifdef VAR_RANGES
		logval("sleep_q", ((int)now.sleep_q));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 7: // STATE 7 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:40 - [r_want = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[1][7] = 1;
		(trpt+1)->bup.oval = ((int)now.r_want);
		now.r_want = 0;
#ifdef VAR_RANGES
		logval("r_want", ((int)now.r_want));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 8 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:45 - [((State==Wakeme))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][8] = 1;
		if (!((now.State==2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 9 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:46 - [State = Running] (0:0:1 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		(trpt+1)->bup.oval = now.State;
		now.State = 1;
#ifdef VAR_RANGES
		logval("State", now.State);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 13 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:49 - [sleep_q = 0] (0:0:1 - 3)
		IfNotBlocked
		reached[1][13] = 1;
		(trpt+1)->bup.oval = ((int)now.sleep_q);
		now.sleep_q = 0;
#ifdef VAR_RANGES
		logval("sleep_q", ((int)now.sleep_q));
#endif
		;
		_m = 3; goto P999; /* 0 */

		 /* PROC client */
	case 11: // STATE 1 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:13 - [((lk==0))] (11:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((((int)now.lk)==0)))
			continue;
		/* merge: lk = 1(0, 2, 11) */
		reached[0][2] = 1;
		(trpt+1)->bup.oval = ((int)now.lk);
		now.lk = 1;
#ifdef VAR_RANGES
		logval("lk", ((int)now.lk));
#endif
		;
		/* merge: .(goto)(0, 12, 11) */
		reached[0][12] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 12: // STATE 4 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:15 - [((r_lock==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!((((int)now.r_lock)==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 5 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:16 - [r_want = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.oval = ((int)now.r_want);
		now.r_want = 1;
#ifdef VAR_RANGES
		logval("r_want", ((int)now.r_want));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 6 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:17 - [State = Wakeme] (0:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.oval = now.State;
		now.State = 2;
#ifdef VAR_RANGES
		logval("State", now.State);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 7 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:18 - [lk = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		(trpt+1)->bup.oval = ((int)now.lk);
		now.lk = 0;
#ifdef VAR_RANGES
		logval("lk", ((int)now.lk));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 8 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:19 - [((State==Running))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		if (!((now.State==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 14 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:24 - [assert((r_lock==0))] (0:0:0 - 3)
		IfNotBlocked
		reached[0][14] = 1;
		spin_assert((((int)now.r_lock)==0), "(r_lock==0)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 15 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:25 - [r_lock = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		(trpt+1)->bup.oval = ((int)now.r_lock);
		now.r_lock = 1;
#ifdef VAR_RANGES
		logval("r_lock", ((int)now.r_lock));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 16 - /home/dougct/Spin/Examples/Exercises/ex_5.pml:26 - [lk = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		(trpt+1)->bup.oval = ((int)now.lk);
		now.lk = 0;
#ifdef VAR_RANGES
		logval("lk", ((int)now.lk));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case  _T5:	/* np_ */
		if (!((!(trpt->o_pm&4) && !(trpt->tau&128))))
			continue;
		/* else fall through */
	case  _T2:	/* true */
		_m = 3; goto P999;
#undef rand
	}

