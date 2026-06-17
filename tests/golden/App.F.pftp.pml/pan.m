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

		 /* PROC :init: */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:15 - [(run userprc(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][1] = 1;
		if (!(addproc(II, 1, 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:15 - [(run userprc(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][2] = 1;
		if (!(addproc(II, 1, 0, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:16 - [(run present(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][3] = 1;
		if (!(addproc(II, 1, 1, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:16 - [(run present(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][4] = 1;
		if (!(addproc(II, 1, 1, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:17 - [(run session(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][5] = 1;
		if (!(addproc(II, 1, 2, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:17 - [(run session(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][6] = 1;
		if (!(addproc(II, 1, 2, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:18 - [(run fserver(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][7] = 1;
		if (!(addproc(II, 1, 3, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:18 - [(run fserver(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][8] = 1;
		if (!(addproc(II, 1, 3, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:19 - [(run fc(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][9] = 1;
		if (!(addproc(II, 1, 4, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 10 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:19 - [(run fc(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[6][10] = 1;
		if (!(addproc(II, 1, 4, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 11 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:20 - [(run data_link())] (0:0:0 - 1)
		IfNotBlocked
		reached[6][11] = 1;
		if (!(addproc(II, 1, 5, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 13 - /home/dougct/Spin/Examples/Book_1991/App.F.pftp.pml:22 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[6][13] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC data_link */
	case 15: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/App.F.datalink.h:9 - [flow_to_dll[0]?type,seq] (0:0:2 - 1)
		reached[5][1] = 1;
		if (q_zero(now.flow_to_dll[0]))
		{	if (boq != now.flow_to_dll[0]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_dll[0]) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P5 *)_this)->type);
		(trpt+1)->bup.ovals[1] = ((int)((P5 *)_this)->seq);
		;
		((P5 *)_this)->type = qrecv(now.flow_to_dll[0], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("data_link:type", ((int)((P5 *)_this)->type));
#endif
		;
		((P5 *)_this)->seq = qrecv(now.flow_to_dll[0], XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("data_link:seq", ((int)((P5 *)_this)->seq));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_dll[0]);
			sprintf(simtmp, "%d", ((int)((P5 *)_this)->type)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P5 *)_this)->seq)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_dll[0]))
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
	case 16: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/App.F.datalink.h:11 - [dll_to_flow[1]!type,seq] (0:0:0 - 1)
		IfNotBlocked
		reached[5][2] = 1;
		if (q_full(now.dll_to_flow[1]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.dll_to_flow[1]);
		sprintf(simtmp, "%d", ((int)((P5 *)_this)->type)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P5 *)_this)->seq)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.dll_to_flow[1], 0, ((int)((P5 *)_this)->type), ((int)((P5 *)_this)->seq), 2);
		if (q_zero(now.dll_to_flow[1])) { boq = now.dll_to_flow[1]; };
		_m = 2; goto P999; /* 0 */
	case 17: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/App.F.datalink.h:14 - [flow_to_dll[1]?type,seq] (0:0:2 - 1)
		reached[5][6] = 1;
		if (q_zero(now.flow_to_dll[1]))
		{	if (boq != now.flow_to_dll[1]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_dll[1]) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P5 *)_this)->type);
		(trpt+1)->bup.ovals[1] = ((int)((P5 *)_this)->seq);
		;
		((P5 *)_this)->type = qrecv(now.flow_to_dll[1], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("data_link:type", ((int)((P5 *)_this)->type));
#endif
		;
		((P5 *)_this)->seq = qrecv(now.flow_to_dll[1], XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("data_link:seq", ((int)((P5 *)_this)->seq));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_dll[1]);
			sprintf(simtmp, "%d", ((int)((P5 *)_this)->type)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P5 *)_this)->seq)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_dll[1]))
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
	case 18: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/App.F.datalink.h:16 - [dll_to_flow[0]!type,seq] (0:0:0 - 1)
		IfNotBlocked
		reached[5][7] = 1;
		if (q_full(now.dll_to_flow[0]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.dll_to_flow[0]);
		sprintf(simtmp, "%d", ((int)((P5 *)_this)->type)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P5 *)_this)->seq)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.dll_to_flow[0], 0, ((int)((P5 *)_this)->type), ((int)((P5 *)_this)->seq), 2);
		if (q_zero(now.dll_to_flow[0])) { boq = now.dll_to_flow[0]; };
		_m = 2; goto P999; /* 0 */
	case 19: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/App.F.datalink.h:20 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[5][14] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC fc */
	case 20: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:27 - [((((window<2)&&(len(ses_to_flow[n])>0))&&(len(flow_to_dll[n])<2)))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][1] = 1;
		if (!((((((int)((P4 *)_this)->window)<2)&&(q_len(now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ])>0))&&(q_len(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ])<2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 21: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:28 - [ses_to_flow[n]?type,x] (6:0:6 - 1)
		reached[4][2] = 1;
		if (q_zero(now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]))
		{	if (boq != now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(6);
		(trpt+1)->bup.ovals[0] = ((int)((P4 *)_this)->type);
		(trpt+1)->bup.ovals[1] = ((int)((P4 *)_this)->x);
		;
		((P4 *)_this)->type = qrecv(now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("fc:type", ((int)((P4 *)_this)->type));
#endif
		;
		((P4 *)_this)->x = qrecv(now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ], XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("fc:x", ((int)((P4 *)_this)->x));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", ((int)((P4 *)_this)->type)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P4 *)_this)->x)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.ses_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]))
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
		if (TstOnly) return 1; /* TT */
		/* dead 2: x */  (trpt+1)->bup.ovals[2] = ((P4 *)_this)->x;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P4 *)_this)->x = 0;
		/* merge: window = (window+1)(6, 3, 6) */
		reached[4][3] = 1;
		(trpt+1)->bup.ovals[3] = ((int)((P4 *)_this)->window);
		((P4 *)_this)->window = (((int)((P4 *)_this)->window)+1);
#ifdef VAR_RANGES
		logval("fc:window", ((int)((P4 *)_this)->window));
#endif
		;
		/* merge: busy[s] = 1(6, 4, 6) */
		reached[4][4] = 1;
		(trpt+1)->bup.ovals[4] = ((int)((P4 *)_this)->busy[ Index(((int)((P4 *)_this)->s), 4) ]);
		((P4 *)_this)->busy[ Index(((P4 *)_this)->s, 4) ] = 1;
#ifdef VAR_RANGES
		logval("fc:busy[fc:s]", ((int)((P4 *)_this)->busy[ Index(((int)((P4 *)_this)->s), 4) ]));
#endif
		;
		/* merge: O_buf[s] = type(6, 5, 6) */
		reached[4][5] = 1;
		(trpt+1)->bup.ovals[5] = ((int)((P4 *)_this)->O_buf[ Index(((int)((P4 *)_this)->s), 4) ]);
		((P4 *)_this)->O_buf[ Index(((P4 *)_this)->s, 4) ] = ((int)((P4 *)_this)->type);
#ifdef VAR_RANGES
		logval("fc:O_buf[fc:s]", ((int)((P4 *)_this)->O_buf[ Index(((int)((P4 *)_this)->s), 4) ]));
#endif
		;
		_m = 4; goto P999; /* 3 */
	case 22: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:32 - [flow_to_dll[n]!type,s] (0:0:0 - 1)
		IfNotBlocked
		reached[4][6] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", ((int)((P4 *)_this)->type)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P4 *)_this)->s)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ], 0, ((int)((P4 *)_this)->type), ((int)((P4 *)_this)->s), 2);
		if (q_zero(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ])) { boq = now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 23: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:34 - [((type!=sync))] (70:0:2 - 1)
		IfNotBlocked
		reached[4][7] = 1;
		if (!((((int)((P4 *)_this)->type)!=5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P4 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P4 *)_this)->type = 0;
		/* merge: s = ((s+1)%4)(70, 8, 70) */
		reached[4][8] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P4 *)_this)->s);
		((P4 *)_this)->s = ((((int)((P4 *)_this)->s)+1)%4);
#ifdef VAR_RANGES
		logval("fc:s", ((int)((P4 *)_this)->s));
#endif
		;
		/* merge: .(goto)(70, 21, 70) */
		reached[4][21] = 1;
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[4][71] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 24: // STATE 21 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:47 - [.(goto)] (0:70:0 - 2)
		IfNotBlocked
		reached[4][21] = 1;
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[4][71] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 25: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:36 - [((type==sync))] (17:0:3 - 1)
		IfNotBlocked
		reached[4][9] = 1;
		if (!((((int)((P4 *)_this)->type)==5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P4 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P4 *)_this)->type = 0;
		/* merge: window = 0(17, 10, 17) */
		reached[4][10] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P4 *)_this)->window);
		((P4 *)_this)->window = 0;
#ifdef VAR_RANGES
		logval("fc:window", ((int)((P4 *)_this)->window));
#endif
		;
		/* merge: s = 4(17, 11, 17) */
		reached[4][11] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P4 *)_this)->s);
		((P4 *)_this)->s = 4;
#ifdef VAR_RANGES
		logval("fc:s", ((int)((P4 *)_this)->s));
#endif
		;
		/* merge: .(goto)(0, 18, 17) */
		reached[4][18] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 26: // STATE 12 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:40 - [((s>0))] (17:0:2 - 1)
		IfNotBlocked
		reached[4][12] = 1;
		if (!((((int)((P4 *)_this)->s)>0)))
			continue;
		/* merge: s = (s-1)(17, 13, 17) */
		reached[4][13] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P4 *)_this)->s);
		((P4 *)_this)->s = (((int)((P4 *)_this)->s)-1);
#ifdef VAR_RANGES
		logval("fc:s", ((int)((P4 *)_this)->s));
#endif
		;
		/* merge: busy[s] = 0(17, 14, 17) */
		reached[4][14] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P4 *)_this)->busy[ Index(((int)((P4 *)_this)->s), 4) ]);
		((P4 *)_this)->busy[ Index(((P4 *)_this)->s, 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:busy[fc:s]", ((int)((P4 *)_this)->busy[ Index(((int)((P4 *)_this)->s), 4) ]));
#endif
		;
		/* merge: .(goto)(0, 18, 17) */
		reached[4][18] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 27: // STATE 15 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:43 - [((s==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][15] = 1;
		if (!((((int)((P4 *)_this)->s)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 28: // STATE 23 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:49 - [(((window>0)&&(busy[q]==0)))] (70:0:2 - 1)
		IfNotBlocked
		reached[4][23] = 1;
		if (!(((((int)((P4 *)_this)->window)>0)&&(((int)((P4 *)_this)->busy[ Index(((int)((P4 *)_this)->q), 4) ])==0))))
			continue;
		/* merge: window = (window-1)(70, 24, 70) */
		reached[4][24] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P4 *)_this)->window);
		((P4 *)_this)->window = (((int)((P4 *)_this)->window)-1);
#ifdef VAR_RANGES
		logval("fc:window", ((int)((P4 *)_this)->window));
#endif
		;
		/* merge: q = ((q+1)%4)(70, 25, 70) */
		reached[4][25] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P4 *)_this)->q);
		((P4 *)_this)->q = ((((int)((P4 *)_this)->q)+1)%4);
#ifdef VAR_RANGES
		logval("fc:q", ((int)((P4 *)_this)->q));
#endif
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[4][71] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 29: // STATE 27 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:62 - [((((timeout&&(len(flow_to_dll[n])<2))&&(window>0))&&(busy[q]==1)))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][27] = 1;
		if (!((((((trpt->tau)&1)&&(q_len(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ])<2))&&(((int)((P4 *)_this)->window)>0))&&(((int)((P4 *)_this)->busy[ Index(((int)((P4 *)_this)->q), 4) ])==1))))
			continue;
		_m = 1; goto P999; /* 0 */
	case 30: // STATE 28 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:63 - [flow_to_dll[n]!O_buf[q],q] (0:0:0 - 1)
		IfNotBlocked
		reached[4][28] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", ((int)((P4 *)_this)->O_buf[ Index(((int)((P4 *)_this)->q), 4) ])); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P4 *)_this)->q)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ], 0, ((int)((P4 *)_this)->O_buf[ Index(((int)((P4 *)_this)->q), 4) ]), ((int)((P4 *)_this)->q), 2);
		if (q_zero(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ])) { boq = now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 31: // STATE 30 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:70 - [dll_to_flow[n]?type,m] (0:0:2 - 1)
		reached[4][30] = 1;
		if (q_zero(now.dll_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]))
		{	if (boq != now.dll_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.dll_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P4 *)_this)->type);
		(trpt+1)->bup.ovals[1] = ((int)((P4 *)_this)->m);
		;
		((P4 *)_this)->type = qrecv(now.dll_to_flow[ Index(((int)((P4 *)_this)->n), 2) ], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("fc:type", ((int)((P4 *)_this)->type));
#endif
		;
		((P4 *)_this)->m = qrecv(now.dll_to_flow[ Index(((int)((P4 *)_this)->n), 2) ], XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("fc:m", ((int)((P4 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.dll_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", ((int)((P4 *)_this)->type)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P4 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.dll_to_flow[ Index(((int)((P4 *)_this)->n), 2) ]))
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
	case 32: // STATE 31 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:73 - [((type==ack))] (70:0:2 - 1)
		IfNotBlocked
		reached[4][31] = 1;
		if (!((((int)((P4 *)_this)->type)==14)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P4 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P4 *)_this)->type = 0;
		/* merge: busy[m] = 0(0, 32, 70) */
		reached[4][32] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P4 *)_this)->busy[ Index(((int)((P4 *)_this)->m), 4) ]);
		((P4 *)_this)->busy[ Index(((P4 *)_this)->m, 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:busy[fc:m]", ((int)((P4 *)_this)->busy[ Index(((int)((P4 *)_this)->m), 4) ]));
#endif
		;
		/* merge: .(goto)(0, 65, 70) */
		reached[4][65] = 1;
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[4][71] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 33: // STATE 34 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:77 - [((type==sync))] (0:0:1 - 1)
		IfNotBlocked
		reached[4][34] = 1;
		if (!((((int)((P4 *)_this)->type)==5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P4 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P4 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 34: // STATE 35 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:78 - [flow_to_dll[n]!sync_ack,m] (0:0:0 - 1)
		IfNotBlocked
		reached[4][35] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P4 *)_this)->m)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ], 0, 13, ((int)((P4 *)_this)->m), 2);
		if (q_zero(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ])) { boq = now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 35: // STATE 36 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:79 - [m = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[4][36] = 1;
		(trpt+1)->bup.oval = ((int)((P4 *)_this)->m);
		((P4 *)_this)->m = 0;
#ifdef VAR_RANGES
		logval("fc:m", ((int)((P4 *)_this)->m));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 36: // STATE 37 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:81 - [((m<4))] (42:0:2 - 1)
		IfNotBlocked
		reached[4][37] = 1;
		if (!((((int)((P4 *)_this)->m)<4)))
			continue;
		/* merge: received[m] = 0(42, 38, 42) */
		reached[4][38] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P4 *)_this)->received[ Index(((int)((P4 *)_this)->m), 4) ]);
		((P4 *)_this)->received[ Index(((P4 *)_this)->m, 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:received[fc:m]", ((int)((P4 *)_this)->received[ Index(((int)((P4 *)_this)->m), 4) ]));
#endif
		;
		/* merge: m = (m+1)(42, 39, 42) */
		reached[4][39] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P4 *)_this)->m);
		((P4 *)_this)->m = (((int)((P4 *)_this)->m)+1);
#ifdef VAR_RANGES
		logval("fc:m", ((int)((P4 *)_this)->m));
#endif
		;
		/* merge: .(goto)(0, 43, 42) */
		reached[4][43] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 37: // STATE 40 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:84 - [((m==4))] (44:0:1 - 1)
		IfNotBlocked
		reached[4][40] = 1;
		if (!((((int)((P4 *)_this)->m)==4)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: m */  (trpt+1)->bup.oval = ((P4 *)_this)->m;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P4 *)_this)->m = 0;
		/* merge: goto :b13(0, 41, 44) */
		reached[4][41] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 38: // STATE 46 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:88 - [((type==sync_ack))] (0:0:1 - 1)
		IfNotBlocked
		reached[4][46] = 1;
		if (!((((int)((P4 *)_this)->type)==13)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P4 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P4 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 39: // STATE 47 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:89 - [flow_to_ses[n]!sync_ack,m] (0:0:0 - 1)
		IfNotBlocked
		reached[4][47] = 1;
		if (q_full(now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P4 *)_this)->m)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ], 0, 13, ((int)((P4 *)_this)->m), 2);
		if (q_zero(now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ])) { boq = now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 40: // STATE 48 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:90 - [((((type!=ack)&&(type!=sync))&&(type!=sync_ack)))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][48] = 1;
		if (!((((((int)((P4 *)_this)->type)!=14)&&(((int)((P4 *)_this)->type)!=5))&&(((int)((P4 *)_this)->type)!=13))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 41: // STATE 49 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:93 - [((received[m]==1))] (55:0:1 - 1)
		IfNotBlocked
		reached[4][49] = 1;
		if (!((((int)((P4 *)_this)->received[ Index(((int)((P4 *)_this)->m), 4) ])==1)))
			continue;
		/* merge: x = (((0<(p-m))&&((p-m)<=2))||((0<((p-m)+4))&&(((p-m)+4)<=2)))(0, 50, 55) */
		reached[4][50] = 1;
		(trpt+1)->bup.oval = ((int)((P4 *)_this)->x);
		((P4 *)_this)->x = (((0<(((int)((P4 *)_this)->p)-((int)((P4 *)_this)->m)))&&((((int)((P4 *)_this)->p)-((int)((P4 *)_this)->m))<=2))||((0<((((int)((P4 *)_this)->p)-((int)((P4 *)_this)->m))+4))&&(((((int)((P4 *)_this)->p)-((int)((P4 *)_this)->m))+4)<=2)));
#ifdef VAR_RANGES
		logval("fc:x", ((int)((P4 *)_this)->x));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 42: // STATE 52 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:97 - [(x)] (0:0:1 - 1)
		IfNotBlocked
		reached[4][52] = 1;
		if (!(((int)((P4 *)_this)->x)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: x */  (trpt+1)->bup.oval = ((P4 *)_this)->x;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P4 *)_this)->x = 0;
		_m = 3; goto P999; /* 0 */
	case 43: // STATE 53 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:97 - [flow_to_dll[n]!ack,m] (0:0:0 - 1)
		IfNotBlocked
		reached[4][53] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P4 *)_this)->m)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ], 0, 14, ((int)((P4 *)_this)->m), 2);
		if (q_zero(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ])) { boq = now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 44: // STATE 54 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:98 - [(!(x))] (0:0:1 - 1)
		IfNotBlocked
		reached[4][54] = 1;
		if (!( !(((int)((P4 *)_this)->x))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: x */  (trpt+1)->bup.oval = ((P4 *)_this)->x;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P4 *)_this)->x = 0;
		_m = 3; goto P999; /* 0 */
	case 45: // STATE 57 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:101 - [((received[m]==0))] (70:0:3 - 1)
		IfNotBlocked
		reached[4][57] = 1;
		if (!((((int)((P4 *)_this)->received[ Index(((int)((P4 *)_this)->m), 4) ])==0)))
			continue;
		/* merge: I_buf[m] = type(70, 58, 70) */
		reached[4][58] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P4 *)_this)->I_buf[ Index(((int)((P4 *)_this)->m), 4) ]);
		((P4 *)_this)->I_buf[ Index(((P4 *)_this)->m, 4) ] = ((int)((P4 *)_this)->type);
#ifdef VAR_RANGES
		logval("fc:I_buf[fc:m]", ((int)((P4 *)_this)->I_buf[ Index(((int)((P4 *)_this)->m), 4) ]));
#endif
		;
		/* merge: received[m] = 1(70, 59, 70) */
		reached[4][59] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P4 *)_this)->received[ Index(((int)((P4 *)_this)->m), 4) ]);
		((P4 *)_this)->received[ Index(((P4 *)_this)->m, 4) ] = 1;
#ifdef VAR_RANGES
		logval("fc:received[fc:m]", ((int)((P4 *)_this)->received[ Index(((int)((P4 *)_this)->m), 4) ]));
#endif
		;
		/* merge: received[(((m-2)+4)%4)] = 0(70, 60, 70) */
		reached[4][60] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P4 *)_this)->received[ Index((((((int)((P4 *)_this)->m)-2)+4)%4), 4) ]);
		((P4 *)_this)->received[ Index((((((P4 *)_this)->m-2)+4)%4), 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:received[(((fc:m-2)+4)%4)]", ((int)((P4 *)_this)->received[ Index((((((int)((P4 *)_this)->m)-2)+4)%4), 4) ]));
#endif
		;
		/* merge: .(goto)(0, 63, 70) */
		reached[4][63] = 1;
		;
		/* merge: .(goto)(0, 65, 70) */
		reached[4][65] = 1;
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[4][71] = 1;
		;
		_m = 3; goto P999; /* 6 */
	case 46: // STATE 66 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:109 - [((((received[p]==1)&&(len(flow_to_ses[n])<2))&&(len(flow_to_dll[n])<2)))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][66] = 1;
		if (!((((((int)((P4 *)_this)->received[ Index(((int)((P4 *)_this)->p), 4) ])==1)&&(q_len(now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ])<2))&&(q_len(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ])<2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 47: // STATE 67 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:110 - [flow_to_ses[n]!I_buf[p],0] (0:0:0 - 1)
		IfNotBlocked
		reached[4][67] = 1;
		if (q_full(now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", ((int)((P4 *)_this)->I_buf[ Index(((int)((P4 *)_this)->p), 4) ])); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ], 0, ((int)((P4 *)_this)->I_buf[ Index(((int)((P4 *)_this)->p), 4) ]), 0, 2);
		if (q_zero(now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ])) { boq = now.flow_to_ses[ Index(((int)((P4 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 48: // STATE 68 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:111 - [flow_to_dll[n]!ack,p] (0:0:0 - 1)
		IfNotBlocked
		reached[4][68] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P4 *)_this)->p)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ], 0, 14, ((int)((P4 *)_this)->p), 2);
		if (q_zero(now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ])) { boq = now.flow_to_dll[ Index(((int)((P4 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 49: // STATE 69 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:112 - [p = ((p+1)%4)] (0:0:1 - 1)
		IfNotBlocked
		reached[4][69] = 1;
		(trpt+1)->bup.oval = ((int)((P4 *)_this)->p);
		((P4 *)_this)->p = ((((int)((P4 *)_this)->p)+1)%4);
#ifdef VAR_RANGES
		logval("fc:p", ((int)((P4 *)_this)->p));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 50: // STATE 73 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:114 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[4][73] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC fserver */
	case 51: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:8 - [ses_to_fsrv[n]?create] (0:0:0 - 1)
		reached[3][1] = 1;
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
		{	if (boq != now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (10 != qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 10); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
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
	case 52: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:10 - [fsrv_to_ses[n]!reject] (0:0:0 - 1)
		IfNotBlocked
		reached[3][2] = 1;
		if (q_full(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ], 0, 6, 0, 1);
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ])) { boq = now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 53: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:11 - [fsrv_to_ses[n]!accept] (0:0:0 - 1)
		IfNotBlocked
		reached[3][3] = 1;
		if (q_full(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ], 0, 15, 0, 1);
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ])) { boq = now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 54: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:13 - [ses_to_fsrv[n]?data] (0:0:0 - 1)
		reached[3][4] = 1;
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
		{	if (boq != now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (9 != qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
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
	case 55: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:14 - [ses_to_fsrv[n]?eof] (0:0:0 - 1)
		reached[3][5] = 1;
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
		{	if (boq != now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (8 != qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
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
	case 56: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:15 - [ses_to_fsrv[n]?close] (0:0:0 - 1)
		reached[3][7] = 1;
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
		{	if (boq != now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (12 != qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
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
	case 57: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:18 - [ses_to_fsrv[n]?open] (0:0:0 - 1)
		reached[3][14] = 1;
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
		{	if (boq != now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (7 != qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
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
	case 58: // STATE 15 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:20 - [fsrv_to_ses[n]!reject] (0:0:0 - 1)
		IfNotBlocked
		reached[3][15] = 1;
		if (q_full(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ], 0, 6, 0, 1);
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ])) { boq = now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 59: // STATE 16 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:21 - [fsrv_to_ses[n]!accept] (0:0:0 - 1)
		IfNotBlocked
		reached[3][16] = 1;
		if (q_full(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ], 0, 15, 0, 1);
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ])) { boq = now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 60: // STATE 17 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:23 - [fsrv_to_ses[n]!data] (0:0:0 - 1)
		IfNotBlocked
		reached[3][17] = 1;
		if (q_full(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ], 0, 9, 0, 1);
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ])) { boq = now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 61: // STATE 19 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:24 - [ses_to_fsrv[n]?close] (0:0:0 - 1)
		reached[3][19] = 1;
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
		{	if (boq != now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (12 != qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P3 *)_this)->n), 2) ]))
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
	case 62: // STATE 21 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:25 - [fsrv_to_ses[n]!eof] (0:0:0 - 1)
		IfNotBlocked
		reached[3][21] = 1;
		if (q_full(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ], 0, 8, 0, 1);
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ])) { boq = now.fsrv_to_ses[ Index(((int)((P3 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 63: // STATE 31 - /home/dougct/Spin/Examples/Book_1991/App.F.fserver.h:29 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[3][31] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC session */
	case 64: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:11 - [pres_to_ses[n]?type] (0:0:1 - 1)
		reached[2][1] = 1;
		if (q_zero(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->type);
		;
		((P2 *)_this)->type = qrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("session:type", ((int)((P2 *)_this)->type));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", ((int)((P2 *)_this)->type)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 65: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:13 - [((type==transfer))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (!((((int)((P2 *)_this)->type)==4)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P2 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 66: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:15 - [((type!=transfer))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][4] = 1;
		if (!((((int)((P2 *)_this)->type)!=4)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P2 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 67: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:17 - [flow_to_ses[n]?type,0] (0:0:1 - 1)
		reached[2][7] = 1;
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (0 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 1, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->type);
		;
		((P2 *)_this)->type = qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("session:type", ((int)((P2 *)_this)->type));
#endif
		;
		qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", ((int)((P2 *)_this)->type)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 68: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:19 - [((type==connect))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][8] = 1;
		if (!((((int)((P2 *)_this)->type)==11)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P2 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 69: // STATE 10 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:21 - [((type!=connect))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][10] = 1;
		if (!((((int)((P2 *)_this)->type)!=11)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P2 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 70: // STATE 16 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:26 - [ses_to_fsrv[n]!create] (0:0:0 - 3)
		IfNotBlocked
		reached[2][16] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 10); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 10, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 71: // STATE 17 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:28 - [fsrv_to_ses[n]?reject] (0:0:0 - 1)
		reached[2][17] = 1;
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (6 != qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 72: // STATE 18 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:29 - [ses_to_flow[n]!reject,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][18] = 1;
		if (q_full(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ], 0, 6, 0, 2);
		if (q_zero(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 73: // STATE 20 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:31 - [fsrv_to_ses[n]?accept] (0:0:0 - 1)
		reached[2][20] = 1;
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (15 != qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 74: // STATE 21 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:32 - [ses_to_flow[n]!accept,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][21] = 1;
		if (q_full(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ], 0, 15, 0, 2);
		if (q_zero(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 75: // STATE 26 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:37 - [flow_to_ses[n]?data,0] (0:0:0 - 1)
		reached[2][26] = 1;
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (9 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 76: // STATE 27 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:38 - [ses_to_fsrv[n]!data] (0:0:0 - 1)
		IfNotBlocked
		reached[2][27] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 9, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 77: // STATE 28 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:39 - [flow_to_ses[n]?eof,0] (0:0:0 - 1)
		reached[2][28] = 1;
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (8 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 78: // STATE 29 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:40 - [ses_to_fsrv[n]!eof] (0:0:0 - 1)
		IfNotBlocked
		reached[2][29] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 8, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 79: // STATE 31 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:42 - [pres_to_ses[n]?transfer] (0:0:0 - 1)
		reached[2][31] = 1;
		if (q_zero(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (4 != qrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 80: // STATE 32 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:43 - [ses_to_pres[n]!reject,NON_FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][32] = 1;
		if (q_full(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ], 0, 6, 2, 2);
		if (q_zero(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 81: // STATE 33 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:44 - [flow_to_ses[n]?close,0] (0:0:0 - 1)
		reached[2][33] = 1;
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (12 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 82: // STATE 34 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:45 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][34] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 12, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 83: // STATE 36 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:47 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[2][36] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 84: // STATE 37 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:48 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][37] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 12, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 85: // STATE 42 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:52 - [ses_to_flow[n]!close,0] (0:0:0 - 5)
		IfNotBlocked
		reached[2][42] = 1;
		if (q_full(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ], 0, 12, 0, 2);
		if (q_zero(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 86: // STATE 44 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:56 - [ses_to_fsrv[n]!open] (0:0:0 - 2)
		IfNotBlocked
		reached[2][44] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 7, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 87: // STATE 45 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:58 - [fsrv_to_ses[n]?reject] (0:0:0 - 1)
		reached[2][45] = 1;
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (6 != qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 88: // STATE 46 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:59 - [ses_to_pres[n]!reject,FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][46] = 1;
		if (q_full(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ], 0, 6, 3, 2);
		if (q_zero(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 89: // STATE 48 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:61 - [fsrv_to_ses[n]?accept] (0:0:0 - 1)
		reached[2][48] = 1;
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (15 != qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 90: // STATE 52 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:65 - [ses_to_flow[n]!sync,toggle] (0:0:0 - 2)
		IfNotBlocked
		reached[2][52] = 1;
		if (q_full(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P2 *)_this)->toggle)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ], 0, 5, ((int)((P2 *)_this)->toggle), 2);
		if (q_zero(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 91: // STATE 53 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:68 - [flow_to_ses[n]?sync_ack,type] (0:0:1 - 1)
		reached[2][53] = 1;
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (13 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->type);
		;
		((P2 *)_this)->type = qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("session:type", ((int)((P2 *)_this)->type));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P2 *)_this)->type)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 92: // STATE 54 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:70 - [((type!=toggle))] (64:0:1 - 1)
		IfNotBlocked
		reached[2][54] = 1;
		if (!((((int)((P2 *)_this)->type)!=((int)((P2 *)_this)->toggle))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P2 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->type = 0;
		/* merge: .(goto)(0, 58, 64) */
		reached[2][58] = 1;
		;
		/* merge: .(goto)(0, 65, 64) */
		reached[2][65] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 93: // STATE 55 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:71 - [((type==toggle))] (66:0:1 - 1)
		IfNotBlocked
		reached[2][55] = 1;
		if (!((((int)((P2 *)_this)->type)==((int)((P2 *)_this)->toggle))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P2 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->type = 0;
		/* merge: goto :b5(0, 56, 66) */
		reached[2][56] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 94: // STATE 60 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:74 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[2][60] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 95: // STATE 61 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:75 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][61] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 12, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 96: // STATE 62 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:76 - [ses_to_pres[n]!reject,FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][62] = 1;
		if (q_full(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ], 0, 6, 3, 2);
		if (q_zero(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 97: // STATE 67 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:79 - [toggle = (1-toggle)] (0:0:1 - 1)
		IfNotBlocked
		reached[2][67] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->toggle);
		((P2 *)_this)->toggle = (1-((int)((P2 *)_this)->toggle));
#ifdef VAR_RANGES
		logval("session:toggle", ((int)((P2 *)_this)->toggle));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 98: // STATE 68 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:81 - [ses_to_flow[n]!connect,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][68] = 1;
		if (q_full(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ], 0, 11, 0, 2);
		if (q_zero(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 99: // STATE 69 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:83 - [flow_to_ses[n]?reject,0] (0:0:0 - 1)
		reached[2][69] = 1;
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (6 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 100: // STATE 70 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:84 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][70] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 12, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 101: // STATE 71 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:85 - [ses_to_pres[n]!reject,FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][71] = 1;
		if (q_full(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ], 0, 6, 3, 2);
		if (q_zero(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 102: // STATE 73 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:87 - [flow_to_ses[n]?connect,0] (0:0:0 - 1)
		reached[2][73] = 1;
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (11 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 103: // STATE 74 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:88 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][74] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 12, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 104: // STATE 75 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:89 - [ses_to_pres[n]!reject,NON_FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][75] = 1;
		if (q_full(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ], 0, 6, 2, 2);
		if (q_zero(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 105: // STATE 77 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:91 - [flow_to_ses[n]?accept,0] (0:0:0 - 1)
		reached[2][77] = 1;
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (15 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 106: // STATE 79 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:93 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[2][79] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 107: // STATE 80 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:94 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][80] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 12, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 108: // STATE 81 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:95 - [ses_to_pres[n]!reject,FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][81] = 1;
		if (q_full(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ], 0, 6, 3, 2);
		if (q_zero(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 109: // STATE 85 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:100 - [fsrv_to_ses[n]?data] (0:0:0 - 1)
		reached[2][85] = 1;
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (9 != qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 110: // STATE 86 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:101 - [ses_to_flow[n]!data,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][86] = 1;
		if (q_full(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ], 0, 9, 0, 2);
		if (q_zero(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 111: // STATE 87 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:102 - [fsrv_to_ses[n]?eof] (0:0:0 - 1)
		reached[2][87] = 1;
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (8 != qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.fsrv_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 112: // STATE 88 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:103 - [ses_to_flow[n]!eof,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][88] = 1;
		if (q_full(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ], 0, 8, 0, 2);
		if (q_zero(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 113: // STATE 89 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:104 - [status = COMPLETE] (0:0:1 - 1)
		IfNotBlocked
		reached[2][89] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->status);
		((P2 *)_this)->status = 1;
#ifdef VAR_RANGES
		logval("session:status", ((int)((P2 *)_this)->status));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 114: // STATE 91 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:106 - [pres_to_ses[n]?abort] (0:0:0 - 1)
		reached[2][91] = 1;
		if (q_zero(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (16 != qrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 16); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 115: // STATE 92 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:107 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][92] = 1;
		if (q_full(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ], 0, 12, 0, 1);
		if (q_zero(now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_fsrv[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 116: // STATE 93 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:108 - [ses_to_flow[n]!close,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][93] = 1;
		if (q_full(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ], 0, 12, 0, 2);
		if (q_zero(now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_flow[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 117: // STATE 94 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:109 - [status = FATAL] (0:0:1 - 1)
		IfNotBlocked
		reached[2][94] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->status);
		((P2 *)_this)->status = 3;
#ifdef VAR_RANGES
		logval("session:status", ((int)((P2 *)_this)->status));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 118: // STATE 99 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:114 - [pres_to_ses[n]?abort] (0:0:0 - 1)
		reached[2][99] = 1;
		if (q_zero(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (16 != qrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 16); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.pres_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 119: // STATE 100 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:115 - [flow_to_ses[n]?close,0] (0:0:0 - 1)
		reached[2][100] = 1;
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
		{	if (boq != now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (12 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.flow_to_ses[ Index(((int)((P2 *)_this)->n), 2) ]))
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
	case 120: // STATE 101 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:117 - [((status==COMPLETE))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][101] = 1;
		if (!((((int)((P2 *)_this)->status)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: status */  (trpt+1)->bup.oval = ((P2 *)_this)->status;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->status = 0;
		_m = 3; goto P999; /* 0 */
	case 121: // STATE 102 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:118 - [ses_to_pres[n]!accept,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][102] = 1;
		if (q_full(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ], 0, 15, 0, 2);
		if (q_zero(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 122: // STATE 103 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:119 - [((status!=COMPLETE))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][103] = 1;
		if (!((((int)((P2 *)_this)->status)!=1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 123: // STATE 104 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:120 - [ses_to_pres[n]!reject,status] (0:0:0 - 1)
		IfNotBlocked
		reached[2][104] = 1;
		if (q_full(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P2 *)_this)->status)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ], 0, 6, ((int)((P2 *)_this)->status), 2);
		if (q_zero(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 124: // STATE 108 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:123 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[2][108] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 125: // STATE 109 - /home/dougct/Spin/Examples/Book_1991/App.F.session.h:124 - [ses_to_pres[n]!reject,FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][109] = 1;
		if (q_full(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ], 0, 6, 3, 2);
		if (q_zero(now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ])) { boq = now.ses_to_pres[ Index(((int)((P2 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */

		 /* PROC present */
	case 126: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:10 - [use_to_pres[n]?transfer] (0:0:0 - 1)
		reached[1][1] = 1;
		if (q_zero(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
		{	if (boq != now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (4 != qrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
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
	case 127: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:11 - [uabort = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->uabort);
		((P1 *)_this)->uabort = 0;
#ifdef VAR_RANGES
		logval("present:uabort", ((int)((P1 *)_this)->uabort));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 128: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:13 - [use_to_pres[n]?abort] (0:0:0 - 1)
		reached[1][4] = 1;
		if (q_zero(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
		{	if (boq != now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (16 != qrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 16); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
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
	case 129: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:18 - [pres_to_ses[n]!transfer] (0:0:0 - 5)
		IfNotBlocked
		reached[1][9] = 1;
		if (q_full(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ], 0, 4, 0, 1);
		if (q_zero(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ])) { boq = now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 130: // STATE 10 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:20 - [use_to_pres[n]?abort] (0:0:0 - 1)
		reached[1][10] = 1;
		if (q_zero(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
		{	if (boq != now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (16 != qrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 16); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.use_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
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
	case 131: // STATE 11 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:22 - [(!(uabort))] (13:0:2 - 1)
		IfNotBlocked
		reached[1][11] = 1;
		if (!( !(((int)((P1 *)_this)->uabort))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: uabort */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P1 *)_this)->uabort;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->uabort = 0;
		/* merge: uabort = 1(0, 12, 13) */
		reached[1][12] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->uabort);
		((P1 *)_this)->uabort = 1;
#ifdef VAR_RANGES
		logval("present:uabort", ((int)((P1 *)_this)->uabort));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 132: // STATE 13 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:24 - [pres_to_ses[n]!abort] (0:0:0 - 1)
		IfNotBlocked
		reached[1][13] = 1;
		if (q_full(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 16); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ], 0, 16, 0, 1);
		if (q_zero(now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ])) { boq = now.pres_to_ses[ Index(((int)((P1 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 133: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:25 - [(uabort)] (28:0:0 - 1)
		IfNotBlocked
		reached[1][14] = 1;
		if (!(((int)((P1 *)_this)->uabort)))
			continue;
		/* merge: assert(((1+1)!=2))(0, 15, 28) */
		reached[1][15] = 1;
		spin_assert(((1+1)!=2), "((1+1)!=2)", II, tt, t);
		/* merge: .(goto)(0, 17, 28) */
		reached[1][17] = 1;
		;
		/* merge: .(goto)(0, 29, 28) */
		reached[1][29] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 134: // STATE 18 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:28 - [ses_to_pres[n]?accept,0] (0:0:0 - 1)
		reached[1][18] = 1;
		if (q_zero(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
		{	if (boq != now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (15 != qrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], 0, 0, 0)) continue;
		if (0 != qrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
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
	case 135: // STATE 20 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:30 - [ses_to_pres[n]?reject,status] (0:0:1 - 1)
		reached[1][20] = 1;
		if (q_zero(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
		{	if (boq != now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (6 != qrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->status);
		;
		((P1 *)_this)->status = qrecv(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ], XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("present:status", ((int)((P1 *)_this)->status));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->status)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.ses_to_pres[ Index(((int)((P1 *)_this)->n), 2) ]))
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
	case 136: // STATE 21 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:32 - [(((status==FATAL)||uabort))] (0:0:2 - 1)
		IfNotBlocked
		reached[1][21] = 1;
		if (!(((((int)((P1 *)_this)->status)==3)||((int)((P1 *)_this)->uabort))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: status */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P1 *)_this)->status;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->status = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 1: uabort */  (trpt+1)->bup.ovals[1] = ((P1 *)_this)->uabort;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->uabort = 0;
		_m = 3; goto P999; /* 0 */
	case 137: // STATE 23 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:34 - [(((status==NON_FATAL)&&!(uabort)))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][23] = 1;
		if (!(((((int)((P1 *)_this)->status)==2)&& !(((int)((P1 *)_this)->uabort)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: status */  (trpt+1)->bup.oval = ((P1 *)_this)->status;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->status = 0;
		_m = 3; goto P999; /* 0 */
	case 138: // STATE 31 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:39 - [pres_to_use[n]!accept] (0:0:0 - 3)
		IfNotBlocked
		reached[1][31] = 1;
		if (q_full(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ], 0, 15, 0, 1);
		if (q_zero(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ])) { boq = now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 139: // STATE 33 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:42 - [pres_to_use[n]!reject] (0:0:0 - 2)
		IfNotBlocked
		reached[1][33] = 1;
		if (q_full(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ], 0, 6, 0, 1);
		if (q_zero(now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ])) { boq = now.pres_to_use[ Index(((int)((P1 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */

		 /* PROC userprc */
	case 140: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/App.F.user.h:7 - [use_to_pres[n]!transfer] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (q_full(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ], 0, 4, 0, 1);
		if (q_zero(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ])) { boq = now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 141: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/App.F.user.h:9 - [pres_to_use[n]?accept] (0:0:1 - 1)
		reached[0][2] = 1;
		if (q_zero(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]))
		{	if (boq != now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (15 != qrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]))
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
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 4; goto P999; /* 0 */
	case 142: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/App.F.user.h:10 - [pres_to_use[n]?reject] (0:0:1 - 1)
		reached[0][4] = 1;
		if (q_zero(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]))
		{	if (boq != now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (6 != qrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]))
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
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 4; goto P999; /* 0 */
	case 143: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/App.F.user.h:11 - [use_to_pres[n]!abort] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		if (q_full(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 16); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ], 0, 16, 0, 1);
		if (q_zero(now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ])) { boq = now.use_to_pres[ Index(((int)((P0 *)_this)->n), 2) ]; };
		_m = 2; goto P999; /* 0 */
	case 144: // STATE 10 - /home/dougct/Spin/Examples/Book_1991/App.F.user.h:15 - [pres_to_use[n]?accept] (0:0:1 - 1)
		reached[0][10] = 1;
		if (q_zero(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]))
		{	if (boq != now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (15 != qrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 15); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]))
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
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 4; goto P999; /* 0 */
	case 145: // STATE 12 - /home/dougct/Spin/Examples/Book_1991/App.F.user.h:16 - [pres_to_use[n]?reject] (0:0:1 - 1)
		reached[0][12] = 1;
		if (q_zero(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]))
		{	if (boq != now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]) continue;
		} else
		{	if (boq != -1) continue;
		}
		if (q_len(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		if (6 != qrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.pres_to_use[ Index(((int)((P0 *)_this)->n), 2) ]))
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
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 4; goto P999; /* 0 */
	case 146: // STATE 17 - /home/dougct/Spin/Examples/Book_1991/App.F.user.h:20 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][17] = 1;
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

