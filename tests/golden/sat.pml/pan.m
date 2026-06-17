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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/sat.pml:4 - [a = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->a);
		((P0 *)_this)->a = 0;
#ifdef VAR_RANGES
		logval("P:a", ((int)((P0 *)_this)->a));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/sat.pml:4 - [a = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->a);
		((P0 *)_this)->a = 1;
#ifdef VAR_RANGES
		logval("P:a", ((int)((P0 *)_this)->a));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 5 - /home/dougct/Spin/Examples/sat.pml:5 - [b = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->b);
		((P0 *)_this)->b = 0;
#ifdef VAR_RANGES
		logval("P:b", ((int)((P0 *)_this)->b));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 6 - /home/dougct/Spin/Examples/sat.pml:5 - [b = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->b);
		((P0 *)_this)->b = 1;
#ifdef VAR_RANGES
		logval("P:b", ((int)((P0 *)_this)->b));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 9 - /home/dougct/Spin/Examples/sat.pml:6 - [c = 0] (0:14:1 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->c);
		((P0 *)_this)->c = 0;
#ifdef VAR_RANGES
		logval("P:c", ((int)((P0 *)_this)->c));
#endif
		;
		/* merge: .(goto)(14, 12, 14) */
		reached[0][12] = 1;
		;
		/* merge: assert(!(((((((a||c)&&(!(a)||!(c)))&&(a||!(b)))&&(!(a)||b))&&(b||!(c)))&&(!(b)||!(c)))))(14, 13, 14) */
		reached[0][13] = 1;
		spin_assert( !(((((((((int)((P0 *)_this)->a)||((int)((P0 *)_this)->c))&&( !(((int)((P0 *)_this)->a))|| !(((int)((P0 *)_this)->c))))&&(((int)((P0 *)_this)->a)|| !(((int)((P0 *)_this)->b))))&&( !(((int)((P0 *)_this)->a))||((int)((P0 *)_this)->b)))&&(((int)((P0 *)_this)->b)|| !(((int)((P0 *)_this)->c))))&&( !(((int)((P0 *)_this)->b))|| !(((int)((P0 *)_this)->c))))), " !(((((((a||c)&&( !(a)|| !(c)))&&(a|| !(b)))&&( !(a)||b))&&(b|| !(c)))&&( !(b)|| !(c))))", II, tt, t);
		_m = 3; goto P999; /* 2 */
	case 8: // STATE 10 - /home/dougct/Spin/Examples/sat.pml:6 - [c = 1] (0:14:1 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->c);
		((P0 *)_this)->c = 1;
#ifdef VAR_RANGES
		logval("P:c", ((int)((P0 *)_this)->c));
#endif
		;
		/* merge: .(goto)(14, 12, 14) */
		reached[0][12] = 1;
		;
		/* merge: assert(!(((((((a||c)&&(!(a)||!(c)))&&(a||!(b)))&&(!(a)||b))&&(b||!(c)))&&(!(b)||!(c)))))(14, 13, 14) */
		reached[0][13] = 1;
		spin_assert( !(((((((((int)((P0 *)_this)->a)||((int)((P0 *)_this)->c))&&( !(((int)((P0 *)_this)->a))|| !(((int)((P0 *)_this)->c))))&&(((int)((P0 *)_this)->a)|| !(((int)((P0 *)_this)->b))))&&( !(((int)((P0 *)_this)->a))||((int)((P0 *)_this)->b)))&&(((int)((P0 *)_this)->b)|| !(((int)((P0 *)_this)->c))))&&( !(((int)((P0 *)_this)->b))|| !(((int)((P0 *)_this)->c))))), " !(((((((a||c)&&( !(a)|| !(c)))&&(a|| !(b)))&&( !(a)||b))&&(b|| !(c)))&&( !(b)|| !(c))))", II, tt, t);
		_m = 3; goto P999; /* 2 */
	case 9: // STATE 13 - /home/dougct/Spin/Examples/sat.pml:10 - [assert(!(((((((a||c)&&(!(a)||!(c)))&&(a||!(b)))&&(!(a)||b))&&(b||!(c)))&&(!(b)||!(c)))))] (0:14:0 - 3)
		IfNotBlocked
		reached[0][13] = 1;
		spin_assert( !(((((((((int)((P0 *)_this)->a)||((int)((P0 *)_this)->c))&&( !(((int)((P0 *)_this)->a))|| !(((int)((P0 *)_this)->c))))&&(((int)((P0 *)_this)->a)|| !(((int)((P0 *)_this)->b))))&&( !(((int)((P0 *)_this)->a))||((int)((P0 *)_this)->b)))&&(((int)((P0 *)_this)->b)|| !(((int)((P0 *)_this)->c))))&&( !(((int)((P0 *)_this)->b))|| !(((int)((P0 *)_this)->c))))), " !(((((((a||c)&&( !(a)|| !(c)))&&(a|| !(b)))&&( !(a)||b))&&(b|| !(c)))&&( !(b)|| !(c))))", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 14 - /home/dougct/Spin/Examples/sat.pml:11 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][14] = 1;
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

