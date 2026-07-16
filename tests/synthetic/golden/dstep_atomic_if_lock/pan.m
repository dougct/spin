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

		 /* PROC P */
	case 3: // STATE 1 - /home/dougct/Spin/tests/synthetic/models/dstep_atomic_if_lock.pml:5 - [((old_value==2))] (14:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((((int)now.old_value)==2)))
			continue;
		/* merge: .(goto)(0, 8, 14) */
		reached[0][8] = 1;
		;
		/* merge: .(goto)(0, 15, 14) */
		reached[0][15] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 4: // STATE 3 - /home/dougct/Spin/tests/synthetic/models/dstep_atomic_if_lock.pml:6 - [assert((old_value==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		spin_assert((((int)now.old_value)==1), "(old_value==1)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 6 - /home/dougct/Spin/tests/synthetic/models/dstep_atomic_if_lock.pml:7 - [D_STEP7]
		IfNotBlocked

		reached[0][6] = 1;
		reached[0][t->st] = 1;
		reached[0][tt] = 1;

		if (TstOnly) return 1;

		sv_save();
		S_003_0: /* 2 */
		now.old_value = ((int)now.word);
#ifdef VAR_RANGES
		logval("old_value", ((int)now.old_value));
#endif
		;
S_004_0: /* 2 */
		now.word = 2;
#ifdef VAR_RANGES
		logval("word", ((int)now.word));
#endif
		;
		goto S_007_0;
S_007_0: /* 1 */

#if defined(C_States) && (HAS_TRACK==1)
		c_update((uchar *) &(now.c_state[0]));
#endif
		_m = 3; goto P999;

	case 6: // STATE 10 - /home/dougct/Spin/tests/synthetic/models/dstep_atomic_if_lock.pml:11 - [((old_value==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		if (!((((int)now.old_value)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 17 - /home/dougct/Spin/tests/synthetic/models/dstep_atomic_if_lock.pml:14 - [-end-] (0:0:0 - 3)
		IfNotBlocked
		reached[0][17] = 1;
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

