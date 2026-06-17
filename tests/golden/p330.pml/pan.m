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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p330.pml:28 - [flow_to_dll[0] = dll_to_flow[1]] (0:3:2 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = now.flow_to_dll[0];
		now.flow_to_dll[0] = now.dll_to_flow[1];
		/* merge: flow_to_dll[1] = dll_to_flow[0](3, 2, 3) */
		reached[2][2] = 1;
		(trpt+1)->bup.ovals[1] = now.flow_to_dll[1];
		now.flow_to_dll[1] = now.dll_to_flow[0];
		_m = 3; goto P999; /* 1 */
	case 4: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p330.pml:30 - [(run fc(0))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][3] = 1;
		if (!(addproc(II, 1, 0, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p330.pml:30 - [(run fc(1))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][4] = 1;
		if (!(addproc(II, 1, 0, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p330.pml:31 - [(run upper())] (0:0:0 - 1)
		IfNotBlocked
		reached[2][5] = 1;
		if (!(addproc(II, 1, 1, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/p330.pml:33 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][7] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC upper */
	case 8: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:5 - [ses_to_flow[0]!sync,toggle] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (q_full(now.ses_to_flow[0]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[0]);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->toggle)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[0], 0, 5, ((int)((P1 *)_this)->toggle), 2);
		_m = 2; goto P999; /* 0 */
	case 9: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:7 - [flow_to_ses[0]?sync_ack,type] (0:0:1 - 1)
		reached[1][2] = 1;
		if (q_len(now.flow_to_ses[0]) == 0) continue;

		XX=1;
		if (13 != qrecv(now.flow_to_ses[0], 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->type);
		;
		((P1 *)_this)->type = qrecv(now.flow_to_ses[0], XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("upper:type", ((int)((P1 *)_this)->type));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[0]);
			sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->type)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 10: // STATE 3 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:9 - [((type!=toggle))] (0:0:1 - 1)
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
	case 11: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:10 - [((type==toggle))] (38:0:3 - 1)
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
		/* merge: goto :b3(38, 5, 38) */
		reached[1][5] = 1;
		;
		/* merge: toggle = (1-toggle)(38, 13, 38) */
		reached[1][13] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->toggle);
		((P1 *)_this)->toggle = (1-((int)((P1 *)_this)->toggle));
#ifdef VAR_RANGES
		logval("upper:toggle", ((int)((P1 *)_this)->toggle));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: toggle */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->toggle = 0;
		/* merge: .(goto)(0, 39, 38) */
		reached[1][39] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 12: // STATE 8 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:12 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][8] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 13: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:13 - [ses_to_flow[0]!sync,toggle] (0:0:0 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		if (q_full(now.ses_to_flow[0]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[0]);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->toggle)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[0], 0, 5, ((int)((P1 *)_this)->toggle), 2);
		_m = 2; goto P999; /* 0 */
	case 14: // STATE 13 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:15 - [toggle = (1-toggle)] (0:38:2 - 3)
		IfNotBlocked
		reached[1][13] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->toggle);
		((P1 *)_this)->toggle = (1-((int)((P1 *)_this)->toggle));
#ifdef VAR_RANGES
		logval("upper:toggle", ((int)((P1 *)_this)->toggle));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: toggle */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->toggle = 0;
		/* merge: .(goto)(0, 39, 38) */
		reached[1][39] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 15: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:19 - [ses_to_flow[0]!white,0] (0:0:0 - 1)
		IfNotBlocked
		reached[1][14] = 1;
		if (q_full(now.ses_to_flow[0]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[0]);
		sprintf(simtmp, "%d", 18); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[0], 0, 18, 0, 2);
		_m = 2; goto P999; /* 0 */
	case 16: // STATE 15 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:21 - [(((s_state==0)&&(len(ses_to_flow[0])<2)))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][15] = 1;
		if (!(((((int)((P1 *)_this)->s_state)==0)&&(q_len(now.ses_to_flow[0])<2))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: s_state */  (trpt+1)->bup.oval = ((P1 *)_this)->s_state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->s_state = 0;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 16 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:22 - [ses_to_flow[0]!red,0] (38:0:1 - 1)
		IfNotBlocked
		reached[1][16] = 1;
		if (q_full(now.ses_to_flow[0]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[0]);
		sprintf(simtmp, "%d", 19); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[0], 0, 19, 0, 2);
		/* merge: s_state = 1(0, 17, 38) */
		reached[1][17] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->s_state);
		((P1 *)_this)->s_state = 1;
#ifdef VAR_RANGES
		logval("upper:s_state", ((int)((P1 *)_this)->s_state));
#endif
		;
		/* merge: .(goto)(0, 39, 38) */
		reached[1][39] = 1;
		;
		_m = 2; goto P999; /* 2 */
	case 18: // STATE 19 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:26 - [(((s_state==1)&&(len(ses_to_flow[0])<2)))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][19] = 1;
		if (!(((((int)((P1 *)_this)->s_state)==1)&&(q_len(now.ses_to_flow[0])<2))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: s_state */  (trpt+1)->bup.oval = ((P1 *)_this)->s_state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->s_state = 0;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 20 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:27 - [ses_to_flow[0]!blue,0] (38:0:1 - 1)
		IfNotBlocked
		reached[1][20] = 1;
		if (q_full(now.ses_to_flow[0]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.ses_to_flow[0]);
		sprintf(simtmp, "%d", 17); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.ses_to_flow[0], 0, 17, 0, 2);
		/* merge: s_state = 2(0, 21, 38) */
		reached[1][21] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->s_state);
		((P1 *)_this)->s_state = 2;
#ifdef VAR_RANGES
		logval("upper:s_state", ((int)((P1 *)_this)->s_state));
#endif
		;
		/* merge: .(goto)(0, 39, 38) */
		reached[1][39] = 1;
		;
		_m = 2; goto P999; /* 2 */
	case 20: // STATE 23 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:31 - [flow_to_ses[1]?white,0] (0:0:0 - 1)
		reached[1][23] = 1;
		if (q_len(now.flow_to_ses[1]) == 0) continue;

		XX=1;
		if (18 != qrecv(now.flow_to_ses[1], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[1], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[1]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[1], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[1]);
			sprintf(simtmp, "%d", 18); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 21: // STATE 24 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:33 - [(((r_state==0)&&flow_to_ses[1]?[red]))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][24] = 1;
		if (!(((((int)((P1 *)_this)->r_state)==0)&&(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 19))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: r_state */  (trpt+1)->bup.oval = ((P1 *)_this)->r_state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->r_state = 0;
		_m = 3; goto P999; /* 0 */
	case 22: // STATE 25 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:34 - [flow_to_ses[1]?red,0] (38:0:1 - 1)
		reached[1][25] = 1;
		if (q_len(now.flow_to_ses[1]) == 0) continue;

		XX=1;
		if (19 != qrecv(now.flow_to_ses[1], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[1], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[1]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[1], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[1]);
			sprintf(simtmp, "%d", 19); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: r_state = 1(0, 26, 38) */
		reached[1][26] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->r_state);
		((P1 *)_this)->r_state = 1;
#ifdef VAR_RANGES
		logval("upper:r_state", ((int)((P1 *)_this)->r_state));
#endif
		;
		/* merge: .(goto)(0, 39, 38) */
		reached[1][39] = 1;
		;
		_m = 4; goto P999; /* 2 */
	case 23: // STATE 28 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:38 - [(((r_state==0)&&flow_to_ses[1]?[blue]))] (38:0:0 - 1)
		IfNotBlocked
		reached[1][28] = 1;
		if (!(((((int)((P1 *)_this)->r_state)==0)&&(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 17))))
			continue;
		/* merge: assert(0)(0, 29, 38) */
		reached[1][29] = 1;
		spin_assert(0, "0", II, tt, t);
		/* merge: .(goto)(0, 39, 38) */
		reached[1][39] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 24: // STATE 31 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:42 - [(((r_state==1)&&flow_to_ses[1]?[blue]))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][31] = 1;
		if (!(((((int)((P1 *)_this)->r_state)==1)&&(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 17))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: r_state */  (trpt+1)->bup.oval = ((P1 *)_this)->r_state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->r_state = 0;
		_m = 3; goto P999; /* 0 */
	case 25: // STATE 32 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:43 - [flow_to_ses[1]?blue,0] (46:0:0 - 1)
		reached[1][32] = 1;
		if (q_len(now.flow_to_ses[1]) == 0) continue;

		XX=1;
		if (17 != qrecv(now.flow_to_ses[1], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[1], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[1]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[1], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[1]);
			sprintf(simtmp, "%d", 17); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: goto :b4(0, 33, 46) */
		reached[1][33] = 1;
		;
		_m = 4; goto P999; /* 1 */
	case 26: // STATE 35 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:47 - [(((r_state==1)&&flow_to_ses[1]?[red]))] (38:0:0 - 1)
		IfNotBlocked
		reached[1][35] = 1;
		if (!(((((int)((P1 *)_this)->r_state)==1)&&(q_len(now.flow_to_ses[1]) > 0 \
		&& qrecv(now.flow_to_ses[1], 0, 0, 0) == 19))))
			continue;
		/* merge: assert(0)(0, 36, 38) */
		reached[1][36] = 1;
		spin_assert(0, "0", II, tt, t);
		/* merge: .(goto)(0, 39, 38) */
		reached[1][39] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 27: // STATE 41 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:53 - [flow_to_ses[1]?white,0] (0:0:0 - 1)
		reached[1][41] = 1;
		if (q_len(now.flow_to_ses[1]) == 0) continue;

		XX=1;
		if (18 != qrecv(now.flow_to_ses[1], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[1], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[1]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[1], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[1]);
			sprintf(simtmp, "%d", 18); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 28: // STATE 42 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:54 - [flow_to_ses[1]?red,0] (0:0:0 - 1)
		reached[1][42] = 1;
		if (q_len(now.flow_to_ses[1]) == 0) continue;

		XX=1;
		if (19 != qrecv(now.flow_to_ses[1], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[1], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[1]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[1], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[1]);
			sprintf(simtmp, "%d", 19); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 29: // STATE 43 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:54 - [assert(0)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][43] = 1;
		spin_assert(0, "0", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 30: // STATE 44 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:55 - [flow_to_ses[1]?blue,0] (0:0:0 - 1)
		reached[1][44] = 1;
		if (q_len(now.flow_to_ses[1]) == 0) continue;

		XX=1;
		if (17 != qrecv(now.flow_to_ses[1], 0, 0, 0)) continue;
		if (0 != qrecv(now.flow_to_ses[1], 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.flow_to_ses[1]-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.flow_to_ses[1], XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.flow_to_ses[1]);
			sprintf(simtmp, "%d", 17); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 31: // STATE 45 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:55 - [assert(0)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][45] = 1;
		spin_assert(0, "0", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 32: // STATE 49 - /home/dougct/Spin/Examples/Book_1991/p327.upper.h:57 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][49] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC fc */
	case 33: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:27 - [((((window<2)&&(len(ses_to_flow[n])>0))&&(len(flow_to_dll[n])<2)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((((((int)((P0 *)_this)->window)<2)&&(q_len(now.ses_to_flow[ Index(((int)((P0 *)_this)->n), 2) ])>0))&&(q_len(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ])<2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 34: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:28 - [ses_to_flow[n]?type,x] (6:0:6 - 1)
		reached[0][2] = 1;
		if (q_len(now.ses_to_flow[ Index(((int)((P0 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(6);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->type);
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->x);
		;
		((P0 *)_this)->type = qrecv(now.ses_to_flow[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("fc:type", ((int)((P0 *)_this)->type));
#endif
		;
		((P0 *)_this)->x = qrecv(now.ses_to_flow[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("fc:x", ((int)((P0 *)_this)->x));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.ses_to_flow[ Index(((int)((P0 *)_this)->n), 2) ]);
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
	case 35: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:32 - [flow_to_dll[n]!type,s] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->type)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->s)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ], 0, ((int)((P0 *)_this)->type), ((int)((P0 *)_this)->s), 2);
		_m = 2; goto P999; /* 0 */
	case 36: // STATE 7 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:34 - [((type!=sync))] (70:0:2 - 1)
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
		/* merge: s = ((s+1)%4)(70, 8, 70) */
		reached[0][8] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->s);
		((P0 *)_this)->s = ((((int)((P0 *)_this)->s)+1)%4);
#ifdef VAR_RANGES
		logval("fc:s", ((int)((P0 *)_this)->s));
#endif
		;
		/* merge: .(goto)(70, 21, 70) */
		reached[0][21] = 1;
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[0][71] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 37: // STATE 21 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:47 - [.(goto)] (0:70:0 - 2)
		IfNotBlocked
		reached[0][21] = 1;
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[0][71] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 38: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:36 - [((type==sync))] (17:0:3 - 1)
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
	case 39: // STATE 12 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:40 - [((s>0))] (17:0:2 - 1)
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
	case 40: // STATE 15 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:43 - [((s==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		if (!((((int)((P0 *)_this)->s)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 41: // STATE 23 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:49 - [(((window>0)&&(busy[q]==0)))] (70:0:2 - 1)
		IfNotBlocked
		reached[0][23] = 1;
		if (!(((((int)((P0 *)_this)->window)>0)&&(((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->q), 4) ])==0))))
			continue;
		/* merge: window = (window-1)(70, 24, 70) */
		reached[0][24] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->window);
		((P0 *)_this)->window = (((int)((P0 *)_this)->window)-1);
#ifdef VAR_RANGES
		logval("fc:window", ((int)((P0 *)_this)->window));
#endif
		;
		/* merge: q = ((q+1)%4)(70, 25, 70) */
		reached[0][25] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->q);
		((P0 *)_this)->q = ((((int)((P0 *)_this)->q)+1)%4);
#ifdef VAR_RANGES
		logval("fc:q", ((int)((P0 *)_this)->q));
#endif
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[0][71] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 42: // STATE 27 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:62 - [((((timeout&&(len(flow_to_dll[n])<2))&&(window>0))&&(busy[q]==1)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][27] = 1;
		if (!((((((trpt->tau)&1)&&(q_len(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ])<2))&&(((int)((P0 *)_this)->window)>0))&&(((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->q), 4) ])==1))))
			continue;
		_m = 1; goto P999; /* 0 */
	case 43: // STATE 28 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:63 - [flow_to_dll[n]!O_buf[q],q] (0:0:0 - 1)
		IfNotBlocked
		reached[0][28] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->O_buf[ Index(((int)((P0 *)_this)->q), 4) ])); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->q)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ], 0, ((int)((P0 *)_this)->O_buf[ Index(((int)((P0 *)_this)->q), 4) ]), ((int)((P0 *)_this)->q), 2);
		_m = 2; goto P999; /* 0 */
	case 44: // STATE 30 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:70 - [dll_to_flow[n]?type,m] (0:0:2 - 1)
		reached[0][30] = 1;
		if (q_len(now.dll_to_flow[ Index(((int)((P0 *)_this)->n), 2) ]) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->type);
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->m);
		;
		((P0 *)_this)->type = qrecv(now.dll_to_flow[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("fc:type", ((int)((P0 *)_this)->type));
#endif
		;
		((P0 *)_this)->m = qrecv(now.dll_to_flow[ Index(((int)((P0 *)_this)->n), 2) ], XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("fc:m", ((int)((P0 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.dll_to_flow[ Index(((int)((P0 *)_this)->n), 2) ]);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->type)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 45: // STATE 31 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:73 - [((type==ack))] (70:0:2 - 1)
		IfNotBlocked
		reached[0][31] = 1;
		if (!((((int)((P0 *)_this)->type)==14)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->type = 0;
		/* merge: busy[m] = 0(0, 32, 70) */
		reached[0][32] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->m), 4) ]);
		((P0 *)_this)->busy[ Index(((P0 *)_this)->m, 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:busy[fc:m]", ((int)((P0 *)_this)->busy[ Index(((int)((P0 *)_this)->m), 4) ]));
#endif
		;
		/* merge: .(goto)(0, 65, 70) */
		reached[0][65] = 1;
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[0][71] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 46: // STATE 34 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:77 - [((type==sync))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][34] = 1;
		if (!((((int)((P0 *)_this)->type)==5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P0 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 47: // STATE 35 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:78 - [flow_to_dll[n]!sync_ack,m] (42:0:1 - 1)
		IfNotBlocked
		reached[0][35] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ], 0, 13, ((int)((P0 *)_this)->m), 2);
		/* merge: m = 0(0, 36, 42) */
		reached[0][36] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->m);
		((P0 *)_this)->m = 0;
#ifdef VAR_RANGES
		logval("fc:m", ((int)((P0 *)_this)->m));
#endif
		;
		/* merge: .(goto)(0, 43, 42) */
		reached[0][43] = 1;
		;
		_m = 2; goto P999; /* 2 */
	case 48: // STATE 37 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:81 - [((m<4))] (42:0:2 - 1)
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
	case 49: // STATE 40 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:84 - [((m==4))] (44:0:1 - 1)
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
	case 50: // STATE 46 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:88 - [((type==sync_ack))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][46] = 1;
		if (!((((int)((P0 *)_this)->type)==13)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P0 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->type = 0;
		_m = 3; goto P999; /* 0 */
	case 51: // STATE 47 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:89 - [flow_to_ses[n]!sync_ack,m] (0:0:0 - 1)
		IfNotBlocked
		reached[0][47] = 1;
		if (q_full(now.flow_to_ses[ Index(((int)((P0 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_ses[ Index(((int)((P0 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_ses[ Index(((int)((P0 *)_this)->n), 2) ], 0, 13, ((int)((P0 *)_this)->m), 2);
		_m = 2; goto P999; /* 0 */
	case 52: // STATE 48 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:90 - [((((type!=ack)&&(type!=sync))&&(type!=sync_ack)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][48] = 1;
		if (!((((((int)((P0 *)_this)->type)!=14)&&(((int)((P0 *)_this)->type)!=5))&&(((int)((P0 *)_this)->type)!=13))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 53: // STATE 49 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:93 - [((received[m]==1))] (55:0:1 - 1)
		IfNotBlocked
		reached[0][49] = 1;
		if (!((((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ])==1)))
			continue;
		/* merge: x = (((0<(p-m))&&((p-m)<=2))||((0<((p-m)+4))&&(((p-m)+4)<=2)))(0, 50, 55) */
		reached[0][50] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->x);
		((P0 *)_this)->x = (((0<(((int)((P0 *)_this)->p)-((int)((P0 *)_this)->m)))&&((((int)((P0 *)_this)->p)-((int)((P0 *)_this)->m))<=2))||((0<((((int)((P0 *)_this)->p)-((int)((P0 *)_this)->m))+4))&&(((((int)((P0 *)_this)->p)-((int)((P0 *)_this)->m))+4)<=2)));
#ifdef VAR_RANGES
		logval("fc:x", ((int)((P0 *)_this)->x));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 54: // STATE 52 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:97 - [(x)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][52] = 1;
		if (!(((int)((P0 *)_this)->x)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: x */  (trpt+1)->bup.oval = ((P0 *)_this)->x;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->x = 0;
		_m = 3; goto P999; /* 0 */
	case 55: // STATE 53 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:97 - [flow_to_dll[n]!ack,m] (0:0:0 - 1)
		IfNotBlocked
		reached[0][53] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ], 0, 14, ((int)((P0 *)_this)->m), 2);
		_m = 2; goto P999; /* 0 */
	case 56: // STATE 54 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:98 - [(!(x))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][54] = 1;
		if (!( !(((int)((P0 *)_this)->x))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: x */  (trpt+1)->bup.oval = ((P0 *)_this)->x;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->x = 0;
		_m = 3; goto P999; /* 0 */
	case 57: // STATE 57 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:101 - [((received[m]==0))] (70:0:3 - 1)
		IfNotBlocked
		reached[0][57] = 1;
		if (!((((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ])==0)))
			continue;
		/* merge: I_buf[m] = type(70, 58, 70) */
		reached[0][58] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->I_buf[ Index(((int)((P0 *)_this)->m), 4) ]);
		((P0 *)_this)->I_buf[ Index(((P0 *)_this)->m, 4) ] = ((int)((P0 *)_this)->type);
#ifdef VAR_RANGES
		logval("fc:I_buf[fc:m]", ((int)((P0 *)_this)->I_buf[ Index(((int)((P0 *)_this)->m), 4) ]));
#endif
		;
		/* merge: received[m] = 1(70, 59, 70) */
		reached[0][59] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ]);
		((P0 *)_this)->received[ Index(((P0 *)_this)->m, 4) ] = 1;
#ifdef VAR_RANGES
		logval("fc:received[fc:m]", ((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->m), 4) ]));
#endif
		;
		/* merge: received[(((m-2)+4)%4)] = 0(70, 60, 70) */
		reached[0][60] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P0 *)_this)->received[ Index((((((int)((P0 *)_this)->m)-2)+4)%4), 4) ]);
		((P0 *)_this)->received[ Index((((((P0 *)_this)->m-2)+4)%4), 4) ] = 0;
#ifdef VAR_RANGES
		logval("fc:received[(((fc:m-2)+4)%4)]", ((int)((P0 *)_this)->received[ Index((((((int)((P0 *)_this)->m)-2)+4)%4), 4) ]));
#endif
		;
		/* merge: .(goto)(0, 63, 70) */
		reached[0][63] = 1;
		;
		/* merge: .(goto)(0, 65, 70) */
		reached[0][65] = 1;
		;
		/* merge: .(goto)(0, 71, 70) */
		reached[0][71] = 1;
		;
		_m = 3; goto P999; /* 6 */
	case 58: // STATE 66 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:109 - [((((received[p]==1)&&(len(flow_to_ses[n])<2))&&(len(flow_to_dll[n])<2)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][66] = 1;
		if (!((((((int)((P0 *)_this)->received[ Index(((int)((P0 *)_this)->p), 4) ])==1)&&(q_len(now.flow_to_ses[ Index(((int)((P0 *)_this)->n), 2) ])<2))&&(q_len(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ])<2))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 59: // STATE 67 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:110 - [flow_to_ses[n]!I_buf[p],0] (0:0:0 - 1)
		IfNotBlocked
		reached[0][67] = 1;
		if (q_full(now.flow_to_ses[ Index(((int)((P0 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_ses[ Index(((int)((P0 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->I_buf[ Index(((int)((P0 *)_this)->p), 4) ])); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_ses[ Index(((int)((P0 *)_this)->n), 2) ], 0, ((int)((P0 *)_this)->I_buf[ Index(((int)((P0 *)_this)->p), 4) ]), 0, 2);
		_m = 2; goto P999; /* 0 */
	case 60: // STATE 68 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:111 - [flow_to_dll[n]!ack,p] (0:0:0 - 1)
		IfNotBlocked
		reached[0][68] = 1;
		if (q_full(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ]);
		sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->p)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.flow_to_dll[ Index(((int)((P0 *)_this)->n), 2) ], 0, 14, ((int)((P0 *)_this)->p), 2);
		_m = 2; goto P999; /* 0 */
	case 61: // STATE 69 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:112 - [p = ((p+1)%4)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][69] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->p);
		((P0 *)_this)->p = ((((int)((P0 *)_this)->p)+1)%4);
#ifdef VAR_RANGES
		logval("fc:p", ((int)((P0 *)_this)->p));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 62: // STATE 73 - /home/dougct/Spin/Examples/Book_1991/App.F.flow_cl.h:114 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][73] = 1;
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

