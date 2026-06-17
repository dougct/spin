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

		 /* CLAIM p3 */
	case 3: // STATE 1 - _spin_nvr.tmp:37 - [((nr_leaders==0))] (0:0:0 - 1)
		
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
		if (!((((int)now.nr_leaders)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 6 - _spin_nvr.tmp:39 - [-end-] (0:0:0 - 1)
		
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
		reached[5][6] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM p2 */
	case 5: // STATE 1 - _spin_nvr.tmp:21 - [(!((nr_leaders==1)))] (0:0:0 - 1)
		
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
		if (!( !((((int)now.nr_leaders)==1))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 3 - _spin_nvr.tmp:22 - [((!((nr_leaders==0))&&!((nr_leaders==1))))] (8:0:0 - 1)
		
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
		reached[4][3] = 1;
		if (!(( !((((int)now.nr_leaders)==0))&& !((((int)now.nr_leaders)==1)))))
			continue;
		/* merge: assert(!((!((nr_leaders==0))&&!((nr_leaders==1)))))(0, 4, 8) */
		reached[4][4] = 1;
		spin_assert( !(( !((((int)now.nr_leaders)==0))&& !((((int)now.nr_leaders)==1)))), " !(( !((nr_leaders==0))&& !((nr_leaders==1))))", II, tt, t);
		/* merge: .(goto)(0, 9, 8) */
		reached[4][9] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 7: // STATE 11 - _spin_nvr.tmp:27 - [(!((nr_leaders==1)))] (0:0:0 - 1)
		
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
		reached[4][11] = 1;
		if (!( !((((int)now.nr_leaders)==1))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 13 - _spin_nvr.tmp:28 - [((!((nr_leaders==0))&&!((nr_leaders==1))))] (16:0:0 - 1)
		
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
		if (!(( !((((int)now.nr_leaders)==0))&& !((((int)now.nr_leaders)==1)))))
			continue;
		/* merge: assert(!((!((nr_leaders==0))&&!((nr_leaders==1)))))(0, 14, 16) */
		reached[4][14] = 1;
		spin_assert( !(( !((((int)now.nr_leaders)==0))&& !((((int)now.nr_leaders)==1)))), " !(( !((nr_leaders==0))&& !((nr_leaders==1))))", II, tt, t);
		/* merge: .(goto)(0, 17, 16) */
		reached[4][17] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 9: // STATE 20 - _spin_nvr.tmp:32 - [-end-] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported20 = 0;
			if (verbose && !reported20)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported20 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported20 = 0;
			if (verbose && !reported20)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported20 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[4][20] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM p1 */
	case 10: // STATE 1 - _spin_nvr.tmp:10 - [(!((nr_leaders==1)))] (0:0:0 - 1)
		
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
		if (!( !((((int)now.nr_leaders)==1))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 13 - _spin_nvr.tmp:17 - [-end-] (0:0:0 - 1)
		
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

		 /* CLAIM p0 */
	case 12: // STATE 1 - _spin_nvr.tmp:4 - [(!((nr_leaders>0)))] (0:0:0 - 1)
		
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
		if (!( !((((int)now.nr_leaders)>0))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 6 - _spin_nvr.tmp:6 - [-end-] (0:0:0 - 1)
		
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
		reached[2][6] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC :init: */
	case 14: // STATE 1 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:105 - [I = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		(trpt+1)->bup.oval = ((int)now.I);
		now.I = 1;
#ifdef VAR_RANGES
		logval("I", ((int)now.I));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 2 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:107 - [((I<=5))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!((((int)now.I)<=5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 3 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:109 - [(((Ini[0]==0)&&(5>=1)))] (20:0:2 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (!(((((int)((P1 *)_this)->Ini[0])==0)&&(5>=1))))
			continue;
		/* merge: Ini[0] = I(20, 4, 20) */
		reached[1][4] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->Ini[0]);
		((P1 *)_this)->Ini[0] = ((int)now.I);
#ifdef VAR_RANGES
		logval(":init::Ini[0]", ((int)((P1 *)_this)->Ini[0]));
#endif
		;
		/* merge: .(goto)(20, 16, 20) */
		reached[1][16] = 1;
		;
		/* merge: I = (I+1)(20, 17, 20) */
		reached[1][17] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.I);
		now.I = (((int)now.I)+1);
#ifdef VAR_RANGES
		logval("I", ((int)now.I));
#endif
		;
		/* merge: .(goto)(0, 21, 20) */
		reached[1][21] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 17: // STATE 5 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:110 - [(((Ini[1]==0)&&(5>=2)))] (20:0:2 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		if (!(((((int)((P1 *)_this)->Ini[1])==0)&&(5>=2))))
			continue;
		/* merge: Ini[1] = I(20, 6, 20) */
		reached[1][6] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->Ini[1]);
		((P1 *)_this)->Ini[1] = ((int)now.I);
#ifdef VAR_RANGES
		logval(":init::Ini[1]", ((int)((P1 *)_this)->Ini[1]));
#endif
		;
		/* merge: .(goto)(20, 16, 20) */
		reached[1][16] = 1;
		;
		/* merge: I = (I+1)(20, 17, 20) */
		reached[1][17] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.I);
		now.I = (((int)now.I)+1);
#ifdef VAR_RANGES
		logval("I", ((int)now.I));
#endif
		;
		/* merge: .(goto)(0, 21, 20) */
		reached[1][21] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 18: // STATE 7 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:111 - [(((Ini[2]==0)&&(5>=3)))] (20:0:2 - 1)
		IfNotBlocked
		reached[1][7] = 1;
		if (!(((((int)((P1 *)_this)->Ini[2])==0)&&(5>=3))))
			continue;
		/* merge: Ini[2] = I(20, 8, 20) */
		reached[1][8] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->Ini[2]);
		((P1 *)_this)->Ini[2] = ((int)now.I);
#ifdef VAR_RANGES
		logval(":init::Ini[2]", ((int)((P1 *)_this)->Ini[2]));
#endif
		;
		/* merge: .(goto)(20, 16, 20) */
		reached[1][16] = 1;
		;
		/* merge: I = (I+1)(20, 17, 20) */
		reached[1][17] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.I);
		now.I = (((int)now.I)+1);
#ifdef VAR_RANGES
		logval("I", ((int)now.I));
#endif
		;
		/* merge: .(goto)(0, 21, 20) */
		reached[1][21] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 19: // STATE 9 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:112 - [(((Ini[3]==0)&&(5>=4)))] (20:0:2 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		if (!(((((int)((P1 *)_this)->Ini[3])==0)&&(5>=4))))
			continue;
		/* merge: Ini[3] = I(20, 10, 20) */
		reached[1][10] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->Ini[3]);
		((P1 *)_this)->Ini[3] = ((int)now.I);
#ifdef VAR_RANGES
		logval(":init::Ini[3]", ((int)((P1 *)_this)->Ini[3]));
#endif
		;
		/* merge: .(goto)(20, 16, 20) */
		reached[1][16] = 1;
		;
		/* merge: I = (I+1)(20, 17, 20) */
		reached[1][17] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.I);
		now.I = (((int)now.I)+1);
#ifdef VAR_RANGES
		logval("I", ((int)now.I));
#endif
		;
		/* merge: .(goto)(0, 21, 20) */
		reached[1][21] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 20: // STATE 11 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:113 - [(((Ini[4]==0)&&(5>=5)))] (20:0:2 - 1)
		IfNotBlocked
		reached[1][11] = 1;
		if (!(((((int)((P1 *)_this)->Ini[4])==0)&&(5>=5))))
			continue;
		/* merge: Ini[4] = I(20, 12, 20) */
		reached[1][12] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->Ini[4]);
		((P1 *)_this)->Ini[4] = ((int)now.I);
#ifdef VAR_RANGES
		logval(":init::Ini[4]", ((int)((P1 *)_this)->Ini[4]));
#endif
		;
		/* merge: .(goto)(20, 16, 20) */
		reached[1][16] = 1;
		;
		/* merge: I = (I+1)(20, 17, 20) */
		reached[1][17] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.I);
		now.I = (((int)now.I)+1);
#ifdef VAR_RANGES
		logval("I", ((int)now.I));
#endif
		;
		/* merge: .(goto)(0, 21, 20) */
		reached[1][21] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 21: // STATE 13 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:114 - [(((Ini[5]==0)&&(5>=6)))] (20:0:2 - 1)
		IfNotBlocked
		reached[1][13] = 1;
		if (!(((((int)((P1 *)_this)->Ini[5])==0)&&(5>=6))))
			continue;
		/* merge: Ini[5] = I(20, 14, 20) */
		reached[1][14] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->Ini[5]);
		((P1 *)_this)->Ini[5] = ((int)now.I);
#ifdef VAR_RANGES
		logval(":init::Ini[5]", ((int)((P1 *)_this)->Ini[5]));
#endif
		;
		/* merge: .(goto)(20, 16, 20) */
		reached[1][16] = 1;
		;
		/* merge: I = (I+1)(20, 17, 20) */
		reached[1][17] = 1;
		(trpt+1)->bup.ovals[1] = ((int)now.I);
		now.I = (((int)now.I)+1);
#ifdef VAR_RANGES
		logval("I", ((int)now.I));
#endif
		;
		/* merge: .(goto)(0, 21, 20) */
		reached[1][21] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 22: // STATE 17 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:116 - [I = (I+1)] (0:20:1 - 7)
		IfNotBlocked
		reached[1][17] = 1;
		(trpt+1)->bup.oval = ((int)now.I);
		now.I = (((int)now.I)+1);
#ifdef VAR_RANGES
		logval("I", ((int)now.I));
#endif
		;
		/* merge: .(goto)(0, 21, 20) */
		reached[1][21] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 23: // STATE 18 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:117 - [((I>5))] (29:0:1 - 1)
		IfNotBlocked
		reached[1][18] = 1;
		if (!((((int)now.I)>5)))
			continue;
		/* merge: goto :b1(29, 19, 29) */
		reached[1][19] = 1;
		;
		/* merge: proc = 1(29, 23, 29) */
		reached[1][23] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->proc);
		((P1 *)_this)->proc = 1;
#ifdef VAR_RANGES
		logval(":init::proc", ((int)((P1 *)_this)->proc));
#endif
		;
		/* merge: .(goto)(0, 30, 29) */
		reached[1][30] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 24: // STATE 23 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:121 - [proc = 1] (0:29:1 - 3)
		IfNotBlocked
		reached[1][23] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->proc);
		((P1 *)_this)->proc = 1;
#ifdef VAR_RANGES
		logval(":init::proc", ((int)((P1 *)_this)->proc));
#endif
		;
		/* merge: .(goto)(0, 30, 29) */
		reached[1][30] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 25: // STATE 24 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:123 - [((proc<=5))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][24] = 1;
		if (!((((int)((P1 *)_this)->proc)<=5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 26: // STATE 25 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:124 - [(run nnode(q[(proc-1)],q[(proc%5)],Ini[(proc-1)]))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][25] = 1;
		if (!(addproc(II, 1, 0, now.q[ Index((((int)((P1 *)_this)->proc)-1), 5) ], now.q[ Index((((int)((P1 *)_this)->proc)%5), 5) ], ((int)((P1 *)_this)->Ini[ Index((((int)((P1 *)_this)->proc)-1), 6) ]))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 27: // STATE 26 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:125 - [proc = (proc+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][26] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->proc);
		((P1 *)_this)->proc = (((int)((P1 *)_this)->proc)+1);
#ifdef VAR_RANGES
		logval(":init::proc", ((int)((P1 *)_this)->proc));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 28: // STATE 27 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:126 - [((proc>5))] (31:0:1 - 1)
		IfNotBlocked
		reached[1][27] = 1;
		if (!((((int)((P1 *)_this)->proc)>5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: proc */  (trpt+1)->bup.oval = ((P1 *)_this)->proc;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->proc = 0;
		/* merge: goto :b2(0, 28, 31) */
		reached[1][28] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 29: // STATE 33 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:130 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][33] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC nnode */
	case 30: // STATE 1 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:52 - [printf('MSC: #%d\\n',mynumber)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		Printf("MSC: #%d\n", ((int)((P0 *)_this)->mynumber));
		_m = 3; goto P999; /* 0 */
	case 31: // STATE 2 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:53 - [out!one,mynumber] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->out]&2)
		{	q_S_check(((P0 *)_this)->out, II);
		}
#endif
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->mynumber)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 3, ((int)((P0 *)_this)->mynumber), 2);
		_m = 2; goto P999; /* 0 */
	case 32: // STATE 3 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:55 - [inp?one,nr] (0:0:1 - 1)
		reached[0][3] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->inp]&1)
		{	q_R_check(((P0 *)_this)->inp, II);
		}
#endif
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (3 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->nr);
		;
		((P0 *)_this)->nr = qrecv(((P0 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("nnode:nr", ((int)((P0 *)_this)->nr));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->nr)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 33: // STATE 4 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:57 - [(Active)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!(((int)((P0 *)_this)->Active)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 34: // STATE 5 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:59 - [((nr!=maximum))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		if (!((((int)((P0 *)_this)->nr)!=((int)((P0 *)_this)->maximum))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 35: // STATE 6 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:60 - [out!two,nr] (45:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->out]&2)
		{	q_S_check(((P0 *)_this)->out, II);
		}
#endif
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 2, ((int)((P0 *)_this)->nr), 2);
		/* merge: neighbourR = nr(0, 7, 45) */
		reached[0][7] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->neighbourR);
		((P0 *)_this)->neighbourR = ((int)((P0 *)_this)->nr);
#ifdef VAR_RANGES
		logval("nnode:neighbourR", ((int)((P0 *)_this)->neighbourR));
#endif
		;
		/* merge: .(goto)(0, 12, 45) */
		reached[0][12] = 1;
		;
		/* merge: .(goto)(0, 16, 45) */
		reached[0][16] = 1;
		;
		/* merge: .(goto)(0, 46, 45) */
		reached[0][46] = 1;
		;
		_m = 2; goto P999; /* 4 */
	case 36: // STATE 9 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:63 - [know_winner = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->know_winner);
		((P0 *)_this)->know_winner = 1;
#ifdef VAR_RANGES
		logval("nnode:know_winner", ((int)((P0 *)_this)->know_winner));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 37: // STATE 10 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:64 - [out!winner,nr] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->out]&2)
		{	q_S_check(((P0 *)_this)->out, II);
		}
#endif
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 1, ((int)((P0 *)_this)->nr), 2);
		_m = 2; goto P999; /* 0 */
	case 38: // STATE 14 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:67 - [out!one,nr] (0:0:0 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->out]&2)
		{	q_S_check(((P0 *)_this)->out, II);
		}
#endif
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 3, ((int)((P0 *)_this)->nr), 2);
		_m = 2; goto P999; /* 0 */
	case 39: // STATE 17 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:70 - [inp?two,nr] (0:0:1 - 1)
		reached[0][17] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->inp]&1)
		{	q_R_check(((P0 *)_this)->inp, II);
		}
#endif
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (2 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->nr);
		;
		((P0 *)_this)->nr = qrecv(((P0 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("nnode:nr", ((int)((P0 *)_this)->nr));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->nr)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 40: // STATE 18 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:72 - [(Active)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][18] = 1;
		if (!(((int)((P0 *)_this)->Active)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 41: // STATE 19 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:74 - [(((neighbourR>nr)&&(neighbourR>maximum)))] (21:0:3 - 1)
		IfNotBlocked
		reached[0][19] = 1;
		if (!(((((int)((P0 *)_this)->neighbourR)>((int)((P0 *)_this)->nr))&&(((int)((P0 *)_this)->neighbourR)>((int)((P0 *)_this)->maximum)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: nr */  (trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->nr;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->nr = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 1: maximum */  (trpt+1)->bup.ovals[1] = ((P0 *)_this)->maximum;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->maximum = 0;
		/* merge: maximum = neighbourR(0, 20, 21) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P0 *)_this)->maximum);
		((P0 *)_this)->maximum = ((int)((P0 *)_this)->neighbourR);
#ifdef VAR_RANGES
		logval("nnode:maximum", ((int)((P0 *)_this)->maximum));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 42: // STATE 21 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:76 - [out!one,neighbourR] (0:0:0 - 1)
		IfNotBlocked
		reached[0][21] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->out]&2)
		{	q_S_check(((P0 *)_this)->out, II);
		}
#endif
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->neighbourR)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 3, ((int)((P0 *)_this)->neighbourR), 2);
		_m = 2; goto P999; /* 0 */
	case 43: // STATE 23 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:78 - [Active = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][23] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->Active);
		((P0 *)_this)->Active = 0;
#ifdef VAR_RANGES
		logval("nnode:Active", ((int)((P0 *)_this)->Active));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 44: // STATE 27 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:81 - [out!two,nr] (0:0:0 - 1)
		IfNotBlocked
		reached[0][27] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->out]&2)
		{	q_S_check(((P0 *)_this)->out, II);
		}
#endif
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 2, ((int)((P0 *)_this)->nr), 2);
		_m = 2; goto P999; /* 0 */
	case 45: // STATE 30 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:83 - [inp?winner,nr] (0:0:1 - 1)
		reached[0][30] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->inp]&1)
		{	q_R_check(((P0 *)_this)->inp, II);
		}
#endif
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		if (1 != qrecv(((P0 *)_this)->inp, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->nr);
		;
		((P0 *)_this)->nr = qrecv(((P0 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("nnode:nr", ((int)((P0 *)_this)->nr));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->nr)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 46: // STATE 31 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:85 - [((nr!=mynumber))] (42:0:1 - 1)
		IfNotBlocked
		reached[0][31] = 1;
		if (!((((int)((P0 *)_this)->nr)!=((int)((P0 *)_this)->mynumber))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: mynumber */  (trpt+1)->bup.oval = ((P0 *)_this)->mynumber;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->mynumber = 0;
		/* merge: printf('MSC: LOST\\n')(0, 32, 42) */
		reached[0][32] = 1;
		Printf("MSC: LOST\n");
		/* merge: .(goto)(0, 38, 42) */
		reached[0][38] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 47: // STATE 34 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:88 - [printf('MSC: LEADER\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][34] = 1;
		Printf("MSC: LEADER\n");
		_m = 3; goto P999; /* 0 */
	case 48: // STATE 35 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:89 - [nr_leaders = (nr_leaders+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][35] = 1;
		(trpt+1)->bup.oval = ((int)now.nr_leaders);
		now.nr_leaders = (((int)now.nr_leaders)+1);
#ifdef VAR_RANGES
		logval("nr_leaders", ((int)now.nr_leaders));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 49: // STATE 36 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:90 - [assert((nr_leaders==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][36] = 1;
		spin_assert((((int)now.nr_leaders)==1), "(nr_leaders==1)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 50: // STATE 39 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:93 - [(know_winner)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][39] = 1;
		if (!(((int)((P0 *)_this)->know_winner)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: know_winner */  (trpt+1)->bup.oval = ((P0 *)_this)->know_winner;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->know_winner = 0;
		_m = 3; goto P999; /* 0 */
	case 51: // STATE 41 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:94 - [out!winner,nr] (0:0:0 - 1)
		IfNotBlocked
		reached[0][41] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->out]&2)
		{	q_S_check(((P0 *)_this)->out, II);
		}
#endif
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, 1, ((int)((P0 *)_this)->nr), 2);
		_m = 2; goto P999; /* 0 */
	case 52: // STATE 48 - /home/dougct/Spin/Examples/LTL/leader_pre.pml:98 - [-end-] (0:0:0 - 5)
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

