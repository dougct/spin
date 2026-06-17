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

		 /* PROC low */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/pathfinder.pml:40 - [l_state = waiting] (0:0:1 - 0)
		IfNotBlocked
		reached[1][1] = 1;
		(trpt+1)->bup.oval = l_state;
		l_state = 2;
#ifdef VAR_RANGES
		logval("l_state", l_state);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/pathfinder.pml:41 - [((mutex==free))] (0:0:0 - 0)
		IfNotBlocked
		reached[1][2] = 1;
		if (!((now.mutex==5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/pathfinder.pml:41 - [mutex = busy] (0:0:1 - 0)
		IfNotBlocked
		reached[1][3] = 1;
		(trpt+1)->bup.oval = now.mutex;
		now.mutex = 4;
#ifdef VAR_RANGES
		logval("mutex", now.mutex);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 5 - /home/dougct/Spin/Examples/pathfinder.pml:42 - [l_state = running] (0:0:1 - 0)
		IfNotBlocked
		reached[1][5] = 1;
		(trpt+1)->bup.oval = l_state;
		l_state = 1;
#ifdef VAR_RANGES
		logval("l_state", l_state);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 6 - /home/dougct/Spin/Examples/pathfinder.pml:46 - [l_state = idle] (0:0:1 - 0)
		IfNotBlocked
		reached[1][6] = 1;
		(trpt+1)->bup.oval = l_state;
		l_state = 3;
#ifdef VAR_RANGES
		logval("l_state", l_state);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 7 - /home/dougct/Spin/Examples/pathfinder.pml:46 - [mutex = free] (0:0:1 - 0)
		IfNotBlocked
		reached[1][7] = 1;
		(trpt+1)->bup.oval = now.mutex;
		now.mutex = 5;
#ifdef VAR_RANGES
		logval("mutex", now.mutex);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 12 - /home/dougct/Spin/Examples/pathfinder.pml:49 - [-end-] (0:0:0 - 0)
		IfNotBlocked
		reached[1][12] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC high */
	case 10: // STATE 1 - /home/dougct/Spin/Examples/pathfinder.pml:27 - [h_state = waiting] (0:0:1 - 0)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = now.h_state;
		now.h_state = 2;
#ifdef VAR_RANGES
		logval("h_state", now.h_state);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 2 - /home/dougct/Spin/Examples/pathfinder.pml:28 - [((mutex==free))] (0:0:0 - 0)
		IfNotBlocked
		reached[0][2] = 1;
		if (!((now.mutex==5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 3 - /home/dougct/Spin/Examples/pathfinder.pml:28 - [mutex = busy] (0:0:1 - 0)
		IfNotBlocked
		reached[0][3] = 1;
		(trpt+1)->bup.oval = now.mutex;
		now.mutex = 4;
#ifdef VAR_RANGES
		logval("mutex", now.mutex);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 5 - /home/dougct/Spin/Examples/pathfinder.pml:29 - [h_state = running] (0:0:1 - 0)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.oval = now.h_state;
		now.h_state = 1;
#ifdef VAR_RANGES
		logval("h_state", now.h_state);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 6 - /home/dougct/Spin/Examples/pathfinder.pml:33 - [h_state = idle] (0:0:1 - 0)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.oval = now.h_state;
		now.h_state = 3;
#ifdef VAR_RANGES
		logval("h_state", now.h_state);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 7 - /home/dougct/Spin/Examples/pathfinder.pml:33 - [mutex = free] (0:0:1 - 0)
		IfNotBlocked
		reached[0][7] = 1;
		(trpt+1)->bup.oval = now.mutex;
		now.mutex = 5;
#ifdef VAR_RANGES
		logval("mutex", now.mutex);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 12 - /home/dougct/Spin/Examples/pathfinder.pml:35 - [-end-] (0:0:0 - 0)
		IfNotBlocked
		reached[0][12] = 1;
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

