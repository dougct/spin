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

		 /* CLAIM never_0 */
	case 3: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p123.pml:55 - [(receiver?[msg0])] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported2 = 0;
			if (verbose && !reported2)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported2 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported2 = 0;
			if (verbose && !reported2)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported2 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[3][2] = 1;
		if (!((q_len(now.receiver) > 0 \
		&& qrecv(now.receiver, 0, 0, 0) == 4)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p123.pml:56 - [(receiver?[msg1])] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported4 = 0;
			if (verbose && !reported4)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported4 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported4 = 0;
			if (verbose && !reported4)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported4 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[3][4] = 1;
		if (!((q_len(now.receiver) > 0 \
		&& qrecv(now.receiver, 0, 0, 0) == 3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 9 - /home/dougct/Spin/Examples/Book_1991/p123.pml:60 - [(!((Receiver[2]._p==P0)))] (0:0:0 - 1)
		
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
		reached[3][9] = 1;
		if (!( !((((int)((P1 *)Pptr(BASE+2))->_p)==16))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 13 - /home/dougct/Spin/Examples/Book_1991/p123.pml:64 - [(!((Receiver[2]._p==P1)))] (0:0:0 - 1)
		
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
		if (!( !((((int)((P1 *)Pptr(BASE+2))->_p)==19))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 17 - /home/dougct/Spin/Examples/Book_1991/p123.pml:66 - [-end-] (0:0:0 - 1)
		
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
		reached[3][17] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC :init: */
	case 8: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p123.pml:50 - [(run Sender())] (0:0:0 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		if (!(addproc(II, 1, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p123.pml:50 - [(run Receiver())] (0:0:0 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (!(addproc(II, 1, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p123.pml:50 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][4] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC Receiver */
	case 11: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p123.pml:36 - [receiver?msg1] (0:0:0 - 1)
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
	case 12: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p123.pml:36 - [sender!ack1] (0:0:0 - 1)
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
	case 13: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p123.pml:37 - [receiver?msg0] (0:0:0 - 1)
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
	case 14: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p123.pml:37 - [sender!ack0] (0:0:0 - 1)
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
	case 15: // STATE 6 - /home/dougct/Spin/Examples/Book_1991/p123.pml:38 - [receiver?any] (0:0:2 - 1)
		reached[1][6] = 1;
		if (q_len(now.receiver) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->any);
		;
		((P1 *)_this)->any = qrecv(now.receiver, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("Receiver:any", ((int)((P1 *)_this)->any));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.receiver);
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->any)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: any */  (trpt+1)->bup.ovals[1] = ((P1 *)_this)->any;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->any = 0;
		_m = 4; goto P999; /* 0 */
	case 16: // STATE 10 - /home/dougct/Spin/Examples/Book_1991/p123.pml:42 - [receiver?msg0] (0:0:0 - 1)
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
	case 17: // STATE 11 - /home/dougct/Spin/Examples/Book_1991/p123.pml:42 - [sender!ack0] (0:0:0 - 1)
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
	case 18: // STATE 13 - /home/dougct/Spin/Examples/Book_1991/p123.pml:43 - [receiver?msg1] (0:0:0 - 1)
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
	case 19: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/p123.pml:43 - [sender!ack1] (0:0:0 - 1)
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
	case 20: // STATE 15 - /home/dougct/Spin/Examples/Book_1991/p123.pml:44 - [receiver?any] (0:0:2 - 1)
		reached[1][15] = 1;
		if (q_len(now.receiver) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->any);
		;
		((P1 *)_this)->any = qrecv(now.receiver, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("Receiver:any", ((int)((P1 *)_this)->any));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.receiver);
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->any)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: any */  (trpt+1)->bup.ovals[1] = ((P1 *)_this)->any;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->any = 0;
		_m = 4; goto P999; /* 0 */

		 /* PROC Sender */
	case 21: // STATE 1 - /home/dougct/Spin/Examples/Book_1991/p123.pml:14 - [receiver!msg1] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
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
	case 22: // STATE 2 - /home/dougct/Spin/Examples/Book_1991/p123.pml:16 - [sender?ack1] (0:0:0 - 1)
		reached[0][2] = 1;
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
	case 23: // STATE 4 - /home/dougct/Spin/Examples/Book_1991/p123.pml:17 - [sender?any] (0:0:2 - 1)
		reached[0][4] = 1;
		if (q_len(now.sender) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->any);
		;
		((P0 *)_this)->any = qrecv(now.sender, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("Sender:any", ((int)((P0 *)_this)->any));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->any)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: any */  (trpt+1)->bup.ovals[1] = ((P0 *)_this)->any;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->any = 0;
		_m = 4; goto P999; /* 0 */
	case 24: // STATE 5 - /home/dougct/Spin/Examples/Book_1991/p123.pml:18 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 25: // STATE 11 - /home/dougct/Spin/Examples/Book_1991/p123.pml:22 - [receiver!msg0] (0:0:0 - 1)
		IfNotBlocked
		reached[0][11] = 1;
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
	case 26: // STATE 12 - /home/dougct/Spin/Examples/Book_1991/p123.pml:24 - [sender?ack0] (0:0:0 - 1)
		reached[0][12] = 1;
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
	case 27: // STATE 14 - /home/dougct/Spin/Examples/Book_1991/p123.pml:25 - [sender?any] (0:0:2 - 1)
		reached[0][14] = 1;
		if (q_len(now.sender) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->any);
		;
		((P0 *)_this)->any = qrecv(now.sender, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("Sender:any", ((int)((P0 *)_this)->any));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->any)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: any */  (trpt+1)->bup.ovals[1] = ((P0 *)_this)->any;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->any = 0;
		_m = 4; goto P999; /* 0 */
	case 28: // STATE 15 - /home/dougct/Spin/Examples/Book_1991/p123.pml:26 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case  _T5:	/* np_ */
		if (!((!(trpt->o_pm&4) && !(trpt->tau&128))))
			continue;
		/* else fall through */
	case  _T2:	/* true */
		_m = 3; goto P999;
#undef rand
	}

