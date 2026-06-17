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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p97.2.pml:8 - [(run nr(1,1,1))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!(addproc(II, 1, 0, 1, 1, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p97.2.pml:8 - [(run nr(1,2,2))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!(addproc(II, 1, 0, 1, 2, 2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p97.2.pml:8 - [(run nr(1,3,2))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (!(addproc(II, 1, 0, 1, 3, 2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p97.2.pml:8 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC nr */
	case 7: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p97.2.pml:4 - [res = ((((a*a)+b)/2)*a)] (0:4:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->res;
		((P0 *)_this)->res = ((((((P0 *)_this)->a*((P0 *)_this)->a)+((P0 *)_this)->b)/2)*((P0 *)_this)->a);
#ifdef VAR_RANGES
		logval("nr:res", ((P0 *)_this)->res);
#endif
		;
		/* merge: printf('result %d: %d\\n',id,res)(4, 2, 4) */
		reached[0][2] = 1;
		Printf("result %d: %d\n", ((P0 *)_this)->id, ((P0 *)_this)->res);
		_m = 3; goto P999; /* 1 */
	case 8: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p97.2.pml:7 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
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

