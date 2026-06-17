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
	case 3: // STATE 1 - _spin_nvr.tmp:3 - [((!((received_r&&!(received_b)))&&sent_r))] (0:0:0 - 1)
		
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
		if (!(( !((((int)now.received_r)&& !(((int)now.received_b))))&&((int)now.sent_r))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 3 - _spin_nvr.tmp:4 - [(!((received_r&&!(received_b))))] (0:0:0 - 1)
		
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
		reached[2][3] = 1;
		if (!( !((((int)now.received_r)&& !(((int)now.received_b))))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 8 - _spin_nvr.tmp:8 - [(!((received_r&&!(received_b))))] (0:0:0 - 1)
		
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
		if (!( !((((int)now.received_r)&& !(((int)now.received_b))))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 13 - _spin_nvr.tmp:10 - [-end-] (0:0:0 - 1)
		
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

		 /* PROC Source */
	case 7: // STATE 1 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:80 - [source!white] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (q_full(now.source))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.source);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.source, 0, 2, 0, 0, 1);
		if (q_zero(now.source)) { boq = now.source; };
		_m = 2; goto P999; /* 0 */
	case 8: // STATE 2 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:81 - [source!red] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (q_full(now.source))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.source);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.source, 0, 3, 0, 0, 1);
		if (q_zero(now.source)) { boq = now.source; };
		_m = 2; goto P999; /* 0 */
	case 9: // STATE 3 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:82 - [sent_r = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		(trpt+1)->bup.oval = ((int)now.sent_r);
		now.sent_r = 1;
#ifdef VAR_RANGES
		logval("sent_r", ((int)now.sent_r));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 8 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:86 - [source!white] (0:0:0 - 1)
		IfNotBlocked
		reached[1][8] = 1;
		if (q_full(now.source))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.source);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.source, 0, 2, 0, 0, 1);
		if (q_zero(now.source)) { boq = now.source; };
		_m = 2; goto P999; /* 0 */
	case 11: // STATE 9 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:87 - [source!blue] (0:0:0 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		if (q_full(now.source))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.source);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.source, 0, 1, 0, 0, 1);
		if (q_zero(now.source)) { boq = now.source; };
		_m = 2; goto P999; /* 0 */
	case 12: // STATE 10 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:88 - [sent_b = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[1][10] = 1;
		(trpt+1)->bup.oval = ((int)sent_b);
		sent_b = 1;
#ifdef VAR_RANGES
		logval("sent_b", ((int)sent_b));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 15 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:92 - [source!white] (0:0:0 - 1)
		IfNotBlocked
		reached[1][15] = 1;
		if (q_full(now.source))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.source);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.source, 0, 2, 0, 0, 1);
		if (q_zero(now.source)) { boq = now.source; };
		_m = 2; goto P999; /* 0 */
	case 14: // STATE 19 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:94 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][19] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC p5 */
	case 15: // STATE 1 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:20 - [inp = q[_pid]] (0:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->inp;
		((P0 *)_this)->inp = now.q[ Index(((int)((P0 *)_this)->_pid), 2) ];
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 2 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:21 - [out = q[(1-_pid)]] (0:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->out;
		((P0 *)_this)->out = now.q[ Index((1-((int)((P0 *)_this)->_pid)), 2) ];
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 3 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:24 - [((nbuf<3))] (8:0:1 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (!((((int)((P0 *)_this)->nbuf)<3)))
			continue;
		/* merge: nbuf = (nbuf+1)(0, 4, 8) */
		reached[0][4] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->nbuf);
		((P0 *)_this)->nbuf = (((int)((P0 *)_this)->nbuf)+1);
#ifdef VAR_RANGES
		logval("p5:nbuf", ((int)((P0 *)_this)->nbuf));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 18: // STATE 5 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:27 - [((_pid%2))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		if (!((((int)((P0 *)_this)->_pid)%2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 6 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:27 - [source?ball] (0:0:1 - 1)
		reached[0][6] = 1;
		if (q_zero(now.source))
		{	if (boq != now.source) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.source) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((P0 *)_this)->ball;
		;
		((P0 *)_this)->ball = qrecv(now.source, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("p5:ball", ((P0 *)_this)->ball);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.source);
			sprintf(simtmp, "%d", ((P0 *)_this)->ball); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.source))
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
	case 20: // STATE 10 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:30 - [frames[NextFrame] = ball] (0:11:1 - 3)
		IfNotBlocked
		reached[0][10] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->frames[ Index(((int)((P0 *)_this)->NextFrame), 4) ]);
		((P0 *)_this)->frames[ Index(((P0 *)_this)->NextFrame, 4) ] = ((P0 *)_this)->ball;
#ifdef VAR_RANGES
		logval("p5:frames[p5:NextFrame]", ((int)((P0 *)_this)->frames[ Index(((int)((P0 *)_this)->NextFrame), 4) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 21: // STATE 11 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:31 - [out!ball,NextFrame,((FrameExp+3)%(3+1))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", ((P0 *)_this)->ball); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->NextFrame)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((((int)((P0 *)_this)->FrameExp)+3)%(3+1))); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, ((P0 *)_this)->ball, ((int)((P0 *)_this)->NextFrame), ((((int)((P0 *)_this)->FrameExp)+3)%(3+1)), 3);
		if (q_zero(((P0 *)_this)->out)) { boq = ((P0 *)_this)->out; };
		_m = 2; goto P999; /* 0 */
	case 22: // STATE 12 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:32 - [printf('MSC: nbuf: %d\\n',nbuf)] (0:57:1 - 1)
		IfNotBlocked
		reached[0][12] = 1;
		Printf("MSC: nbuf: %d\n", ((int)((P0 *)_this)->nbuf));
		/* merge: NextFrame = ((NextFrame+1)%(3+1))(57, 13, 57) */
		reached[0][13] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->NextFrame);
		((P0 *)_this)->NextFrame = ((((int)((P0 *)_this)->NextFrame)+1)%(3+1));
#ifdef VAR_RANGES
		logval("p5:NextFrame", ((int)((P0 *)_this)->NextFrame));
#endif
		;
		/* merge: .(goto)(0, 58, 57) */
		reached[0][58] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 23: // STATE 14 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:34 - [inp?ball,r,s] (0:0:3 - 1)
		reached[0][14] = 1;
		if (q_zero(((P0 *)_this)->inp))
		{	if (boq != ((P0 *)_this)->inp) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->ball;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->r);
		(trpt+1)->bup.ovals[2] = ((int)((P0 *)_this)->s);
		;
		((P0 *)_this)->ball = qrecv(((P0 *)_this)->inp, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("p5:ball", ((P0 *)_this)->ball);
#endif
		;
		((P0 *)_this)->r = qrecv(((P0 *)_this)->inp, XX-1, 1, 0);
#ifdef VAR_RANGES
		logval("p5:r", ((int)((P0 *)_this)->r));
#endif
		;
		((P0 *)_this)->s = qrecv(((P0 *)_this)->inp, XX-1, 2, 1);
#ifdef VAR_RANGES
		logval("p5:s", ((int)((P0 *)_this)->s));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", ((P0 *)_this)->ball); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->r)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->s)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(((P0 *)_this)->inp))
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
	case 24: // STATE 15 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:36 - [((r==FrameExp))] (22:0:0 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		if (!((((int)((P0 *)_this)->r)==((int)((P0 *)_this)->FrameExp))))
			continue;
		/* merge: printf('MSC: accept %e %d\\n',ball,r)(0, 16, 22) */
		reached[0][16] = 1;
		Printf("MSC: accept %e %d\n", ((P0 *)_this)->ball, ((int)((P0 *)_this)->r));
		_m = 3; goto P999; /* 1 */
	case 25: // STATE 17 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:39 - [((!((_pid%2))&&(ball==red)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][17] = 1;
		if (!(( !((((int)((P0 *)_this)->_pid)%2))&&(((P0 *)_this)->ball==3))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 26: // STATE 18 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:39 - [received_r = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][18] = 1;
		(trpt+1)->bup.oval = ((int)now.received_r);
		now.received_r = 1;
#ifdef VAR_RANGES
		logval("received_r", ((int)now.received_r));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 27: // STATE 19 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:40 - [((!((_pid%2))&&(ball==blue)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][19] = 1;
		if (!(( !((((int)((P0 *)_this)->_pid)%2))&&(((P0 *)_this)->ball==1))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 28: // STATE 20 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:40 - [received_b = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][20] = 1;
		(trpt+1)->bup.oval = ((int)now.received_b);
		now.received_b = 1;
#ifdef VAR_RANGES
		logval("received_b", ((int)now.received_b));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 29: // STATE 24 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:43 - [FrameExp = ((FrameExp+1)%(3+1))] (0:36:1 - 4)
		IfNotBlocked
		reached[0][24] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->FrameExp);
		((P0 *)_this)->FrameExp = ((((int)((P0 *)_this)->FrameExp)+1)%(3+1));
#ifdef VAR_RANGES
		logval("p5:FrameExp", ((int)((P0 *)_this)->FrameExp));
#endif
		;
		/* merge: .(goto)(0, 28, 36) */
		reached[0][28] = 1;
		;
		/* merge: .(goto)(0, 37, 36) */
		reached[0][37] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 30: // STATE 26 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:45 - [printf('MSC: reject\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][26] = 1;
		Printf("MSC: reject\n");
		_m = 3; goto P999; /* 0 */
	case 31: // STATE 29 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:50 - [(((((AckExp<=s)&&(s<NextFrame))||((AckExp<=s)&&(NextFrame<AckExp)))||((s<NextFrame)&&(NextFrame<AckExp))))] (36:0:2 - 1)
		IfNotBlocked
		reached[0][29] = 1;
		if (!(((((((int)((P0 *)_this)->AckExp)<=((int)((P0 *)_this)->s))&&(((int)((P0 *)_this)->s)<((int)((P0 *)_this)->NextFrame)))||((((int)((P0 *)_this)->AckExp)<=((int)((P0 *)_this)->s))&&(((int)((P0 *)_this)->NextFrame)<((int)((P0 *)_this)->AckExp))))||((((int)((P0 *)_this)->s)<((int)((P0 *)_this)->NextFrame))&&(((int)((P0 *)_this)->NextFrame)<((int)((P0 *)_this)->AckExp))))))
			continue;
		/* merge: nbuf = (nbuf-1)(36, 30, 36) */
		reached[0][30] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->nbuf);
		((P0 *)_this)->nbuf = (((int)((P0 *)_this)->nbuf)-1);
#ifdef VAR_RANGES
		logval("p5:nbuf", ((int)((P0 *)_this)->nbuf));
#endif
		;
		/* merge: printf('MSC: nbuf: %d\\n',nbuf)(36, 31, 36) */
		reached[0][31] = 1;
		Printf("MSC: nbuf: %d\n", ((int)((P0 *)_this)->nbuf));
		/* merge: AckExp = ((AckExp+1)%(3+1))(36, 32, 36) */
		reached[0][32] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->AckExp);
		((P0 *)_this)->AckExp = ((((int)((P0 *)_this)->AckExp)+1)%(3+1));
#ifdef VAR_RANGES
		logval("p5:AckExp", ((int)((P0 *)_this)->AckExp));
#endif
		;
		/* merge: .(goto)(0, 37, 36) */
		reached[0][37] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 32: // STATE 34 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:55 - [printf('MSC: %d %d %d\\n',AckExp,s,NextFrame)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][34] = 1;
		Printf("MSC: %d %d %d\n", ((int)((P0 *)_this)->AckExp), ((int)((P0 *)_this)->s), ((int)((P0 *)_this)->NextFrame));
		_m = 3; goto P999; /* 0 */
	case 33: // STATE 39 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:58 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][39] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 34: // STATE 40 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:59 - [NextFrame = AckExp] (0:54:2 - 1)
		IfNotBlocked
		reached[0][40] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->NextFrame);
		((P0 *)_this)->NextFrame = ((int)((P0 *)_this)->AckExp);
#ifdef VAR_RANGES
		logval("p5:NextFrame", ((int)((P0 *)_this)->NextFrame));
#endif
		;
		/* merge: printf('MSC: timeout\\n')(54, 41, 54) */
		reached[0][41] = 1;
		Printf("MSC: timeout\n");
		/* merge: i = 1(54, 42, 54) */
		reached[0][42] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->i);
		((P0 *)_this)->i = 1;
#ifdef VAR_RANGES
		logval("p5:i", ((int)((P0 *)_this)->i));
#endif
		;
		/* merge: .(goto)(0, 55, 54) */
		reached[0][55] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 35: // STATE 43 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:63 - [((i<=nbuf))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][43] = 1;
		if (!((((int)((P0 *)_this)->i)<=((int)((P0 *)_this)->nbuf))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 36: // STATE 44 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:65 - [((_pid%2))] (49:0:1 - 1)
		IfNotBlocked
		reached[0][44] = 1;
		if (!((((int)((P0 *)_this)->_pid)%2)))
			continue;
		/* merge: ball = frames[NextFrame](0, 45, 49) */
		reached[0][45] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->ball;
		((P0 *)_this)->ball = ((int)((P0 *)_this)->frames[ Index(((int)((P0 *)_this)->NextFrame), 4) ]);
#ifdef VAR_RANGES
		logval("p5:ball", ((P0 *)_this)->ball);
#endif
		;
		/* merge: .(goto)(0, 48, 49) */
		reached[0][48] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 37: // STATE 49 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:68 - [out!ball,NextFrame,((FrameExp+3)%(3+1))] (0:0:0 - 3)
		IfNotBlocked
		reached[0][49] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", ((P0 *)_this)->ball); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->NextFrame)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((((int)((P0 *)_this)->FrameExp)+3)%(3+1))); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, ((P0 *)_this)->ball, ((int)((P0 *)_this)->NextFrame), ((((int)((P0 *)_this)->FrameExp)+3)%(3+1)), 3);
		if (q_zero(((P0 *)_this)->out)) { boq = ((P0 *)_this)->out; };
		_m = 2; goto P999; /* 0 */
	case 38: // STATE 50 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:69 - [NextFrame = ((NextFrame+1)%(3+1))] (0:54:2 - 1)
		IfNotBlocked
		reached[0][50] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->NextFrame);
		((P0 *)_this)->NextFrame = ((((int)((P0 *)_this)->NextFrame)+1)%(3+1));
#ifdef VAR_RANGES
		logval("p5:NextFrame", ((int)((P0 *)_this)->NextFrame));
#endif
		;
		/* merge: i = (i+1)(54, 51, 54) */
		reached[0][51] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->i);
		((P0 *)_this)->i = (((int)((P0 *)_this)->i)+1);
#ifdef VAR_RANGES
		logval("p5:i", ((int)((P0 *)_this)->i));
#endif
		;
		/* merge: .(goto)(0, 55, 54) */
		reached[0][55] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 39: // STATE 60 - /home/dougct/Spin/Examples/Exercises/ex_6.pml:75 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][60] = 1;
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

