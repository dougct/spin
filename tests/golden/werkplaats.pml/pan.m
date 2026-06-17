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

		 /* CLAIM never_0 */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/werkplaats.pml:114 - [assert(!(((j1_done&&j2_done)&&j3_done)))] (0:0:0 - 1)
		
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
		reached[3][1] = 1;
		spin_assert( !(((((int)now.j1_done)&&((int)now.j2_done))&&((int)now.j3_done))), " !(((j1_done&&j2_done)&&j3_done))", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 5 - /home/dougct/Spin/Examples/werkplaats.pml:116 - [-end-] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported5 = 0;
			if (verbose && !reported5)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported5 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported5 = 0;
			if (verbose && !reported5)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported5 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[3][5] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC j3 */
	case 5: // STATE 1 - /home/dougct/Spin/Examples/werkplaats.pml:106 - [((i<(9-7)))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		if (!((((P2 *)_this)->i<(9-7))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 2 - /home/dougct/Spin/Examples/werkplaats.pml:106 - [((!(m2[i])&&!(m2[(i+1)])))] (27:0:3 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (!(( !(((int)now.m2[ Index(((P2 *)_this)->i, 9) ]))&& !(((int)now.m2[ Index((((P2 *)_this)->i+1), 9) ])))))
			continue;
		/* merge: m2[i] = 3(27, 3, 27) */
		reached[2][3] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)now.m2[ Index(((P2 *)_this)->i, 9) ]);
		now.m2[ Index(((P2 *)_this)->i, 9) ] = 3;
#ifdef VAR_RANGES
		logval("m2[j3:i]", ((int)now.m2[ Index(((P2 *)_this)->i, 9) ]));
#endif
		;
		/* merge: m2[(i+1)] = 3(27, 4, 27) */
		reached[2][4] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.m2[ Index((((P2 *)_this)->i+1), 9) ]);
		now.m2[ Index((((P2 *)_this)->i+1), 9) ] = 3;
#ifdef VAR_RANGES
		logval("m2[(j3:i+1)]", ((int)now.m2[ Index((((P2 *)_this)->i+1), 9) ]));
#endif
		;
		/* merge: i = (i+2)(27, 5, 27) */
		reached[2][5] = 1;
		(trpt+1)->bup.ovals[2] = ((P2 *)_this)->i;
		((P2 *)_this)->i = (((P2 *)_this)->i+2);
#ifdef VAR_RANGES
		logval("j3:i", ((P2 *)_this)->i);
#endif
		;
		/* merge: goto :b5(27, 6, 27) */
		reached[2][6] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 7: // STATE 9 - /home/dougct/Spin/Examples/werkplaats.pml:106 - [i = (i+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[2][9] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->i;
		((P2 *)_this)->i = (((P2 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("j3:i", ((P2 *)_this)->i);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 15 - /home/dougct/Spin/Examples/werkplaats.pml:107 - [((i<(9-5)))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][15] = 1;
		if (!((((P2 *)_this)->i<(9-5))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 16 - /home/dougct/Spin/Examples/werkplaats.pml:107 - [(((!(m1[i])&&!(m1[(i+1)]))&&!(m1[(i+2)])))] (41:0:4 - 1)
		IfNotBlocked
		reached[2][16] = 1;
		if (!((( !(((int)now.m1[ Index(((P2 *)_this)->i, 9) ]))&& !(((int)now.m1[ Index((((P2 *)_this)->i+1), 9) ])))&& !(((int)now.m1[ Index((((P2 *)_this)->i+2), 9) ])))))
			continue;
		/* merge: m1[i] = 3(41, 17, 41) */
		reached[2][17] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((int)now.m1[ Index(((P2 *)_this)->i, 9) ]);
		now.m1[ Index(((P2 *)_this)->i, 9) ] = 3;
#ifdef VAR_RANGES
		logval("m1[j3:i]", ((int)now.m1[ Index(((P2 *)_this)->i, 9) ]));
#endif
		;
		/* merge: m1[(i+1)] = 3(41, 18, 41) */
		reached[2][18] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.m1[ Index((((P2 *)_this)->i+1), 9) ]);
		now.m1[ Index((((P2 *)_this)->i+1), 9) ] = 3;
#ifdef VAR_RANGES
		logval("m1[(j3:i+1)]", ((int)now.m1[ Index((((P2 *)_this)->i+1), 9) ]));
#endif
		;
		/* merge: m1[(i+2)] = 3(41, 19, 41) */
		reached[2][19] = 1;
		(trpt+1)->bup.ovals[2] = ((int)now.m1[ Index((((P2 *)_this)->i+2), 9) ]);
		now.m1[ Index((((P2 *)_this)->i+2), 9) ] = 3;
#ifdef VAR_RANGES
		logval("m1[(j3:i+2)]", ((int)now.m1[ Index((((P2 *)_this)->i+2), 9) ]));
#endif
		;
		/* merge: i = (i+3)(41, 20, 41) */
		reached[2][20] = 1;
		(trpt+1)->bup.ovals[3] = ((P2 *)_this)->i;
		((P2 *)_this)->i = (((P2 *)_this)->i+3);
#ifdef VAR_RANGES
		logval("j3:i", ((P2 *)_this)->i);
#endif
		;
		/* merge: goto :b6(41, 21, 41) */
		reached[2][21] = 1;
		;
		_m = 3; goto P999; /* 5 */
	case 10: // STATE 24 - /home/dougct/Spin/Examples/werkplaats.pml:107 - [i = (i+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[2][24] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->i;
		((P2 *)_this)->i = (((P2 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("j3:i", ((P2 *)_this)->i);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 30 - /home/dougct/Spin/Examples/werkplaats.pml:108 - [((i<(9-2)))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][30] = 1;
		if (!((((P2 *)_this)->i<(9-2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 31 - /home/dougct/Spin/Examples/werkplaats.pml:108 - [((!(m3[i])&&!(m3[(i+1)])))] (44:0:4 - 1)
		IfNotBlocked
		reached[2][31] = 1;
		if (!(( !(((int)now.m3[ Index(((P2 *)_this)->i, 9) ]))&& !(((int)now.m3[ Index((((P2 *)_this)->i+1), 9) ])))))
			continue;
		/* merge: m3[i] = 3(44, 32, 44) */
		reached[2][32] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((int)now.m3[ Index(((P2 *)_this)->i, 9) ]);
		now.m3[ Index(((P2 *)_this)->i, 9) ] = 3;
#ifdef VAR_RANGES
		logval("m3[j3:i]", ((int)now.m3[ Index(((P2 *)_this)->i, 9) ]));
#endif
		;
		/* merge: m3[(i+1)] = 3(44, 33, 44) */
		reached[2][33] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.m3[ Index((((P2 *)_this)->i+1), 9) ]);
		now.m3[ Index((((P2 *)_this)->i+1), 9) ] = 3;
#ifdef VAR_RANGES
		logval("m3[(j3:i+1)]", ((int)now.m3[ Index((((P2 *)_this)->i+1), 9) ]));
#endif
		;
		/* merge: i = (i+2)(44, 34, 44) */
		reached[2][34] = 1;
		(trpt+1)->bup.ovals[2] = ((P2 *)_this)->i;
		((P2 *)_this)->i = (((P2 *)_this)->i+2);
#ifdef VAR_RANGES
		logval("j3:i", ((P2 *)_this)->i);
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: i */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->i = 0;
		/* merge: goto :b7(44, 35, 44) */
		reached[2][35] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 13: // STATE 38 - /home/dougct/Spin/Examples/werkplaats.pml:108 - [i = (i+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[2][38] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->i;
		((P2 *)_this)->i = (((P2 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("j3:i", ((P2 *)_this)->i);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 44 - /home/dougct/Spin/Examples/werkplaats.pml:109 - [j3_done = 1] (0:0:1 - 2)
		IfNotBlocked
		reached[2][44] = 1;
		(trpt+1)->bup.oval = ((int)now.j3_done);
		now.j3_done = 1;
#ifdef VAR_RANGES
		logval("j3_done", ((int)now.j3_done));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 45 - /home/dougct/Spin/Examples/werkplaats.pml:110 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][45] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC j2 */
	case 16: // STATE 1 - /home/dougct/Spin/Examples/werkplaats.pml:98 - [((i<(9-4)))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!((((P1 *)_this)->i<(9-4))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 2 - /home/dougct/Spin/Examples/werkplaats.pml:98 - [(((!(m2[i])&&!(m2[(i+1)]))&&!(m2[(i+2)])))] (26:0:4 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!((( !(((int)now.m2[ Index(((P1 *)_this)->i, 9) ]))&& !(((int)now.m2[ Index((((P1 *)_this)->i+1), 9) ])))&& !(((int)now.m2[ Index((((P1 *)_this)->i+2), 9) ])))))
			continue;
		/* merge: m2[i] = 2(26, 3, 26) */
		reached[1][3] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((int)now.m2[ Index(((P1 *)_this)->i, 9) ]);
		now.m2[ Index(((P1 *)_this)->i, 9) ] = 2;
#ifdef VAR_RANGES
		logval("m2[j2:i]", ((int)now.m2[ Index(((P1 *)_this)->i, 9) ]));
#endif
		;
		/* merge: m2[(i+1)] = 2(26, 4, 26) */
		reached[1][4] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.m2[ Index((((P1 *)_this)->i+1), 9) ]);
		now.m2[ Index((((P1 *)_this)->i+1), 9) ] = 2;
#ifdef VAR_RANGES
		logval("m2[(j2:i+1)]", ((int)now.m2[ Index((((P1 *)_this)->i+1), 9) ]));
#endif
		;
		/* merge: m2[(i+2)] = 2(26, 5, 26) */
		reached[1][5] = 1;
		(trpt+1)->bup.ovals[2] = ((int)now.m2[ Index((((P1 *)_this)->i+2), 9) ]);
		now.m2[ Index((((P1 *)_this)->i+2), 9) ] = 2;
#ifdef VAR_RANGES
		logval("m2[(j2:i+2)]", ((int)now.m2[ Index((((P1 *)_this)->i+2), 9) ]));
#endif
		;
		/* merge: i = (i+3)(26, 6, 26) */
		reached[1][6] = 1;
		(trpt+1)->bup.ovals[3] = ((P1 *)_this)->i;
		((P1 *)_this)->i = (((P1 *)_this)->i+3);
#ifdef VAR_RANGES
		logval("j2:i", ((P1 *)_this)->i);
#endif
		;
		/* merge: goto :b3(26, 7, 26) */
		reached[1][7] = 1;
		;
		_m = 3; goto P999; /* 5 */
	case 18: // STATE 10 - /home/dougct/Spin/Examples/werkplaats.pml:98 - [i = (i+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][10] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->i;
		((P1 *)_this)->i = (((P1 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("j2:i", ((P1 *)_this)->i);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 16 - /home/dougct/Spin/Examples/werkplaats.pml:99 - [((i<(9-1)))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][16] = 1;
		if (!((((P1 *)_this)->i<(9-1))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 17 - /home/dougct/Spin/Examples/werkplaats.pml:99 - [(!(m3[i]))] (29:0:3 - 1)
		IfNotBlocked
		reached[1][17] = 1;
		if (!( !(((int)now.m3[ Index(((P1 *)_this)->i, 9) ]))))
			continue;
		/* merge: m3[i] = 2(29, 18, 29) */
		reached[1][18] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)now.m3[ Index(((P1 *)_this)->i, 9) ]);
		now.m3[ Index(((P1 *)_this)->i, 9) ] = 2;
#ifdef VAR_RANGES
		logval("m3[j2:i]", ((int)now.m3[ Index(((P1 *)_this)->i, 9) ]));
#endif
		;
		/* merge: i = (i+1)(29, 19, 29) */
		reached[1][19] = 1;
		(trpt+1)->bup.ovals[1] = ((P1 *)_this)->i;
		((P1 *)_this)->i = (((P1 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("j2:i", ((P1 *)_this)->i);
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: i */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->i = 0;
		/* merge: goto :b4(29, 20, 29) */
		reached[1][20] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 21: // STATE 23 - /home/dougct/Spin/Examples/werkplaats.pml:99 - [i = (i+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][23] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->i;
		((P1 *)_this)->i = (((P1 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("j2:i", ((P1 *)_this)->i);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 22: // STATE 29 - /home/dougct/Spin/Examples/werkplaats.pml:100 - [j2_done = 1] (0:0:1 - 2)
		IfNotBlocked
		reached[1][29] = 1;
		(trpt+1)->bup.oval = ((int)now.j2_done);
		now.j2_done = 1;
#ifdef VAR_RANGES
		logval("j2_done", ((int)now.j2_done));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 23: // STATE 30 - /home/dougct/Spin/Examples/werkplaats.pml:101 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][30] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC j1 */
	case 24: // STATE 1 - /home/dougct/Spin/Examples/werkplaats.pml:84 - [((i<(9-8)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((((P0 *)_this)->i<(9-8))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 25: // STATE 2 - /home/dougct/Spin/Examples/werkplaats.pml:84 - [((!(m3[i])&&!(m3[(i+1)])))] (26:0:3 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!(( !(((int)now.m3[ Index(((P0 *)_this)->i, 9) ]))&& !(((int)now.m3[ Index((((P0 *)_this)->i+1), 9) ])))))
			continue;
		/* merge: m3[i] = 1(26, 3, 26) */
		reached[0][3] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)now.m3[ Index(((P0 *)_this)->i, 9) ]);
		now.m3[ Index(((P0 *)_this)->i, 9) ] = 1;
#ifdef VAR_RANGES
		logval("m3[j1:i]", ((int)now.m3[ Index(((P0 *)_this)->i, 9) ]));
#endif
		;
		/* merge: m3[(i+1)] = 1(26, 4, 26) */
		reached[0][4] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.m3[ Index((((P0 *)_this)->i+1), 9) ]);
		now.m3[ Index((((P0 *)_this)->i+1), 9) ] = 1;
#ifdef VAR_RANGES
		logval("m3[(j1:i+1)]", ((int)now.m3[ Index((((P0 *)_this)->i+1), 9) ]));
#endif
		;
		/* merge: i = (i+2)(26, 5, 26) */
		reached[0][5] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->i;
		((P0 *)_this)->i = (((P0 *)_this)->i+2);
#ifdef VAR_RANGES
		logval("j1:i", ((P0 *)_this)->i);
#endif
		;
		/* merge: goto :b0(26, 6, 26) */
		reached[0][6] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 26: // STATE 9 - /home/dougct/Spin/Examples/werkplaats.pml:84 - [i = (i+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->i;
		((P0 *)_this)->i = (((P0 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("j1:i", ((P0 *)_this)->i);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 27: // STATE 15 - /home/dougct/Spin/Examples/werkplaats.pml:85 - [((i<(9-6)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		if (!((((P0 *)_this)->i<(9-6))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 28: // STATE 16 - /home/dougct/Spin/Examples/werkplaats.pml:85 - [((!(m2[i])&&!(m2[(i+1)])))] (45:0:3 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		if (!(( !(((int)now.m2[ Index(((P0 *)_this)->i, 9) ]))&& !(((int)now.m2[ Index((((P0 *)_this)->i+1), 9) ])))))
			continue;
		/* merge: m2[i] = 1(45, 17, 45) */
		reached[0][17] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)now.m2[ Index(((P0 *)_this)->i, 9) ]);
		now.m2[ Index(((P0 *)_this)->i, 9) ] = 1;
#ifdef VAR_RANGES
		logval("m2[j1:i]", ((int)now.m2[ Index(((P0 *)_this)->i, 9) ]));
#endif
		;
		/* merge: m2[(i+1)] = 1(45, 18, 45) */
		reached[0][18] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.m2[ Index((((P0 *)_this)->i+1), 9) ]);
		now.m2[ Index((((P0 *)_this)->i+1), 9) ] = 1;
#ifdef VAR_RANGES
		logval("m2[(j1:i+1)]", ((int)now.m2[ Index((((P0 *)_this)->i+1), 9) ]));
#endif
		;
		/* merge: i = (i+2)(45, 19, 45) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->i;
		((P0 *)_this)->i = (((P0 *)_this)->i+2);
#ifdef VAR_RANGES
		logval("j1:i", ((P0 *)_this)->i);
#endif
		;
		/* merge: goto :b1(45, 20, 45) */
		reached[0][20] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 29: // STATE 23 - /home/dougct/Spin/Examples/werkplaats.pml:85 - [i = (i+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][23] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->i;
		((P0 *)_this)->i = (((P0 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("j1:i", ((P0 *)_this)->i);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 30: // STATE 29 - /home/dougct/Spin/Examples/werkplaats.pml:88 - [((i<(9-4)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][29] = 1;
		if (!((((P0 *)_this)->i<(9-4))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 31: // STATE 30 - /home/dougct/Spin/Examples/werkplaats.pml:88 - [((((!(m1[i])&&!(m1[(i+1)]))&&!(m1[(i+2)]))&&!(m1[(i+3)])))] (47:0:6 - 1)
		IfNotBlocked
		reached[0][30] = 1;
		if (!(((( !(((int)now.m1[ Index(((P0 *)_this)->i, 9) ]))&& !(((int)now.m1[ Index((((P0 *)_this)->i+1), 9) ])))&& !(((int)now.m1[ Index((((P0 *)_this)->i+2), 9) ])))&& !(((int)now.m1[ Index((((P0 *)_this)->i+3), 9) ])))))
			continue;
		/* merge: m1[i] = 1(47, 31, 47) */
		reached[0][31] = 1;
		(trpt+1)->bup.ovals = grab_ints(6);
		(trpt+1)->bup.ovals[0] = ((int)now.m1[ Index(((P0 *)_this)->i, 9) ]);
		now.m1[ Index(((P0 *)_this)->i, 9) ] = 1;
#ifdef VAR_RANGES
		logval("m1[j1:i]", ((int)now.m1[ Index(((P0 *)_this)->i, 9) ]));
#endif
		;
		/* merge: m1[(i+1)] = 1(47, 32, 47) */
		reached[0][32] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.m1[ Index((((P0 *)_this)->i+1), 9) ]);
		now.m1[ Index((((P0 *)_this)->i+1), 9) ] = 1;
#ifdef VAR_RANGES
		logval("m1[(j1:i+1)]", ((int)now.m1[ Index((((P0 *)_this)->i+1), 9) ]));
#endif
		;
		/* merge: m1[(i+2)] = 1(47, 33, 47) */
		reached[0][33] = 1;
		(trpt+1)->bup.ovals[2] = ((int)now.m1[ Index((((P0 *)_this)->i+2), 9) ]);
		now.m1[ Index((((P0 *)_this)->i+2), 9) ] = 1;
#ifdef VAR_RANGES
		logval("m1[(j1:i+2)]", ((int)now.m1[ Index((((P0 *)_this)->i+2), 9) ]));
#endif
		;
		/* merge: m1[(i+3)] = 1(47, 34, 47) */
		reached[0][34] = 1;
		(trpt+1)->bup.ovals[3] = ((int)now.m1[ Index((((P0 *)_this)->i+3), 9) ]);
		now.m1[ Index((((P0 *)_this)->i+3), 9) ] = 1;
#ifdef VAR_RANGES
		logval("m1[(j1:i+3)]", ((int)now.m1[ Index((((P0 *)_this)->i+3), 9) ]));
#endif
		;
		/* merge: i = (i+3)(47, 35, 47) */
		reached[0][35] = 1;
		(trpt+1)->bup.ovals[4] = ((P0 *)_this)->i;
		((P0 *)_this)->i = (((P0 *)_this)->i+3);
#ifdef VAR_RANGES
		logval("j1:i", ((P0 *)_this)->i);
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: i */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->i = 0;
		/* merge: goto :b2(47, 36, 47) */
		reached[0][36] = 1;
		;
		_m = 3; goto P999; /* 6 */
	case 32: // STATE 39 - /home/dougct/Spin/Examples/werkplaats.pml:88 - [i = (i+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][39] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->i;
		((P0 *)_this)->i = (((P0 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("j1:i", ((P0 *)_this)->i);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 33: // STATE 47 - /home/dougct/Spin/Examples/werkplaats.pml:92 - [j1_done = 1] (0:0:1 - 3)
		IfNotBlocked
		reached[0][47] = 1;
		(trpt+1)->bup.oval = ((int)now.j1_done);
		now.j1_done = 1;
#ifdef VAR_RANGES
		logval("j1_done", ((int)now.j1_done));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 34: // STATE 48 - /home/dougct/Spin/Examples/werkplaats.pml:93 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][48] = 1;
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

