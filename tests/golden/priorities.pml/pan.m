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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/priorities.pml:18 - [(run A())] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!(addproc(II, 1, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/priorities.pml:19 - [(run A())] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!(addproc(II, 2, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/priorities.pml:20 - [(run A())] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (!(addproc(II, 3, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/priorities.pml:21 - [(run A())] (0:0:0 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (!(addproc(II, 4, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 6 - /home/dougct/Spin/Examples/priorities.pml:22 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][6] = 1;
		if (TstOnly)
			return (II+1 == now._nr_pr);
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC A */
	case 8: // STATE 1 - /home/dougct/Spin/Examples/priorities.pml:12 - [printf('%d\\n',_pid)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (TstOnly) return 1; /* T4 */
		Printf("%d\n", ((int)((P0 *)_this)->_pid));
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 2 - /home/dougct/Spin/Examples/priorities.pml:12 - [a[_pid] = (a[_pid]+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (TstOnly) return 1; /* T3 */
		(trpt+1)->bup.oval = a[ Index(((int)((P0 *)_this)->_pid), 5) ];
		a[ Index(((P0 *)_this)->_pid, 5) ] = (a[ Index(((int)((P0 *)_this)->_pid), 5) ]+1);
#ifdef VAR_RANGES
		logval("a[_pid]", a[ Index(((int)((P0 *)_this)->_pid), 5) ]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 6 - /home/dougct/Spin/Examples/priorities.pml:14 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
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

