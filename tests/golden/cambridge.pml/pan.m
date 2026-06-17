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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/cambridge.pml:147 - [recv?_,_] (0:0:2 - 1)
		reached[1][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = qrecv(now.recv, XX-1, 0, 0);
		(trpt+1)->bup.ovals[1] = qrecv(now.recv, XX-1, 1, 0);
		;
		qrecv(now.recv, XX-1, 0, 0);
		qrecv(now.recv, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 4: // STATE 3 - /home/dougct/Spin/Examples/cambridge.pml:149 - [recv?RESET,0] (0:0:0 - 1)
		reached[1][3] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		if (1 != qrecv(now.recv, 0, 0, 0)) continue;
		if (0 != qrecv(now.recv, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.recv-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.recv, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 5: // STATE 4 - /home/dougct/Spin/Examples/cambridge.pml:150 - [sender!RESET,0] (27:0:2 - 5)
		IfNotBlocked
		reached[1][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&2)
		{	q_S_check(now.sender, II);
		}
#endif
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 1, 0, 2);
		/* merge: n = 0(27, 5, 27) */
		reached[1][5] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->n);
		((P1 *)_this)->n = 0;
#ifdef VAR_RANGES
		logval("Receiver:n", ((int)((P1 *)_this)->n));
#endif
		;
		/* merge: Nexp = 0(27, 6, 27) */
		reached[1][6] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->Nexp);
		((P1 *)_this)->Nexp = 0;
#ifdef VAR_RANGES
		logval("Receiver:Nexp", ((int)((P1 *)_this)->Nexp));
#endif
		;
		/* merge: goto I(0, 7, 27) */
		reached[1][7] = 1;
		;
		_m = 2; goto P999; /* 3 */
	case 6: // STATE 8 - /home/dougct/Spin/Examples/cambridge.pml:154 - [recv?DATA,m] (10:0:1 - 1)
		reached[1][8] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		if (3 != qrecv(now.recv, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->m);
		;
		((P1 *)_this)->m = qrecv(now.recv, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Receiver:m", ((int)((P1 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert((m==n))(0, 9, 10) */
		reached[1][9] = 1;
		spin_assert((((int)((P1 *)_this)->m)==((int)((P1 *)_this)->n)), "(m==n)", II, tt, t);
		_m = 4; goto P999; /* 1 */
	case 7: // STATE 10 - /home/dougct/Spin/Examples/cambridge.pml:156 - [printf('MSC: EXP\\n')] (0:0:0 - 3)
		IfNotBlocked
		reached[1][10] = 1;
		Printf("MSC: EXP\n");
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 11 - /home/dougct/Spin/Examples/cambridge.pml:157 - [n = ((n+1)%4)] (0:18:2 - 1)
		IfNotBlocked
		reached[1][11] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->n);
		((P1 *)_this)->n = ((((int)((P1 *)_this)->n)+1)%4);
#ifdef VAR_RANGES
		logval("Receiver:n", ((int)((P1 *)_this)->n));
#endif
		;
		/* merge: assert((m==Nexp))(18, 12, 18) */
		reached[1][12] = 1;
		spin_assert((((int)((P1 *)_this)->m)==((int)((P1 *)_this)->Nexp)), "(m==Nexp)", II, tt, t);
		/* merge: Nexp = ((m+1)%4)(18, 13, 18) */
		reached[1][13] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->Nexp);
		((P1 *)_this)->Nexp = ((((int)((P1 *)_this)->m)+1)%4);
#ifdef VAR_RANGES
		logval("Receiver:Nexp", ((int)((P1 *)_this)->Nexp));
#endif
		;
		_m = 3; goto P999; /* 2 */
	case 9: // STATE 14 - /home/dougct/Spin/Examples/cambridge.pml:161 - [sender!RDY,n] (51:0:0 - 1)
		IfNotBlocked
		reached[1][14] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&2)
		{	q_S_check(now.sender, II);
		}
#endif
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->n)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 5, ((int)((P1 *)_this)->n), 2);
		/* merge: goto E(0, 15, 51) */
		reached[1][15] = 1;
		;
		_m = 2; goto P999; /* 1 */
	case 10: // STATE 16 - /home/dougct/Spin/Examples/cambridge.pml:162 - [sender!NOTRDY,n] (65:0:0 - 1)
		IfNotBlocked
		reached[1][16] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&2)
		{	q_S_check(now.sender, II);
		}
#endif
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->n)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 4, ((int)((P1 *)_this)->n), 2);
		/* merge: goto N(0, 17, 65) */
		reached[1][17] = 1;
		;
		_m = 2; goto P999; /* 1 */
	case 11: // STATE 21 - /home/dougct/Spin/Examples/cambridge.pml:166 - [recv?NODATA,m] (27:0:1 - 1)
		reached[1][21] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		if (2 != qrecv(now.recv, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->m);
		;
		((P1 *)_this)->m = qrecv(now.recv, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Receiver:m", ((int)((P1 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert((m==n))(0, 22, 27) */
		reached[1][22] = 1;
		spin_assert((((int)((P1 *)_this)->m)==((int)((P1 *)_this)->n)), "(m==n)", II, tt, t);
		/* merge: .(goto)(0, 28, 27) */
		reached[1][28] = 1;
		;
		_m = 4; goto P999; /* 2 */
	case 12: // STATE 23 - /home/dougct/Spin/Examples/cambridge.pml:172 - [(empty(recv))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][23] = 1;
		if (!(
#ifndef XUSAFE
		(!(q_claim[now.recv]&1) || q_R_check(now.recv, II)) &&
		(!(q_claim[now.recv]&2) || q_S_check(now.recv, II)) &&
#endif
		(q_len(now.recv)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 24 - /home/dougct/Spin/Examples/cambridge.pml:172 - [sender!RDY,n] (0:0:0 - 1)
		IfNotBlocked
		reached[1][24] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&2)
		{	q_S_check(now.sender, II);
		}
#endif
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->n)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 5, ((int)((P1 *)_this)->n), 2);
		_m = 2; goto P999; /* 0 */
	case 14: // STATE 30 - /home/dougct/Spin/Examples/cambridge.pml:180 - [recv?_,_] (0:0:2 - 1)
		reached[1][30] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = qrecv(now.recv, XX-1, 0, 0);
		(trpt+1)->bup.ovals[1] = qrecv(now.recv, XX-1, 1, 0);
		;
		qrecv(now.recv, XX-1, 0, 0);
		qrecv(now.recv, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 15: // STATE 32 - /home/dougct/Spin/Examples/cambridge.pml:182 - [recv?RESET,0] (0:0:0 - 1)
		reached[1][32] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		if (1 != qrecv(now.recv, 0, 0, 0)) continue;
		if (0 != qrecv(now.recv, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.recv-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.recv, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 16: // STATE 34 - /home/dougct/Spin/Examples/cambridge.pml:185 - [recv?DATA,m] (0:0:1 - 1)
		reached[1][34] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		if (3 != qrecv(now.recv, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->m);
		;
		((P1 *)_this)->m = qrecv(now.recv, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Receiver:m", ((int)((P1 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 17: // STATE 35 - /home/dougct/Spin/Examples/cambridge.pml:187 - [((((m+1)%4)==n))] (48:0:1 - 1)
		IfNotBlocked
		reached[1][35] = 1;
		if (!((((((int)((P1 *)_this)->m)+1)%4)==((int)((P1 *)_this)->n))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: m */  (trpt+1)->bup.oval = ((P1 *)_this)->m;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->m = 0;
		/* merge: printf('MSC: REP\\n')(48, 36, 48) */
		reached[1][36] = 1;
		Printf("MSC: REP\n");
		/* merge: goto retrans(48, 37, 48) */
		reached[1][37] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 18: // STATE 38 - /home/dougct/Spin/Examples/cambridge.pml:190 - [((m==n))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][38] = 1;
		if (!((((int)((P1 *)_this)->m)==((int)((P1 *)_this)->n))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 43 - /home/dougct/Spin/Examples/cambridge.pml:195 - [recv?NODATA,m] (27:0:1 - 1)
		reached[1][43] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		if (2 != qrecv(now.recv, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->m);
		;
		((P1 *)_this)->m = qrecv(now.recv, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Receiver:m", ((int)((P1 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert((m==n))(0, 44, 27) */
		reached[1][44] = 1;
		spin_assert((((int)((P1 *)_this)->m)==((int)((P1 *)_this)->n)), "(m==n)", II, tt, t);
		/* merge: goto I(0, 45, 27) */
		reached[1][45] = 1;
		;
		_m = 4; goto P999; /* 2 */
	case 20: // STATE 46 - /home/dougct/Spin/Examples/cambridge.pml:199 - [(empty(recv))] (48:0:0 - 1)
		IfNotBlocked
		reached[1][46] = 1;
		if (!(
#ifndef XUSAFE
		(!(q_claim[now.recv]&1) || q_R_check(now.recv, II)) &&
		(!(q_claim[now.recv]&2) || q_S_check(now.recv, II)) &&
#endif
		(q_len(now.recv)==0)))
			continue;
		/* merge: printf('MSC: RTO\\n')(0, 47, 48) */
		reached[1][47] = 1;
		Printf("MSC: RTO\n");
		_m = 3; goto P999; /* 1 */
	case 21: // STATE 48 - /home/dougct/Spin/Examples/cambridge.pml:201 - [sender!RDY,n] (0:0:0 - 2)
		IfNotBlocked
		reached[1][48] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&2)
		{	q_S_check(now.sender, II);
		}
#endif
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->n)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 5, ((int)((P1 *)_this)->n), 2);
		_m = 2; goto P999; /* 0 */
	case 22: // STATE 54 - /home/dougct/Spin/Examples/cambridge.pml:211 - [recv?_,_] (0:0:2 - 1)
		reached[1][54] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = qrecv(now.recv, XX-1, 0, 0);
		(trpt+1)->bup.ovals[1] = qrecv(now.recv, XX-1, 1, 0);
		;
		qrecv(now.recv, XX-1, 0, 0);
		qrecv(now.recv, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 23: // STATE 56 - /home/dougct/Spin/Examples/cambridge.pml:213 - [recv?RESET,0] (0:0:0 - 1)
		reached[1][56] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		if (1 != qrecv(now.recv, 0, 0, 0)) continue;
		if (0 != qrecv(now.recv, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.recv-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.recv, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 24: // STATE 58 - /home/dougct/Spin/Examples/cambridge.pml:216 - [recv?DATA,m] (61:0:1 - 1)
		reached[1][58] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		if (3 != qrecv(now.recv, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->m);
		;
		((P1 *)_this)->m = qrecv(now.recv, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Receiver:m", ((int)((P1 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert((((m+1)%4)==n))(61, 59, 61) */
		reached[1][59] = 1;
		spin_assert((((((int)((P1 *)_this)->m)+1)%4)==((int)((P1 *)_this)->n)), "(((m+1)%4)==n)", II, tt, t);
		/* merge: printf('MSC: REP\\n')(61, 60, 61) */
		reached[1][60] = 1;
		Printf("MSC: REP\n");
		_m = 4; goto P999; /* 2 */
	case 25: // STATE 61 - /home/dougct/Spin/Examples/cambridge.pml:219 - [sender!NOTRDY,n] (0:0:0 - 1)
		IfNotBlocked
		reached[1][61] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&2)
		{	q_S_check(now.sender, II);
		}
#endif
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->n)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 4, ((int)((P1 *)_this)->n), 2);
		_m = 2; goto P999; /* 0 */
	case 26: // STATE 62 - /home/dougct/Spin/Examples/cambridge.pml:221 - [sender!RDY,n] (0:0:0 - 1)
		IfNotBlocked
		reached[1][62] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&2)
		{	q_S_check(now.sender, II);
		}
#endif
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->n)); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 5, ((int)((P1 *)_this)->n), 2);
		_m = 2; goto P999; /* 0 */
	case 27: // STATE 68 - /home/dougct/Spin/Examples/cambridge.pml:231 - [sender!RESET,0] (0:0:0 - 6)
		IfNotBlocked
		reached[1][68] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&2)
		{	q_S_check(now.sender, II);
		}
#endif
		if (q_full(now.sender))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.sender);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.sender, 0, 1, 0, 2);
		_m = 2; goto P999; /* 0 */
	case 28: // STATE 69 - /home/dougct/Spin/Examples/cambridge.pml:234 - [recv?_,_] (0:0:2 - 1)
		reached[1][69] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = qrecv(now.recv, XX-1, 0, 0);
		(trpt+1)->bup.ovals[1] = qrecv(now.recv, XX-1, 1, 0);
		;
		qrecv(now.recv, XX-1, 0, 0);
		qrecv(now.recv, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 29: // STATE 71 - /home/dougct/Spin/Examples/cambridge.pml:236 - [recv?t,m] (0:0:3 - 1)
		reached[1][71] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&1)
		{	q_R_check(now.recv, II);
		}
#endif
		if (q_len(now.recv) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P1 *)_this)->t);
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->m);
		;
		((P1 *)_this)->t = qrecv(now.recv, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("Receiver:t", ((int)((P1 *)_this)->t));
#endif
		;
		((P1 *)_this)->m = qrecv(now.recv, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Receiver:m", ((int)((P1 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.recv);
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->t)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: m */  (trpt+1)->bup.ovals[2] = ((P1 *)_this)->m;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->m = 0;
		_m = 4; goto P999; /* 0 */
	case 30: // STATE 72 - /home/dougct/Spin/Examples/cambridge.pml:238 - [((t==RESET))] (27:0:3 - 1)
		IfNotBlocked
		reached[1][72] = 1;
		if (!((((int)((P1 *)_this)->t)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: t */  (trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P1 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->t = 0;
		/* merge: n = 0(27, 73, 27) */
		reached[1][73] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->n);
		((P1 *)_this)->n = 0;
#ifdef VAR_RANGES
		logval("Receiver:n", ((int)((P1 *)_this)->n));
#endif
		;
		/* merge: Nexp = 0(27, 74, 27) */
		reached[1][74] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P1 *)_this)->Nexp);
		((P1 *)_this)->Nexp = 0;
#ifdef VAR_RANGES
		logval("Receiver:Nexp", ((int)((P1 *)_this)->Nexp));
#endif
		;
		/* merge: goto I(0, 75, 27) */
		reached[1][75] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 31: // STATE 79 - /home/dougct/Spin/Examples/cambridge.pml:241 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][79] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 32: // STATE 84 - /home/dougct/Spin/Examples/cambridge.pml:244 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][84] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC Sender */
	case 33: // STATE 1 - /home/dougct/Spin/Examples/cambridge.pml:40 - [sender?_,_] (0:0:2 - 1)
		reached[0][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = qrecv(now.sender, XX-1, 0, 0);
		(trpt+1)->bup.ovals[1] = qrecv(now.sender, XX-1, 1, 0);
		;
		qrecv(now.sender, XX-1, 0, 0);
		qrecv(now.sender, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 34: // STATE 3 - /home/dougct/Spin/Examples/cambridge.pml:42 - [sender?RESET,0] (0:0:0 - 1)
		reached[0][3] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (1 != qrecv(now.sender, 0, 0, 0)) continue;
		if (0 != qrecv(now.sender, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.sender-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.sender, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 35: // STATE 4 - /home/dougct/Spin/Examples/cambridge.pml:43 - [recv!RESET,0] (22:0:1 - 5)
		IfNotBlocked
		reached[0][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&2)
		{	q_S_check(now.recv, II);
		}
#endif
		if (q_full(now.recv))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.recv);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.recv, 0, 1, 0, 2);
		/* merge: n = -(1)(0, 5, 22) */
		reached[0][5] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->n;
		((P0 *)_this)->n =  -(1);
#ifdef VAR_RANGES
		logval("Sender:n", ((P0 *)_this)->n);
#endif
		;
		/* merge: goto I(0, 6, 22) */
		reached[0][6] = 1;
		;
		_m = 2; goto P999; /* 2 */
	case 36: // STATE 7 - /home/dougct/Spin/Examples/cambridge.pml:49 - [sender?RDY,m] (9:0:1 - 1)
		reached[0][7] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (5 != qrecv(now.sender, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->m);
		;
		((P0 *)_this)->m = qrecv(now.sender, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Sender:m", ((int)((P0 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert((m==((n+1)%4)))(0, 8, 9) */
		reached[0][8] = 1;
		spin_assert((((int)((P0 *)_this)->m)==((((P0 *)_this)->n+1)%4)), "(m==((n+1)%4))", II, tt, t);
		_m = 4; goto P999; /* 1 */
	case 37: // STATE 9 - /home/dougct/Spin/Examples/cambridge.pml:51 - [n = ((n+1)%4)] (0:0:1 - 3)
		IfNotBlocked
		reached[0][9] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->n;
		((P0 *)_this)->n = ((((P0 *)_this)->n+1)%4);
#ifdef VAR_RANGES
		logval("Sender:n", ((P0 *)_this)->n);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 38: // STATE 10 - /home/dougct/Spin/Examples/cambridge.pml:54 - [printf('MSC: NEW\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		Printf("MSC: NEW\n");
		_m = 3; goto P999; /* 0 */
	case 39: // STATE 11 - /home/dougct/Spin/Examples/cambridge.pml:55 - [recv!DATA,n] (42:0:0 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&2)
		{	q_S_check(now.recv, II);
		}
#endif
		if (q_full(now.recv))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.recv);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->n); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.recv, 0, 3, ((P0 *)_this)->n, 2);
		/* merge: goto E(0, 12, 42) */
		reached[0][12] = 1;
		;
		_m = 2; goto P999; /* 1 */
	case 40: // STATE 14 - /home/dougct/Spin/Examples/cambridge.pml:58 - [recv!NODATA,n] (0:0:0 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&2)
		{	q_S_check(now.recv, II);
		}
#endif
		if (q_full(now.recv))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.recv);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->n); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.recv, 0, 2, ((P0 *)_this)->n, 2);
		_m = 2; goto P999; /* 0 */
	case 41: // STATE 18 - /home/dougct/Spin/Examples/cambridge.pml:62 - [sender?NOTRDY,m] (0:0:1 - 1)
		reached[0][18] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (4 != qrecv(now.sender, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->m);
		;
		((P0 *)_this)->m = qrecv(now.sender, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Sender:m", ((int)((P0 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 42: // STATE 19 - /home/dougct/Spin/Examples/cambridge.pml:63 - [assert((m==((n+1)%4)))] (0:0:0 - 3)
		IfNotBlocked
		reached[0][19] = 1;
		spin_assert((((int)((P0 *)_this)->m)==((((P0 *)_this)->n+1)%4)), "(m==((n+1)%4))", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 43: // STATE 25 - /home/dougct/Spin/Examples/cambridge.pml:76 - [sender?_,_] (0:0:2 - 1)
		reached[0][25] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = qrecv(now.sender, XX-1, 0, 0);
		(trpt+1)->bup.ovals[1] = qrecv(now.sender, XX-1, 1, 0);
		;
		qrecv(now.sender, XX-1, 0, 0);
		qrecv(now.sender, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 44: // STATE 27 - /home/dougct/Spin/Examples/cambridge.pml:78 - [sender?RESET,0] (0:0:0 - 1)
		reached[0][27] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (1 != qrecv(now.sender, 0, 0, 0)) continue;
		if (0 != qrecv(now.sender, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.sender-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.sender, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 45: // STATE 29 - /home/dougct/Spin/Examples/cambridge.pml:81 - [sender?RDY,m] (0:0:1 - 1)
		reached[0][29] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (5 != qrecv(now.sender, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->m);
		;
		((P0 *)_this)->m = qrecv(now.sender, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Sender:m", ((int)((P0 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 46: // STATE 30 - /home/dougct/Spin/Examples/cambridge.pml:83 - [((m==n))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][30] = 1;
		if (!((((int)((P0 *)_this)->m)==((P0 *)_this)->n)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: m */  (trpt+1)->bup.oval = ((P0 *)_this)->m;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->m = 0;
		_m = 3; goto P999; /* 0 */
	case 47: // STATE 32 - /home/dougct/Spin/Examples/cambridge.pml:85 - [((m==((n+1)%4)))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][32] = 1;
		if (!((((int)((P0 *)_this)->m)==((((P0 *)_this)->n+1)%4))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: m */  (trpt+1)->bup.oval = ((P0 *)_this)->m;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->m = 0;
		_m = 3; goto P999; /* 0 */
	case 48: // STATE 36 - /home/dougct/Spin/Examples/cambridge.pml:89 - [sender?NOTRDY,m] (0:0:1 - 1)
		reached[0][36] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (4 != qrecv(now.sender, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->m);
		;
		((P0 *)_this)->m = qrecv(now.sender, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Sender:m", ((int)((P0 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 49: // STATE 38 - /home/dougct/Spin/Examples/cambridge.pml:93 - [(empty(sender))] (40:0:0 - 1)
		IfNotBlocked
		reached[0][38] = 1;
		if (!(
#ifndef XUSAFE
		(!(q_claim[now.sender]&1) || q_R_check(now.sender, II)) &&
		(!(q_claim[now.sender]&2) || q_S_check(now.sender, II)) &&
#endif
		(q_len(now.sender)==0)))
			continue;
		/* merge: printf('MSC: STO\\n')(0, 39, 40) */
		reached[0][39] = 1;
		Printf("MSC: STO\n");
		_m = 3; goto P999; /* 1 */
	case 50: // STATE 40 - /home/dougct/Spin/Examples/cambridge.pml:95 - [recv!DATA,n] (0:0:0 - 3)
		IfNotBlocked
		reached[0][40] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&2)
		{	q_S_check(now.recv, II);
		}
#endif
		if (q_full(now.recv))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.recv);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->n); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.recv, 0, 3, ((P0 *)_this)->n, 2);
		_m = 2; goto P999; /* 0 */
	case 51: // STATE 45 - /home/dougct/Spin/Examples/cambridge.pml:105 - [sender?_,_] (0:0:2 - 1)
		reached[0][45] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = qrecv(now.sender, XX-1, 0, 0);
		(trpt+1)->bup.ovals[1] = qrecv(now.sender, XX-1, 1, 0);
		;
		qrecv(now.sender, XX-1, 0, 0);
		qrecv(now.sender, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 52: // STATE 47 - /home/dougct/Spin/Examples/cambridge.pml:107 - [sender?RESET,0] (0:0:0 - 1)
		reached[0][47] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (1 != qrecv(now.sender, 0, 0, 0)) continue;
		if (0 != qrecv(now.sender, 0, 1, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.sender-1))->_t] != 2)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.sender, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 53: // STATE 49 - /home/dougct/Spin/Examples/cambridge.pml:110 - [sender?RDY,m] (51:0:1 - 1)
		reached[0][49] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		if (5 != qrecv(now.sender, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->m);
		;
		((P0 *)_this)->m = qrecv(now.sender, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Sender:m", ((int)((P0 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: assert((m==n))(0, 50, 51) */
		reached[0][50] = 1;
		spin_assert((((int)((P0 *)_this)->m)==((P0 *)_this)->n), "(m==n)", II, tt, t);
		_m = 4; goto P999; /* 1 */
	case 54: // STATE 51 - /home/dougct/Spin/Examples/cambridge.pml:112 - [recv!NODATA,n] (0:0:0 - 1)
		IfNotBlocked
		reached[0][51] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&2)
		{	q_S_check(now.recv, II);
		}
#endif
		if (q_full(now.recv))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.recv);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->n); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.recv, 0, 2, ((P0 *)_this)->n, 2);
		_m = 2; goto P999; /* 0 */
	case 55: // STATE 52 - /home/dougct/Spin/Examples/cambridge.pml:114 - [recv!DATA,n] (0:0:0 - 1)
		IfNotBlocked
		reached[0][52] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&2)
		{	q_S_check(now.recv, II);
		}
#endif
		if (q_full(now.recv))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.recv);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->n); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.recv, 0, 3, ((P0 *)_this)->n, 2);
		_m = 2; goto P999; /* 0 */
	case 56: // STATE 58 - /home/dougct/Spin/Examples/cambridge.pml:123 - [recv!RESET,0] (0:0:0 - 6)
		IfNotBlocked
		reached[0][58] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.recv]&2)
		{	q_S_check(now.recv, II);
		}
#endif
		if (q_full(now.recv))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.recv);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 0); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.recv, 0, 1, 0, 2);
		_m = 2; goto P999; /* 0 */
	case 57: // STATE 59 - /home/dougct/Spin/Examples/cambridge.pml:126 - [sender?_,_] (0:0:2 - 1)
		reached[0][59] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = qrecv(now.sender, XX-1, 0, 0);
		(trpt+1)->bup.ovals[1] = qrecv(now.sender, XX-1, 1, 0);
		;
		qrecv(now.sender, XX-1, 0, 0);
		qrecv(now.sender, XX-1, 1, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 58: // STATE 61 - /home/dougct/Spin/Examples/cambridge.pml:128 - [sender?t,m] (0:0:3 - 1)
		reached[0][61] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.sender]&1)
		{	q_R_check(now.sender, II);
		}
#endif
		if (q_len(now.sender) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->t);
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->m);
		;
		((P0 *)_this)->t = qrecv(now.sender, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("Sender:t", ((int)((P0 *)_this)->t));
#endif
		;
		((P0 *)_this)->m = qrecv(now.sender, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("Sender:m", ((int)((P0 *)_this)->m));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.sender);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->t)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->m)); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: m */  (trpt+1)->bup.ovals[2] = ((P0 *)_this)->m;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->m = 0;
		_m = 4; goto P999; /* 0 */
	case 59: // STATE 62 - /home/dougct/Spin/Examples/cambridge.pml:130 - [((t==RESET))] (22:0:2 - 1)
		IfNotBlocked
		reached[0][62] = 1;
		if (!((((int)((P0 *)_this)->t)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: t */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->t = 0;
		/* merge: n = -(1)(0, 63, 22) */
		reached[0][63] = 1;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->n;
		((P0 *)_this)->n =  -(1);
#ifdef VAR_RANGES
		logval("Sender:n", ((P0 *)_this)->n);
#endif
		;
		/* merge: goto I(0, 64, 22) */
		reached[0][64] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 60: // STATE 68 - /home/dougct/Spin/Examples/cambridge.pml:133 - [(timeout)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][68] = 1;
		if (!(((trpt->tau)&1)))
			continue;
		_m = 1; goto P999; /* 0 */
	case 61: // STATE 73 - /home/dougct/Spin/Examples/cambridge.pml:136 - [-end-] (0:0:0 - 1)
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

