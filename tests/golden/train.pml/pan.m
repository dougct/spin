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

		 /* CLAIM c8 */
	case 3: // STATE 1 - _spin_nvr.tmp:75 - [((!((train[0]._p==Crossed))&&(train[0]._p==Approaching)))] (0:0:0 - 1)
		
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
		if (!(( !((((int)((P0 *)Pptr(BASE+0))->_p)==10))&&(((int)((P0 *)Pptr(BASE+0))->_p)==6))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 6 - _spin_nvr.tmp:77 - [-end-] (0:0:0 - 1)
		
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
		reached[10][6] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM c7 */
	case 5: // STATE 1 - _spin_nvr.tmp:65 - [(!((!(((gate._p==Add1)||(gate._p==Add2)))||(len(list)<4))))] (6:0:0 - 1)
		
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
		reached[9][1] = 1;
		if (!( !(( !(((((int)((P1 *)Pptr(f_pid(1)))->_p)==3)||(((int)((P1 *)Pptr(f_pid(1)))->_p)==10)))||(q_len(now.list)<4)))))
			continue;
		/* merge: assert(!(!((!(((gate._p==Add1)||(gate._p==Add2)))||(len(list)<4)))))(0, 2, 6) */
		reached[9][2] = 1;
		spin_assert( !( !(( !(((((int)((P1 *)Pptr(f_pid(1)))->_p)==3)||(((int)((P1 *)Pptr(f_pid(1)))->_p)==10)))||(q_len(now.list)<4)))), " !( !(( !(((gate._p==Add1)||(gate._p==Add2)))||(q_len(list)<4))))", II, tt, t);
		/* merge: .(goto)(0, 7, 6) */
		reached[9][7] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 6: // STATE 10 - _spin_nvr.tmp:70 - [-end-] (0:0:0 - 1)
		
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
		reached[9][10] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM c6 */
	case 7: // STATE 1 - _spin_nvr.tmp:56 - [(!((len(list)<4)))] (6:0:0 - 1)
		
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
		reached[8][1] = 1;
		if (!( !((q_len(now.list)<4))))
			continue;
		/* merge: assert(!(!((len(list)<4))))(0, 2, 6) */
		reached[8][2] = 1;
		spin_assert( !( !((q_len(now.list)<4))), " !( !((q_len(list)<4)))", II, tt, t);
		/* merge: .(goto)(0, 7, 6) */
		reached[8][7] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 8: // STATE 10 - _spin_nvr.tmp:61 - [-end-] (0:0:0 - 1)
		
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
		reached[8][10] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM c5 */
	case 9: // STATE 1 - _spin_nvr.tmp:47 - [(!((((((train[0]._p==Crossed)+(train[1]._p==Crossed))+(train[2]._p==Crossed))+(train[3]._p==Crossed))<=1)))] (6:0:0 - 1)
		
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
		reached[7][1] = 1;
		if (!( !((((((((int)((P0 *)Pptr(BASE+0))->_p)==10)+(((int)((P0 *)Pptr(BASE+1))->_p)==10))+(((int)((P0 *)Pptr(BASE+2))->_p)==10))+(((int)((P0 *)Pptr(BASE+3))->_p)==10))<=1))))
			continue;
		/* merge: assert(!(!((((((train[0]._p==Crossed)+(train[1]._p==Crossed))+(train[2]._p==Crossed))+(train[3]._p==Crossed))<=1))))(0, 2, 6) */
		reached[7][2] = 1;
		spin_assert( !( !((((((((int)((P0 *)Pptr(BASE+0))->_p)==10)+(((int)((P0 *)Pptr(BASE+1))->_p)==10))+(((int)((P0 *)Pptr(BASE+2))->_p)==10))+(((int)((P0 *)Pptr(BASE+3))->_p)==10))<=1))), " !( !((((((train[0]._p==Crossed)+(train[1]._p==Crossed))+(train[2]._p==Crossed))+(train[3]._p==Crossed))<=1)))", II, tt, t);
		/* merge: .(goto)(0, 7, 6) */
		reached[7][7] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 10: // STATE 10 - _spin_nvr.tmp:52 - [-end-] (0:0:0 - 1)
		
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
		reached[7][10] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM c4 */
	case 11: // STATE 1 - _spin_nvr.tmp:36 - [(!(((((train[0]._p==Crossed)&&(train[1]._p==Stopped))&&(train[2]._p==Stopped))&&(train[3]._p==Stopped))))] (0:0:0 - 1)
		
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
		if (!( !(((((((int)((P0 *)Pptr(BASE+0))->_p)==10)&&(((int)((P0 *)Pptr(BASE+1))->_p)==8))&&(((int)((P0 *)Pptr(BASE+2))->_p)==8))&&(((int)((P0 *)Pptr(BASE+3))->_p)==8)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 8 - _spin_nvr.tmp:41 - [(!(((((train[0]._p==Crossed)&&(train[1]._p==Stopped))&&(train[2]._p==Stopped))&&(train[3]._p==Stopped))))] (0:0:0 - 1)
		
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
		reached[6][8] = 1;
		if (!( !(((((((int)((P0 *)Pptr(BASE+0))->_p)==10)&&(((int)((P0 *)Pptr(BASE+1))->_p)==8))&&(((int)((P0 *)Pptr(BASE+2))->_p)==8))&&(((int)((P0 *)Pptr(BASE+3))->_p)==8)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 13 - _spin_nvr.tmp:43 - [-end-] (0:0:0 - 1)
		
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
		reached[6][13] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM c3 */
	case 14: // STATE 1 - _spin_nvr.tmp:25 - [(!(((train[0]._p==Crossed)&&(train[1]._p==Stopped))))] (0:0:0 - 1)
		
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
		reached[5][1] = 1;
		if (!( !(((((int)((P0 *)Pptr(BASE+0))->_p)==10)&&(((int)((P0 *)Pptr(BASE+1))->_p)==8)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 8 - _spin_nvr.tmp:30 - [(!(((train[0]._p==Crossed)&&(train[1]._p==Stopped))))] (0:0:0 - 1)
		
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
		reached[5][8] = 1;
		if (!( !(((((int)((P0 *)Pptr(BASE+0))->_p)==10)&&(((int)((P0 *)Pptr(BASE+1))->_p)==8)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 13 - _spin_nvr.tmp:32 - [-end-] (0:0:0 - 1)
		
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
		reached[5][13] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM c2 */
	case 17: // STATE 1 - _spin_nvr.tmp:14 - [(!((train[0]._p==Crossed)))] (0:0:0 - 1)
		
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
		reached[4][1] = 1;
		if (!( !((((int)((P0 *)Pptr(BASE+0))->_p)==10))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 8 - _spin_nvr.tmp:19 - [(!((train[0]._p==Crossed)))] (0:0:0 - 1)
		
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
		reached[4][8] = 1;
		if (!( !((((int)((P0 *)Pptr(BASE+0))->_p)==10))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 13 - _spin_nvr.tmp:21 - [-end-] (0:0:0 - 1)
		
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
		reached[4][13] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM c1 */
	case 20: // STATE 1 - _spin_nvr.tmp:3 - [(!((gate._p==Occupied)))] (0:0:0 - 1)
		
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
		if (!( !((((int)((P1 *)Pptr(f_pid(1)))->_p)==14))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 21: // STATE 8 - _spin_nvr.tmp:8 - [(!((gate._p==Occupied)))] (0:0:0 - 1)
		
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
		reached[3][8] = 1;
		if (!( !((((int)((P1 *)Pptr(f_pid(1)))->_p)==14))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 22: // STATE 13 - _spin_nvr.tmp:10 - [-end-] (0:0:0 - 1)
		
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
		reached[3][13] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC queue */
	case 23: // STATE 1 - /home/dougct/Spin/Examples/LTL/train.pml:60 - [(nempty(list))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		if (!((q_len(now.list)>0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 24: // STATE 2 - /home/dougct/Spin/Examples/LTL/train.pml:61 - [list?<who>] (0:0:2 - 1)
		reached[2][2] = 1;
		if (q_zero(now.list))
		{	uerror("polling rv chan");
			continue;
		}
		IfNotBlocked
		if (q_len(now.list) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P2 *)_this)->who);
		;
		((P2 *)_this)->who = qrecv(now.list, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("queue:who", ((int)((P2 *)_this)->who));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.list);
			sprintf(simtmp, "%d", ((int)((P2 *)_this)->who)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.list))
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
	case 25: // STATE 3 - /home/dougct/Spin/Examples/LTL/train.pml:62 - [qg!Notempty,who] (0:0:0 - 1)
		IfNotBlocked
		reached[2][3] = 1;
		if (q_full(now.qg))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.qg);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P2 *)_this)->who)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.qg, 0, 4, ((int)((P2 *)_this)->who), 2);
		if (q_zero(now.qg)) { boq = now.qg; };
		_m = 2; goto P999; /* 0 */
	case 26: // STATE 4 - /home/dougct/Spin/Examples/LTL/train.pml:63 - [(empty(list))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][4] = 1;
		if (!((q_len(now.list)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 27: // STATE 5 - /home/dougct/Spin/Examples/LTL/train.pml:64 - [qg!Empty,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][5] = 1;
		if (q_full(now.qg))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.qg);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.qg, 0, 5, 0, 2);
		if (q_zero(now.qg)) { boq = now.qg; };
		_m = 2; goto P999; /* 0 */
	case 28: // STATE 8 - /home/dougct/Spin/Examples/LTL/train.pml:67 - [q?add,who] (0:0:1 - 1)
		reached[2][8] = 1;
		if (q_zero(now.q))
		{	if (boq != now.q) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.q) == 0) continue;

		XX=1;
		if (3 != qrecv(now.q, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->who);
		;
		((P2 *)_this)->who = qrecv(now.q, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("queue:who", ((int)((P2 *)_this)->who));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.q);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P2 *)_this)->who)); strcat(simvals, simtmp);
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
	case 29: // STATE 9 - /home/dougct/Spin/Examples/LTL/train.pml:68 - [list!who] (0:0:0 - 1)
		IfNotBlocked
		reached[2][9] = 1;
		if (q_full(now.list))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.list);
		sprintf(simtmp, "%d", ((int)((P2 *)_this)->who)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.list, 0, ((int)((P2 *)_this)->who), 0, 1);
		if (q_zero(now.list)) { boq = now.list; };
		_m = 2; goto P999; /* 0 */
	case 30: // STATE 10 - /home/dougct/Spin/Examples/LTL/train.pml:69 - [q?rem,who] (0:0:1 - 1)
		reached[2][10] = 1;
		if (q_zero(now.q))
		{	if (boq != now.q) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.q) == 0) continue;

		XX=1;
		if (2 != qrecv(now.q, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->who);
		;
		((P2 *)_this)->who = qrecv(now.q, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("queue:who", ((int)((P2 *)_this)->who));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.q);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P2 *)_this)->who)); strcat(simvals, simtmp);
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
	case 31: // STATE 11 - /home/dougct/Spin/Examples/LTL/train.pml:70 - [list?x] (0:0:1 - 1)
		reached[2][11] = 1;
		if (q_zero(now.list))
		{	if (boq != now.list) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.list) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->x);
		;
		((P2 *)_this)->x = qrecv(now.list, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("queue:x", ((int)((P2 *)_this)->x));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.list);
			sprintf(simtmp, "%d", ((int)((P2 *)_this)->x)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.list))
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
	case 32: // STATE 12 - /home/dougct/Spin/Examples/LTL/train.pml:71 - [assert((x==who))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][12] = 1;
		spin_assert((((int)((P2 *)_this)->x)==((int)((P2 *)_this)->who)), "(x==who)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 33: // STATE 17 - /home/dougct/Spin/Examples/LTL/train.pml:74 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][17] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC gate */
	case 34: // STATE 1 - /home/dougct/Spin/Examples/LTL/train.pml:37 - [qg?Empty,_] (0:0:1 - 1)
		reached[1][1] = 1;
		if (q_zero(now.qg))
		{	if (boq != now.qg) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.qg) == 0) continue;

		XX=1;
		if (5 != qrecv(now.qg, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = qrecv(now.qg, XX-1, 1, 0);
		;
		qrecv(now.qg, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.qg);
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.qg))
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
	case 35: // STATE 2 - /home/dougct/Spin/Examples/LTL/train.pml:38 - [g?appr,who] (0:0:1 - 1)
		reached[1][2] = 1;
		if (q_zero(now.g))
		{	if (boq != now.g) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.g) == 0) continue;

		XX=1;
		if (9 != qrecv(now.g, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->who);
		;
		((P1 *)_this)->who = qrecv(now.g, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("gate:who", ((int)((P1 *)_this)->who));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.g);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->who)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.g))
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
	case 36: // STATE 3 - /home/dougct/Spin/Examples/LTL/train.pml:39 - [q!add,who] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (q_full(now.q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.q);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->who)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.q, 0, 3, ((int)((P1 *)_this)->who), 2);
		if (q_zero(now.q)) { boq = now.q; };
		_m = 2; goto P999; /* 0 */
	case 37: // STATE 4 - /home/dougct/Spin/Examples/LTL/train.pml:40 - [qg?Notempty,who] (0:0:1 - 1)
		reached[1][4] = 1;
		if (q_zero(now.qg))
		{	if (boq != now.qg) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.qg) == 0) continue;

		XX=1;
		if (4 != qrecv(now.qg, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->who);
		;
		((P1 *)_this)->who = qrecv(now.qg, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("gate:who", ((int)((P1 *)_this)->who));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.qg);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->who)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.qg))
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
	case 38: // STATE 7 - /home/dougct/Spin/Examples/LTL/train.pml:42 - [t[who]!go] (0:0:0 - 3)
		IfNotBlocked
		reached[1][7] = 1;
		if (q_full(now.t[ Index(((int)((P1 *)_this)->who), 4) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.t[ Index(((int)((P1 *)_this)->who), 4) ]);
		sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.t[ Index(((int)((P1 *)_this)->who), 4) ], 0, 7, 0, 1);
		if (q_zero(now.t[ Index(((int)((P1 *)_this)->who), 4) ])) { boq = now.t[ Index(((int)((P1 *)_this)->who), 4) ]; };
		_m = 2; goto P999; /* 0 */
	case 39: // STATE 8 - /home/dougct/Spin/Examples/LTL/train.pml:45 - [g?appr,who] (0:0:1 - 1)
		reached[1][8] = 1;
		if (q_zero(now.g))
		{	if (boq != now.g) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.g) == 0) continue;

		XX=1;
		if (9 != qrecv(now.g, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->who);
		;
		((P1 *)_this)->who = qrecv(now.g, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("gate:who", ((int)((P1 *)_this)->who));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.g);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->who)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.g))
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
	case 40: // STATE 9 - /home/dougct/Spin/Examples/LTL/train.pml:46 - [t[who]!stop] (0:0:0 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		if (q_full(now.t[ Index(((int)((P1 *)_this)->who), 4) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.t[ Index(((int)((P1 *)_this)->who), 4) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.t[ Index(((int)((P1 *)_this)->who), 4) ], 0, 6, 0, 1);
		if (q_zero(now.t[ Index(((int)((P1 *)_this)->who), 4) ])) { boq = now.t[ Index(((int)((P1 *)_this)->who), 4) ]; };
		_m = 2; goto P999; /* 0 */
	case 41: // STATE 10 - /home/dougct/Spin/Examples/LTL/train.pml:47 - [q!add,who] (0:0:0 - 1)
		IfNotBlocked
		reached[1][10] = 1;
		if (q_full(now.q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.q);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->who)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.q, 0, 3, ((int)((P1 *)_this)->who), 2);
		if (q_zero(now.q)) { boq = now.q; };
		_m = 2; goto P999; /* 0 */
	case 42: // STATE 11 - /home/dougct/Spin/Examples/LTL/train.pml:48 - [g?leave,who] (0:0:1 - 1)
		reached[1][11] = 1;
		if (q_zero(now.g))
		{	if (boq != now.g) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.g) == 0) continue;

		XX=1;
		if (8 != qrecv(now.g, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->who);
		;
		((P1 *)_this)->who = qrecv(now.g, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("gate:who", ((int)((P1 *)_this)->who));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.g);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->who)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.g))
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
	case 43: // STATE 12 - /home/dougct/Spin/Examples/LTL/train.pml:49 - [q!rem,who] (0:0:0 - 1)
		IfNotBlocked
		reached[1][12] = 1;
		if (q_full(now.q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.q);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->who)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.q, 0, 2, ((int)((P1 *)_this)->who), 2);
		if (q_zero(now.q)) { boq = now.q; };
		_m = 2; goto P999; /* 0 */
	case 44: // STATE 17 - /home/dougct/Spin/Examples/LTL/train.pml:52 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][17] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC train */
	case 45: // STATE 1 - /home/dougct/Spin/Examples/LTL/train.pml:19 - [assert(((_pid>=0)&&(_pid<4)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		spin_assert(((((int)((P0 *)_this)->_pid)>=0)&&(((int)((P0 *)_this)->_pid)<4)), "((_pid>=0)&&(_pid<4))", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 46: // STATE 2 - /home/dougct/Spin/Examples/LTL/train.pml:21 - [g!appr,_pid] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (q_full(now.g))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.g);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->_pid)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.g, 0, 9, ((int)((P0 *)_this)->_pid), 2);
		if (q_zero(now.g)) { boq = now.g; };
		_m = 2; goto P999; /* 0 */
	case 47: // STATE 3 - /home/dougct/Spin/Examples/LTL/train.pml:23 - [t[_pid]?go] (0:0:0 - 1)
		reached[0][3] = 1;
		if (q_zero(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]))
		{	if (boq != now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]) == 0) continue;

		XX=1;
		if (7 != qrecv(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]);
			sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]))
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
	case 48: // STATE 5 - /home/dougct/Spin/Examples/LTL/train.pml:25 - [t[_pid]?stop] (0:0:0 - 1)
		reached[0][5] = 1;
		if (q_zero(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]))
		{	if (boq != now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]) == 0) continue;

		XX=1;
		if (6 != qrecv(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]);
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]))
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
	case 49: // STATE 8 - /home/dougct/Spin/Examples/LTL/train.pml:27 - [t[_pid]?go] (0:0:0 - 2)
		reached[0][8] = 1;
		if (q_zero(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]))
		{	if (boq != now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]) == 0) continue;

		XX=1;
		if (7 != qrecv(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]);
			sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.t[ Index(((int)((P0 *)_this)->_pid), 4) ]))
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
	case 50: // STATE 10 - /home/dougct/Spin/Examples/LTL/train.pml:29 - [g!leave,_pid] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		if (q_full(now.g))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.g);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->_pid)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.g, 0, 8, ((int)((P0 *)_this)->_pid), 2);
		if (q_zero(now.g)) { boq = now.g; };
		_m = 2; goto P999; /* 0 */
	case 51: // STATE 14 - /home/dougct/Spin/Examples/LTL/train.pml:31 - [-end-] (0:0:0 - 1)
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

