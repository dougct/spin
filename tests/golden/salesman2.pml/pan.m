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

		 /* CLAIM p */
	case 3: // STATE 1 - _spin_nvr.tmp:3 - [(!(((seen<4)||(tour>97))))] (6:0:0 - 1)
		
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
		if (!( !(((((int)now.seen)<4)||(((int)now.tour)>97)))))
			continue;
		/* merge: assert(!(!(((seen<4)||(tour>97)))))(0, 2, 6) */
		reached[1][2] = 1;
		spin_assert( !( !(((((int)now.seen)<4)||(((int)now.tour)>97)))), " !( !(((seen<4)||(tour>97))))", II, tt, t);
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

		 /* PROC :init: */
	case 5: // STATE 1 - /home/dougct/Spin/Examples/LTL/salesman2.pml:34 - [distance[((0*4)+1)] = 20] (0:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((0*4)+1), 16) ]);
		now.distance[ Index(((0*4)+1), 16) ] = 20;
#ifdef VAR_RANGES
		logval("distance[((0*4)+1)]", ((int)now.distance[ Index(((0*4)+1), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 2 - /home/dougct/Spin/Examples/LTL/salesman2.pml:34 - [distance[((1*4)+0)] = 20] (0:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((1*4)+0), 16) ]);
		now.distance[ Index(((1*4)+0), 16) ] = 20;
#ifdef VAR_RANGES
		logval("distance[((1*4)+0)]", ((int)now.distance[ Index(((1*4)+0), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 3 - /home/dougct/Spin/Examples/LTL/salesman2.pml:35 - [distance[((0*4)+2)] = 42] (0:0:1 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((0*4)+2), 16) ]);
		now.distance[ Index(((0*4)+2), 16) ] = 42;
#ifdef VAR_RANGES
		logval("distance[((0*4)+2)]", ((int)now.distance[ Index(((0*4)+2), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 4 - /home/dougct/Spin/Examples/LTL/salesman2.pml:35 - [distance[((1*4)+2)] = 30] (0:0:1 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((1*4)+2), 16) ]);
		now.distance[ Index(((1*4)+2), 16) ] = 30;
#ifdef VAR_RANGES
		logval("distance[((1*4)+2)]", ((int)now.distance[ Index(((1*4)+2), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 5 - /home/dougct/Spin/Examples/LTL/salesman2.pml:36 - [distance[((0*4)+3)] = 35] (0:0:1 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((0*4)+3), 16) ]);
		now.distance[ Index(((0*4)+3), 16) ] = 35;
#ifdef VAR_RANGES
		logval("distance[((0*4)+3)]", ((int)now.distance[ Index(((0*4)+3), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 6 - /home/dougct/Spin/Examples/LTL/salesman2.pml:36 - [distance[((1*4)+3)] = 34] (0:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((1*4)+3), 16) ]);
		now.distance[ Index(((1*4)+3), 16) ] = 34;
#ifdef VAR_RANGES
		logval("distance[((1*4)+3)]", ((int)now.distance[ Index(((1*4)+3), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 7 - /home/dougct/Spin/Examples/LTL/salesman2.pml:38 - [distance[((2*4)+0)] = 42] (0:0:1 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((2*4)+0), 16) ]);
		now.distance[ Index(((2*4)+0), 16) ] = 42;
#ifdef VAR_RANGES
		logval("distance[((2*4)+0)]", ((int)now.distance[ Index(((2*4)+0), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 8 - /home/dougct/Spin/Examples/LTL/salesman2.pml:38 - [distance[((3*4)+0)] = 35] (0:0:1 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((3*4)+0), 16) ]);
		now.distance[ Index(((3*4)+0), 16) ] = 35;
#ifdef VAR_RANGES
		logval("distance[((3*4)+0)]", ((int)now.distance[ Index(((3*4)+0), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 9 - /home/dougct/Spin/Examples/LTL/salesman2.pml:39 - [distance[((2*4)+1)] = 30] (0:0:1 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((2*4)+1), 16) ]);
		now.distance[ Index(((2*4)+1), 16) ] = 30;
#ifdef VAR_RANGES
		logval("distance[((2*4)+1)]", ((int)now.distance[ Index(((2*4)+1), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 10 - /home/dougct/Spin/Examples/LTL/salesman2.pml:39 - [distance[((3*4)+1)] = 34] (0:0:1 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((3*4)+1), 16) ]);
		now.distance[ Index(((3*4)+1), 16) ] = 34;
#ifdef VAR_RANGES
		logval("distance[((3*4)+1)]", ((int)now.distance[ Index(((3*4)+1), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 11 - /home/dougct/Spin/Examples/LTL/salesman2.pml:40 - [distance[((2*4)+3)] = 12] (0:0:1 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((2*4)+3), 16) ]);
		now.distance[ Index(((2*4)+3), 16) ] = 12;
#ifdef VAR_RANGES
		logval("distance[((2*4)+3)]", ((int)now.distance[ Index(((2*4)+3), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 12 - /home/dougct/Spin/Examples/LTL/salesman2.pml:40 - [distance[((3*4)+2)] = 12] (0:0:1 - 1)
		IfNotBlocked
		reached[0][12] = 1;
		(trpt+1)->bup.oval = ((int)now.distance[ Index(((3*4)+2), 16) ]);
		now.distance[ Index(((3*4)+2), 16) ] = 12;
#ifdef VAR_RANGES
		logval("distance[((3*4)+2)]", ((int)now.distance[ Index(((3*4)+2), 16) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 13 - /home/dougct/Spin/Examples/LTL/salesman2.pml:44 - [dest = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][13] = 1;
		(trpt+1)->bup.oval = ((int)now.dest);
		now.dest = 0;
#ifdef VAR_RANGES
		logval("dest", ((int)now.dest));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 14 - /home/dougct/Spin/Examples/LTL/salesman2.pml:44 - [((dest<(4-1)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		if (!((((int)now.dest)<(4-1))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 15 - /home/dougct/Spin/Examples/LTL/salesman2.pml:44 - [dest = (dest+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		(trpt+1)->bup.oval = ((int)now.dest);
		now.dest = (((int)now.dest)+1);
#ifdef VAR_RANGES
		logval("dest", ((int)now.dest));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 20 - /home/dougct/Spin/Examples/LTL/salesman2.pml:20 - [((((city!=dest)&&(tour<=97))&&((visited[dest]==0)||((tour+distance[((city*4)+dest)])<visited[dest]))))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][20] = 1;
		if (!((((((int)now.city)!=((int)now.dest))&&(((int)now.tour)<=97))&&((((int)now.visited[ Index(((int)now.dest), 4) ])==0)||((((int)now.tour)+((int)now.distance[ Index(((((int)now.city)*4)+((int)now.dest)), 16) ]))<((int)now.visited[ Index(((int)now.dest), 4) ]))))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 21: // STATE 21 - /home/dougct/Spin/Examples/LTL/salesman2.pml:22 - [tour = (tour+distance[((city*4)+dest)])] (0:0:1 - 1)
		IfNotBlocked
		reached[0][21] = 1;
		(trpt+1)->bup.oval = ((int)now.tour);
		now.tour = (((int)now.tour)+((int)now.distance[ Index(((((int)now.city)*4)+((int)now.dest)), 16) ]));
#ifdef VAR_RANGES
		logval("tour", ((int)now.tour));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 22: // STATE 22 - /home/dougct/Spin/Examples/LTL/salesman2.pml:23 - [city = dest] (0:0:1 - 1)
		IfNotBlocked
		reached[0][22] = 1;
		(trpt+1)->bup.oval = ((int)now.city);
		now.city = ((int)now.dest);
#ifdef VAR_RANGES
		logval("city", ((int)now.city));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 23: // STATE 23 - /home/dougct/Spin/Examples/LTL/salesman2.pml:25 - [(!(visited[city]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][23] = 1;
		if (!( !(((int)now.visited[ Index(((int)now.city), 4) ]))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 24: // STATE 24 - /home/dougct/Spin/Examples/LTL/salesman2.pml:26 - [visited[city] = tour] (0:0:1 - 1)
		IfNotBlocked
		reached[0][24] = 1;
		(trpt+1)->bup.oval = ((int)now.visited[ Index(((int)now.city), 4) ]);
		now.visited[ Index(now.city, 4) ] = ((int)now.tour);
#ifdef VAR_RANGES
		logval("visited[city]", ((int)now.visited[ Index(((int)now.city), 4) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 25: // STATE 25 - /home/dougct/Spin/Examples/LTL/salesman2.pml:27 - [printf('visit %d -- tour %d\\n',city,tour)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][25] = 1;
		Printf("visit %d -- tour %d\n", ((int)now.city), ((int)now.tour));
		_m = 3; goto P999; /* 0 */
	case 26: // STATE 26 - /home/dougct/Spin/Examples/LTL/salesman2.pml:28 - [seen = (seen+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][26] = 1;
		(trpt+1)->bup.oval = ((int)now.seen);
		now.seen = (((int)now.seen)+1);
#ifdef VAR_RANGES
		logval("seen", ((int)now.seen));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 27: // STATE 34 - /home/dougct/Spin/Examples/LTL/salesman2.pml:47 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][34] = 1;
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

