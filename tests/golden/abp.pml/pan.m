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

		 /* PROC Receiver */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/abp.pml:28 - [receiver?3] (0:0:0 - 1)
		reached[1][1] = 1;
		if (q_len(now.receiver) == 0) continue;

		XX=1;
		if (3 != qrecv(now.receiver, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.receiver-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.receiver, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.receiver);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/abp.pml:28 - [sender!1] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 5: // STATE 4 - /home/dougct/Spin/Examples/abp.pml:29 - [receiver?4] (0:0:0 - 1)
		reached[1][4] = 1;
		if (q_len(now.receiver) == 0) continue;

		XX=1;
		if (4 != qrecv(now.receiver, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.receiver-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.receiver, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.receiver);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 6: // STATE 5 - /home/dougct/Spin/Examples/abp.pml:29 - [sender!2] (0:0:0 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 2, 1);
		_m = 2; goto P999; /* 0 */
	case 7: // STATE 10 - /home/dougct/Spin/Examples/abp.pml:28 - [receiver?4] (0:0:0 - 1)
		reached[1][10] = 1;
		if (q_len(now.receiver) == 0) continue;

		XX=1;
		if (4 != qrecv(now.receiver, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.receiver-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.receiver, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.receiver);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 8: // STATE 11 - /home/dougct/Spin/Examples/abp.pml:28 - [sender!2] (0:0:0 - 1)
		IfNotBlocked
		reached[1][11] = 1;
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 2, 1);
		_m = 2; goto P999; /* 0 */
	case 9: // STATE 13 - /home/dougct/Spin/Examples/abp.pml:29 - [receiver?3] (0:0:0 - 1)
		reached[1][13] = 1;
		if (q_len(now.receiver) == 0) continue;

		XX=1;
		if (3 != qrecv(now.receiver, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.receiver-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.receiver, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.receiver);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 10: // STATE 14 - /home/dougct/Spin/Examples/abp.pml:29 - [sender!1] (0:0:0 - 1)
		IfNotBlocked
		reached[1][14] = 1;
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 11: // STATE 22 - /home/dougct/Spin/Examples/abp.pml:47 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][22] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC Sender */
	case 12: // STATE 1 - /home/dougct/Spin/Examples/abp.pml:15 - [sender?1] (0:0:0 - 1)
		reached[0][1] = 1;
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (1 != qrecv(now.sender, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.sender-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.sender, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 13: // STATE 3 - /home/dougct/Spin/Examples/abp.pml:16 - [sender?2] (0:0:0 - 1)
		reached[0][3] = 1;
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (2 != qrecv(now.sender, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.sender-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.sender, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 14: // STATE 4 - /home/dougct/Spin/Examples/abp.pml:17 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 15: // STATE 5 - /home/dougct/Spin/Examples/abp.pml:19 - [receiver!3] (0:0:0 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		if (q_full(now.receiver))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.receiver);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.receiver, 0, 3, 1);
		_m = 2; goto P999; /* 0 */
	case 16: // STATE 13 - /home/dougct/Spin/Examples/abp.pml:15 - [sender?2] (0:0:0 - 1)
		reached[0][13] = 1;
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (2 != qrecv(now.sender, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.sender-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.sender, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 17: // STATE 15 - /home/dougct/Spin/Examples/abp.pml:16 - [sender?1] (0:0:0 - 1)
		reached[0][15] = 1;
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (1 != qrecv(now.sender, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.sender-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.sender, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 18: // STATE 16 - /home/dougct/Spin/Examples/abp.pml:17 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 19: // STATE 17 - /home/dougct/Spin/Examples/abp.pml:19 - [receiver!4] (0:0:0 - 1)
		IfNotBlocked
		reached[0][17] = 1;
		if (q_full(now.receiver))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.receiver);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.receiver, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 20: // STATE 28 - /home/dougct/Spin/Examples/abp.pml:39 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][28] = 1;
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

