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

		 /* CLAIM bounded_bypass */
	case 3: // STATE 1 - _spin_nvr.tmp:4 - [((!(!((user[1]._p==again)))&&!((user[1]._p==cs))))] (0:0:0 - 1)
		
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
		if (!(( !( !((((int)((P0 *)Pptr(BASE+1))->_p)==1)))&& !((((int)((P0 *)Pptr(BASE+1))->_p)==26)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 6 - _spin_nvr.tmp:9 - [(!((user[1]._p==cs)))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported6 = 0;
			if (verbose && !reported6)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported6 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported6 = 0;
			if (verbose && !reported6)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported6 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[1][6] = 1;
		if (!( !((((int)((P0 *)Pptr(BASE+1))->_p)==26))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 11 - _spin_nvr.tmp:11 - [-end-] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported11 = 0;
			if (verbose && !reported11)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported11 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported11 = 0;
			if (verbose && !reported11)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported11 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[1][11] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC user */
	case 6: // STATE 1 - /home/dougct/Spin/Examples/LTL/petersonN.pml:13 - [k = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->k);
		((P0 *)_this)->k = 0;
#ifdef VAR_RANGES
		logval("user:k", ((int)((P0 *)_this)->k));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 2 - /home/dougct/Spin/Examples/LTL/petersonN.pml:15 - [((k<(5-1)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!((((int)((P0 *)_this)->k)<(5-1))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 3 - /home/dougct/Spin/Examples/LTL/petersonN.pml:16 - [flag[_pid] = k] (0:0:1 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		(trpt+1)->bup.oval = ((int)now.flag[ Index(((int)((P0 *)_this)->_pid), 5) ]);
		now.flag[ Index(((P0 *)_this)->_pid, 5) ] = ((int)((P0 *)_this)->k);
#ifdef VAR_RANGES
		logval("flag[_pid]", ((int)now.flag[ Index(((int)((P0 *)_this)->_pid), 5) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 4 - /home/dougct/Spin/Examples/LTL/petersonN.pml:17 - [turn[k] = _pid] (0:0:1 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		(trpt+1)->bup.oval = ((int)now.turn[ Index(((int)((P0 *)_this)->k), 5) ]);
		now.turn[ Index(((P0 *)_this)->k, 5) ] = ((int)((P0 *)_this)->_pid);
#ifdef VAR_RANGES
		logval("turn[user:k]", ((int)now.turn[ Index(((int)((P0 *)_this)->k), 5) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 5 - /home/dougct/Spin/Examples/LTL/petersonN.pml:19 - [j = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->j);
		((P0 *)_this)->j = 0;
#ifdef VAR_RANGES
		logval("user:j", ((int)((P0 *)_this)->j));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 6 - /home/dougct/Spin/Examples/LTL/petersonN.pml:21 - [((j==_pid))] (16:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		if (!((((int)((P0 *)_this)->j)==((int)((P0 *)_this)->_pid))))
			continue;
		/* merge: j = (j+1)(0, 7, 16) */
		reached[0][7] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->j);
		((P0 *)_this)->j = (((int)((P0 *)_this)->j)+1);
#ifdef VAR_RANGES
		logval("user:j", ((int)((P0 *)_this)->j));
#endif
		;
		/* merge: .(goto)(0, 17, 16) */
		reached[0][17] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 12: // STATE 8 - /home/dougct/Spin/Examples/LTL/petersonN.pml:23 - [((j!=_pid))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		if (!((((int)((P0 *)_this)->j)!=((int)((P0 *)_this)->_pid))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 9 - /home/dougct/Spin/Examples/LTL/petersonN.pml:25 - [((j<5))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		if (!((((int)((P0 *)_this)->j)<5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 10 - /home/dougct/Spin/Examples/LTL/petersonN.pml:26 - [(((flag[j]<k)||(turn[k]!=_pid)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		if (!(((((int)now.flag[ Index(((int)((P0 *)_this)->j), 5) ])<((int)((P0 *)_this)->k))||(((int)now.turn[ Index(((int)((P0 *)_this)->k), 5) ])!=((int)((P0 *)_this)->_pid)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 11 - /home/dougct/Spin/Examples/LTL/petersonN.pml:27 - [j = (j+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->j);
		((P0 *)_this)->j = (((int)((P0 *)_this)->j)+1);
#ifdef VAR_RANGES
		logval("user:j", ((int)((P0 *)_this)->j));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 12 - /home/dougct/Spin/Examples/LTL/petersonN.pml:28 - [((j>=5))] (22:0:2 - 1)
		IfNotBlocked
		reached[0][12] = 1;
		if (!((((int)((P0 *)_this)->j)>=5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: j */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->j;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->j = 0;
		/* merge: goto :b1(22, 13, 22) */
		reached[0][13] = 1;
		;
		/* merge: k = (k+1)(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->k);
		((P0 *)_this)->k = (((int)((P0 *)_this)->k)+1);
#ifdef VAR_RANGES
		logval("user:k", ((int)((P0 *)_this)->k));
#endif
		;
		/* merge: .(goto)(0, 23, 22) */
		reached[0][23] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 17: // STATE 19 - /home/dougct/Spin/Examples/LTL/petersonN.pml:32 - [k = (k+1)] (0:22:1 - 3)
		IfNotBlocked
		reached[0][19] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->k);
		((P0 *)_this)->k = (((int)((P0 *)_this)->k)+1);
#ifdef VAR_RANGES
		logval("user:k", ((int)((P0 *)_this)->k));
#endif
		;
		/* merge: .(goto)(0, 23, 22) */
		reached[0][23] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 18: // STATE 25 - /home/dougct/Spin/Examples/LTL/petersonN.pml:37 - [ncrit = (ncrit+1)] (0:0:1 - 3)
		IfNotBlocked
		reached[0][25] = 1;
		(trpt+1)->bup.oval = ((int)now.ncrit);
		now.ncrit = (((int)now.ncrit)+1);
#ifdef VAR_RANGES
		logval("ncrit", ((int)now.ncrit));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 26 - /home/dougct/Spin/Examples/LTL/petersonN.pml:38 - [assert((ncrit==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][26] = 1;
		spin_assert((((int)now.ncrit)==1), "(ncrit==1)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 27 - /home/dougct/Spin/Examples/LTL/petersonN.pml:39 - [ncrit = (ncrit-1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][27] = 1;
		(trpt+1)->bup.oval = ((int)now.ncrit);
		now.ncrit = (((int)now.ncrit)-1);
#ifdef VAR_RANGES
		logval("ncrit", ((int)now.ncrit));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 21: // STATE 28 - /home/dougct/Spin/Examples/LTL/petersonN.pml:41 - [flag[_pid] = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][28] = 1;
		(trpt+1)->bup.oval = ((int)now.flag[ Index(((int)((P0 *)_this)->_pid), 5) ]);
		now.flag[ Index(((P0 *)_this)->_pid, 5) ] = 0;
#ifdef VAR_RANGES
		logval("flag[_pid]", ((int)now.flag[ Index(((int)((P0 *)_this)->_pid), 5) ]));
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

