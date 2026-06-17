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

		 /* CLAIM p1 */
	case 3: // STATE 1 - _spin_nvr.tmp:3 - [((!(!((zune._p==S)))&&!((zune._p==E))))] (0:0:0 - 1)
		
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
		reached[2][1] = 1;
		if (!(( !( !((((int)((P0 *)Pptr(f_pid(0)))->_p)==17)))&& !((((int)((P0 *)Pptr(f_pid(0)))->_p)==20)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 8 - _spin_nvr.tmp:8 - [(!((zune._p==E)))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported8 = 0;
			if (verbose && !reported8)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported8 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported8 = 0;
			if (verbose && !reported8)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported8 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[2][8] = 1;
		if (!( !((((int)((P0 *)Pptr(f_pid(0)))->_p)==20))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 13 - _spin_nvr.tmp:10 - [-end-] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported13 = 0;
			if (verbose && !reported13)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported13 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported13 = 0;
			if (verbose && !reported13)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported13 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[2][13] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC :init: */
	case 6: // STATE 1 - /home/dougct/Spin/Examples/LTL/zune.pml:56 - [q!(days+365)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (q_len(now.q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.q);
		sprintf(simtmp, "%d", (((P1 *)_this)->days+365)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.q, 0, (((P1 *)_this)->days+365), 1);
		{ boq = now.q; };
		_m = 2; goto P999; /* 0 */
	case 7: // STATE 2 - /home/dougct/Spin/Examples/LTL/zune.pml:57 - [q!(days+366)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (q_len(now.q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.q);
		sprintf(simtmp, "%d", (((P1 *)_this)->days+366)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.q, 0, (((P1 *)_this)->days+366), 1);
		{ boq = now.q; };
		_m = 2; goto P999; /* 0 */
	case 8: // STATE 3 - /home/dougct/Spin/Examples/LTL/zune.pml:58 - [q!(days+367)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (q_len(now.q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.q);
		sprintf(simtmp, "%d", (((P1 *)_this)->days+367)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.q, 0, (((P1 *)_this)->days+367), 1);
		{ boq = now.q; };
		_m = 2; goto P999; /* 0 */
	case 9: // STATE 6 - /home/dougct/Spin/Examples/LTL/zune.pml:60 - [-end-] (0:0:0 - 4)
		IfNotBlocked
		reached[1][6] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC zune */
	case 10: // STATE 1 - /home/dougct/Spin/Examples/LTL/zune.pml:23 - [q?days] (0:0:1 - 1)
		reached[0][1] = 1;
		if (boq != now.q) continue;
		if (q_len(now.q) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->days;
		;
		((P0 *)_this)->days = qrecv(now.q, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("zune:days", ((P0 *)_this)->days);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.q);
			sprintf(simtmp, "%d", ((P0 *)_this)->days); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.q))
		{	boq = -1;
#ifndef NOFAIR
			if (fairness
			&& !(trpt->o_pm&32)
			&& (now._a_t&2)
			&&  now._cnt[now._a_t&1] == II+2)
			{	now._cnt[now._a_t&1] -= 1;
#ifdef VERI
				if (II == 1)
					now._cnt[now._a_t&1] = 1;
#endif
#ifdef DEBUG
			printf("%3ld: proc %d fairness ", depth, II);
			printf("Rule 2: --cnt to %d (%d)\n",
				now._cnt[now._a_t&1], now._a_t);
#endif
				trpt->o_pm |= (32|64);
			}
#endif

		};
		_m = 4; goto P999; /* 0 */
	case 11: // STATE 2 - /home/dougct/Spin/Examples/LTL/zune.pml:25 - [((days>365))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!((((P0 *)_this)->days>365)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 3 - /home/dougct/Spin/Examples/LTL/zune.pml:27 - [(((((year%4)==0)&&((year%100)!=0))||((year%400)==0)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (!(((((((P0 *)_this)->year%4)==0)&&((((P0 *)_this)->year%100)!=0))||((((P0 *)_this)->year%400)==0))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 4 - /home/dougct/Spin/Examples/LTL/zune.pml:29 - [((days>366))] (17:0:2 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!((((P0 *)_this)->days>366)))
			continue;
		/* merge: days = (days-366)(17, 5, 17) */
		reached[0][5] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->days;
		((P0 *)_this)->days = (((P0 *)_this)->days-366);
#ifdef VAR_RANGES
		logval("zune:days", ((P0 *)_this)->days);
#endif
		;
		/* merge: year = (year+1)(17, 6, 17) */
		reached[0][6] = 1;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->year;
		((P0 *)_this)->year = (((P0 *)_this)->year+1);
#ifdef VAR_RANGES
		logval("zune:year", ((P0 *)_this)->year);
#endif
		;
		/* merge: .(goto)(0, 9, 17) */
		reached[0][9] = 1;
		;
		/* merge: .(goto)(0, 14, 17) */
		reached[0][14] = 1;
		;
		/* merge: .(goto)(0, 18, 17) */
		reached[0][18] = 1;
		;
		_m = 3; goto P999; /* 5 */
	case 14: // STATE 11 - /home/dougct/Spin/Examples/LTL/zune.pml:38 - [days = (days-365)] (0:17:2 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->days;
		((P0 *)_this)->days = (((P0 *)_this)->days-365);
#ifdef VAR_RANGES
		logval("zune:days", ((P0 *)_this)->days);
#endif
		;
		/* merge: year = (year+1)(17, 12, 17) */
		reached[0][12] = 1;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->year;
		((P0 *)_this)->year = (((P0 *)_this)->year+1);
#ifdef VAR_RANGES
		logval("zune:year", ((P0 *)_this)->year);
#endif
		;
		/* merge: .(goto)(0, 14, 17) */
		reached[0][14] = 1;
		;
		/* merge: .(goto)(0, 18, 17) */
		reached[0][18] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 15: // STATE 20 - /home/dougct/Spin/Examples/LTL/zune.pml:44 - [printf('Year: %d, Day %d\\n',year,days)] (0:0:0 - 3)
		IfNotBlocked
		reached[0][20] = 1;
		Printf("Year: %d, Day %d\n", ((P0 *)_this)->year, ((P0 *)_this)->days);
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 24 - /home/dougct/Spin/Examples/LTL/zune.pml:47 - [assert(((days>=1)&&(days<=366)))] (0:26:0 - 1)
		IfNotBlocked
		reached[0][24] = 1;
		spin_assert(((((P0 *)_this)->days>=1)&&(((P0 *)_this)->days<=366)), "((days>=1)&&(days<=366))", II, tt, t);
		/* merge: assert(((days<366)||((((year%4)==0)&&((year%100)!=0))||((year%400)==0))))(26, 25, 26) */
		reached[0][25] = 1;
		spin_assert(((((P0 *)_this)->days<366)||((((((P0 *)_this)->year%4)==0)&&((((P0 *)_this)->year%100)!=0))||((((P0 *)_this)->year%400)==0))), "((days<366)||((((year%4)==0)&&((year%100)!=0))||((year%400)==0)))", II, tt, t);
		_m = 3; goto P999; /* 1 */
	case 17: // STATE 26 - /home/dougct/Spin/Examples/LTL/zune.pml:49 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][26] = 1;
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

