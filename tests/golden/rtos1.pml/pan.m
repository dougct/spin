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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/rtos1.pml:30 - [assert(((_priority==1)&&(cnt==2)))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		if (TstOnly) return 1; /* T7 */
		spin_assert(((((int)((P2 *)_this)->_priority)==1)&&(((int)now.cnt)==2)), "((_priority==1)&&(cnt==2))", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/rtos1.pml:31 - [printf('low %d\\n',_priority)] (0:0:0 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (TstOnly) return 1; /* T4 */
		Printf("low %d\n", ((int)((P2 *)_this)->_priority));
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/rtos1.pml:32 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][3] = 1;
		if (TstOnly)
			return (II+1 == now._nr_pr);
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC high */
	case 6: // STATE 1 - /home/dougct/Spin/Examples/rtos1.pml:18 - [_priority = 9] (0:3:1 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (TstOnly) return 1; /* T3 */
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->_priority);
		((P1 *)_this)->_priority = 9;
#ifdef VAR_RANGES
		logval("_priority", ((int)((P1 *)_this)->_priority));
#endif
		;
		/* merge: printf('high %d\\n',_priority)(3, 2, 3) */
		reached[1][2] = 1;
		if (TstOnly) return 1; /* T4 */
		Printf("high %d\n", ((int)((P1 *)_this)->_priority));
		_m = 3; goto P999; /* 1 */
	case 7: // STATE 3 - /home/dougct/Spin/Examples/rtos1.pml:20 - [cnt = (cnt+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (TstOnly) return 1; /* T3 */
		(trpt+1)->bup.oval = ((int)now.cnt);
		now.cnt = (((int)now.cnt)+1);
#ifdef VAR_RANGES
		logval("cnt", ((int)now.cnt));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 4 - /home/dougct/Spin/Examples/rtos1.pml:21 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (TstOnly)
			return (II+1 == now._nr_pr);
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC medium */
	case 9: // STATE 1 - /home/dougct/Spin/Examples/rtos1.pml:11 - [set_priority(0, 8)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (TstOnly) return 1; /* T30 */
		set_priority(0, 8);
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 2 - /home/dougct/Spin/Examples/rtos1.pml:12 - [printf('medium %d - pid %d pr %d pr1 %d\\n',_priority,_pid,get_priority(_pid),get_priority(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (TstOnly) return 1; /* T4 */
		Printf("medium %d - pid %d pr %d pr1 %d\n", ((int)((P0 *)_this)->_priority), ((int)((P0 *)_this)->_pid), get_priority(((int)((P0 *)_this)->_pid)), get_priority(0));
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 3 - /home/dougct/Spin/Examples/rtos1.pml:13 - [cnt = (cnt+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (TstOnly) return 1; /* T3 */
		(trpt+1)->bup.oval = ((int)now.cnt);
		now.cnt = (((int)now.cnt)+1);
#ifdef VAR_RANGES
		logval("cnt", ((int)now.cnt));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 4 - /home/dougct/Spin/Examples/rtos1.pml:14 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (TstOnly)
			return (II+1 == now._nr_pr);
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

