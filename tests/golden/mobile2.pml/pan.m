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

		 /* CLAIM ltl_0 */
	case 3: // STATE 1 - _spin_nvr.tmp:3 - [(((!(!(inp?[red]))&&!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress))))&&!(out?[red])))] (0:0:0 - 1)
		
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
		reached[6][1] = 1;
		if (!((( !( !(not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2)))&& !(((((int)((P2 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P2 *)Pptr(BASE+((int)now.p_id)))->_p)==13))))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 3 - _spin_nvr.tmp:4 - [(!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress))))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported3 = 0;
			if (verbose && !reported3)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported3 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported3 = 0;
			if (verbose && !reported3)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported3 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[6][3] = 1;
		if (!( !(((((int)((P2 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P2 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 5 - _spin_nvr.tmp:5 - [((!(!(inp?[red]))&&!(out?[red])))] (0:0:0 - 1)
		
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
		reached[6][5] = 1;
		if (!(( !( !(not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 12 - _spin_nvr.tmp:10 - [(((!(!(inp?[red]))&&!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress))))&&!(out?[red])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported12 = 0;
			if (verbose && !reported12)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported12 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported12 = 0;
			if (verbose && !reported12)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported12 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[6][12] = 1;
		if (!((( !( !(not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2)))&& !(((((int)((P2 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P2 *)Pptr(BASE+((int)now.p_id)))->_p)==13))))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 17 - _spin_nvr.tmp:14 - [(((!(!(inp?[red]))&&!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress))))&&!(out?[red])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported17 = 0;
			if (verbose && !reported17)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported17 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported17 = 0;
			if (verbose && !reported17)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported17 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[6][17] = 1;
		if (!((( !( !(not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2)))&& !(((((int)((P2 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P2 *)Pptr(BASE+((int)now.p_id)))->_p)==13))))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 19 - _spin_nvr.tmp:15 - [(!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress))))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported19 = 0;
			if (verbose && !reported19)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported19 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported19 = 0;
			if (verbose && !reported19)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported19 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[6][19] = 1;
		if (!( !(((((int)((P2 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P2 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 24 - _spin_nvr.tmp:19 - [(((!(!(inp?[red]))&&!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress))))&&!(out?[red])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported24 = 0;
			if (verbose && !reported24)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported24 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported24 = 0;
			if (verbose && !reported24)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported24 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[6][24] = 1;
		if (!((( !( !(not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2)))&& !(((((int)((P2 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P2 *)Pptr(BASE+((int)now.p_id)))->_p)==13))))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 26 - _spin_nvr.tmp:20 - [((!(!(inp?[red]))&&!(out?[red])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported26 = 0;
			if (verbose && !reported26)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported26 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported26 = 0;
			if (verbose && !reported26)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported26 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[6][26] = 1;
		if (!(( !( !(not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 31 - _spin_nvr.tmp:22 - [-end-] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported31 = 0;
			if (verbose && !reported31)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported31 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported31 = 0;
			if (verbose && !reported31)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported31 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[6][31] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC Out */
	case 12: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile2.pml:125 - [out?red] (0:0:0 - 1)
		reached[5][1] = 1;
		if (q_zero(now.out))
		{	if (boq != now.out) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.out) == 0) continue;

		XX=1;
		if (2 != qrecv(now.out, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.out-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.out, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.out);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.out))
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
	case 13: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile2.pml:125 - [out?white] (0:0:0 - 1)
		reached[5][2] = 1;
		if (q_zero(now.out))
		{	if (boq != now.out) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.out) == 0) continue;

		XX=1;
		if (3 != qrecv(now.out, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.out-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.out, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.out);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.out))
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
	case 14: // STATE 3 - /home/dougct/Spin/Examples/LTL/mobile2.pml:125 - [out?blue] (0:0:0 - 1)
		reached[5][3] = 1;
		if (q_zero(now.out))
		{	if (boq != now.out) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.out) == 0) continue;

		XX=1;
		if (1 != qrecv(now.out, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.out-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.out, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.out);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.out))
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
	case 15: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile2.pml:127 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[5][7] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC System */
	case 16: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile2.pml:110 - [(run HC(m1))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][1] = 1;
		if (!(addproc(II, 1, 1, now.m1, 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile2.pml:111 - [(run CC())] (0:0:0 - 1)
		IfNotBlocked
		reached[4][2] = 1;
		if (!(addproc(II, 1, 0, 0, 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 3 - /home/dougct/Spin/Examples/LTL/mobile2.pml:112 - [p_id = run BS(fp,m1,0)] (0:5:2 - 1)
		IfNotBlocked
		reached[4][3] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)now.p_id);
		now.p_id = addproc(II, 1, 2, now.fp, now.m1, 0);
#ifdef VAR_RANGES
		logval("p_id", ((int)now.p_id));
#endif
		;
		/* merge: a_id = run BS(fa,m2,1)(5, 4, 5) */
		reached[4][4] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.a_id);
		now.a_id = addproc(II, 1, 2, now.fa, now.m2, 1);
#ifdef VAR_RANGES
		logval("a_id", ((int)now.a_id));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 19: // STATE 5 - /home/dougct/Spin/Examples/LTL/mobile2.pml:114 - [(run MS(m2))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][5] = 1;
		if (!(addproc(II, 1, 3, now.m2, 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile2.pml:118 - [inp!red] (0:0:0 - 1)
		IfNotBlocked
		reached[4][7] = 1;
		if (q_full(now.inp))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.inp);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.inp, 0, 2, 1);
		if (q_zero(now.inp)) { boq = now.inp; };
		_m = 2; goto P999; /* 0 */
	case 21: // STATE 8 - /home/dougct/Spin/Examples/LTL/mobile2.pml:118 - [inp!white] (0:0:0 - 1)
		IfNotBlocked
		reached[4][8] = 1;
		if (q_full(now.inp))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.inp);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.inp, 0, 3, 1);
		if (q_zero(now.inp)) { boq = now.inp; };
		_m = 2; goto P999; /* 0 */
	case 22: // STATE 9 - /home/dougct/Spin/Examples/LTL/mobile2.pml:118 - [inp!blue] (0:0:0 - 1)
		IfNotBlocked
		reached[4][9] = 1;
		if (q_full(now.inp))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.inp);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.inp, 0, 1, 1);
		if (q_zero(now.inp)) { boq = now.inp; };
		_m = 2; goto P999; /* 0 */
	case 23: // STATE 13 - /home/dougct/Spin/Examples/LTL/mobile2.pml:120 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[4][13] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC MS */
	case 24: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile2.pml:98 - [m?data] (0:0:0 - 1)
		reached[3][1] = 1;
		if (q_zero(((P3 *)_this)->m))
		{	if (boq != ((P3 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->m) == 0) continue;

		XX=1;
		if (9 != qrecv(((P3 *)_this)->m, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P3 *)_this)->m-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P3 *)_this)->m, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->m);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P3 *)_this)->m))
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
	case 25: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile2.pml:98 - [m?v] (0:0:1 - 1)
		reached[3][2] = 1;
		if (q_zero(((P3 *)_this)->m))
		{	if (boq != ((P3 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->m) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P3 *)_this)->v;
		;
		((P3 *)_this)->v = qrecv(((P3 *)_this)->m, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("MS:v", ((P3 *)_this)->v);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->m);
			sprintf(simtmp, "%d", ((P3 *)_this)->v); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P3 *)_this)->m))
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
	case 26: // STATE 3 - /home/dougct/Spin/Examples/LTL/mobile2.pml:98 - [out!v] (0:0:0 - 1)
		IfNotBlocked
		reached[3][3] = 1;
		if (q_full(now.out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.out);
		sprintf(simtmp, "%d", ((P3 *)_this)->v); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.out, 0, ((P3 *)_this)->v, 1);
		if (q_zero(now.out)) { boq = now.out; };
		_m = 2; goto P999; /* 0 */
	case 27: // STATE 4 - /home/dougct/Spin/Examples/LTL/mobile2.pml:99 - [m?ho_cmd] (0:0:0 - 1)
		reached[3][4] = 1;
		if (q_zero(((P3 *)_this)->m))
		{	if (boq != ((P3 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->m) == 0) continue;

		XX=1;
		if (8 != qrecv(((P3 *)_this)->m, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P3 *)_this)->m-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P3 *)_this)->m, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->m);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P3 *)_this)->m))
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
	case 28: // STATE 5 - /home/dougct/Spin/Examples/LTL/mobile2.pml:99 - [m?m_new] (0:0:1 - 1)
		reached[3][5] = 1;
		if (q_zero(((P3 *)_this)->m))
		{	if (boq != ((P3 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->m) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P3 *)_this)->m_new;
		;
		((P3 *)_this)->m_new = qrecv(((P3 *)_this)->m, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->m);
			sprintf(simtmp, "%d", ((P3 *)_this)->m_new); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P3 *)_this)->m))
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
	case 29: // STATE 6 - /home/dougct/Spin/Examples/LTL/mobile2.pml:101 - [m_new!ho_acc] (0:0:0 - 1)
		IfNotBlocked
		reached[3][6] = 1;
		if (q_full(((P3 *)_this)->m_new))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->m_new);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->m_new, 0, 6, 1);
		if (q_zero(((P3 *)_this)->m_new)) { boq = ((P3 *)_this)->m_new; };
		_m = 2; goto P999; /* 0 */
	case 30: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile2.pml:101 - [m = m_new] (0:0:1 - 1)
		IfNotBlocked
		reached[3][7] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->m;
		((P3 *)_this)->m = ((P3 *)_this)->m_new;
		_m = 3; goto P999; /* 0 */
	case 31: // STATE 8 - /home/dougct/Spin/Examples/LTL/mobile2.pml:102 - [m!ho_fail] (0:0:0 - 1)
		IfNotBlocked
		reached[3][8] = 1;
		if (q_full(((P3 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->m);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->m, 0, 5, 1);
		if (q_zero(((P3 *)_this)->m)) { boq = ((P3 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 32: // STATE 14 - /home/dougct/Spin/Examples/LTL/mobile2.pml:105 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[3][14] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC BS */
	case 33: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile2.pml:67 - [(how)] (0:0:1 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		if (!(((int)((P2 *)_this)->how)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: how */  (trpt+1)->bup.oval = ((P2 *)_this)->how;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->how = 0;
		_m = 3; goto P999; /* 0 */
	case 34: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile2.pml:72 - [printf('MSC: ACTIVE\\n')] (0:0:0 - 5)
		IfNotBlocked
		reached[2][7] = 1;
		Printf("MSC: ACTIVE\n");
		_m = 3; goto P999; /* 0 */
	case 35: // STATE 8 - /home/dougct/Spin/Examples/LTL/mobile2.pml:74 - [f?data] (0:0:0 - 1)
		reached[2][8] = 1;
		if (q_zero(((P2 *)_this)->f))
		{	if (boq != ((P2 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P2 *)_this)->f) == 0) continue;

		XX=1;
		if (9 != qrecv(((P2 *)_this)->f, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P2 *)_this)->f))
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
	case 36: // STATE 9 - /home/dougct/Spin/Examples/LTL/mobile2.pml:74 - [f?v] (0:0:1 - 1)
		reached[2][9] = 1;
		if (q_zero(((P2 *)_this)->f))
		{	if (boq != ((P2 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P2 *)_this)->f) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P2 *)_this)->v;
		;
		((P2 *)_this)->v = qrecv(((P2 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f);
			sprintf(simtmp, "%d", ((P2 *)_this)->v); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P2 *)_this)->f))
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
	case 37: // STATE 10 - /home/dougct/Spin/Examples/LTL/mobile2.pml:74 - [m!data] (0:0:0 - 1)
		IfNotBlocked
		reached[2][10] = 1;
		if (q_full(((P2 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->m);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->m, 0, 9, 1);
		if (q_zero(((P2 *)_this)->m)) { boq = ((P2 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 38: // STATE 11 - /home/dougct/Spin/Examples/LTL/mobile2.pml:74 - [m!v] (0:0:0 - 1)
		IfNotBlocked
		reached[2][11] = 1;
		if (q_full(((P2 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->m);
		sprintf(simtmp, "%d", ((P2 *)_this)->v); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->m, 0, ((P2 *)_this)->v, 1);
		if (q_zero(((P2 *)_this)->m)) { boq = ((P2 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 39: // STATE 12 - /home/dougct/Spin/Examples/LTL/mobile2.pml:75 - [f?ho_cmd] (0:0:0 - 1)
		reached[2][12] = 1;
		if (q_zero(((P2 *)_this)->f))
		{	if (boq != ((P2 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P2 *)_this)->f) == 0) continue;

		XX=1;
		if (8 != qrecv(((P2 *)_this)->f, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P2 *)_this)->f))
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
	case 40: // STATE 13 - /home/dougct/Spin/Examples/LTL/mobile2.pml:76 - [f?v] (0:0:1 - 1)
		reached[2][13] = 1;
		if (q_zero(((P2 *)_this)->f))
		{	if (boq != ((P2 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P2 *)_this)->f) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P2 *)_this)->v;
		;
		((P2 *)_this)->v = qrecv(((P2 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f);
			sprintf(simtmp, "%d", ((P2 *)_this)->v); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P2 *)_this)->f))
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
	case 41: // STATE 14 - /home/dougct/Spin/Examples/LTL/mobile2.pml:76 - [m!ho_cmd] (0:0:0 - 1)
		IfNotBlocked
		reached[2][14] = 1;
		if (q_full(((P2 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->m);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->m, 0, 8, 1);
		if (q_zero(((P2 *)_this)->m)) { boq = ((P2 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 42: // STATE 15 - /home/dougct/Spin/Examples/LTL/mobile2.pml:76 - [m!v] (0:0:0 - 1)
		IfNotBlocked
		reached[2][15] = 1;
		if (q_full(((P2 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->m);
		sprintf(simtmp, "%d", ((P2 *)_this)->v); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->m, 0, ((P2 *)_this)->v, 1);
		if (q_zero(((P2 *)_this)->m)) { boq = ((P2 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 43: // STATE 16 - /home/dougct/Spin/Examples/LTL/mobile2.pml:78 - [f?ch_rel] (0:0:0 - 1)
		reached[2][16] = 1;
		if (q_zero(((P2 *)_this)->f))
		{	if (boq != ((P2 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P2 *)_this)->f) == 0) continue;

		XX=1;
		if (4 != qrecv(((P2 *)_this)->f, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P2 *)_this)->f))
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
	case 44: // STATE 17 - /home/dougct/Spin/Examples/LTL/mobile2.pml:79 - [f!m] (0:0:0 - 1)
		IfNotBlocked
		reached[2][17] = 1;
		if (q_full(((P2 *)_this)->f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->f);
		sprintf(simtmp, "%d", ((P2 *)_this)->m); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->f, 0, ((P2 *)_this)->m, 1);
		if (q_zero(((P2 *)_this)->f)) { boq = ((P2 *)_this)->f; };
		_m = 2; goto P999; /* 0 */
	case 45: // STATE 19 - /home/dougct/Spin/Examples/LTL/mobile2.pml:81 - [m?ho_fail] (0:0:0 - 1)
		reached[2][19] = 1;
		if (q_zero(((P2 *)_this)->m))
		{	if (boq != ((P2 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P2 *)_this)->m) == 0) continue;

		XX=1;
		if (5 != qrecv(((P2 *)_this)->m, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->m-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->m, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->m);
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P2 *)_this)->m))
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
	case 46: // STATE 20 - /home/dougct/Spin/Examples/LTL/mobile2.pml:82 - [printf('MSC: FAILURE\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[2][20] = 1;
		Printf("MSC: FAILURE\n");
		_m = 3; goto P999; /* 0 */
	case 47: // STATE 21 - /home/dougct/Spin/Examples/LTL/mobile2.pml:83 - [f!ho_fail] (0:0:0 - 1)
		IfNotBlocked
		reached[2][21] = 1;
		if (q_full(((P2 *)_this)->f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->f);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->f, 0, 5, 1);
		if (q_zero(((P2 *)_this)->f)) { boq = ((P2 *)_this)->f; };
		_m = 2; goto P999; /* 0 */
	case 48: // STATE 27 - /home/dougct/Spin/Examples/LTL/mobile2.pml:88 - [printf('MSC: PASSIVE\\n')] (0:0:0 - 5)
		IfNotBlocked
		reached[2][27] = 1;
		Printf("MSC: PASSIVE\n");
		_m = 3; goto P999; /* 0 */
	case 49: // STATE 28 - /home/dougct/Spin/Examples/LTL/mobile2.pml:89 - [m?ho_acc] (0:0:0 - 1)
		reached[2][28] = 1;
		if (q_zero(((P2 *)_this)->m))
		{	if (boq != ((P2 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P2 *)_this)->m) == 0) continue;

		XX=1;
		if (6 != qrecv(((P2 *)_this)->m, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->m-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->m, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->m);
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P2 *)_this)->m))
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
	case 50: // STATE 29 - /home/dougct/Spin/Examples/LTL/mobile2.pml:89 - [f!ho_com] (0:0:0 - 1)
		IfNotBlocked
		reached[2][29] = 1;
		if (q_full(((P2 *)_this)->f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->f);
		sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->f, 0, 7, 1);
		if (q_zero(((P2 *)_this)->f)) { boq = ((P2 *)_this)->f; };
		_m = 2; goto P999; /* 0 */

		 /* PROC HC */
	case 51: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile2.pml:59 - [l!m] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (q_full(now.l))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.l);
		sprintf(simtmp, "%d", ((P1 *)_this)->m); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.l, 0, ((P1 *)_this)->m, 1);
		if (q_zero(now.l)) { boq = now.l; };
		_m = 2; goto P999; /* 0 */
	case 52: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile2.pml:59 - [l?m] (0:0:1 - 1)
		reached[1][2] = 1;
		if (q_zero(now.l))
		{	if (boq != now.l) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.l) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P1 *)_this)->m;
		;
		((P1 *)_this)->m = qrecv(now.l, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.l);
			sprintf(simtmp, "%d", ((P1 *)_this)->m); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.l))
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
	case 53: // STATE 6 - /home/dougct/Spin/Examples/LTL/mobile2.pml:61 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][6] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC CC */
	case 54: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile2.pml:37 - [inp?v] (0:0:1 - 1)
		reached[0][1] = 1;
		if (q_zero(now.inp))
		{	if (boq != now.inp) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->v;
		;
		((P0 *)_this)->v = qrecv(now.inp, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("CC:v", ((P0 *)_this)->v);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.inp);
			sprintf(simtmp, "%d", ((P0 *)_this)->v); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.inp))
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
	case 55: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile2.pml:38 - [printf('MSC: DATA\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		Printf("MSC: DATA\n");
		_m = 3; goto P999; /* 0 */
	case 56: // STATE 3 - /home/dougct/Spin/Examples/LTL/mobile2.pml:39 - [fa!data] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (q_full(now.fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fa);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fa, 0, 9, 1);
		if (q_zero(now.fa)) { boq = now.fa; };
		_m = 2; goto P999; /* 0 */
	case 57: // STATE 4 - /home/dougct/Spin/Examples/LTL/mobile2.pml:39 - [fa!v] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (q_full(now.fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fa);
		sprintf(simtmp, "%d", ((P0 *)_this)->v); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fa, 0, ((P0 *)_this)->v, 1);
		if (q_zero(now.fa)) { boq = now.fa; };
		_m = 2; goto P999; /* 0 */
	case 58: // STATE 5 - /home/dougct/Spin/Examples/LTL/mobile2.pml:40 - [l?m_new] (0:0:1 - 1)
		reached[0][5] = 1;
		if (q_zero(now.l))
		{	if (boq != now.l) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.l) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->m_new;
		;
		((P0 *)_this)->m_new = qrecv(now.l, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.l);
			sprintf(simtmp, "%d", ((P0 *)_this)->m_new); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.l))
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
	case 59: // STATE 6 - /home/dougct/Spin/Examples/LTL/mobile2.pml:41 - [fa!ho_cmd] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		if (q_full(now.fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fa);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fa, 0, 8, 1);
		if (q_zero(now.fa)) { boq = now.fa; };
		_m = 2; goto P999; /* 0 */
	case 60: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile2.pml:41 - [fa!m_new] (0:0:0 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		if (q_full(now.fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fa);
		sprintf(simtmp, "%d", ((P0 *)_this)->m_new); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fa, 0, ((P0 *)_this)->m_new, 1);
		if (q_zero(now.fa)) { boq = now.fa; };
		_m = 2; goto P999; /* 0 */
	case 61: // STATE 8 - /home/dougct/Spin/Examples/LTL/mobile2.pml:42 - [printf('MSC: HAND-OFF\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		Printf("MSC: HAND-OFF\n");
		_m = 3; goto P999; /* 0 */
	case 62: // STATE 9 - /home/dougct/Spin/Examples/LTL/mobile2.pml:44 - [fp?ho_com] (0:0:0 - 1)
		reached[0][9] = 1;
		if (q_zero(now.fp))
		{	if (boq != now.fp) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.fp) == 0) continue;

		XX=1;
		if (7 != qrecv(now.fp, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fp-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fp, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fp);
			sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.fp))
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
	case 63: // STATE 10 - /home/dougct/Spin/Examples/LTL/mobile2.pml:45 - [printf('MSC: CH_REL\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		Printf("MSC: CH_REL\n");
		_m = 3; goto P999; /* 0 */
	case 64: // STATE 11 - /home/dougct/Spin/Examples/LTL/mobile2.pml:46 - [fa!ch_rel] (0:0:0 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		if (q_full(now.fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fa);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fa, 0, 4, 1);
		if (q_zero(now.fa)) { boq = now.fa; };
		_m = 2; goto P999; /* 0 */
	case 65: // STATE 12 - /home/dougct/Spin/Examples/LTL/mobile2.pml:46 - [fa?m_old] (0:0:1 - 1)
		reached[0][12] = 1;
		if (q_zero(now.fa))
		{	if (boq != now.fa) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.fa) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->m_old;
		;
		((P0 *)_this)->m_old = qrecv(now.fa, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fa);
			sprintf(simtmp, "%d", ((P0 *)_this)->m_old); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.fa))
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
	case 66: // STATE 13 - /home/dougct/Spin/Examples/LTL/mobile2.pml:47 - [l!m_old] (0:0:0 - 1)
		IfNotBlocked
		reached[0][13] = 1;
		if (q_full(now.l))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.l);
		sprintf(simtmp, "%d", ((P0 *)_this)->m_old); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.l, 0, ((P0 *)_this)->m_old, 1);
		if (q_zero(now.l)) { boq = now.l; };
		_m = 2; goto P999; /* 0 */
	case 67: // STATE 14 - /home/dougct/Spin/Examples/LTL/mobile2.pml:48 - [x = fa] (0:0:1 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->x;
		((P0 *)_this)->x = now.fa;
		_m = 3; goto P999; /* 0 */
	case 68: // STATE 15 - /home/dougct/Spin/Examples/LTL/mobile2.pml:48 - [fa = fp] (0:0:1 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		(trpt+1)->bup.oval = now.fa;
		now.fa = now.fp;
		_m = 3; goto P999; /* 0 */
	case 69: // STATE 16 - /home/dougct/Spin/Examples/LTL/mobile2.pml:48 - [fp = x] (0:0:1 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		(trpt+1)->bup.oval = now.fp;
		now.fp = ((P0 *)_this)->x;
		_m = 3; goto P999; /* 0 */
	case 70: // STATE 17 - /home/dougct/Spin/Examples/LTL/mobile2.pml:49 - [fa?ho_fail] (0:0:0 - 1)
		reached[0][17] = 1;
		if (q_zero(now.fa))
		{	if (boq != now.fa) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.fa) == 0) continue;

		XX=1;
		if (5 != qrecv(now.fa, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fa-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fa, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fa);
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.fa))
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
	case 71: // STATE 18 - /home/dougct/Spin/Examples/LTL/mobile2.pml:50 - [printf('MSC: FAIL\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][18] = 1;
		Printf("MSC: FAIL\n");
		_m = 3; goto P999; /* 0 */
	case 72: // STATE 19 - /home/dougct/Spin/Examples/LTL/mobile2.pml:51 - [l!m_new] (0:0:0 - 1)
		IfNotBlocked
		reached[0][19] = 1;
		if (q_full(now.l))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.l);
		sprintf(simtmp, "%d", ((P0 *)_this)->m_new); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.l, 0, ((P0 *)_this)->m_new, 1);
		if (q_zero(now.l)) { boq = now.l; };
		_m = 2; goto P999; /* 0 */
	case 73: // STATE 25 - /home/dougct/Spin/Examples/LTL/mobile2.pml:54 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][25] = 1;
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

