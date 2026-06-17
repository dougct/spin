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
	case 3: // STATE 1 - _spin_nvr.tmp:3 - [(((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red]))&&inp?[red]))] (0:0:0 - 1)
		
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
		reached[10][1] = 1;
		if (!((( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))&&not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 3 - _spin_nvr.tmp:4 - [((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red])))] (0:0:0 - 1)
		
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
		reached[10][3] = 1;
		if (!(( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 5 - _spin_nvr.tmp:5 - [((!(out?[red])&&inp?[red]))] (0:0:0 - 1)
		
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
		reached[10][5] = 1;
		if (!(( !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2))&&not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 7 - _spin_nvr.tmp:6 - [(!(out?[red]))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported7 = 0;
			if (verbose && !reported7)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported7 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported7 = 0;
			if (verbose && !reported7)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported7 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][7] = 1;
		if (!( !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 9 - _spin_nvr.tmp:7 - [(!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress))))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported9 = 0;
			if (verbose && !reported9)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported9 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported9 = 0;
			if (verbose && !reported9)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported9 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][9] = 1;
		if (!( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 16 - _spin_nvr.tmp:12 - [((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported16 = 0;
			if (verbose && !reported16)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported16 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported16 = 0;
			if (verbose && !reported16)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported16 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][16] = 1;
		if (!(( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 21 - _spin_nvr.tmp:16 - [((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported21 = 0;
			if (verbose && !reported21)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported21 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported21 = 0;
			if (verbose && !reported21)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported21 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][21] = 1;
		if (!(( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 23 - _spin_nvr.tmp:17 - [(!(out?[red]))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported23 = 0;
			if (verbose && !reported23)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported23 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported23 = 0;
			if (verbose && !reported23)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported23 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][23] = 1;
		if (!( !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 28 - _spin_nvr.tmp:21 - [(((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red]))&&inp?[red]))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported28 = 0;
			if (verbose && !reported28)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported28 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported28 = 0;
			if (verbose && !reported28)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported28 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][28] = 1;
		if (!((( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))&&not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 30 - _spin_nvr.tmp:22 - [((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported30 = 0;
			if (verbose && !reported30)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported30 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported30 = 0;
			if (verbose && !reported30)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported30 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][30] = 1;
		if (!(( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 32 - _spin_nvr.tmp:23 - [((!(out?[red])&&inp?[red]))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported32 = 0;
			if (verbose && !reported32)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported32 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported32 = 0;
			if (verbose && !reported32)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported32 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][32] = 1;
		if (!(( !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2))&&not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 34 - _spin_nvr.tmp:24 - [(!(out?[red]))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported34 = 0;
			if (verbose && !reported34)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported34 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported34 = 0;
			if (verbose && !reported34)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported34 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][34] = 1;
		if (!( !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 39 - _spin_nvr.tmp:28 - [(((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red]))&&inp?[red]))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported39 = 0;
			if (verbose && !reported39)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported39 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported39 = 0;
			if (verbose && !reported39)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported39 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][39] = 1;
		if (!((( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))&&not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 41 - _spin_nvr.tmp:29 - [((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported41 = 0;
			if (verbose && !reported41)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported41 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported41 = 0;
			if (verbose && !reported41)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported41 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][41] = 1;
		if (!(( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 46 - _spin_nvr.tmp:33 - [(((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red]))&&inp?[red]))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported46 = 0;
			if (verbose && !reported46)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported46 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported46 = 0;
			if (verbose && !reported46)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported46 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][46] = 1;
		if (!((( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))&&not_RV(now.inp) && \
		(q_len(now.inp) > 0 \
		&& qrecv(now.inp, 0, 0, 0) == 2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 48 - _spin_nvr.tmp:34 - [((!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress)))&&!(out?[red])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported48 = 0;
			if (verbose && !reported48)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported48 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported48 = 0;
			if (verbose && !reported48)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported48 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][48] = 1;
		if (!(( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))&& !(not_RV(now.out) && \
		(q_len(now.out) > 0 \
		&& qrecv(now.out, 0, 0, 0) == 2)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 50 - _spin_nvr.tmp:35 - [(!(((BS[a_id]._p==progress)||(BS[p_id]._p==progress))))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported50 = 0;
			if (verbose && !reported50)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported50 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported50 = 0;
			if (verbose && !reported50)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported50 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][50] = 1;
		if (!( !(((((int)((P3 *)Pptr(BASE+((int)now.a_id)))->_p)==13)||(((int)((P3 *)Pptr(BASE+((int)now.p_id)))->_p)==13)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 55 - _spin_nvr.tmp:37 - [-end-] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported55 = 0;
			if (verbose && !reported55)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported55 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported55 = 0;
			if (verbose && !reported55)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported55 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[10][55] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC bot */
	case 21: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:145 - [out?red] (0:0:0 - 1)
		reached[9][1] = 1;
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
	case 22: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile1.pml:145 - [out?white] (0:0:0 - 1)
		reached[9][2] = 1;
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
	case 23: // STATE 3 - /home/dougct/Spin/Examples/LTL/mobile1.pml:145 - [out?blue] (0:0:0 - 1)
		reached[9][3] = 1;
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
	case 24: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile1.pml:147 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[9][7] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC top */
	case 25: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:139 - [inp!red] (0:0:0 - 1)
		IfNotBlocked
		reached[8][1] = 1;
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
	case 26: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile1.pml:139 - [inp!white] (0:0:0 - 1)
		IfNotBlocked
		reached[8][2] = 1;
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
	case 27: // STATE 3 - /home/dougct/Spin/Examples/LTL/mobile1.pml:139 - [inp!blue] (0:0:0 - 1)
		IfNotBlocked
		reached[8][3] = 1;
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
	case 28: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile1.pml:141 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[8][7] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC System */
	case 29: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:131 - [(run P(fa,fp))] (0:0:0 - 1)
		IfNotBlocked
		reached[7][1] = 1;
		if (!(addproc(II, 1, 5, ((P7 *)_this)->fa, ((P7 *)_this)->fp, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 30: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile1.pml:132 - [(run Q(fa))] (0:0:0 - 1)
		IfNotBlocked
		reached[7][2] = 1;
		if (!(addproc(II, 1, 6, ((P7 *)_this)->fa, 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 31: // STATE 4 - /home/dougct/Spin/Examples/LTL/mobile1.pml:134 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[7][4] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC Q */
	case 32: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:121 - [a_id = run BS(fa,m,1)] (0:0:1 - 1)
		IfNotBlocked
		reached[6][1] = 1;
		(trpt+1)->bup.oval = ((int)now.a_id);
		now.a_id = addproc(II, 1, 3, ((P6 *)_this)->fa, ((P6 *)_this)->m, 1);
#ifdef VAR_RANGES
		logval("a_id", ((int)now.a_id));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 33: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile1.pml:122 - [(run MS(m))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][2] = 1;
		if (!(addproc(II, 1, 4, ((P6 *)_this)->m, 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 34: // STATE 4 - /home/dougct/Spin/Examples/LTL/mobile1.pml:124 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[6][4] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC P */
	case 35: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:112 - [(run MSC(fa,fp,m))] (0:0:0 - 1)
		IfNotBlocked
		reached[5][1] = 1;
		if (!(addproc(II, 1, 2, ((P5 *)_this)->fa, ((P5 *)_this)->fp, ((P5 *)_this)->m)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 36: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile1.pml:113 - [p_id = run BS(fp,m,0)] (0:0:1 - 1)
		IfNotBlocked
		reached[5][2] = 1;
		(trpt+1)->bup.oval = ((int)now.p_id);
		now.p_id = addproc(II, 1, 3, ((P5 *)_this)->fp, ((P5 *)_this)->m, 0);
#ifdef VAR_RANGES
		logval("p_id", ((int)now.p_id));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 37: // STATE 4 - /home/dougct/Spin/Examples/LTL/mobile1.pml:115 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[5][4] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC MS */
	case 38: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:99 - [m?data] (0:0:0 - 1)
		reached[4][1] = 1;
		if (q_zero(((P4 *)_this)->m))
		{	if (boq != ((P4 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P4 *)_this)->m) == 0) continue;

		XX=1;
		if (9 != qrecv(((P4 *)_this)->m, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P4 *)_this)->m-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P4 *)_this)->m, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P4 *)_this)->m);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P4 *)_this)->m))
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
	case 39: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile1.pml:99 - [m?v] (0:0:1 - 1)
		reached[4][2] = 1;
		if (q_zero(((P4 *)_this)->m))
		{	if (boq != ((P4 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P4 *)_this)->m) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P4 *)_this)->v;
		;
		((P4 *)_this)->v = qrecv(((P4 *)_this)->m, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("MS:v", ((P4 *)_this)->v);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P4 *)_this)->m);
			sprintf(simtmp, "%d", ((P4 *)_this)->v); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P4 *)_this)->m))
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
	case 40: // STATE 3 - /home/dougct/Spin/Examples/LTL/mobile1.pml:99 - [out!v] (0:0:0 - 1)
		IfNotBlocked
		reached[4][3] = 1;
		if (q_full(now.out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.out);
		sprintf(simtmp, "%d", ((P4 *)_this)->v); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.out, 0, ((P4 *)_this)->v, 1);
		if (q_zero(now.out)) { boq = now.out; };
		_m = 2; goto P999; /* 0 */
	case 41: // STATE 4 - /home/dougct/Spin/Examples/LTL/mobile1.pml:100 - [m?ho_cmd] (0:0:0 - 1)
		reached[4][4] = 1;
		if (q_zero(((P4 *)_this)->m))
		{	if (boq != ((P4 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P4 *)_this)->m) == 0) continue;

		XX=1;
		if (8 != qrecv(((P4 *)_this)->m, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P4 *)_this)->m-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P4 *)_this)->m, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P4 *)_this)->m);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P4 *)_this)->m))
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
	case 42: // STATE 5 - /home/dougct/Spin/Examples/LTL/mobile1.pml:100 - [m?m_new] (0:0:1 - 1)
		reached[4][5] = 1;
		if (q_zero(((P4 *)_this)->m))
		{	if (boq != ((P4 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P4 *)_this)->m) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P4 *)_this)->m_new;
		;
		((P4 *)_this)->m_new = qrecv(((P4 *)_this)->m, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P4 *)_this)->m);
			sprintf(simtmp, "%d", ((P4 *)_this)->m_new); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P4 *)_this)->m))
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
	case 43: // STATE 6 - /home/dougct/Spin/Examples/LTL/mobile1.pml:102 - [m_new!ho_acc] (0:0:0 - 1)
		IfNotBlocked
		reached[4][6] = 1;
		if (q_full(((P4 *)_this)->m_new))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P4 *)_this)->m_new);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P4 *)_this)->m_new, 0, 6, 1);
		if (q_zero(((P4 *)_this)->m_new)) { boq = ((P4 *)_this)->m_new; };
		_m = 2; goto P999; /* 0 */
	case 44: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile1.pml:102 - [m = m_new] (0:0:1 - 1)
		IfNotBlocked
		reached[4][7] = 1;
		(trpt+1)->bup.oval = ((P4 *)_this)->m;
		((P4 *)_this)->m = ((P4 *)_this)->m_new;
		_m = 3; goto P999; /* 0 */
	case 45: // STATE 8 - /home/dougct/Spin/Examples/LTL/mobile1.pml:103 - [m!ho_fail] (0:0:0 - 1)
		IfNotBlocked
		reached[4][8] = 1;
		if (q_full(((P4 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P4 *)_this)->m);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P4 *)_this)->m, 0, 5, 1);
		if (q_zero(((P4 *)_this)->m)) { boq = ((P4 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 46: // STATE 14 - /home/dougct/Spin/Examples/LTL/mobile1.pml:106 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[4][14] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC BS */
	case 47: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:68 - [(how)] (0:0:1 - 1)
		IfNotBlocked
		reached[3][1] = 1;
		if (!(((int)((P3 *)_this)->how)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: how */  (trpt+1)->bup.oval = ((P3 *)_this)->how;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->how = 0;
		_m = 3; goto P999; /* 0 */
	case 48: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile1.pml:73 - [printf('MSC: ACTIVE\\n')] (0:0:0 - 5)
		IfNotBlocked
		reached[3][7] = 1;
		Printf("MSC: ACTIVE\n");
		_m = 3; goto P999; /* 0 */
	case 49: // STATE 8 - /home/dougct/Spin/Examples/LTL/mobile1.pml:75 - [f?data] (0:0:0 - 1)
		reached[3][8] = 1;
		if (q_zero(((P3 *)_this)->f))
		{	if (boq != ((P3 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->f) == 0) continue;

		XX=1;
		if (9 != qrecv(((P3 *)_this)->f, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P3 *)_this)->f-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P3 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->f);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P3 *)_this)->f))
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
	case 50: // STATE 9 - /home/dougct/Spin/Examples/LTL/mobile1.pml:75 - [f?v] (0:0:1 - 1)
		reached[3][9] = 1;
		if (q_zero(((P3 *)_this)->f))
		{	if (boq != ((P3 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->f) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P3 *)_this)->v;
		;
		((P3 *)_this)->v = qrecv(((P3 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->f);
			sprintf(simtmp, "%d", ((P3 *)_this)->v); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P3 *)_this)->f))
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
	case 51: // STATE 10 - /home/dougct/Spin/Examples/LTL/mobile1.pml:75 - [m!data] (0:0:0 - 1)
		IfNotBlocked
		reached[3][10] = 1;
		if (q_full(((P3 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->m);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->m, 0, 9, 1);
		if (q_zero(((P3 *)_this)->m)) { boq = ((P3 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 52: // STATE 11 - /home/dougct/Spin/Examples/LTL/mobile1.pml:75 - [m!v] (0:0:0 - 1)
		IfNotBlocked
		reached[3][11] = 1;
		if (q_full(((P3 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->m);
		sprintf(simtmp, "%d", ((P3 *)_this)->v); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->m, 0, ((P3 *)_this)->v, 1);
		if (q_zero(((P3 *)_this)->m)) { boq = ((P3 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 53: // STATE 12 - /home/dougct/Spin/Examples/LTL/mobile1.pml:76 - [f?ho_cmd] (0:0:0 - 1)
		reached[3][12] = 1;
		if (q_zero(((P3 *)_this)->f))
		{	if (boq != ((P3 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->f) == 0) continue;

		XX=1;
		if (8 != qrecv(((P3 *)_this)->f, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P3 *)_this)->f-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P3 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->f);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P3 *)_this)->f))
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
	case 54: // STATE 13 - /home/dougct/Spin/Examples/LTL/mobile1.pml:77 - [f?v] (0:0:1 - 1)
		reached[3][13] = 1;
		if (q_zero(((P3 *)_this)->f))
		{	if (boq != ((P3 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->f) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P3 *)_this)->v;
		;
		((P3 *)_this)->v = qrecv(((P3 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->f);
			sprintf(simtmp, "%d", ((P3 *)_this)->v); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P3 *)_this)->f))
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
	case 55: // STATE 14 - /home/dougct/Spin/Examples/LTL/mobile1.pml:77 - [m!ho_cmd] (0:0:0 - 1)
		IfNotBlocked
		reached[3][14] = 1;
		if (q_full(((P3 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->m);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->m, 0, 8, 1);
		if (q_zero(((P3 *)_this)->m)) { boq = ((P3 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 56: // STATE 15 - /home/dougct/Spin/Examples/LTL/mobile1.pml:77 - [m!v] (0:0:0 - 1)
		IfNotBlocked
		reached[3][15] = 1;
		if (q_full(((P3 *)_this)->m))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->m);
		sprintf(simtmp, "%d", ((P3 *)_this)->v); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->m, 0, ((P3 *)_this)->v, 1);
		if (q_zero(((P3 *)_this)->m)) { boq = ((P3 *)_this)->m; };
		_m = 2; goto P999; /* 0 */
	case 57: // STATE 16 - /home/dougct/Spin/Examples/LTL/mobile1.pml:79 - [f?ch_rel] (0:0:0 - 1)
		reached[3][16] = 1;
		if (q_zero(((P3 *)_this)->f))
		{	if (boq != ((P3 *)_this)->f) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->f) == 0) continue;

		XX=1;
		if (4 != qrecv(((P3 *)_this)->f, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P3 *)_this)->f-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P3 *)_this)->f, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->f);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P3 *)_this)->f))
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
	case 58: // STATE 17 - /home/dougct/Spin/Examples/LTL/mobile1.pml:80 - [f!m] (0:0:0 - 1)
		IfNotBlocked
		reached[3][17] = 1;
		if (q_full(((P3 *)_this)->f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->f);
		sprintf(simtmp, "%d", ((P3 *)_this)->m); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->f, 0, ((P3 *)_this)->m, 1);
		if (q_zero(((P3 *)_this)->f)) { boq = ((P3 *)_this)->f; };
		_m = 2; goto P999; /* 0 */
	case 59: // STATE 19 - /home/dougct/Spin/Examples/LTL/mobile1.pml:82 - [m?ho_fail] (0:0:0 - 1)
		reached[3][19] = 1;
		if (q_zero(((P3 *)_this)->m))
		{	if (boq != ((P3 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->m) == 0) continue;

		XX=1;
		if (5 != qrecv(((P3 *)_this)->m, 0, 0, 0)) continue;
		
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
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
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
	case 60: // STATE 20 - /home/dougct/Spin/Examples/LTL/mobile1.pml:83 - [printf('MSC: FAILURE\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[3][20] = 1;
		Printf("MSC: FAILURE\n");
		_m = 3; goto P999; /* 0 */
	case 61: // STATE 21 - /home/dougct/Spin/Examples/LTL/mobile1.pml:84 - [f!ho_fail] (0:0:0 - 1)
		IfNotBlocked
		reached[3][21] = 1;
		if (q_full(((P3 *)_this)->f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->f);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->f, 0, 5, 1);
		if (q_zero(((P3 *)_this)->f)) { boq = ((P3 *)_this)->f; };
		_m = 2; goto P999; /* 0 */
	case 62: // STATE 27 - /home/dougct/Spin/Examples/LTL/mobile1.pml:89 - [printf('MSC: PASSIVE\\n')] (0:0:0 - 5)
		IfNotBlocked
		reached[3][27] = 1;
		Printf("MSC: PASSIVE\n");
		_m = 3; goto P999; /* 0 */
	case 63: // STATE 28 - /home/dougct/Spin/Examples/LTL/mobile1.pml:90 - [m?ho_acc] (0:0:0 - 1)
		reached[3][28] = 1;
		if (q_zero(((P3 *)_this)->m))
		{	if (boq != ((P3 *)_this)->m) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P3 *)_this)->m) == 0) continue;

		XX=1;
		if (6 != qrecv(((P3 *)_this)->m, 0, 0, 0)) continue;
		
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
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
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
	case 64: // STATE 29 - /home/dougct/Spin/Examples/LTL/mobile1.pml:90 - [f!ho_com] (0:0:0 - 1)
		IfNotBlocked
		reached[3][29] = 1;
		if (q_full(((P3 *)_this)->f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->f);
		sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->f, 0, 7, 1);
		if (q_zero(((P3 *)_this)->f)) { boq = ((P3 *)_this)->f; };
		_m = 2; goto P999; /* 0 */

		 /* PROC MSC */
	case 65: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:59 - [(run HC(l,m))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		if (!(addproc(II, 1, 1, ((P2 *)_this)->l, ((P2 *)_this)->m, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 66: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile1.pml:60 - [(run CC(fa,fp,l))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (!(addproc(II, 1, 0, ((P2 *)_this)->fa, ((P2 *)_this)->fp, ((P2 *)_this)->l)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 67: // STATE 4 - /home/dougct/Spin/Examples/LTL/mobile1.pml:62 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][4] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC HC */
	case 68: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:51 - [l!m] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (q_full(((P1 *)_this)->l))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->l);
		sprintf(simtmp, "%d", ((P1 *)_this)->m); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->l, 0, ((P1 *)_this)->m, 1);
		if (q_zero(((P1 *)_this)->l)) { boq = ((P1 *)_this)->l; };
		_m = 2; goto P999; /* 0 */
	case 69: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile1.pml:51 - [l?m] (0:0:1 - 1)
		reached[1][2] = 1;
		if (q_zero(((P1 *)_this)->l))
		{	if (boq != ((P1 *)_this)->l) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P1 *)_this)->l) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P1 *)_this)->m;
		;
		((P1 *)_this)->m = qrecv(((P1 *)_this)->l, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->l);
			sprintf(simtmp, "%d", ((P1 *)_this)->m); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P1 *)_this)->l))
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
	case 70: // STATE 6 - /home/dougct/Spin/Examples/LTL/mobile1.pml:53 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][6] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC CC */
	case 71: // STATE 1 - /home/dougct/Spin/Examples/LTL/mobile1.pml:29 - [inp?v] (0:0:1 - 1)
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
	case 72: // STATE 2 - /home/dougct/Spin/Examples/LTL/mobile1.pml:30 - [printf('MSC: DATA\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		Printf("MSC: DATA\n");
		_m = 3; goto P999; /* 0 */
	case 73: // STATE 3 - /home/dougct/Spin/Examples/LTL/mobile1.pml:31 - [fa!data] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (q_full(((P0 *)_this)->fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->fa);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->fa, 0, 9, 1);
		if (q_zero(((P0 *)_this)->fa)) { boq = ((P0 *)_this)->fa; };
		_m = 2; goto P999; /* 0 */
	case 74: // STATE 4 - /home/dougct/Spin/Examples/LTL/mobile1.pml:31 - [fa!v] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (q_full(((P0 *)_this)->fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->fa);
		sprintf(simtmp, "%d", ((P0 *)_this)->v); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->fa, 0, ((P0 *)_this)->v, 1);
		if (q_zero(((P0 *)_this)->fa)) { boq = ((P0 *)_this)->fa; };
		_m = 2; goto P999; /* 0 */
	case 75: // STATE 5 - /home/dougct/Spin/Examples/LTL/mobile1.pml:32 - [l?m_new] (0:0:1 - 1)
		reached[0][5] = 1;
		if (q_zero(((P0 *)_this)->l))
		{	if (boq != ((P0 *)_this)->l) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P0 *)_this)->l) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->m_new;
		;
		((P0 *)_this)->m_new = qrecv(((P0 *)_this)->l, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->l);
			sprintf(simtmp, "%d", ((P0 *)_this)->m_new); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P0 *)_this)->l))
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
	case 76: // STATE 6 - /home/dougct/Spin/Examples/LTL/mobile1.pml:33 - [fa!ho_cmd] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		if (q_full(((P0 *)_this)->fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->fa);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->fa, 0, 8, 1);
		if (q_zero(((P0 *)_this)->fa)) { boq = ((P0 *)_this)->fa; };
		_m = 2; goto P999; /* 0 */
	case 77: // STATE 7 - /home/dougct/Spin/Examples/LTL/mobile1.pml:33 - [fa!m_new] (0:0:0 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		if (q_full(((P0 *)_this)->fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->fa);
		sprintf(simtmp, "%d", ((P0 *)_this)->m_new); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->fa, 0, ((P0 *)_this)->m_new, 1);
		if (q_zero(((P0 *)_this)->fa)) { boq = ((P0 *)_this)->fa; };
		_m = 2; goto P999; /* 0 */
	case 78: // STATE 8 - /home/dougct/Spin/Examples/LTL/mobile1.pml:34 - [printf('MSC: HAND-OFF\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		Printf("MSC: HAND-OFF\n");
		_m = 3; goto P999; /* 0 */
	case 79: // STATE 9 - /home/dougct/Spin/Examples/LTL/mobile1.pml:36 - [fp?ho_com] (0:0:0 - 1)
		reached[0][9] = 1;
		if (q_zero(((P0 *)_this)->fp))
		{	if (boq != ((P0 *)_this)->fp) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P0 *)_this)->fp) == 0) continue;

		XX=1;
		if (7 != qrecv(((P0 *)_this)->fp, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P0 *)_this)->fp-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P0 *)_this)->fp, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->fp);
			sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P0 *)_this)->fp))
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
	case 80: // STATE 10 - /home/dougct/Spin/Examples/LTL/mobile1.pml:37 - [printf('MSC: CH_REL\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		Printf("MSC: CH_REL\n");
		_m = 3; goto P999; /* 0 */
	case 81: // STATE 11 - /home/dougct/Spin/Examples/LTL/mobile1.pml:38 - [fa!ch_rel] (0:0:0 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		if (q_full(((P0 *)_this)->fa))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->fa);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->fa, 0, 4, 1);
		if (q_zero(((P0 *)_this)->fa)) { boq = ((P0 *)_this)->fa; };
		_m = 2; goto P999; /* 0 */
	case 82: // STATE 12 - /home/dougct/Spin/Examples/LTL/mobile1.pml:38 - [fa?m_old] (0:0:1 - 1)
		reached[0][12] = 1;
		if (q_zero(((P0 *)_this)->fa))
		{	if (boq != ((P0 *)_this)->fa) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P0 *)_this)->fa) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->m_old;
		;
		((P0 *)_this)->m_old = qrecv(((P0 *)_this)->fa, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->fa);
			sprintf(simtmp, "%d", ((P0 *)_this)->m_old); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P0 *)_this)->fa))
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
	case 83: // STATE 13 - /home/dougct/Spin/Examples/LTL/mobile1.pml:39 - [l!m_old] (0:0:0 - 1)
		IfNotBlocked
		reached[0][13] = 1;
		if (q_full(((P0 *)_this)->l))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->l);
		sprintf(simtmp, "%d", ((P0 *)_this)->m_old); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->l, 0, ((P0 *)_this)->m_old, 1);
		if (q_zero(((P0 *)_this)->l)) { boq = ((P0 *)_this)->l; };
		_m = 2; goto P999; /* 0 */
	case 84: // STATE 14 - /home/dougct/Spin/Examples/LTL/mobile1.pml:40 - [x = fa] (0:22:3 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->x;
		((P0 *)_this)->x = ((P0 *)_this)->fa;
		/* merge: fa = fp(22, 15, 22) */
		reached[0][15] = 1;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->fa;
		((P0 *)_this)->fa = ((P0 *)_this)->fp;
		/* merge: fp = x(22, 16, 22) */
		reached[0][16] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->fp;
		((P0 *)_this)->fp = ((P0 *)_this)->x;
		/* merge: .(goto)(0, 21, 22) */
		reached[0][21] = 1;
		;
		/* merge: .(goto)(0, 23, 22) */
		reached[0][23] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 85: // STATE 17 - /home/dougct/Spin/Examples/LTL/mobile1.pml:41 - [fa?ho_fail] (0:0:0 - 1)
		reached[0][17] = 1;
		if (q_zero(((P0 *)_this)->fa))
		{	if (boq != ((P0 *)_this)->fa) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P0 *)_this)->fa) == 0) continue;

		XX=1;
		if (5 != qrecv(((P0 *)_this)->fa, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P0 *)_this)->fa-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P0 *)_this)->fa, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->fa);
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P0 *)_this)->fa))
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
	case 86: // STATE 18 - /home/dougct/Spin/Examples/LTL/mobile1.pml:42 - [printf('MSC: FAIL\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][18] = 1;
		Printf("MSC: FAIL\n");
		_m = 3; goto P999; /* 0 */
	case 87: // STATE 19 - /home/dougct/Spin/Examples/LTL/mobile1.pml:43 - [l!m_new] (0:0:0 - 1)
		IfNotBlocked
		reached[0][19] = 1;
		if (q_full(((P0 *)_this)->l))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->l);
		sprintf(simtmp, "%d", ((P0 *)_this)->m_new); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->l, 0, ((P0 *)_this)->m_new, 1);
		if (q_zero(((P0 *)_this)->l)) { boq = ((P0 *)_this)->l; };
		_m = 2; goto P999; /* 0 */
	case 88: // STATE 25 - /home/dougct/Spin/Examples/LTL/mobile1.pml:46 - [-end-] (0:0:0 - 1)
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

