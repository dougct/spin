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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/snoopy.pml:259 - [(run cpu0())] (0:0:0 - 1)
		IfNotBlocked
		reached[6][1] = 1;
		if (!(addproc(II, 1, 0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/snoopy.pml:259 - [(run cpu1())] (0:0:0 - 1)
		IfNotBlocked
		reached[6][2] = 1;
		if (!(addproc(II, 1, 1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/snoopy.pml:260 - [(run cache0())] (0:0:0 - 1)
		IfNotBlocked
		reached[6][3] = 1;
		if (!(addproc(II, 1, 2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/snoopy.pml:260 - [(run cache1())] (0:0:0 - 1)
		IfNotBlocked
		reached[6][4] = 1;
		if (!(addproc(II, 1, 3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/snoopy.pml:261 - [(run bus())] (0:0:0 - 1)
		IfNotBlocked
		reached[6][5] = 1;
		if (!(addproc(II, 1, 5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 6 - /home/dougct/Spin/Examples/snoopy.pml:261 - [(run busarbiter())] (0:0:0 - 1)
		IfNotBlocked
		reached[6][6] = 1;
		if (!(addproc(II, 1, 4)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 8 - /home/dougct/Spin/Examples/snoopy.pml:263 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[6][8] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC bus */
	case 10: // STATE 1 - /home/dougct/Spin/Examples/snoopy.pml:237 - [tobus0?CtoB] (0:0:0 - 1)
		reached[5][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&1)
		{	q_R_check(now.tobus0, II);
		}
#endif
		if (q_len(now.tobus0) == 0) continue;

		XX=1;
		if (4 != qrecv(now.tobus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus0);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 11: // STATE 2 - /home/dougct/Spin/Examples/snoopy.pml:237 - [frombus1!BtoC] (0:0:0 - 1)
		IfNotBlocked
		reached[5][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&2)
		{	q_S_check(now.frombus1, II);
		}
#endif
		if (q_full(now.frombus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus1);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus1, 0, 3, 1);
		_m = 2; goto P999; /* 0 */
	case 12: // STATE 3 - /home/dougct/Spin/Examples/snoopy.pml:238 - [tobus1?CtoB] (0:0:0 - 1)
		reached[5][3] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&1)
		{	q_R_check(now.tobus1, II);
		}
#endif
		if (q_len(now.tobus1) == 0) continue;

		XX=1;
		if (4 != qrecv(now.tobus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus1);
			sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 13: // STATE 4 - /home/dougct/Spin/Examples/snoopy.pml:238 - [frombus0!BtoC] (0:0:0 - 1)
		IfNotBlocked
		reached[5][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&2)
		{	q_S_check(now.frombus0, II);
		}
#endif
		if (q_full(now.frombus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus0);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus0, 0, 3, 1);
		_m = 2; goto P999; /* 0 */
	case 14: // STATE 5 - /home/dougct/Spin/Examples/snoopy.pml:240 - [tobus0?done] (0:0:0 - 1)
		reached[5][5] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&1)
		{	q_R_check(now.tobus0, II);
		}
#endif
		if (q_len(now.tobus0) == 0) continue;

		XX=1;
		if (1 != qrecv(now.tobus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus0);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 15: // STATE 6 - /home/dougct/Spin/Examples/snoopy.pml:240 - [frombus1!BtoC] (0:0:0 - 1)
		IfNotBlocked
		reached[5][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&2)
		{	q_S_check(now.frombus1, II);
		}
#endif
		if (q_full(now.frombus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus1);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus1, 0, 3, 1);
		_m = 2; goto P999; /* 0 */
	case 16: // STATE 7 - /home/dougct/Spin/Examples/snoopy.pml:241 - [tobus1?done] (0:0:0 - 1)
		reached[5][7] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&1)
		{	q_R_check(now.tobus1, II);
		}
#endif
		if (q_len(now.tobus1) == 0) continue;

		XX=1;
		if (1 != qrecv(now.tobus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus1);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 17: // STATE 8 - /home/dougct/Spin/Examples/snoopy.pml:241 - [frombus0!BtoC] (0:0:0 - 1)
		IfNotBlocked
		reached[5][8] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&2)
		{	q_S_check(now.frombus0, II);
		}
#endif
		if (q_full(now.frombus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus0);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus0, 0, 3, 1);
		_m = 2; goto P999; /* 0 */
	case 18: // STATE 9 - /home/dougct/Spin/Examples/snoopy.pml:243 - [tobus0?MXdone] (0:0:0 - 1)
		reached[5][9] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&1)
		{	q_R_check(now.tobus0, II);
		}
#endif
		if (q_len(now.tobus0) == 0) continue;

		XX=1;
		if (7 != qrecv(now.tobus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus0);
			sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 19: // STATE 10 - /home/dougct/Spin/Examples/snoopy.pml:243 - [frombus1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[5][10] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&2)
		{	q_S_check(now.frombus1, II);
		}
#endif
		if (q_full(now.frombus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 20: // STATE 11 - /home/dougct/Spin/Examples/snoopy.pml:244 - [tobus1?MXdone] (0:0:0 - 1)
		reached[5][11] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&1)
		{	q_R_check(now.tobus1, II);
		}
#endif
		if (q_len(now.tobus1) == 0) continue;

		XX=1;
		if (7 != qrecv(now.tobus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus1);
			sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 21: // STATE 12 - /home/dougct/Spin/Examples/snoopy.pml:244 - [frombus0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[5][12] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&2)
		{	q_S_check(now.frombus0, II);
		}
#endif
		if (q_full(now.frombus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 22: // STATE 13 - /home/dougct/Spin/Examples/snoopy.pml:246 - [tobus0?RD] (0:0:0 - 1)
		reached[5][13] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&1)
		{	q_R_check(now.tobus0, II);
		}
#endif
		if (q_len(now.tobus0) == 0) continue;

		XX=1;
		if (11 != qrecv(now.tobus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus0);
			sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 23: // STATE 14 - /home/dougct/Spin/Examples/snoopy.pml:246 - [frombus1!RD] (0:0:0 - 1)
		IfNotBlocked
		reached[5][14] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&2)
		{	q_S_check(now.frombus1, II);
		}
#endif
		if (q_full(now.frombus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus1);
		sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus1, 0, 11, 1);
		_m = 2; goto P999; /* 0 */
	case 24: // STATE 15 - /home/dougct/Spin/Examples/snoopy.pml:247 - [tobus1?RD] (0:0:0 - 1)
		reached[5][15] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&1)
		{	q_R_check(now.tobus1, II);
		}
#endif
		if (q_len(now.tobus1) == 0) continue;

		XX=1;
		if (11 != qrecv(now.tobus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus1);
			sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 25: // STATE 16 - /home/dougct/Spin/Examples/snoopy.pml:247 - [frombus0!RD] (0:0:0 - 1)
		IfNotBlocked
		reached[5][16] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&2)
		{	q_S_check(now.frombus0, II);
		}
#endif
		if (q_full(now.frombus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus0);
		sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus0, 0, 11, 1);
		_m = 2; goto P999; /* 0 */
	case 26: // STATE 17 - /home/dougct/Spin/Examples/snoopy.pml:249 - [tobus0?MX] (0:0:0 - 1)
		reached[5][17] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&1)
		{	q_R_check(now.tobus0, II);
		}
#endif
		if (q_len(now.tobus0) == 0) continue;

		XX=1;
		if (8 != qrecv(now.tobus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus0);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 27: // STATE 18 - /home/dougct/Spin/Examples/snoopy.pml:249 - [frombus1!MX] (0:0:0 - 1)
		IfNotBlocked
		reached[5][18] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&2)
		{	q_S_check(now.frombus1, II);
		}
#endif
		if (q_full(now.frombus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus1);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus1, 0, 8, 1);
		_m = 2; goto P999; /* 0 */
	case 28: // STATE 19 - /home/dougct/Spin/Examples/snoopy.pml:250 - [tobus1?MX] (0:0:0 - 1)
		reached[5][19] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&1)
		{	q_R_check(now.tobus1, II);
		}
#endif
		if (q_len(now.tobus1) == 0) continue;

		XX=1;
		if (8 != qrecv(now.tobus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus1);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 29: // STATE 20 - /home/dougct/Spin/Examples/snoopy.pml:250 - [frombus0!MX] (0:0:0 - 1)
		IfNotBlocked
		reached[5][20] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&2)
		{	q_S_check(now.frombus0, II);
		}
#endif
		if (q_full(now.frombus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus0);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus0, 0, 8, 1);
		_m = 2; goto P999; /* 0 */
	case 30: // STATE 21 - /home/dougct/Spin/Examples/snoopy.pml:252 - [tobus0?RX] (0:0:0 - 1)
		reached[5][21] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&1)
		{	q_R_check(now.tobus0, II);
		}
#endif
		if (q_len(now.tobus0) == 0) continue;

		XX=1;
		if (9 != qrecv(now.tobus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus0);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 31: // STATE 22 - /home/dougct/Spin/Examples/snoopy.pml:252 - [frombus1!RX] (0:0:0 - 1)
		IfNotBlocked
		reached[5][22] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&2)
		{	q_S_check(now.frombus1, II);
		}
#endif
		if (q_full(now.frombus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus1);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus1, 0, 9, 1);
		_m = 2; goto P999; /* 0 */
	case 32: // STATE 23 - /home/dougct/Spin/Examples/snoopy.pml:253 - [tobus1?RX] (0:0:0 - 1)
		reached[5][23] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&1)
		{	q_R_check(now.tobus1, II);
		}
#endif
		if (q_len(now.tobus1) == 0) continue;

		XX=1;
		if (9 != qrecv(now.tobus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tobus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tobus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tobus1);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 33: // STATE 24 - /home/dougct/Spin/Examples/snoopy.pml:253 - [frombus0!RX] (0:0:0 - 1)
		IfNotBlocked
		reached[5][24] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&2)
		{	q_S_check(now.frombus0, II);
		}
#endif
		if (q_full(now.frombus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.frombus0);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.frombus0, 0, 9, 1);
		_m = 2; goto P999; /* 0 */
	case 34: // STATE 28 - /home/dougct/Spin/Examples/snoopy.pml:255 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[5][28] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC busarbiter */
	case 35: // STATE 1 - /home/dougct/Spin/Examples/snoopy.pml:224 - [claim0?req0] (0:0:0 - 1)
		reached[4][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.claim0]&1)
		{	q_R_check(now.claim0, II);
		}
#endif
		if (q_len(now.claim0) == 0) continue;

		XX=1;
		if (6 != qrecv(now.claim0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.claim0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.claim0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.claim0);
			sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 36: // STATE 2 - /home/dougct/Spin/Examples/snoopy.pml:224 - [grant0!grant] (0:0:0 - 1)
		IfNotBlocked
		reached[4][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.grant0]&2)
		{	q_S_check(now.grant0, II);
		}
#endif
		if (q_full(now.grant0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.grant0);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.grant0, 0, 2, 1);
		_m = 2; goto P999; /* 0 */
	case 37: // STATE 3 - /home/dougct/Spin/Examples/snoopy.pml:224 - [release0?done] (0:0:0 - 1)
		reached[4][3] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.release0]&1)
		{	q_R_check(now.release0, II);
		}
#endif
		if (q_len(now.release0) == 0) continue;

		XX=1;
		if (1 != qrecv(now.release0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.release0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.release0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.release0);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 38: // STATE 4 - /home/dougct/Spin/Examples/snoopy.pml:225 - [claim1?req1] (0:0:0 - 1)
		reached[4][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.claim1]&1)
		{	q_R_check(now.claim1, II);
		}
#endif
		if (q_len(now.claim1) == 0) continue;

		XX=1;
		if (5 != qrecv(now.claim1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.claim1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.claim1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.claim1);
			sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 39: // STATE 5 - /home/dougct/Spin/Examples/snoopy.pml:225 - [grant1!grant] (0:0:0 - 1)
		IfNotBlocked
		reached[4][5] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.grant1]&2)
		{	q_S_check(now.grant1, II);
		}
#endif
		if (q_full(now.grant1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.grant1);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.grant1, 0, 2, 1);
		_m = 2; goto P999; /* 0 */
	case 40: // STATE 6 - /home/dougct/Spin/Examples/snoopy.pml:225 - [release1?done] (0:0:0 - 1)
		reached[4][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.release1]&1)
		{	q_R_check(now.release1, II);
		}
#endif
		if (q_len(now.release1) == 0) continue;

		XX=1;
		if (1 != qrecv(now.release1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.release1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.release1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.release1);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 41: // STATE 10 - /home/dougct/Spin/Examples/snoopy.pml:227 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[4][10] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC cache1 */
	case 42: // STATE 1 - /home/dougct/Spin/Examples/snoopy.pml:151 - [frombus1?RD] (0:0:0 - 1)
		reached[3][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&1)
		{	q_R_check(now.frombus1, II);
		}
#endif
		if (q_len(now.frombus1) == 0) continue;

		XX=1;
		if (11 != qrecv(now.frombus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus1);
			sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 43: // STATE 2 - /home/dougct/Spin/Examples/snoopy.pml:153 - [((state==1))] (4:0:2 - 1)
		IfNotBlocked
		reached[3][2] = 1;
		if (!((((int)((P3 *)_this)->state)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->state = 0;
		/* merge: state = 2(0, 3, 4) */
		reached[3][3] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 44: // STATE 4 - /home/dougct/Spin/Examples/snoopy.pml:153 - [tobus1!CtoB] (0:0:0 - 1)
		IfNotBlocked
		reached[3][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 45: // STATE 5 - /home/dougct/Spin/Examples/snoopy.pml:154 - [((state!=1))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][5] = 1;
		if (!((((int)((P3 *)_this)->state)!=1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 46: // STATE 6 - /home/dougct/Spin/Examples/snoopy.pml:154 - [tobus1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[3][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 47: // STATE 9 - /home/dougct/Spin/Examples/snoopy.pml:156 - [frombus1?MX] (11:0:1 - 1)
		reached[3][9] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&1)
		{	q_R_check(now.frombus1, II);
		}
#endif
		if (q_len(now.frombus1) == 0) continue;

		XX=1;
		if (8 != qrecv(now.frombus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus1);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: state = 3(0, 10, 11) */
		reached[3][10] = 1;
		(trpt+1)->bup.oval = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		_m = 4; goto P999; /* 1 */
	case 48: // STATE 11 - /home/dougct/Spin/Examples/snoopy.pml:156 - [tobus1!MXdone] (0:0:0 - 1)
		IfNotBlocked
		reached[3][11] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 7, 1);
		_m = 2; goto P999; /* 0 */
	case 49: // STATE 12 - /home/dougct/Spin/Examples/snoopy.pml:157 - [frombus1?RX] (0:0:0 - 1)
		reached[3][12] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&1)
		{	q_R_check(now.frombus1, II);
		}
#endif
		if (q_len(now.frombus1) == 0) continue;

		XX=1;
		if (9 != qrecv(now.frombus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus1);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 50: // STATE 13 - /home/dougct/Spin/Examples/snoopy.pml:159 - [((state==1))] (15:0:2 - 1)
		IfNotBlocked
		reached[3][13] = 1;
		if (!((((int)((P3 *)_this)->state)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->state = 0;
		/* merge: state = 3(0, 14, 15) */
		reached[3][14] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 51: // STATE 15 - /home/dougct/Spin/Examples/snoopy.pml:159 - [tobus1!CtoB] (0:0:0 - 1)
		IfNotBlocked
		reached[3][15] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 52: // STATE 16 - /home/dougct/Spin/Examples/snoopy.pml:160 - [((state==2))] (18:0:2 - 1)
		IfNotBlocked
		reached[3][16] = 1;
		if (!((((int)((P3 *)_this)->state)==2)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->state = 0;
		/* merge: state = 3(0, 17, 18) */
		reached[3][17] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 53: // STATE 18 - /home/dougct/Spin/Examples/snoopy.pml:160 - [tobus1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[3][18] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 54: // STATE 19 - /home/dougct/Spin/Examples/snoopy.pml:161 - [((state==3))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][19] = 1;
		if (!((((int)((P3 *)_this)->state)==3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 55: // STATE 20 - /home/dougct/Spin/Examples/snoopy.pml:161 - [tobus1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[3][20] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 56: // STATE 23 - /home/dougct/Spin/Examples/snoopy.pml:164 - [fromcpu1?r] (0:0:0 - 1)
		reached[3][23] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu1]&1)
		{	q_R_check(now.fromcpu1, II);
		}
#endif
		if (q_len(now.fromcpu1) == 0) continue;

		XX=1;
		if (14 != qrecv(now.fromcpu1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fromcpu1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fromcpu1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fromcpu1);
			sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 57: // STATE 24 - /home/dougct/Spin/Examples/snoopy.pml:166 - [((state!=3))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][24] = 1;
		if (!((((int)((P3 *)_this)->state)!=3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 58: // STATE 25 - /home/dougct/Spin/Examples/snoopy.pml:166 - [tocpu1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[3][25] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu1]&2)
		{	q_S_check(now.tocpu1, II);
		}
#endif
		if (q_full(now.tocpu1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tocpu1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tocpu1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 59: // STATE 26 - /home/dougct/Spin/Examples/snoopy.pml:167 - [((state==3))] (50:0:1 - 1)
		IfNotBlocked
		reached[3][26] = 1;
		if (!((((int)((P3 *)_this)->state)==3)))
			continue;
		/* merge: which = RD(0, 27, 50) */
		reached[3][27] = 1;
		(trpt+1)->bup.oval = ((int)((P3 *)_this)->which);
		((P3 *)_this)->which = 11;
#ifdef VAR_RANGES
		logval("cache1:which", ((int)((P3 *)_this)->which));
#endif
		;
		/* merge: goto buscycle(0, 28, 50) */
		reached[3][28] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 60: // STATE 31 - /home/dougct/Spin/Examples/snoopy.pml:169 - [fromcpu1?w] (0:0:0 - 1)
		reached[3][31] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu1]&1)
		{	q_R_check(now.fromcpu1, II);
		}
#endif
		if (q_len(now.fromcpu1) == 0) continue;

		XX=1;
		if (13 != qrecv(now.fromcpu1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fromcpu1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fromcpu1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fromcpu1);
			sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 61: // STATE 32 - /home/dougct/Spin/Examples/snoopy.pml:171 - [((state==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][32] = 1;
		if (!((((int)((P3 *)_this)->state)==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 62: // STATE 33 - /home/dougct/Spin/Examples/snoopy.pml:171 - [tocpu1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[3][33] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu1]&2)
		{	q_S_check(now.tocpu1, II);
		}
#endif
		if (q_full(now.tocpu1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tocpu1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tocpu1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 63: // STATE 34 - /home/dougct/Spin/Examples/snoopy.pml:172 - [((state!=1))] (50:0:1 - 1)
		IfNotBlocked
		reached[3][34] = 1;
		if (!((((int)((P3 *)_this)->state)!=1)))
			continue;
		/* merge: which = MX(0, 35, 50) */
		reached[3][35] = 1;
		(trpt+1)->bup.oval = ((int)((P3 *)_this)->which);
		((P3 *)_this)->which = 8;
#ifdef VAR_RANGES
		logval("cache1:which", ((int)((P3 *)_this)->which));
#endif
		;
		/* merge: goto buscycle(0, 36, 50) */
		reached[3][36] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 64: // STATE 39 - /home/dougct/Spin/Examples/snoopy.pml:174 - [fromcpu1?raw] (0:0:0 - 1)
		reached[3][39] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu1]&1)
		{	q_R_check(now.fromcpu1, II);
		}
#endif
		if (q_len(now.fromcpu1) == 0) continue;

		XX=1;
		if (12 != qrecv(now.fromcpu1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fromcpu1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fromcpu1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fromcpu1);
			sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 65: // STATE 40 - /home/dougct/Spin/Examples/snoopy.pml:176 - [((state==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][40] = 1;
		if (!((((int)((P3 *)_this)->state)==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 66: // STATE 41 - /home/dougct/Spin/Examples/snoopy.pml:176 - [tocpu1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[3][41] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu1]&2)
		{	q_S_check(now.tocpu1, II);
		}
#endif
		if (q_full(now.tocpu1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tocpu1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tocpu1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 67: // STATE 42 - /home/dougct/Spin/Examples/snoopy.pml:177 - [((state!=1))] (50:0:1 - 1)
		IfNotBlocked
		reached[3][42] = 1;
		if (!((((int)((P3 *)_this)->state)!=1)))
			continue;
		/* merge: which = RX(0, 43, 50) */
		reached[3][43] = 1;
		(trpt+1)->bup.oval = ((int)((P3 *)_this)->which);
		((P3 *)_this)->which = 9;
#ifdef VAR_RANGES
		logval("cache1:which", ((int)((P3 *)_this)->which));
#endif
		;
		/* merge: goto buscycle(0, 44, 50) */
		reached[3][44] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 68: // STATE 50 - /home/dougct/Spin/Examples/snoopy.pml:181 - [claim1!req1] (0:0:0 - 7)
		IfNotBlocked
		reached[3][50] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.claim1]&2)
		{	q_S_check(now.claim1, II);
		}
#endif
		if (q_full(now.claim1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.claim1);
		sprintf(simtmp, "%d", 5); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.claim1, 0, 5, 1);
		_m = 2; goto P999; /* 0 */
	case 69: // STATE 51 - /home/dougct/Spin/Examples/snoopy.pml:183 - [frombus1?RD] (0:0:0 - 1)
		reached[3][51] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&1)
		{	q_R_check(now.frombus1, II);
		}
#endif
		if (q_len(now.frombus1) == 0) continue;

		XX=1;
		if (11 != qrecv(now.frombus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus1);
			sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 70: // STATE 52 - /home/dougct/Spin/Examples/snoopy.pml:185 - [((state==1))] (54:0:2 - 1)
		IfNotBlocked
		reached[3][52] = 1;
		if (!((((int)((P3 *)_this)->state)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->state = 0;
		/* merge: state = 2(0, 53, 54) */
		reached[3][53] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 71: // STATE 54 - /home/dougct/Spin/Examples/snoopy.pml:185 - [tobus1!CtoB] (0:0:0 - 1)
		IfNotBlocked
		reached[3][54] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 72: // STATE 55 - /home/dougct/Spin/Examples/snoopy.pml:186 - [((state!=1))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][55] = 1;
		if (!((((int)((P3 *)_this)->state)!=1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 73: // STATE 56 - /home/dougct/Spin/Examples/snoopy.pml:186 - [tobus1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[3][56] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 74: // STATE 59 - /home/dougct/Spin/Examples/snoopy.pml:188 - [frombus1?MX] (61:0:1 - 1)
		reached[3][59] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&1)
		{	q_R_check(now.frombus1, II);
		}
#endif
		if (q_len(now.frombus1) == 0) continue;

		XX=1;
		if (8 != qrecv(now.frombus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus1);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: state = 3(0, 60, 61) */
		reached[3][60] = 1;
		(trpt+1)->bup.oval = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		_m = 4; goto P999; /* 1 */
	case 75: // STATE 61 - /home/dougct/Spin/Examples/snoopy.pml:188 - [tobus1!MXdone] (0:0:0 - 1)
		IfNotBlocked
		reached[3][61] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 7, 1);
		_m = 2; goto P999; /* 0 */
	case 76: // STATE 62 - /home/dougct/Spin/Examples/snoopy.pml:189 - [frombus1?RX] (0:0:0 - 1)
		reached[3][62] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&1)
		{	q_R_check(now.frombus1, II);
		}
#endif
		if (q_len(now.frombus1) == 0) continue;

		XX=1;
		if (9 != qrecv(now.frombus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus1);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 77: // STATE 63 - /home/dougct/Spin/Examples/snoopy.pml:191 - [((state==1))] (65:0:2 - 1)
		IfNotBlocked
		reached[3][63] = 1;
		if (!((((int)((P3 *)_this)->state)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->state = 0;
		/* merge: state = 3(0, 64, 65) */
		reached[3][64] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 78: // STATE 65 - /home/dougct/Spin/Examples/snoopy.pml:191 - [tobus1!CtoB] (0:0:0 - 1)
		IfNotBlocked
		reached[3][65] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 79: // STATE 66 - /home/dougct/Spin/Examples/snoopy.pml:192 - [((state==2))] (68:0:2 - 1)
		IfNotBlocked
		reached[3][66] = 1;
		if (!((((int)((P3 *)_this)->state)==2)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->state = 0;
		/* merge: state = 3(0, 67, 68) */
		reached[3][67] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 80: // STATE 68 - /home/dougct/Spin/Examples/snoopy.pml:192 - [tobus1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[3][68] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 81: // STATE 69 - /home/dougct/Spin/Examples/snoopy.pml:193 - [((state==3))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][69] = 1;
		if (!((((int)((P3 *)_this)->state)==3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 82: // STATE 70 - /home/dougct/Spin/Examples/snoopy.pml:193 - [tobus1!done] (0:0:0 - 1)
		IfNotBlocked
		reached[3][70] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 83: // STATE 73 - /home/dougct/Spin/Examples/snoopy.pml:195 - [grant1?grant] (0:0:0 - 1)
		reached[3][73] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.grant1]&1)
		{	q_R_check(now.grant1, II);
		}
#endif
		if (q_len(now.grant1) == 0) continue;

		XX=1;
		if (2 != qrecv(now.grant1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.grant1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.grant1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.grant1);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 84: // STATE 74 - /home/dougct/Spin/Examples/snoopy.pml:197 - [((which==RD))] (82:0:1 - 1)
		IfNotBlocked
		reached[3][74] = 1;
		if (!((((int)((P3 *)_this)->which)==11)))
			continue;
		/* merge: state = 2(0, 75, 82) */
		reached[3][75] = 1;
		(trpt+1)->bup.oval = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		/* merge: .(goto)(0, 81, 82) */
		reached[3][81] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 85: // STATE 76 - /home/dougct/Spin/Examples/snoopy.pml:198 - [((which==MX))] (82:0:1 - 1)
		IfNotBlocked
		reached[3][76] = 1;
		if (!((((int)((P3 *)_this)->which)==8)))
			continue;
		/* merge: state = 1(0, 77, 82) */
		reached[3][77] = 1;
		(trpt+1)->bup.oval = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 1;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		/* merge: .(goto)(0, 81, 82) */
		reached[3][81] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 86: // STATE 78 - /home/dougct/Spin/Examples/snoopy.pml:199 - [((which==RX))] (82:0:1 - 1)
		IfNotBlocked
		reached[3][78] = 1;
		if (!((((int)((P3 *)_this)->which)==9)))
			continue;
		/* merge: state = 1(0, 79, 82) */
		reached[3][79] = 1;
		(trpt+1)->bup.oval = ((int)((P3 *)_this)->state);
		((P3 *)_this)->state = 1;
#ifdef VAR_RANGES
		logval("cache1:state", ((int)((P3 *)_this)->state));
#endif
		;
		/* merge: .(goto)(0, 81, 82) */
		reached[3][81] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 87: // STATE 82 - /home/dougct/Spin/Examples/snoopy.pml:201 - [tocpu1!done] (0:0:0 - 4)
		IfNotBlocked
		reached[3][82] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu1]&2)
		{	q_S_check(now.tocpu1, II);
		}
#endif
		if (q_full(now.tocpu1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tocpu1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tocpu1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 88: // STATE 87 - /home/dougct/Spin/Examples/snoopy.pml:204 - [release1!done] (0:0:0 - 3)
		IfNotBlocked
		reached[3][87] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.release1]&2)
		{	q_S_check(now.release1, II);
		}
#endif
		if (q_full(now.release1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.release1);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.release1, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 89: // STATE 88 - /home/dougct/Spin/Examples/snoopy.pml:207 - [((which==RD))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][88] = 1;
		if (!((((int)((P3 *)_this)->which)==11)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: which */  (trpt+1)->bup.oval = ((P3 *)_this)->which;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->which = 0;
		_m = 3; goto P999; /* 0 */
	case 90: // STATE 89 - /home/dougct/Spin/Examples/snoopy.pml:207 - [tobus1!RD] (0:0:0 - 1)
		IfNotBlocked
		reached[3][89] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 11, 1);
		_m = 2; goto P999; /* 0 */
	case 91: // STATE 90 - /home/dougct/Spin/Examples/snoopy.pml:207 - [frombus1?BtoC] (0:0:0 - 1)
		reached[3][90] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&1)
		{	q_R_check(now.frombus1, II);
		}
#endif
		if (q_len(now.frombus1) == 0) continue;

		XX=1;
		if (3 != qrecv(now.frombus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus1);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 92: // STATE 91 - /home/dougct/Spin/Examples/snoopy.pml:208 - [((which==MX))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][91] = 1;
		if (!((((int)((P3 *)_this)->which)==8)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: which */  (trpt+1)->bup.oval = ((P3 *)_this)->which;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->which = 0;
		_m = 3; goto P999; /* 0 */
	case 93: // STATE 92 - /home/dougct/Spin/Examples/snoopy.pml:208 - [tobus1!MX] (0:0:0 - 1)
		IfNotBlocked
		reached[3][92] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 8, 1);
		_m = 2; goto P999; /* 0 */
	case 94: // STATE 93 - /home/dougct/Spin/Examples/snoopy.pml:208 - [frombus1?done] (0:0:0 - 1)
		reached[3][93] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&1)
		{	q_R_check(now.frombus1, II);
		}
#endif
		if (q_len(now.frombus1) == 0) continue;

		XX=1;
		if (1 != qrecv(now.frombus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus1);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 95: // STATE 94 - /home/dougct/Spin/Examples/snoopy.pml:209 - [((which==RX))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][94] = 1;
		if (!((((int)((P3 *)_this)->which)==9)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: which */  (trpt+1)->bup.oval = ((P3 *)_this)->which;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->which = 0;
		_m = 3; goto P999; /* 0 */
	case 96: // STATE 95 - /home/dougct/Spin/Examples/snoopy.pml:209 - [tobus1!RX] (0:0:0 - 1)
		IfNotBlocked
		reached[3][95] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus1]&2)
		{	q_S_check(now.tobus1, II);
		}
#endif
		if (q_full(now.tobus1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus1);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus1, 0, 9, 1);
		_m = 2; goto P999; /* 0 */
	case 97: // STATE 96 - /home/dougct/Spin/Examples/snoopy.pml:209 - [frombus1?BtoC] (0:0:0 - 1)
		reached[3][96] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus1]&1)
		{	q_R_check(now.frombus1, II);
		}
#endif
		if (q_len(now.frombus1) == 0) continue;

		XX=1;
		if (3 != qrecv(now.frombus1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus1);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */

		 /* PROC cache0 */
	case 98: // STATE 1 - /home/dougct/Spin/Examples/snoopy.pml:75 - [frombus0?RD] (0:0:0 - 1)
		reached[2][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&1)
		{	q_R_check(now.frombus0, II);
		}
#endif
		if (q_len(now.frombus0) == 0) continue;

		XX=1;
		if (11 != qrecv(now.frombus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus0);
			sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 99: // STATE 2 - /home/dougct/Spin/Examples/snoopy.pml:77 - [((state==1))] (4:0:2 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (!((((int)((P2 *)_this)->state)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->state = 0;
		/* merge: state = 2(0, 3, 4) */
		reached[2][3] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 100: // STATE 4 - /home/dougct/Spin/Examples/snoopy.pml:77 - [tobus0!CtoB] (0:0:0 - 1)
		IfNotBlocked
		reached[2][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 101: // STATE 5 - /home/dougct/Spin/Examples/snoopy.pml:78 - [((state!=1))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][5] = 1;
		if (!((((int)((P2 *)_this)->state)!=1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 102: // STATE 6 - /home/dougct/Spin/Examples/snoopy.pml:78 - [tobus0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[2][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 103: // STATE 9 - /home/dougct/Spin/Examples/snoopy.pml:80 - [frombus0?MX] (11:0:1 - 1)
		reached[2][9] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&1)
		{	q_R_check(now.frombus0, II);
		}
#endif
		if (q_len(now.frombus0) == 0) continue;

		XX=1;
		if (8 != qrecv(now.frombus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus0);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: state = 3(0, 10, 11) */
		reached[2][10] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		_m = 4; goto P999; /* 1 */
	case 104: // STATE 11 - /home/dougct/Spin/Examples/snoopy.pml:80 - [tobus0!MXdone] (0:0:0 - 1)
		IfNotBlocked
		reached[2][11] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 7, 1);
		_m = 2; goto P999; /* 0 */
	case 105: // STATE 12 - /home/dougct/Spin/Examples/snoopy.pml:81 - [frombus0?RX] (0:0:0 - 1)
		reached[2][12] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&1)
		{	q_R_check(now.frombus0, II);
		}
#endif
		if (q_len(now.frombus0) == 0) continue;

		XX=1;
		if (9 != qrecv(now.frombus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus0);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 106: // STATE 13 - /home/dougct/Spin/Examples/snoopy.pml:83 - [((state==1))] (15:0:2 - 1)
		IfNotBlocked
		reached[2][13] = 1;
		if (!((((int)((P2 *)_this)->state)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->state = 0;
		/* merge: state = 3(0, 14, 15) */
		reached[2][14] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 107: // STATE 15 - /home/dougct/Spin/Examples/snoopy.pml:83 - [tobus0!CtoB] (0:0:0 - 1)
		IfNotBlocked
		reached[2][15] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 108: // STATE 16 - /home/dougct/Spin/Examples/snoopy.pml:84 - [((state==2))] (18:0:2 - 1)
		IfNotBlocked
		reached[2][16] = 1;
		if (!((((int)((P2 *)_this)->state)==2)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->state = 0;
		/* merge: state = 3(0, 17, 18) */
		reached[2][17] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 109: // STATE 18 - /home/dougct/Spin/Examples/snoopy.pml:84 - [tobus0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[2][18] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 110: // STATE 19 - /home/dougct/Spin/Examples/snoopy.pml:85 - [((state==3))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][19] = 1;
		if (!((((int)((P2 *)_this)->state)==3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 111: // STATE 20 - /home/dougct/Spin/Examples/snoopy.pml:85 - [tobus0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[2][20] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 112: // STATE 23 - /home/dougct/Spin/Examples/snoopy.pml:88 - [fromcpu0?r] (0:0:0 - 1)
		reached[2][23] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu0]&1)
		{	q_R_check(now.fromcpu0, II);
		}
#endif
		if (q_len(now.fromcpu0) == 0) continue;

		XX=1;
		if (14 != qrecv(now.fromcpu0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fromcpu0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fromcpu0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fromcpu0);
			sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 113: // STATE 24 - /home/dougct/Spin/Examples/snoopy.pml:90 - [((state!=3))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][24] = 1;
		if (!((((int)((P2 *)_this)->state)!=3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 114: // STATE 25 - /home/dougct/Spin/Examples/snoopy.pml:90 - [tocpu0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[2][25] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu0]&2)
		{	q_S_check(now.tocpu0, II);
		}
#endif
		if (q_full(now.tocpu0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tocpu0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tocpu0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 115: // STATE 26 - /home/dougct/Spin/Examples/snoopy.pml:91 - [((state==3))] (50:0:1 - 1)
		IfNotBlocked
		reached[2][26] = 1;
		if (!((((int)((P2 *)_this)->state)==3)))
			continue;
		/* merge: which = RD(0, 27, 50) */
		reached[2][27] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->which);
		((P2 *)_this)->which = 11;
#ifdef VAR_RANGES
		logval("cache0:which", ((int)((P2 *)_this)->which));
#endif
		;
		/* merge: goto buscycle(0, 28, 50) */
		reached[2][28] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 116: // STATE 31 - /home/dougct/Spin/Examples/snoopy.pml:93 - [fromcpu0?w] (0:0:0 - 1)
		reached[2][31] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu0]&1)
		{	q_R_check(now.fromcpu0, II);
		}
#endif
		if (q_len(now.fromcpu0) == 0) continue;

		XX=1;
		if (13 != qrecv(now.fromcpu0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fromcpu0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fromcpu0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fromcpu0);
			sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 117: // STATE 32 - /home/dougct/Spin/Examples/snoopy.pml:95 - [((state==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][32] = 1;
		if (!((((int)((P2 *)_this)->state)==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 118: // STATE 33 - /home/dougct/Spin/Examples/snoopy.pml:95 - [tocpu0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[2][33] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu0]&2)
		{	q_S_check(now.tocpu0, II);
		}
#endif
		if (q_full(now.tocpu0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tocpu0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tocpu0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 119: // STATE 34 - /home/dougct/Spin/Examples/snoopy.pml:96 - [((state!=1))] (50:0:1 - 1)
		IfNotBlocked
		reached[2][34] = 1;
		if (!((((int)((P2 *)_this)->state)!=1)))
			continue;
		/* merge: which = MX(0, 35, 50) */
		reached[2][35] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->which);
		((P2 *)_this)->which = 8;
#ifdef VAR_RANGES
		logval("cache0:which", ((int)((P2 *)_this)->which));
#endif
		;
		/* merge: goto buscycle(0, 36, 50) */
		reached[2][36] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 120: // STATE 39 - /home/dougct/Spin/Examples/snoopy.pml:98 - [fromcpu0?raw] (0:0:0 - 1)
		reached[2][39] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu0]&1)
		{	q_R_check(now.fromcpu0, II);
		}
#endif
		if (q_len(now.fromcpu0) == 0) continue;

		XX=1;
		if (12 != qrecv(now.fromcpu0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.fromcpu0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.fromcpu0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.fromcpu0);
			sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 121: // STATE 40 - /home/dougct/Spin/Examples/snoopy.pml:100 - [((state==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][40] = 1;
		if (!((((int)((P2 *)_this)->state)==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 122: // STATE 41 - /home/dougct/Spin/Examples/snoopy.pml:100 - [tocpu0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[2][41] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu0]&2)
		{	q_S_check(now.tocpu0, II);
		}
#endif
		if (q_full(now.tocpu0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tocpu0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tocpu0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 123: // STATE 42 - /home/dougct/Spin/Examples/snoopy.pml:101 - [((state!=1))] (50:0:1 - 1)
		IfNotBlocked
		reached[2][42] = 1;
		if (!((((int)((P2 *)_this)->state)!=1)))
			continue;
		/* merge: which = RX(0, 43, 50) */
		reached[2][43] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->which);
		((P2 *)_this)->which = 9;
#ifdef VAR_RANGES
		logval("cache0:which", ((int)((P2 *)_this)->which));
#endif
		;
		/* merge: goto buscycle(0, 44, 50) */
		reached[2][44] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 124: // STATE 50 - /home/dougct/Spin/Examples/snoopy.pml:105 - [claim0!req0] (0:0:0 - 7)
		IfNotBlocked
		reached[2][50] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.claim0]&2)
		{	q_S_check(now.claim0, II);
		}
#endif
		if (q_full(now.claim0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.claim0);
		sprintf(simtmp, "%d", 6); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.claim0, 0, 6, 1);
		_m = 2; goto P999; /* 0 */
	case 125: // STATE 51 - /home/dougct/Spin/Examples/snoopy.pml:107 - [frombus0?RD] (0:0:0 - 1)
		reached[2][51] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&1)
		{	q_R_check(now.frombus0, II);
		}
#endif
		if (q_len(now.frombus0) == 0) continue;

		XX=1;
		if (11 != qrecv(now.frombus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus0);
			sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 126: // STATE 52 - /home/dougct/Spin/Examples/snoopy.pml:109 - [((state==1))] (54:0:2 - 1)
		IfNotBlocked
		reached[2][52] = 1;
		if (!((((int)((P2 *)_this)->state)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->state = 0;
		/* merge: state = 2(0, 53, 54) */
		reached[2][53] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 127: // STATE 54 - /home/dougct/Spin/Examples/snoopy.pml:109 - [tobus0!CtoB] (0:0:0 - 1)
		IfNotBlocked
		reached[2][54] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 128: // STATE 55 - /home/dougct/Spin/Examples/snoopy.pml:110 - [((state!=1))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][55] = 1;
		if (!((((int)((P2 *)_this)->state)!=1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 129: // STATE 56 - /home/dougct/Spin/Examples/snoopy.pml:110 - [tobus0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[2][56] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 130: // STATE 59 - /home/dougct/Spin/Examples/snoopy.pml:112 - [frombus0?MX] (61:0:1 - 1)
		reached[2][59] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&1)
		{	q_R_check(now.frombus0, II);
		}
#endif
		if (q_len(now.frombus0) == 0) continue;

		XX=1;
		if (8 != qrecv(now.frombus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus0);
			sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: state = 3(0, 60, 61) */
		reached[2][60] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		_m = 4; goto P999; /* 1 */
	case 131: // STATE 61 - /home/dougct/Spin/Examples/snoopy.pml:112 - [tobus0!MXdone] (0:0:0 - 1)
		IfNotBlocked
		reached[2][61] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 7, 1);
		_m = 2; goto P999; /* 0 */
	case 132: // STATE 62 - /home/dougct/Spin/Examples/snoopy.pml:113 - [frombus0?RX] (0:0:0 - 1)
		reached[2][62] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&1)
		{	q_R_check(now.frombus0, II);
		}
#endif
		if (q_len(now.frombus0) == 0) continue;

		XX=1;
		if (9 != qrecv(now.frombus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus0);
			sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 133: // STATE 63 - /home/dougct/Spin/Examples/snoopy.pml:115 - [((state==1))] (65:0:2 - 1)
		IfNotBlocked
		reached[2][63] = 1;
		if (!((((int)((P2 *)_this)->state)==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->state = 0;
		/* merge: state = 3(0, 64, 65) */
		reached[2][64] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 134: // STATE 65 - /home/dougct/Spin/Examples/snoopy.pml:115 - [tobus0!CtoB] (0:0:0 - 1)
		IfNotBlocked
		reached[2][65] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 4); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 4, 1);
		_m = 2; goto P999; /* 0 */
	case 135: // STATE 66 - /home/dougct/Spin/Examples/snoopy.pml:116 - [((state==2))] (68:0:2 - 1)
		IfNotBlocked
		reached[2][66] = 1;
		if (!((((int)((P2 *)_this)->state)==2)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->state = 0;
		/* merge: state = 3(0, 67, 68) */
		reached[2][67] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 136: // STATE 68 - /home/dougct/Spin/Examples/snoopy.pml:116 - [tobus0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[2][68] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 137: // STATE 69 - /home/dougct/Spin/Examples/snoopy.pml:117 - [((state==3))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][69] = 1;
		if (!((((int)((P2 *)_this)->state)==3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 138: // STATE 70 - /home/dougct/Spin/Examples/snoopy.pml:117 - [tobus0!done] (0:0:0 - 1)
		IfNotBlocked
		reached[2][70] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 139: // STATE 73 - /home/dougct/Spin/Examples/snoopy.pml:119 - [grant0?grant] (0:0:0 - 1)
		reached[2][73] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.grant0]&1)
		{	q_R_check(now.grant0, II);
		}
#endif
		if (q_len(now.grant0) == 0) continue;

		XX=1;
		if (2 != qrecv(now.grant0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.grant0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.grant0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.grant0);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 140: // STATE 74 - /home/dougct/Spin/Examples/snoopy.pml:121 - [((which==RD))] (82:0:1 - 1)
		IfNotBlocked
		reached[2][74] = 1;
		if (!((((int)((P2 *)_this)->which)==11)))
			continue;
		/* merge: state = 2(0, 75, 82) */
		reached[2][75] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		/* merge: .(goto)(0, 81, 82) */
		reached[2][81] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 141: // STATE 76 - /home/dougct/Spin/Examples/snoopy.pml:122 - [((which==MX))] (82:0:1 - 1)
		IfNotBlocked
		reached[2][76] = 1;
		if (!((((int)((P2 *)_this)->which)==8)))
			continue;
		/* merge: state = 1(0, 77, 82) */
		reached[2][77] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 1;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		/* merge: .(goto)(0, 81, 82) */
		reached[2][81] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 142: // STATE 78 - /home/dougct/Spin/Examples/snoopy.pml:123 - [((which==RX))] (82:0:1 - 1)
		IfNotBlocked
		reached[2][78] = 1;
		if (!((((int)((P2 *)_this)->which)==9)))
			continue;
		/* merge: state = 1(0, 79, 82) */
		reached[2][79] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->state);
		((P2 *)_this)->state = 1;
#ifdef VAR_RANGES
		logval("cache0:state", ((int)((P2 *)_this)->state));
#endif
		;
		/* merge: .(goto)(0, 81, 82) */
		reached[2][81] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 143: // STATE 82 - /home/dougct/Spin/Examples/snoopy.pml:125 - [tocpu0!done] (0:0:0 - 4)
		IfNotBlocked
		reached[2][82] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu0]&2)
		{	q_S_check(now.tocpu0, II);
		}
#endif
		if (q_full(now.tocpu0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tocpu0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tocpu0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 144: // STATE 87 - /home/dougct/Spin/Examples/snoopy.pml:128 - [release0!done] (0:0:0 - 3)
		IfNotBlocked
		reached[2][87] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.release0]&2)
		{	q_S_check(now.release0, II);
		}
#endif
		if (q_full(now.release0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.release0);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.release0, 0, 1, 1);
		_m = 2; goto P999; /* 0 */
	case 145: // STATE 88 - /home/dougct/Spin/Examples/snoopy.pml:131 - [((which==RD))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][88] = 1;
		if (!((((int)((P2 *)_this)->which)==11)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: which */  (trpt+1)->bup.oval = ((P2 *)_this)->which;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->which = 0;
		_m = 3; goto P999; /* 0 */
	case 146: // STATE 89 - /home/dougct/Spin/Examples/snoopy.pml:131 - [tobus0!RD] (0:0:0 - 1)
		IfNotBlocked
		reached[2][89] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 11); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 11, 1);
		_m = 2; goto P999; /* 0 */
	case 147: // STATE 90 - /home/dougct/Spin/Examples/snoopy.pml:131 - [frombus0?BtoC] (0:0:0 - 1)
		reached[2][90] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&1)
		{	q_R_check(now.frombus0, II);
		}
#endif
		if (q_len(now.frombus0) == 0) continue;

		XX=1;
		if (3 != qrecv(now.frombus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus0);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 148: // STATE 91 - /home/dougct/Spin/Examples/snoopy.pml:132 - [((which==MX))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][91] = 1;
		if (!((((int)((P2 *)_this)->which)==8)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: which */  (trpt+1)->bup.oval = ((P2 *)_this)->which;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->which = 0;
		_m = 3; goto P999; /* 0 */
	case 149: // STATE 92 - /home/dougct/Spin/Examples/snoopy.pml:132 - [tobus0!MX] (0:0:0 - 1)
		IfNotBlocked
		reached[2][92] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 8, 1);
		_m = 2; goto P999; /* 0 */
	case 150: // STATE 93 - /home/dougct/Spin/Examples/snoopy.pml:132 - [frombus0?done] (0:0:0 - 1)
		reached[2][93] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&1)
		{	q_R_check(now.frombus0, II);
		}
#endif
		if (q_len(now.frombus0) == 0) continue;

		XX=1;
		if (1 != qrecv(now.frombus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus0);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 151: // STATE 94 - /home/dougct/Spin/Examples/snoopy.pml:133 - [((which==RX))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][94] = 1;
		if (!((((int)((P2 *)_this)->which)==9)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: which */  (trpt+1)->bup.oval = ((P2 *)_this)->which;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->which = 0;
		_m = 3; goto P999; /* 0 */
	case 152: // STATE 95 - /home/dougct/Spin/Examples/snoopy.pml:133 - [tobus0!RX] (0:0:0 - 1)
		IfNotBlocked
		reached[2][95] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tobus0]&2)
		{	q_S_check(now.tobus0, II);
		}
#endif
		if (q_full(now.tobus0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.tobus0);
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.tobus0, 0, 9, 1);
		_m = 2; goto P999; /* 0 */
	case 153: // STATE 96 - /home/dougct/Spin/Examples/snoopy.pml:133 - [frombus0?BtoC] (0:0:0 - 1)
		reached[2][96] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.frombus0]&1)
		{	q_R_check(now.frombus0, II);
		}
#endif
		if (q_len(now.frombus0) == 0) continue;

		XX=1;
		if (3 != qrecv(now.frombus0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.frombus0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.frombus0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.frombus0);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */

		 /* PROC cpu1 */
	case 154: // STATE 1 - /home/dougct/Spin/Examples/snoopy.pml:56 - [fromcpu1!r] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu1]&2)
		{	q_S_check(now.fromcpu1, II);
		}
#endif
		if (q_full(now.fromcpu1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fromcpu1);
		sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fromcpu1, 0, 14, 1);
		_m = 2; goto P999; /* 0 */
	case 155: // STATE 2 - /home/dougct/Spin/Examples/snoopy.pml:56 - [tocpu1?done] (0:0:0 - 1)
		reached[1][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu1]&1)
		{	q_R_check(now.tocpu1, II);
		}
#endif
		if (q_len(now.tocpu1) == 0) continue;

		XX=1;
		if (1 != qrecv(now.tocpu1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tocpu1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tocpu1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tocpu1);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 156: // STATE 3 - /home/dougct/Spin/Examples/snoopy.pml:57 - [fromcpu1!w] (0:0:0 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu1]&2)
		{	q_S_check(now.fromcpu1, II);
		}
#endif
		if (q_full(now.fromcpu1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fromcpu1);
		sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fromcpu1, 0, 13, 1);
		_m = 2; goto P999; /* 0 */
	case 157: // STATE 4 - /home/dougct/Spin/Examples/snoopy.pml:57 - [tocpu1?done] (0:0:0 - 1)
		reached[1][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu1]&1)
		{	q_R_check(now.tocpu1, II);
		}
#endif
		if (q_len(now.tocpu1) == 0) continue;

		XX=1;
		if (1 != qrecv(now.tocpu1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tocpu1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tocpu1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tocpu1);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 158: // STATE 5 - /home/dougct/Spin/Examples/snoopy.pml:58 - [fromcpu1!raw] (0:0:0 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu1]&2)
		{	q_S_check(now.fromcpu1, II);
		}
#endif
		if (q_full(now.fromcpu1))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fromcpu1);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fromcpu1, 0, 12, 1);
		_m = 2; goto P999; /* 0 */
	case 159: // STATE 6 - /home/dougct/Spin/Examples/snoopy.pml:58 - [tocpu1?done] (0:0:0 - 1)
		reached[1][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu1]&1)
		{	q_R_check(now.tocpu1, II);
		}
#endif
		if (q_len(now.tocpu1) == 0) continue;

		XX=1;
		if (1 != qrecv(now.tocpu1, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tocpu1-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tocpu1, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tocpu1);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 160: // STATE 10 - /home/dougct/Spin/Examples/snoopy.pml:60 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][10] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC cpu0 */
	case 161: // STATE 1 - /home/dougct/Spin/Examples/snoopy.pml:45 - [fromcpu0!r] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu0]&2)
		{	q_S_check(now.fromcpu0, II);
		}
#endif
		if (q_full(now.fromcpu0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fromcpu0);
		sprintf(simtmp, "%d", 14); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fromcpu0, 0, 14, 1);
		_m = 2; goto P999; /* 0 */
	case 162: // STATE 2 - /home/dougct/Spin/Examples/snoopy.pml:45 - [tocpu0?done] (0:0:0 - 1)
		reached[0][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu0]&1)
		{	q_R_check(now.tocpu0, II);
		}
#endif
		if (q_len(now.tocpu0) == 0) continue;

		XX=1;
		if (1 != qrecv(now.tocpu0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tocpu0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tocpu0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tocpu0);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 163: // STATE 3 - /home/dougct/Spin/Examples/snoopy.pml:46 - [fromcpu0!w] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu0]&2)
		{	q_S_check(now.fromcpu0, II);
		}
#endif
		if (q_full(now.fromcpu0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fromcpu0);
		sprintf(simtmp, "%d", 13); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fromcpu0, 0, 13, 1);
		_m = 2; goto P999; /* 0 */
	case 164: // STATE 4 - /home/dougct/Spin/Examples/snoopy.pml:46 - [tocpu0?done] (0:0:0 - 1)
		reached[0][4] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu0]&1)
		{	q_R_check(now.tocpu0, II);
		}
#endif
		if (q_len(now.tocpu0) == 0) continue;

		XX=1;
		if (1 != qrecv(now.tocpu0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tocpu0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tocpu0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tocpu0);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 165: // STATE 5 - /home/dougct/Spin/Examples/snoopy.pml:47 - [fromcpu0!raw] (0:0:0 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.fromcpu0]&2)
		{	q_S_check(now.fromcpu0, II);
		}
#endif
		if (q_full(now.fromcpu0))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.fromcpu0);
		sprintf(simtmp, "%d", 12); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.fromcpu0, 0, 12, 1);
		_m = 2; goto P999; /* 0 */
	case 166: // STATE 6 - /home/dougct/Spin/Examples/snoopy.pml:47 - [tocpu0?done] (0:0:0 - 1)
		reached[0][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[now.tocpu0]&1)
		{	q_R_check(now.tocpu0, II);
		}
#endif
		if (q_len(now.tocpu0) == 0) continue;

		XX=1;
		if (1 != qrecv(now.tocpu0, 0, 0, 0)) continue;
		
#ifndef BFS_PAR
		if (q_flds[((Q0 *)qptr(now.tocpu0-1))->_t] != 1)
			Uerror("wrong nr of msg fields in rcv");
#endif
		;
		qrecv(now.tocpu0, XX-1, 0, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.tocpu0);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 167: // STATE 10 - /home/dougct/Spin/Examples/snoopy.pml:49 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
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

