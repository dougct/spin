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

		 /* CLAIM invariant */
	case 3: // STATE 1 - _spin_nvr.tmp:3 - [(!((!((p[0]._p==CS))||!((p[1]._p==CS)))))] (6:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported1 = 0;
			if (verbose && !reported1)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported1 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported1 = 0;
			if (verbose && !reported1)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported1 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[1][1] = 1;
		if (!( !(( !((((int)((P0 *)Pptr(BASE+0))->_p)==11))|| !((((int)((P0 *)Pptr(BASE+1))->_p)==11))))))
			continue;
		/* merge: assert(!(!((!((p[0]._p==CS))||!((p[1]._p==CS))))))(0, 2, 6) */
		reached[1][2] = 1;
		spin_assert( !( !(( !((((int)((P0 *)Pptr(BASE+0))->_p)==11))|| !((((int)((P0 *)Pptr(BASE+1))->_p)==11))))), " !( !(( !((p[0]._p==CS))|| !((p[1]._p==CS)))))", II, tt, t);
		/* merge: .(goto)(0, 7, 6) */
		reached[1][7] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 4: // STATE 10 - _spin_nvr.tmp:8 - [-end-] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported10 = 0;
			if (verbose && !reported10)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported10 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported10 = 0;
			if (verbose && !reported10)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported10 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[1][10] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC p */
	case 5: // STATE 1 - /home/dougct/Spin/Examples/Exercises/ex_3a.pml:6 - [b[i] = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = ((int)now.b[ Index(((int)((P0 *)_this)->i), 2) ]);
		now.b[ Index(((P0 *)_this)->i, 2) ] = 0;
#ifdef VAR_RANGES
		logval("b[p:i]", ((int)now.b[ Index(((int)((P0 *)_this)->i), 2) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 2 - /home/dougct/Spin/Examples/Exercises/ex_3a.pml:8 - [((k!=i))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!((((int)((P0 *)_this)->k)!=((int)((P0 *)_this)->i))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: k */  (trpt+1)->bup.oval = ((P0 *)_this)->k;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->k = 0;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 3 - /home/dougct/Spin/Examples/Exercises/ex_3a.pml:10 - [(!(b[j]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (!( !(((int)now.b[ Index(((int)((P0 *)_this)->j), 2) ]))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 6 - /home/dougct/Spin/Examples/Exercises/ex_3a.pml:11 - [k = i] (0:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->k);
		((P0 *)_this)->k = ((int)((P0 *)_this)->i);
#ifdef VAR_RANGES
		logval("p:k", ((int)((P0 *)_this)->k));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 14 - /home/dougct/Spin/Examples/Exercises/ex_3a.pml:16 - [b[i] = 1] (0:0:1 - 3)
		IfNotBlocked
		reached[0][14] = 1;
		(trpt+1)->bup.oval = ((int)now.b[ Index(((int)((P0 *)_this)->i), 2) ]);
		now.b[ Index(((P0 *)_this)->i, 2) ] = 1;
#ifdef VAR_RANGES
		logval("b[p:i]", ((int)now.b[ Index(((int)((P0 *)_this)->i), 2) ]));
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

