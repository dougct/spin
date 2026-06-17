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
	case 3: // STATE 1 - _spin_nvr.tmp:24 - [(!(flow_to_ses[1]?[blue]))] (0:0:0 - 1)
		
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
		if (!( !(
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 17))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 6 - _spin_nvr.tmp:26 - [-end-] (0:0:0 - 1)
		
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
		reached[6][6] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM p2 */
	case 5: // STATE 1 - _spin_nvr.tmp:14 - [(!(flow_to_ses[1]?[red]))] (0:0:0 - 1)
		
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
		if (!( !(
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 19))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 3 - _spin_nvr.tmp:15 - [((!(!(flow_to_ses[1]?[blue]))&&!(flow_to_ses[1]?[red])))] (6:0:0 - 1)
		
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
		reached[5][3] = 1;
		if (!(( !( !(
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 17)))&& !(
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 19)))))
			continue;
		/* merge: assert(!((!(!(flow_to_ses[1]?[blue]))&&!(flow_to_ses[1]?[red]))))(0, 4, 6) */
		reached[5][4] = 1;
		spin_assert( !(( !( !(
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 17)))&& !(
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 19)))), " !(( !( !((q_len(flow_to_ses[1]) > 0 \
		&& qrecv(flow_to_ses[1], 0, 0, 0) == 17)))&& !((q_len(flow_to_ses[1]) > 0 \
		&& qrecv(flow_to_ses[1], 0, 0, 0) == 19))))", II, tt, t);
		/* merge: .(goto)(0, 7, 6) */
		reached[5][7] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 7: // STATE 10 - _spin_nvr.tmp:19 - [-end-] (0:0:0 - 1)
		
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
		reached[5][10] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM p1 */
	case 8: // STATE 1 - _spin_nvr.tmp:4 - [(!(flow_to_ses[1]?[red]))] (0:0:0 - 1)
		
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
		if (!( !(
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 19))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 3 - _spin_nvr.tmp:5 - [((!((!((len(flow_to_ses[1])>0))||flow_to_ses[1]?[white]))&&!(flow_to_ses[1]?[red])))] (6:0:0 - 1)
		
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
		if (!(( !(( !((
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		q_len(now.flow_to_ses[1])>0))||
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 18)))&& !(
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 19)))))
			continue;
		/* merge: assert(!((!((!((len(flow_to_ses[1])>0))||flow_to_ses[1]?[white]))&&!(flow_to_ses[1]?[red]))))(0, 4, 6) */
		reached[4][4] = 1;
		spin_assert( !(( !(( !((
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		q_len(now.flow_to_ses[1])>0))||
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 18)))&& !(
#ifndef XUSAFE
		(!(q_claim[now.flow_to_ses[1]]&1) || q_R_check(now.flow_to_ses[1], II)) &&
		(!(q_claim[now.flow_to_ses[1]]&2) || q_S_check(now.flow_to_ses[1], II)) &&
#endif
		(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 19)))), " !(( !(( !((q_len(flow_to_ses[1])>0))||(q_len(flow_to_ses[1]) > 0 \
		&& qrecv(flow_to_ses[1], 0, 0, 0) == 18)))&& !((q_len(flow_to_ses[1]) > 0 \
		&& qrecv(flow_to_ses[1], 0, 0, 0) == 19))))", II, tt, t);
		/* merge: .(goto)(0, 7, 6) */
		reached[4][7] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 10: // STATE 10 - _spin_nvr.tmp:9 - [-end-] (0:0:0 - 1)
		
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
		reached[4][10] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC :init: */
	case 11: // STATE 1 - /home/dougct/Spin/Examples/LTL/pftp.pml:201 - [(run fc(ses_to_flow[0],dll_to_flow[1],flow_to_ses[0],dll_to_flow[0]))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][1] = 1;
		if (!(addproc(II, 1, 0, now.ses_to_flow[0], now.dll_to_flow[1], now.flow_to_ses[0], now.dll_to_flow[0])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 2 - /home/dougct/Spin/Examples/LTL/pftp.pml:202 - [(run fc(ses_to_flow[1],dll_to_flow[0],flow_to_ses[1],dll_to_flow[1]))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][2] = 1;
		if (!(addproc(II, 1, 0, now.ses_to_flow[1], now.dll_to_flow[0], now.flow_to_ses[1], now.dll_to_flow[1])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 3 - /home/dougct/Spin/Examples/LTL/pftp.pml:203 - [(run upper_s(ses_to_flow[0],flow_to_ses[0]))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][3] = 1;
		if (!(addproc(II, 1, 1, now.ses_to_flow[0], now.flow_to_ses[0], 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 4 - /home/dougct/Spin/Examples/LTL/pftp.pml:204 - [(run upper_r(flow_to_ses[1]))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][4] = 1;
		if (!(addproc(II, 1, 2, now.flow_to_ses[1], 0, 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 6 - /home/dougct/Spin/Examples/LTL/pftp.pml:206 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[3][6] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC upper_r */
	case 16: // STATE 1 - /home/dougct/Spin/Examples/LTL/pftp.pml:180 - [f2s1?white,0] (0:0:0 - 1)
		reached[2][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->f2s1]&1)
		{	q_R_check(((P2 *)_this)->f2s1, II);
		}
#endif
		if (q_len(((P2 *)_this)->f2s1) == 0) continue;

		XX=1;
		if (18 != qrecv(((P2 *)_this)->f2s1, 0, 0, 0)) continue;
		if (0 != qrecv(((P2 *)_this)->f2s1, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f2s1-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f2s1, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f2s1);
			sprintf(simtmp, "%d", 18); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 17: // STATE 2 - /home/dougct/Spin/Examples/LTL/pftp.pml:181 - [f2s1?red,0] (0:0:0 - 1)
		reached[2][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->f2s1]&1)
		{	q_R_check(((P2 *)_this)->f2s1, II);
		}
#endif
		if (q_len(((P2 *)_this)->f2s1) == 0) continue;

		XX=1;
		if (19 != qrecv(((P2 *)_this)->f2s1, 0, 0, 0)) continue;
		if (0 != qrecv(((P2 *)_this)->f2s1, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f2s1-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f2s1, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f2s1);
			sprintf(simtmp, "%d", 19); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 18: // STATE 4 - /home/dougct/Spin/Examples/LTL/pftp.pml:182 - [f2s1?blue,0] (6:0:0 - 1)
		reached[2][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->f2s1]&1)
		{	q_R_check(((P2 *)_this)->f2s1, II);
		}
#endif
		if (q_len(((P2 *)_this)->f2s1) == 0) continue;

		XX=1;
		if (17 != qrecv(((P2 *)_this)->f2s1, 0, 0, 0)) continue;
		if (0 != qrecv(((P2 *)_this)->f2s1, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f2s1-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f2s1, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f2s1);
			sprintf(simtmp, "%d", 17); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert(0)(0, 5, 6) */
		reached[2][5] = 1;
		spin_assert(0, "0", II, tt, t);
		/* merge: .(goto)(0, 7, 6) */
		reached[2][7] = 1;
		;
		_m = 4; goto P999; /* 2 */
	case 19: // STATE 9 - /home/dougct/Spin/Examples/LTL/pftp.pml:186 - [f2s1?white,0] (0:0:0 - 1)
		reached[2][9] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->f2s1]&1)
		{	q_R_check(((P2 *)_this)->f2s1, II);
		}
#endif
		if (q_len(((P2 *)_this)->f2s1) == 0) continue;

		XX=1;
		if (18 != qrecv(((P2 *)_this)->f2s1, 0, 0, 0)) continue;
		if (0 != qrecv(((P2 *)_this)->f2s1, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f2s1-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f2s1, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f2s1);
			sprintf(simtmp, "%d", 18); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 20: // STATE 10 - /home/dougct/Spin/Examples/LTL/pftp.pml:187 - [f2s1?red,0] (14:0:0 - 1)
		reached[2][10] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->f2s1]&1)
		{	q_R_check(((P2 *)_this)->f2s1, II);
		}
#endif
		if (q_len(((P2 *)_this)->f2s1) == 0) continue;

		XX=1;
		if (19 != qrecv(((P2 *)_this)->f2s1, 0, 0, 0)) continue;
		if (0 != qrecv(((P2 *)_this)->f2s1, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f2s1-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f2s1, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f2s1);
			sprintf(simtmp, "%d", 19); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert(0)(0, 11, 14) */
		reached[2][11] = 1;
		spin_assert(0, "0", II, tt, t);
		/* merge: .(goto)(0, 15, 14) */
		reached[2][15] = 1;
		;
		_m = 4; goto P999; /* 2 */
	case 21: // STATE 12 - /home/dougct/Spin/Examples/LTL/pftp.pml:188 - [f2s1?blue,0] (0:0:0 - 1)
		reached[2][12] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->f2s1]&1)
		{	q_R_check(((P2 *)_this)->f2s1, II);
		}
#endif
		if (q_len(((P2 *)_this)->f2s1) == 0) continue;

		XX=1;
		if (17 != qrecv(((P2 *)_this)->f2s1, 0, 0, 0)) continue;
		if (0 != qrecv(((P2 *)_this)->f2s1, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f2s1-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f2s1, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f2s1);
			sprintf(simtmp, "%d", 17); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 22: // STATE 17 - /home/dougct/Spin/Examples/LTL/pftp.pml:192 - [f2s1?white,0] (0:0:0 - 1)
		reached[2][17] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->f2s1]&1)
		{	q_R_check(((P2 *)_this)->f2s1, II);
		}
#endif
		if (q_len(((P2 *)_this)->f2s1) == 0) continue;

		XX=1;
		if (18 != qrecv(((P2 *)_this)->f2s1, 0, 0, 0)) continue;
		if (0 != qrecv(((P2 *)_this)->f2s1, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f2s1-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f2s1, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f2s1);
			sprintf(simtmp, "%d", 18); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 23: // STATE 18 - /home/dougct/Spin/Examples/LTL/pftp.pml:193 - [f2s1?red,0] (22:0:0 - 1)
		reached[2][18] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->f2s1]&1)
		{	q_R_check(((P2 *)_this)->f2s1, II);
		}
#endif
		if (q_len(((P2 *)_this)->f2s1) == 0) continue;

		XX=1;
		if (19 != qrecv(((P2 *)_this)->f2s1, 0, 0, 0)) continue;
		if (0 != qrecv(((P2 *)_this)->f2s1, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f2s1-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f2s1, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f2s1);
			sprintf(simtmp, "%d", 19); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert(0)(0, 19, 22) */
		reached[2][19] = 1;
		spin_assert(0, "0", II, tt, t);
		/* merge: .(goto)(0, 23, 22) */
		reached[2][23] = 1;
		;
		_m = 4; goto P999; /* 2 */
	case 24: // STATE 20 - /home/dougct/Spin/Examples/LTL/pftp.pml:194 - [f2s1?blue,0] (22:0:0 - 1)
		reached[2][20] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->f2s1]&1)
		{	q_R_check(((P2 *)_this)->f2s1, II);
		}
#endif
		if (q_len(((P2 *)_this)->f2s1) == 0) continue;

		XX=1;
		if (17 != qrecv(((P2 *)_this)->f2s1, 0, 0, 0)) continue;
		if (0 != qrecv(((P2 *)_this)->f2s1, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(((P2 *)_this)->f2s1-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(((P2 *)_this)->f2s1, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->f2s1);
			sprintf(simtmp, "%d", 17); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert(0)(0, 21, 22) */
		reached[2][21] = 1;
		spin_assert(0, "0", II, tt, t);
		/* merge: .(goto)(0, 23, 22) */
		reached[2][23] = 1;
		;
		_m = 4; goto P999; /* 2 */
	case 25: // STATE 25 - /home/dougct/Spin/Examples/LTL/pftp.pml:196 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][25] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC upper_s */
	case 26: // STATE 1 - /home/dougct/Spin/Examples/LTL/pftp.pml:147 - [s2f!sync,toggle] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->s2f]&2)
		{	q_S_check(((P1 *)_this)->s2f, II);
		}
#endif
		if (q_full(((P1 *)_this)->s2f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->s2f);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->toggle)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->s2f, 0, 5, ((int)((P1 *)_this)->toggle), 2);
		_m = 2; goto P999; /* 0 */
	case 27: // STATE 2 - /home/dougct/Spin/Examples/LTL/pftp.pml:149 - [f2s0?sync_ack,type] (0:0:1 - 1)
		reached[1][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->f2s0]&1)
		{	q_R_check(((P1 *)_this)->f2s0, II);
		}
#endif
		if (q_len(((P1 *)_this)->f2s0) == 0) continue;

		XX=1;
		if (13 != qrecv(((P1 *)_this)->f2s0, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->type);
		;
		((P1 *)_this)->type = qrecv(((P1 *)_this)->f2s0, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("upper_s:type", ((int)((P1 *)_this)->type));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->f2s0);
			sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->type)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 28: // STATE 3 - /home/dougct/Spin/Examples/LTL/pftp.pml:151 - [((type!=toggle))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (!((((int)((P1 *)_this)->type)!=((int)((P1 *)_this)->toggle))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P1 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 29: // STATE 4 - /home/dougct/Spin/Examples/LTL/pftp.pml:152 - [((type==toggle))] (23:0:3 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (!((((int)((P1 *)_this)->type)==((int)((P1 *)_this)->toggle))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P1 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->type = 0;
		/* merge: goto :b3(23, 5, 23) */
		reached[1][5] = 1;
		;
		/* merge: toggle = (1-toggle)(23, 13, 23) */
		reached[1][13] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->toggle);
		((P1 *)_this)->toggle = (1-((int)((P1 *)_this)->toggle));
#ifdef VAR_RANGES
		logval("upper_s:toggle", ((int)((P1 *)_this)->toggle));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: toggle */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->toggle = 0;
		/* merge: .(goto)(0, 24, 23) */
		reached[1][24] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 30: // STATE 8 - /home/dougct/Spin/Examples/LTL/pftp.pml:154 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][8] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 31: // STATE 9 - /home/dougct/Spin/Examples/LTL/pftp.pml:155 - [s2f!sync,toggle] (0:0:0 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->s2f]&2)
		{	q_S_check(((P1 *)_this)->s2f, II);
		}
#endif
		if (q_full(((P1 *)_this)->s2f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->s2f);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->toggle)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->s2f, 0, 5, ((int)((P1 *)_this)->toggle), 2);
		_m = 2; goto P999; /* 0 */
	case 32: // STATE 13 - /home/dougct/Spin/Examples/LTL/pftp.pml:157 - [toggle = (1-toggle)] (0:23:2 - 3)
		IfNotBlocked
		reached[1][13] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->toggle);
		((P1 *)_this)->toggle = (1-((int)((P1 *)_this)->toggle));
#ifdef VAR_RANGES
		logval("upper_s:toggle", ((int)((P1 *)_this)->toggle));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: toggle */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->toggle = 0;
		/* merge: .(goto)(0, 24, 23) */
		reached[1][24] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 33: // STATE 14 - /home/dougct/Spin/Examples/LTL/pftp.pml:160 - [s2f!white,0] (0:0:0 - 1)
		IfNotBlocked
		reached[1][14] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->s2f]&2)
		{	q_S_check(((P1 *)_this)->s2f, II);
		}
#endif
		if (q_full(((P1 *)_this)->s2f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->s2f);
		sprintf(simtmp, "%d", 18); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->s2f, 0, 18, 0, 2);
		_m = 2; goto P999; /* 0 */
	case 34: // STATE 15 - /home/dougct/Spin/Examples/LTL/pftp.pml:162 - [(((s_state==0)&&nfull(s2f)))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][15] = 1;
		if (!(((((int)((P1 *)_this)->s_state)==0)&&
#ifndef XUSAFE
		(!(q_claim[((P1 *)_this)->s2f]&2) || q_S_check(((P1 *)_this)->s2f, II)) &&
#endif
		(!q_full(((P1 *)_this)->s2f)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: s_state */  (trpt+1)->bup.oval = ((P1 *)_this)->s_state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->s_state = 0;
		_m = 3; goto P999; /* 0 */
	case 35: // STATE 16 - /home/dougct/Spin/Examples/LTL/pftp.pml:163 - [s2f!red,0] (23:0:1 - 1)
		IfNotBlocked
		reached[1][16] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->s2f]&2)
		{	q_S_check(((P1 *)_this)->s2f, II);
		}
#endif
		if (q_full(((P1 *)_this)->s2f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->s2f);
		sprintf(simtmp, "%d", 19); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->s2f, 0, 19, 0, 2);
		/* merge: s_state = 1(0, 17, 23) */
		reached[1][17] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->s_state);
		((P1 *)_this)->s_state = 1;
#ifdef VAR_RANGES
		logval("upper_s:s_state", ((int)((P1 *)_this)->s_state));
#endif
		;
		/* merge: .(goto)(0, 24, 23) */
		reached[1][24] = 1;
		;
		_m = 2; goto P999; /* 2 */
	case 36: // STATE 19 - /home/dougct/Spin/Examples/LTL/pftp.pml:167 - [(((s_state==1)&&nfull(s2f)))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][19] = 1;
		if (!(((((int)((P1 *)_this)->s_state)==1)&&
#ifndef XUSAFE
		(!(q_claim[((P1 *)_this)->s2f]&2) || q_S_check(((P1 *)_this)->s2f, II)) &&
#endif
		(!q_full(((P1 *)_this)->s2f)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: s_state */  (trpt+1)->bup.oval = ((P1 *)_this)->s_state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->s_state = 0;
		_m = 3; goto P999; /* 0 */
	case 37: // STATE 20 - /home/dougct/Spin/Examples/LTL/pftp.pml:168 - [s2f!blue,0] (23:0:1 - 1)
		IfNotBlocked
		reached[1][20] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->s2f]&2)
		{	q_S_check(((P1 *)_this)->s2f, II);
		}
#endif
		if (q_full(((P1 *)_this)->s2f))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->s2f);
		sprintf(simtmp, "%d", 17); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->s2f, 0, 17, 0, 2);
		/* merge: s_state = 2(0, 21, 23) */
		reached[1][21] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->s_state);
		((P1 *)_this)->s_state = 2;
#ifdef VAR_RANGES
		logval("upper_s:s_state", ((int)((P1 *)_this)->s_state));
#endif
		;
		/* merge: .(goto)(0, 24, 23) */
		reached[1][24] = 1;
		;
		_m = 2; goto P999; /* 2 */
	case 38: // STATE 26 - /home/dougct/Spin/Examples/LTL/pftp.pml:172 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][26] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC fc */
	case 39: // STATE 1 - /home/dougct/Spin/Examples/LTL/pftp.pml:54 - [((((window<2)&&nempty(s2f))&&nfull(f2d)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((((((int)((P0 *)_this)->window)<2)&&
#ifndef XUSAFE
		(!(q_claim[((P0 *)_this)->s2f]&1) || q_R_check(((P0 *)_this)->s2f, II)) &&
#endif
		(q_len(((P0 *)_this)->s2f)>0))&&
#ifndef XUSAFE
		(!(q_claim[((P0 *)_this)->f2d]&2) || q_S_check(((P0 *)_this)->f2d, II)) &&
#endif
		(!q_full(((P0 *)_this)->f2d)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 40: // STATE 2 - /home/dougct/Spin/Examples/LTL/pftp.pml:55 - [s2f?type,x] (6:0:6 - 1)
		reached[0][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->s2f]&1)
		{	q_R_check(((P0 *)_this)->s2f, II);
		}
#endif
		if (q_len(((P0 *)_this)->s2f) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(6);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->type);
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->x);
		;
		((P0 *)_this)->type = qrecv(((P0 *)_this)->s2f, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("fc:type", ((int)((P0 *)_this)->type));
#endif
		;
		((P0 *)_this)->x = qrecv(((P0 *)_this)->s2f, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("fc:x", ((int)((P0 *)_this)->x));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->s2f);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->type)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->x)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: x */  (trpt+1)->bup.ovals[2] = ((P0 *)_this)->x;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->x = 0;
		/* merge: window = (window+1)(6, 3, 6) */
		reached[0][3] = 1;
		(trpt+1)->bup.ovals[3] = ((int)((P0 *)_this)->window);
		((P0 *)_this)->window = (((int)((P0 *)_this)->window)+1);
#ifdef VAR_RANGES
		logval("fc:window", ((int)((P0 *)_this)->window));
#endif
		;
		/* merge: busy[s] = 1(6, 4, 6) */
		reached[0][4] = 1;
		(trpt+1)->bup.ovals[4] = ((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->s), 4) ]);
		((P0 *)_this)->busy[ Index(((P0 *)_this)->s, 4) ] = 1;
#ifdef VAR_RANGES
		logval("fc:busy[fc:s]", ((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->s), 4) ]));
#endif
		;
		/* merge: O_buf[s] = type(6, 5, 6) */
		reached[0][5] = 1;
		(trpt+1)->bup.ovals[5] = ((int)((P0 *)_this)->O_buf[ Index(((int)((P0 *)_this)->s), 4) ]);
		((P0 *)_this)->O_buf[ Index(((P0 *)_this)->s, 4) ] = ((int)((P0 *)_this)->type);
#ifdef VAR_RANGES
		logval("fc:O_buf[fc:s]", ((int)((P0 *)_this)->O_buf[ Index(((int)((P0 *)_this)->s), 4) ]));
#endif
		;
		_m = 4; goto P999; /* 3 */
	case 41: // STATE 6 - /home/dougct/Spin/Examples/LTL/pftp.pml:59 - [f2d!type,s] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->f2d]&2)
		{	q_S_check(((P0 *)_this)->f2d, II);
		}
#endif
		if (q_full(((P0 *)_this)->f2d))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->f2d);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->type)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->s)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->f2d, 0, ((int)((P0 *)_this)->type), ((int)((P0 *)_this)->s), 2);
		_m = 2; goto P999; /* 0 */
	case 42: // STATE 7 - /home/dougct/Spin/Examples/LTL/pftp.pml:61 - [((type!=sync))] (71:0:2 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		if (!((((int)((P0 *)_this)->type)!=5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->type = 0;
		/* merge: s = ((s+1)%4)(71, 8, 71) */
		reached[0][8] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->s);
		((P0 *)_this)->s = ((((int)((P0 *)_this)->s)+1)%4);
#ifdef VAR_RANGES
		logval("fc:s", ((int)((P0 *)_this)->s));
#endif
		;
		/* merge: .(goto)(71, 21, 71) */
		reached[0][21] = 1;
		;
		/* merge: .(goto)(0, 72, 71) */
		reached[0][72] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 43: // STATE 21 - /home/dougct/Spin/Examples/LTL/pftp.pml:74 - [.(goto)] (0:71:0 - 2)
		IfNotBlocked
		reached[0][21] = 1;
		;
		/* merge: .(goto)(0, 72, 71) */
		reached[0][72] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 44: // STATE 9 - /home/dougct/Spin/Examples/LTL/pftp.pml:63 - [((type==sync))] (17:0:3 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		if (!((((int)((P0 *)_this)->type)==5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->type = 0;
		/* merge: window = 0(17, 10, 17) */
		reached[0][10] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->window);
		((P0 *)_this)->window = 0;
#ifdef VAR_RANGES
		logval("fc:window", ((int)((P0 *)_this)->window));
#endif
		;
		/* merge: s = 4(17, 11, 17) */
		reached[0][11] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P0 *)_this)->s);
		((P0 *)_this)->s = 4;
#ifdef VAR_RANGES
		logval("fc:s", ((int)((P0 *)_this)->s));
#endif
		;
		/* merge: .(goto)(0, 18, 17) */
		reached[0][18] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 45: // STATE 12 - /home/dougct/Spin/Examples/LTL/pftp.pml:67 - [((s>0))] (17:0:2 - 1)
		IfNotBlocked
		reached[0][12] = 1;
		if (!((((int)((P0 *)_this)->s)>0)))
			continue;
		/* merge: s = (s-1)(17, 13, 17) */
		reached[0][13] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->s);
		((P0 *)_this)->s = (((int)((P0 *)_this)->s)-1);
#ifdef VAR_RANGES
		logval("fc:s", ((int)((P0 *)_this)->s));
#endif
		;
		/* merge: busy[s] = 0(17, 14, 17) */
		reached[0][14] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->s), 4) ]);
		((P0 *)_this)->busy[ Index(((P0 *)_this)->s, 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:busy[fc:s]", ((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->s), 4) ]));
#endif
		;
		/* merge: .(goto)(0, 18, 17) */
		reached[0][18] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 46: // STATE 15 - /home/dougct/Spin/Examples/LTL/pftp.pml:70 - [((s==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		if (!((((int)((P0 *)_this)->s)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 47: // STATE 23 - /home/dougct/Spin/Examples/LTL/pftp.pml:76 - [(((window>0)&&(busy[q]==0)))] (71:0:2 - 1)
		IfNotBlocked
		reached[0][23] = 1;
		if (!(((((int)((P0 *)_this)->window)>0)&&(((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->q), 4) ])==0))))
			continue;
		/* merge: window = (window-1)(71, 24, 71) */
		reached[0][24] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->window);
		((P0 *)_this)->window = (((int)((P0 *)_this)->window)-1);
#ifdef VAR_RANGES
		logval("fc:window", ((int)((P0 *)_this)->window));
#endif
		;
		/* merge: q = ((q+1)%4)(71, 25, 71) */
		reached[0][25] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->q);
		((P0 *)_this)->q = ((((int)((P0 *)_this)->q)+1)%4);
#ifdef VAR_RANGES
		logval("fc:q", ((int)((P0 *)_this)->q));
#endif
		;
		/* merge: .(goto)(0, 72, 71) */
		reached[0][72] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 48: // STATE 27 - /home/dougct/Spin/Examples/LTL/pftp.pml:87 - [((((timeout&&nfull(f2d))&&(window>0))&&(busy[q]==1)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][27] = 1;
		if (!((((((trpt->tau)&1)&&
#ifndef XUSAFE
		(!(q_claim[((P0 *)_this)->f2d]&2) || q_S_check(((P0 *)_this)->f2d, II)) &&
#endif
		(!q_full(((P0 *)_this)->f2d)))&&(((int)((P0 *)_this)->window)>0))&&(((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->q), 4) ])==1))))
			continue;
		_m = 1; goto P999; /* 0 */
	case 49: // STATE 28 - /home/dougct/Spin/Examples/LTL/pftp.pml:88 - [f2d!O_buf[q],q] (0:0:0 - 1)
		IfNotBlocked
		reached[0][28] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->f2d]&2)
		{	q_S_check(((P0 *)_this)->f2d, II);
		}
#endif
		if (q_full(((P0 *)_this)->f2d))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->f2d);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->O_buf[ Index(((int)((P0 *)_this)->q), 4) ])); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->q)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->f2d, 0, ((int)((P0 *)_this)->O_buf[ Index(((int)((P0 *)_this)->q), 4) ]), ((int)((P0 *)_this)->q), 2);
		_m = 2; goto P999; /* 0 */
	case 50: // STATE 30 - /home/dougct/Spin/Examples/LTL/pftp.pml:92 - [d2f?type,m] (0:0:4 - 1)
		reached[0][30] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->d2f]&1)
		{	q_R_check(((P0 *)_this)->d2f, II);
		}
#endif
		if (q_len(((P0 *)_this)->d2f) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->type);
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->m);
		;
		((P0 *)_this)->type = qrecv(((P0 *)_this)->d2f, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("fc:type", ((int)((P0 *)_this)->type));
#endif
		;
		((P0 *)_this)->m = qrecv(((P0 *)_this)->d2f, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("fc:m", ((int)((P0 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->d2f);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->type)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: type */  (trpt+1)->bup.ovals[2] = ((P0 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->type = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 2: m */  (trpt+1)->bup.ovals[3] = ((P0 *)_this)->m;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->m = 0;
		_m = 4; goto P999; /* 0 */
	case 51: // STATE 31 - /home/dougct/Spin/Examples/LTL/pftp.pml:94 - [d2f?type,m] (0:0:2 - 1)
		reached[0][31] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->d2f]&1)
		{	q_R_check(((P0 *)_this)->d2f, II);
		}
#endif
		if (q_len(((P0 *)_this)->d2f) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->type);
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->m);
		;
		((P0 *)_this)->type = qrecv(((P0 *)_this)->d2f, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("fc:type", ((int)((P0 *)_this)->type));
#endif
		;
		((P0 *)_this)->m = qrecv(((P0 *)_this)->d2f, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("fc:m", ((int)((P0 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->d2f);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->type)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 52: // STATE 32 - /home/dougct/Spin/Examples/LTL/pftp.pml:97 - [((type==ack))] (71:0:2 - 1)
		IfNotBlocked
		reached[0][32] = 1;
		if (!((((int)((P0 *)_this)->type)==14)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->type = 0;
		/* merge: busy[m] = 0(0, 33, 71) */
		reached[0][33] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->m), 4) ]);
		((P0 *)_this)->busy[ Index(((P0 *)_this)->m, 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:busy[fc:m]", ((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->m), 4) ]));
#endif
		;
		/* merge: .(goto)(0, 66, 71) */
		reached[0][66] = 1;
		;
		/* merge: .(goto)(0, 72, 71) */
		reached[0][72] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 53: // STATE 35 - /home/dougct/Spin/Examples/LTL/pftp.pml:101 - [((type==sync))] (42:0:2 - 1)
		IfNotBlocked
		reached[0][35] = 1;
		if (!((((int)((P0 *)_this)->type)==5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->type = 0;
		/* merge: m = 0(0, 36, 42) */
		reached[0][36] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->m);
		((P0 *)_this)->m = 0;
#ifdef VAR_RANGES
		logval("fc:m", ((int)((P0 *)_this)->m));
#endif
		;
		/* merge: .(goto)(0, 43, 42) */
		reached[0][43] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 54: // STATE 37 - /home/dougct/Spin/Examples/LTL/pftp.pml:104 - [((m<4))] (42:0:2 - 1)
		IfNotBlocked
		reached[0][37] = 1;
		if (!((((int)((P0 *)_this)->m)<4)))
			continue;
		/* merge: received[m] = 0(42, 38, 42) */
		reached[0][38] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ]);
		((P0 *)_this)->received[ Index(((P0 *)_this)->m, 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:received[fc:m]", ((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ]));
#endif
		;
		/* merge: m = (m+1)(42, 39, 42) */
		reached[0][39] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->m);
		((P0 *)_this)->m = (((int)((P0 *)_this)->m)+1);
#ifdef VAR_RANGES
		logval("fc:m", ((int)((P0 *)_this)->m));
#endif
		;
		/* merge: .(goto)(0, 43, 42) */
		reached[0][43] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 55: // STATE 40 - /home/dougct/Spin/Examples/LTL/pftp.pml:107 - [((m==4))] (44:0:1 - 1)
		IfNotBlocked
		reached[0][40] = 1;
		if (!((((int)((P0 *)_this)->m)==4)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: m */  (trpt+1)->bup.oval = ((P0 *)_this)->m;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->m = 0;
		/* merge: goto :b2(0, 41, 44) */
		reached[0][41] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 56: // STATE 46 - /home/dougct/Spin/Examples/LTL/pftp.pml:110 - [f2d!sync_ack,0] (0:0:0 - 1)
		IfNotBlocked
		reached[0][46] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->f2d]&2)
		{	q_S_check(((P0 *)_this)->f2d, II);
		}
#endif
		if (q_full(((P0 *)_this)->f2d))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->f2d);
		sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->f2d, 0, 13, 0, 2);
		_m = 2; goto P999; /* 0 */
	case 57: // STATE 47 - /home/dougct/Spin/Examples/LTL/pftp.pml:111 - [((type==sync_ack))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][47] = 1;
		if (!((((int)((P0 *)_this)->type)==13)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P0 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 58: // STATE 48 - /home/dougct/Spin/Examples/LTL/pftp.pml:112 - [f2s!sync_ack,0] (0:0:0 - 1)
		IfNotBlocked
		reached[0][48] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->f2s]&2)
		{	q_S_check(((P0 *)_this)->f2s, II);
		}
#endif
		if (q_full(((P0 *)_this)->f2s))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->f2s);
		sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->f2s, 0, 13, 0, 2);
		_m = 2; goto P999; /* 0 */
	case 59: // STATE 49 - /home/dougct/Spin/Examples/LTL/pftp.pml:113 - [((((type!=ack)&&(type!=sync))&&(type!=sync_ack)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][49] = 1;
		if (!((((((int)((P0 *)_this)->type)!=14)&&(((int)((P0 *)_this)->type)!=5))&&(((int)((P0 *)_this)->type)!=13))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 60: // STATE 50 - /home/dougct/Spin/Examples/LTL/pftp.pml:116 - [((received[m]==1))] (56:0:1 - 1)
		IfNotBlocked
		reached[0][50] = 1;
		if (!((((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ])==1)))
			continue;
		/* merge: x = (((0<(p-m))&&((p-m)<=2))||((0<((p-m)+4))&&(((p-m)+4)<=2)))(0, 51, 56) */
		reached[0][51] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->x);
		((P0 *)_this)->x = (((0<(((int)((P0 *)_this)->p)-((int)((P0 *)_this)->m)))&&((((int)((P0 *)_this)->p)-((int)((P0 *)_this)->m))<=2))||((0<((((int)((P0 *)_this)->p)-((int)((P0 *)_this)->m))+4))&&(((((int)((P0 *)_this)->p)-((int)((P0 *)_this)->m))+4)<=2)));
#ifdef VAR_RANGES
		logval("fc:x", ((int)((P0 *)_this)->x));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 61: // STATE 53 - /home/dougct/Spin/Examples/LTL/pftp.pml:120 - [(x)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][53] = 1;
		if (!(((int)((P0 *)_this)->x)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: x */  (trpt+1)->bup.oval = ((P0 *)_this)->x;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->x = 0;
		_m = 3; goto P999; /* 0 */
	case 62: // STATE 54 - /home/dougct/Spin/Examples/LTL/pftp.pml:120 - [f2d!ack,m] (0:0:0 - 1)
		IfNotBlocked
		reached[0][54] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->f2d]&2)
		{	q_S_check(((P0 *)_this)->f2d, II);
		}
#endif
		if (q_full(((P0 *)_this)->f2d))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->f2d);
		sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->f2d, 0, 14, ((int)((P0 *)_this)->m), 2);
		_m = 2; goto P999; /* 0 */
	case 63: // STATE 55 - /home/dougct/Spin/Examples/LTL/pftp.pml:121 - [(!(x))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][55] = 1;
		if (!( !(((int)((P0 *)_this)->x))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: x */  (trpt+1)->bup.oval = ((P0 *)_this)->x;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->x = 0;
		_m = 3; goto P999; /* 0 */
	case 64: // STATE 58 - /home/dougct/Spin/Examples/LTL/pftp.pml:124 - [((received[m]==0))] (71:0:3 - 1)
		IfNotBlocked
		reached[0][58] = 1;
		if (!((((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ])==0)))
			continue;
		/* merge: I_buf[m] = type(71, 59, 71) */
		reached[0][59] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->I_buf[ Index(((int)((P0 *)_this)->m), 4) ]);
		((P0 *)_this)->I_buf[ Index(((P0 *)_this)->m, 4) ] = ((int)((P0 *)_this)->type);
#ifdef VAR_RANGES
		logval("fc:I_buf[fc:m]", ((int)((P0 *)_this)->I_buf[ Index(((int)((P0 *)_this)->m), 4) ]));
#endif
		;
		/* merge: received[m] = 1(71, 60, 71) */
		reached[0][60] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ]);
		((P0 *)_this)->received[ Index(((P0 *)_this)->m, 4) ] = 1;
#ifdef VAR_RANGES
		logval("fc:received[fc:m]", ((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ]));
#endif
		;
		/* merge: received[(((m-2)+4)%4)] = 0(71, 61, 71) */
		reached[0][61] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P0 *)_this)->received[ Index((((((int)((P0 *)_this)->m)-2)+4)%4), 4) ]);
		((P0 *)_this)->received[ Index((((((P0 *)_this)->m-2)+4)%4), 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:received[(((fc:m-2)+4)%4)]", ((int)((P0 *)_this)->received[ Index((((((int)((P0 *)_this)->m)-2)+4)%4), 4) ]));
#endif
		;
		/* merge: .(goto)(0, 64, 71) */
		reached[0][64] = 1;
		;
		/* merge: .(goto)(0, 66, 71) */
		reached[0][66] = 1;
		;
		/* merge: .(goto)(0, 72, 71) */
		reached[0][72] = 1;
		;
		_m = 3; goto P999; /* 6 */
	case 65: // STATE 67 - /home/dougct/Spin/Examples/LTL/pftp.pml:132 - [((((received[p]==1)&&nfull(f2s))&&nfull(f2d)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][67] = 1;
		if (!((((((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->p), 4) ])==1)&&
#ifndef XUSAFE
		(!(q_claim[((P0 *)_this)->f2s]&2) || q_S_check(((P0 *)_this)->f2s, II)) &&
#endif
		(!q_full(((P0 *)_this)->f2s)))&&
#ifndef XUSAFE
		(!(q_claim[((P0 *)_this)->f2d]&2) || q_S_check(((P0 *)_this)->f2d, II)) &&
#endif
		(!q_full(((P0 *)_this)->f2d)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 66: // STATE 68 - /home/dougct/Spin/Examples/LTL/pftp.pml:133 - [f2s!I_buf[p],0] (0:0:0 - 1)
		IfNotBlocked
		reached[0][68] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->f2s]&2)
		{	q_S_check(((P0 *)_this)->f2s, II);
		}
#endif
		if (q_full(((P0 *)_this)->f2s))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->f2s);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->I_buf[ Index(((int)((P0 *)_this)->p), 4) ])); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->f2s, 0, ((int)((P0 *)_this)->I_buf[ Index(((int)((P0 *)_this)->p), 4) ]), 0, 2);
		_m = 2; goto P999; /* 0 */
	case 67: // STATE 69 - /home/dougct/Spin/Examples/LTL/pftp.pml:134 - [f2d!ack,p] (71:0:1 - 1)
		IfNotBlocked
		reached[0][69] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P0 *)_this)->f2d]&2)
		{	q_S_check(((P0 *)_this)->f2d, II);
		}
#endif
		if (q_full(((P0 *)_this)->f2d))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->f2d);
		sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->p)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->f2d, 0, 14, ((int)((P0 *)_this)->p), 2);
		/* merge: p = ((p+1)%4)(0, 70, 71) */
		reached[0][70] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->p);
		((P0 *)_this)->p = ((((int)((P0 *)_this)->p)+1)%4);
#ifdef VAR_RANGES
		logval("fc:p", ((int)((P0 *)_this)->p));
#endif
		;
		/* merge: .(goto)(0, 72, 71) */
		reached[0][72] = 1;
		;
		_m = 2; goto P999; /* 2 */
	case 68: // STATE 74 - /home/dougct/Spin/Examples/LTL/pftp.pml:138 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][74] = 1;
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

