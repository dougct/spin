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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:14 - [(run userprc(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][1] = 1;
		if (!(addproc(II, 1, 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:14 - [(run userprc(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][2] = 1;
		if (!(addproc(II, 1, 0, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:15 - [(run present(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][3] = 1;
		if (!(addproc(II, 1, 1, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:15 - [(run present(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][4] = 1;
		if (!(addproc(II, 1, 1, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:16 - [(run session(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][5] = 1;
		if (!(addproc(II, 1, 2, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:16 - [(run session(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][6] = 1;
		if (!(addproc(II, 1, 2, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:17 - [(run fserver(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][7] = 1;
		if (!(addproc(II, 1, 3, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:17 - [(run fserver(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[4][8] = 1;
		if (!(addproc(II, 1, 3, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:18 - [flow_to_ses[0] = ses_to_flow[1]] (0:12:2 - 1)
		IfNotBlocked
		reached[4][9] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = now.flow_to_ses[0];
		now.flow_to_ses[0] = now.ses_to_flow[1];
		/* merge: flow_to_ses[1] = ses_to_flow[0](12, 10, 12) */
		reached[4][10] = 1;
		(trpt+1)->bup.ovals[1] = now.flow_to_ses[1];
		now.flow_to_ses[1] = now.ses_to_flow[0];
		_m = 3; goto P999; /* 1 */
	case 12: // STATE 12 - /home/dougct/Spin/Examples/Book_1991/p337.pftp.ses.pml:21 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[4][12] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC fserver */
	case 13: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:8 - [ses_to_fsrv[n]?create] (0:0:0 - 1)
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
	case 14: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:10 - [fsrv_to_ses[n]!reject] (0:0:0 - 1)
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
	case 15: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:11 - [fsrv_to_ses[n]!accept] (0:0:0 - 1)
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
	case 16: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:13 - [ses_to_fsrv[n]?data] (0:0:0 - 1)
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
	case 17: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:14 - [ses_to_fsrv[n]?eof] (0:0:0 - 1)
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
	case 18: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:15 - [ses_to_fsrv[n]?close] (0:0:0 - 1)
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
	case 19: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:18 - [ses_to_fsrv[n]?open] (0:0:0 - 1)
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
	case 20: // STATE 15 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:20 - [fsrv_to_ses[n]!reject] (0:0:0 - 1)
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
	case 21: // STATE 16 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:21 - [fsrv_to_ses[n]!accept] (0:0:0 - 1)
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
	case 22: // STATE 17 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:23 - [fsrv_to_ses[n]!data] (0:0:0 - 1)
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
	case 23: // STATE 19 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:24 - [ses_to_fsrv[n]?close] (0:0:0 - 1)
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
	case 24: // STATE 21 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:25 - [fsrv_to_ses[n]!eof] (0:0:0 - 1)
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
	case 25: // STATE 31 - /home/dougct/Spin/Examples/Book_1991/p337.fserver.h:29 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[3][31] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC session */
	case 26: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:11 - [pres_to_ses[n]?type] (0:0:1 - 1)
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
	case 27: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:13 - [((type==transfer))] (0:0:1 - 1)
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
	case 28: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:15 - [((type!=transfer))] (0:0:1 - 1)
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
	case 29: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:17 - [flow_to_ses[n]?type,0] (0:0:1 - 1)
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
	case 30: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:19 - [((type==connect))] (0:0:1 - 1)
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
	case 31: // STATE 10 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:21 - [((type!=connect))] (0:0:1 - 1)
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
	case 32: // STATE 16 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:26 - [ses_to_fsrv[n]!create] (0:0:0 - 3)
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
	case 33: // STATE 17 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:28 - [fsrv_to_ses[n]?reject] (0:0:0 - 1)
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
	case 34: // STATE 18 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:29 - [ses_to_flow[n]!reject,0] (0:0:0 - 1)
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
	case 35: // STATE 20 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:31 - [fsrv_to_ses[n]?accept] (0:0:0 - 1)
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
	case 36: // STATE 21 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:32 - [ses_to_flow[n]!accept,0] (0:0:0 - 1)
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
	case 37: // STATE 26 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:37 - [flow_to_ses[n]?data,0] (0:0:0 - 1)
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
	case 38: // STATE 27 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:38 - [ses_to_fsrv[n]!data] (0:0:0 - 1)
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
	case 39: // STATE 28 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:39 - [flow_to_ses[n]?eof,0] (0:0:0 - 1)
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
	case 40: // STATE 29 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:40 - [ses_to_fsrv[n]!eof] (0:0:0 - 1)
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
	case 41: // STATE 31 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:42 - [pres_to_ses[n]?transfer] (0:0:0 - 1)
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
	case 42: // STATE 32 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:43 - [ses_to_pres[n]!reject,NON_FATAL] (0:0:0 - 1)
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
	case 43: // STATE 33 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:44 - [flow_to_ses[n]?close,0] (0:0:0 - 1)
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
	case 44: // STATE 34 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:45 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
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
	case 45: // STATE 36 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:47 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[2][36] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 46: // STATE 37 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:48 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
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
	case 47: // STATE 42 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:52 - [ses_to_flow[n]!close,0] (0:0:0 - 5)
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
	case 48: // STATE 44 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:56 - [ses_to_fsrv[n]!open] (0:0:0 - 2)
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
	case 49: // STATE 45 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:58 - [fsrv_to_ses[n]?reject] (0:0:0 - 1)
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
	case 50: // STATE 46 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:59 - [ses_to_pres[n]!reject,FATAL] (0:0:0 - 1)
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
	case 51: // STATE 48 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:61 - [fsrv_to_ses[n]?accept] (0:0:0 - 1)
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
	case 52: // STATE 52 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:81 - [ses_to_flow[n]!connect,0] (0:0:0 - 2)
		IfNotBlocked
		reached[2][52] = 1;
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
	case 53: // STATE 53 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:83 - [flow_to_ses[n]?reject,0] (0:0:0 - 1)
		reached[2][53] = 1;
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
	case 54: // STATE 54 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:84 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][54] = 1;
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
	case 55: // STATE 55 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:85 - [ses_to_pres[n]!reject,FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][55] = 1;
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
	case 56: // STATE 57 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:87 - [flow_to_ses[n]?connect,0] (0:0:0 - 1)
		reached[2][57] = 1;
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
	case 57: // STATE 58 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:88 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][58] = 1;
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
	case 58: // STATE 59 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:89 - [ses_to_pres[n]!reject,NON_FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][59] = 1;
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
	case 59: // STATE 61 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:91 - [flow_to_ses[n]?accept,0] (0:0:0 - 1)
		reached[2][61] = 1;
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
	case 60: // STATE 63 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:93 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[2][63] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 61: // STATE 64 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:94 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][64] = 1;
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
	case 62: // STATE 65 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:95 - [ses_to_pres[n]!reject,FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][65] = 1;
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
	case 63: // STATE 69 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:100 - [fsrv_to_ses[n]?data] (0:0:0 - 1)
		reached[2][69] = 1;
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
	case 64: // STATE 70 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:101 - [ses_to_flow[n]!data,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][70] = 1;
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
	case 65: // STATE 71 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:102 - [fsrv_to_ses[n]?eof] (0:0:0 - 1)
		reached[2][71] = 1;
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
	case 66: // STATE 72 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:103 - [ses_to_flow[n]!eof,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][72] = 1;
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
	case 67: // STATE 73 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:104 - [status = COMPLETE] (0:0:1 - 1)
		IfNotBlocked
		reached[2][73] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->status);
		((P2 *)_this)->status = 1;
#ifdef VAR_RANGES
		logval("session:status", ((int)((P2 *)_this)->status));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 68: // STATE 75 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:106 - [pres_to_ses[n]?abort] (0:0:0 - 1)
		reached[2][75] = 1;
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
	case 69: // STATE 76 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:107 - [ses_to_fsrv[n]!close] (0:0:0 - 1)
		IfNotBlocked
		reached[2][76] = 1;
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
	case 70: // STATE 77 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:108 - [ses_to_flow[n]!close,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][77] = 1;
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
	case 71: // STATE 78 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:109 - [status = FATAL] (0:0:1 - 1)
		IfNotBlocked
		reached[2][78] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->status);
		((P2 *)_this)->status = 3;
#ifdef VAR_RANGES
		logval("session:status", ((int)((P2 *)_this)->status));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 72: // STATE 83 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:114 - [pres_to_ses[n]?abort] (0:0:0 - 1)
		reached[2][83] = 1;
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
	case 73: // STATE 84 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:115 - [flow_to_ses[n]?close,0] (0:0:0 - 1)
		reached[2][84] = 1;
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
	case 74: // STATE 85 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:117 - [((status==COMPLETE))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][85] = 1;
		if (!((((int)((P2 *)_this)->status)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: status */  (trpt+1)->bup.oval = ((P2 *)_this)->status;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->status = 0;
		_m = 3; goto P999; /* 0 */
	case 75: // STATE 86 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:118 - [ses_to_pres[n]!accept,0] (0:0:0 - 1)
		IfNotBlocked
		reached[2][86] = 1;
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
	case 76: // STATE 87 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:119 - [((status!=COMPLETE))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][87] = 1;
		if (!((((int)((P2 *)_this)->status)!=1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 77: // STATE 88 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:120 - [ses_to_pres[n]!reject,status] (0:0:0 - 1)
		IfNotBlocked
		reached[2][88] = 1;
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
	case 78: // STATE 92 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:123 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[2][92] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 79: // STATE 93 - /home/dougct/Spin/Examples/Book_1991/p337.session.h:124 - [ses_to_pres[n]!reject,FATAL] (0:0:0 - 1)
		IfNotBlocked
		reached[2][93] = 1;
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
	case 80: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:10 - [use_to_pres[n]?transfer] (0:0:0 - 1)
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
	case 81: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:11 - [uabort = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->uabort);
		((P1 *)_this)->uabort = 0;
#ifdef VAR_RANGES
		logval("present:uabort", ((int)((P1 *)_this)->uabort));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 82: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:13 - [use_to_pres[n]?abort] (0:0:0 - 1)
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
	case 83: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:18 - [pres_to_ses[n]!transfer] (0:0:0 - 5)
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
	case 84: // STATE 10 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:20 - [use_to_pres[n]?abort] (0:0:0 - 1)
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
	case 85: // STATE 11 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:22 - [(!(uabort))] (13:0:2 - 1)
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
	case 86: // STATE 13 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:24 - [pres_to_ses[n]!abort] (0:0:0 - 1)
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
	case 87: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:25 - [(uabort)] (28:0:0 - 1)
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
	case 88: // STATE 18 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:28 - [ses_to_pres[n]?accept,0] (0:0:0 - 1)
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
	case 89: // STATE 20 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:30 - [ses_to_pres[n]?reject,status] (0:0:1 - 1)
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
	case 90: // STATE 21 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:32 - [(((status==FATAL)||uabort))] (0:0:2 - 1)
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
	case 91: // STATE 23 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:34 - [(((status==NON_FATAL)&&!(uabort)))] (0:0:1 - 1)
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
	case 92: // STATE 31 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:39 - [pres_to_use[n]!accept] (0:0:0 - 3)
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
	case 93: // STATE 33 - /home/dougct/Spin/Examples/Book_1991/App.F.present.h:42 - [pres_to_use[n]!reject] (0:0:0 - 2)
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
	case 94: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p337.user.h:7 - [use_to_pres[n]!transfer] (0:0:0 - 1)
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
	case 95: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p337.user.h:9 - [pres_to_use[n]?accept] (0:0:1 - 1)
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
	case 96: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p337.user.h:10 - [pres_to_use[n]?reject] (0:0:1 - 1)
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
	case 97: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p337.user.h:11 - [use_to_pres[n]!abort] (0:0:0 - 1)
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
	case 98: // STATE 10 - /home/dougct/Spin/Examples/Book_1991/p337.user.h:15 - [pres_to_use[n]?accept] (0:0:1 - 1)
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
	case 99: // STATE 12 - /home/dougct/Spin/Examples/Book_1991/p337.user.h:16 - [pres_to_use[n]?reject] (0:0:1 - 1)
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
	case 100: // STATE 17 - /home/dougct/Spin/Examples/Book_1991/p337.user.h:20 - [-end-] (0:0:0 - 1)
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

