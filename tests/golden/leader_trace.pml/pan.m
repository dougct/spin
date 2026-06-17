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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/leader_trace.pml:86 - [proc = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->proc);
		((P2 *)_this)->proc = 1;
#ifdef VAR_RANGES
		logval(":init::proc", ((int)((P2 *)_this)->proc));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/leader_trace.pml:88 - [((proc<=5))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][2] = 1;
		if (!((((int)((P2 *)_this)->proc)<=5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/leader_trace.pml:89 - [(run node(q[(proc-1)],q[(proc%5)],((((5+3)-proc)%5)+1)))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][3] = 1;
		if (!(addproc(II, 1, 1, now.q[ Index((((int)((P2 *)_this)->proc)-1), 5) ], now.q[ Index((((int)((P2 *)_this)->proc)%5), 5) ], ((((5+3)-((int)((P2 *)_this)->proc))%5)+1))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/leader_trace.pml:90 - [proc = (proc+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[2][4] = 1;
		(trpt+1)->bup.oval = ((int)((P2 *)_this)->proc);
		((P2 *)_this)->proc = (((int)((P2 *)_this)->proc)+1);
#ifdef VAR_RANGES
		logval(":init::proc", ((int)((P2 *)_this)->proc));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/leader_trace.pml:91 - [((proc>5))] (9:0:1 - 1)
		IfNotBlocked
		reached[2][5] = 1;
		if (!((((int)((P2 *)_this)->proc)>5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: proc */  (trpt+1)->bup.oval = ((P2 *)_this)->proc;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->proc = 0;
		/* merge: goto :b3(0, 6, 9) */
		reached[2][6] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 8: // STATE 11 - /home/dougct/Spin/Examples/leader_trace.pml:95 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][11] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC node */
	case 9: // STATE 1 - /home/dougct/Spin/Examples/leader_trace.pml:33 - [printf('MSC: %d\\n',mynumber)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		Printf("MSC: %d\n", ((int)((P1 *)_this)->mynumber));
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 2 - /home/dougct/Spin/Examples/leader_trace.pml:34 - [out!one,mynumber] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->out]&2)
		{	q_S_check(((P1 *)_this)->out, II);
		}
#endif
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->mynumber)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, 3, ((int)((P1 *)_this)->mynumber), 2);
		_m = 2; goto P999; /* 0 */
	case 11: // STATE 3 - /home/dougct/Spin/Examples/leader_trace.pml:36 - [inp?one,nr] (0:0:1 - 1)
		reached[1][3] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->inp]&1)
		{	q_R_check(((P1 *)_this)->inp, II);
		}
#endif
		if (q_len(((P1 *)_this)->inp) == 0) continue;

		XX=1;
		if (3 != qrecv(((P1 *)_this)->inp, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->nr);
		;
		((P1 *)_this)->nr = qrecv(((P1 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("node:nr", ((int)((P1 *)_this)->nr));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->inp);
			sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->nr)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 12: // STATE 4 - /home/dougct/Spin/Examples/leader_trace.pml:38 - [(Active)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (!(((int)((P1 *)_this)->Active)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 5 - /home/dougct/Spin/Examples/leader_trace.pml:40 - [((nr!=maximum))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		if (!((((int)((P1 *)_this)->nr)!=((int)((P1 *)_this)->maximum))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 6 - /home/dougct/Spin/Examples/leader_trace.pml:41 - [out!two,nr] (46:0:1 - 1)
		IfNotBlocked
		reached[1][6] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->out]&2)
		{	q_S_check(((P1 *)_this)->out, II);
		}
#endif
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, 2, ((int)((P1 *)_this)->nr), 2);
		/* merge: neighbourR = nr(0, 7, 46) */
		reached[1][7] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->neighbourR);
		((P1 *)_this)->neighbourR = ((int)((P1 *)_this)->nr);
#ifdef VAR_RANGES
		logval("node:neighbourR", ((int)((P1 *)_this)->neighbourR));
#endif
		;
		/* merge: .(goto)(0, 13, 46) */
		reached[1][13] = 1;
		;
		/* merge: .(goto)(0, 17, 46) */
		reached[1][17] = 1;
		;
		/* merge: .(goto)(0, 47, 46) */
		reached[1][47] = 1;
		;
		_m = 2; goto P999; /* 4 */
	case 15: // STATE 9 - /home/dougct/Spin/Examples/leader_trace.pml:45 - [assert((nr==5))] (0:11:1 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		spin_assert((((int)((P1 *)_this)->nr)==5), "(nr==5)", II, tt, t);
		/* merge: know_winner = 1(11, 10, 11) */
		reached[1][10] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->know_winner);
		((P1 *)_this)->know_winner = 1;
#ifdef VAR_RANGES
		logval("node:know_winner", ((int)((P1 *)_this)->know_winner));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 16: // STATE 11 - /home/dougct/Spin/Examples/leader_trace.pml:47 - [out!winner,nr] (0:0:0 - 1)
		IfNotBlocked
		reached[1][11] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->out]&2)
		{	q_S_check(((P1 *)_this)->out, II);
		}
#endif
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, 1, ((int)((P1 *)_this)->nr), 2);
		_m = 2; goto P999; /* 0 */
	case 17: // STATE 15 - /home/dougct/Spin/Examples/leader_trace.pml:50 - [out!one,nr] (0:0:0 - 1)
		IfNotBlocked
		reached[1][15] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->out]&2)
		{	q_S_check(((P1 *)_this)->out, II);
		}
#endif
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, 3, ((int)((P1 *)_this)->nr), 2);
		_m = 2; goto P999; /* 0 */
	case 18: // STATE 18 - /home/dougct/Spin/Examples/leader_trace.pml:53 - [inp?two,nr] (0:0:1 - 1)
		reached[1][18] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->inp]&1)
		{	q_R_check(((P1 *)_this)->inp, II);
		}
#endif
		if (q_len(((P1 *)_this)->inp) == 0) continue;

		XX=1;
		if (2 != qrecv(((P1 *)_this)->inp, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->nr);
		;
		((P1 *)_this)->nr = qrecv(((P1 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("node:nr", ((int)((P1 *)_this)->nr));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->inp);
			sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->nr)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 19: // STATE 19 - /home/dougct/Spin/Examples/leader_trace.pml:55 - [(Active)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][19] = 1;
		if (!(((int)((P1 *)_this)->Active)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 20 - /home/dougct/Spin/Examples/leader_trace.pml:57 - [(((neighbourR>nr)&&(neighbourR>maximum)))] (22:0:3 - 1)
		IfNotBlocked
		reached[1][20] = 1;
		if (!(((((int)((P1 *)_this)->neighbourR)>((int)((P1 *)_this)->nr))&&(((int)((P1 *)_this)->neighbourR)>((int)((P1 *)_this)->maximum)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: nr */  (trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P1 *)_this)->nr;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->nr = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 1: maximum */  (trpt+1)->bup.ovals[1] = ((P1 *)_this)->maximum;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->maximum = 0;
		/* merge: maximum = neighbourR(0, 21, 22) */
		reached[1][21] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P1 *)_this)->maximum);
		((P1 *)_this)->maximum = ((int)((P1 *)_this)->neighbourR);
#ifdef VAR_RANGES
		logval("node:maximum", ((int)((P1 *)_this)->maximum));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 21: // STATE 22 - /home/dougct/Spin/Examples/leader_trace.pml:59 - [out!one,neighbourR] (0:0:0 - 1)
		IfNotBlocked
		reached[1][22] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->out]&2)
		{	q_S_check(((P1 *)_this)->out, II);
		}
#endif
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", 3); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->neighbourR)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, 3, ((int)((P1 *)_this)->neighbourR), 2);
		_m = 2; goto P999; /* 0 */
	case 22: // STATE 24 - /home/dougct/Spin/Examples/leader_trace.pml:61 - [Active = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[1][24] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->Active);
		((P1 *)_this)->Active = 0;
#ifdef VAR_RANGES
		logval("node:Active", ((int)((P1 *)_this)->Active));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 23: // STATE 28 - /home/dougct/Spin/Examples/leader_trace.pml:64 - [out!two,nr] (0:0:0 - 1)
		IfNotBlocked
		reached[1][28] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->out]&2)
		{	q_S_check(((P1 *)_this)->out, II);
		}
#endif
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", 2); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, 2, ((int)((P1 *)_this)->nr), 2);
		_m = 2; goto P999; /* 0 */
	case 24: // STATE 31 - /home/dougct/Spin/Examples/leader_trace.pml:66 - [inp?winner,nr] (0:0:1 - 1)
		reached[1][31] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->inp]&1)
		{	q_R_check(((P1 *)_this)->inp, II);
		}
#endif
		if (q_len(((P1 *)_this)->inp) == 0) continue;

		XX=1;
		if (1 != qrecv(((P1 *)_this)->inp, 0, 0, 0)) continue;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->nr);
		;
		((P1 *)_this)->nr = qrecv(((P1 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("node:nr", ((int)((P1 *)_this)->nr));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->inp);
			sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P1 *)_this)->nr)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 25: // STATE 32 - /home/dougct/Spin/Examples/leader_trace.pml:68 - [((nr!=mynumber))] (43:0:1 - 1)
		IfNotBlocked
		reached[1][32] = 1;
		if (!((((int)((P1 *)_this)->nr)!=((int)((P1 *)_this)->mynumber))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: mynumber */  (trpt+1)->bup.oval = ((P1 *)_this)->mynumber;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->mynumber = 0;
		/* merge: printf('MSC: LOST\\n')(0, 33, 43) */
		reached[1][33] = 1;
		Printf("MSC: LOST\n");
		/* merge: .(goto)(0, 39, 43) */
		reached[1][39] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 26: // STATE 35 - /home/dougct/Spin/Examples/leader_trace.pml:71 - [printf('MSC: LEADER\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[1][35] = 1;
		Printf("MSC: LEADER\n");
		_m = 3; goto P999; /* 0 */
	case 27: // STATE 36 - /home/dougct/Spin/Examples/leader_trace.pml:72 - [nr_leaders = (nr_leaders+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][36] = 1;
		(trpt+1)->bup.oval = ((int)now.nr_leaders);
		now.nr_leaders = (((int)now.nr_leaders)+1);
#ifdef VAR_RANGES
		logval("nr_leaders", ((int)now.nr_leaders));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 28: // STATE 37 - /home/dougct/Spin/Examples/leader_trace.pml:73 - [assert((nr_leaders==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][37] = 1;
		spin_assert((((int)now.nr_leaders)==1), "(nr_leaders==1)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 29: // STATE 40 - /home/dougct/Spin/Examples/leader_trace.pml:76 - [(know_winner)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][40] = 1;
		if (!(((int)((P1 *)_this)->know_winner)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: know_winner */  (trpt+1)->bup.oval = ((P1 *)_this)->know_winner;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->know_winner = 0;
		_m = 3; goto P999; /* 0 */
	case 30: // STATE 42 - /home/dougct/Spin/Examples/leader_trace.pml:77 - [out!winner,nr] (0:0:0 - 1)
		IfNotBlocked
		reached[1][42] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->out]&2)
		{	q_S_check(((P1 *)_this)->out, II);
		}
#endif
		if (q_full(((P1 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P1 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P1 *)_this)->nr)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, 1, ((int)((P1 *)_this)->nr), 2);
		_m = 2; goto P999; /* 0 */
	case 31: // STATE 49 - /home/dougct/Spin/Examples/leader_trace.pml:81 - [-end-] (0:0:0 - 5)
		IfNotBlocked
		reached[1][49] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* CLAIM :notrace: */
	case 32: // STATE 1 - /home/dougct/Spin/Examples/leader_trace.pml:17 - [q[0]?one,_] (0:0:1 - 1)
		reached[0][1] = 1;
		if ((II == -EVENT_TRACE && _tp != 'r') || _qid+1 != now.q[0] \
		|| qrecv(now.q[0], 0, 0, 0) != 3)
			continue;
		_m = 4; goto P999; /* 0 */
	case 33: // STATE 2 - /home/dougct/Spin/Examples/leader_trace.pml:18 - [q[0]?two,_] (0:0:1 - 1)
		reached[0][2] = 1;
		if ((II == -EVENT_TRACE && _tp != 'r') || _qid+1 != now.q[0] \
		|| qrecv(now.q[0], 0, 0, 0) != 2)
			continue;
		_m = 4; goto P999; /* 0 */
	case 34: // STATE 7 - /home/dougct/Spin/Examples/leader_trace.pml:21 - [q[0]?two,_] (0:0:1 - 1)
		reached[0][7] = 1;
		if ((II == -EVENT_TRACE && _tp != 'r') || _qid+1 != now.q[0] \
		|| qrecv(now.q[0], 0, 0, 0) != 2)
			continue;
		_m = 4; goto P999; /* 0 */
	case 35: // STATE 8 - /home/dougct/Spin/Examples/leader_trace.pml:22 - [q[0]?winner,_] (0:0:1 - 1)
		reached[0][8] = 1;
		if ((II == -EVENT_TRACE && _tp != 'r') || _qid+1 != now.q[0] \
		|| qrecv(now.q[0], 0, 0, 0) != 1)
			continue;
		_m = 4; goto P999; /* 0 */
	case 36: // STATE 13 - /home/dougct/Spin/Examples/leader_trace.pml:24 - [-end-] (0:0:0 - 3)
		reached[0][13] = 1;
		return 0;
		_m = 3; goto P999; /* 0 */
	case  _T5:	/* np_ */
		if (!((!(trpt->o_pm&4) && !(trpt->tau&128))))
			continue;
		/* else fall through */
	case  _T2:	/* true */
		_m = 3; goto P999;
#undef rand
	}

