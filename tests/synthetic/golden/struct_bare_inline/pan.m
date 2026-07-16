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
	case 3: // STATE 1 - /home/dougct/Spin/tests/synthetic/models/struct_bare_inline.pml:4 - [] (0:4:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		;
		/* merge: foo.x = 1(4, 2, 4) */
		reached[0][2] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->_2_1_foo.x);
		((P0 *)_this)->_2_1_foo.x = 1;
#ifdef VAR_RANGES
		logval("P:foo.x", ((int)((P0 *)_this)->_2_1_foo.x));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 4: // STATE 4 - /home/dougct/Spin/tests/synthetic/models/struct_bare_inline.pml:5 - [-end-] (0:0:0 - 1)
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

