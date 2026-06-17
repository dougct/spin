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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/test_mtype.pml:42 - [(run recipient(two,two))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!(addproc(II, 1, 0, 2, 2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/test_mtype.pml:47 - [numbers = one] (0:9:3 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P1 *)_this)->numbers;
		((P1 *)_this)->numbers = 3;
#ifdef VAR_RANGES
		logval(":init::numbers", ((P1 *)_this)->numbers);
#endif
		;
		/* merge: snack = two(9, 3, 9) */
		reached[1][3] = 1;
		(trpt+1)->bup.ovals[1] = ((P1 *)_this)->snack;
		((P1 *)_this)->snack = 2;
#ifdef VAR_RANGES
		logval(":init::snack", ((P1 *)_this)->snack);
#endif
		;
		/* merge: package = three(9, 4, 9) */
		reached[1][4] = 1;
		(trpt+1)->bup.ovals[2] = ((P1 *)_this)->package;
		((P1 *)_this)->package = 1;
#ifdef VAR_RANGES
		logval(":init::package", ((P1 *)_this)->package);
#endif
		;
		/* merge: printm(numbers, "_unnamed_")(9, 5, 9) */
		reached[1][5] = 1;
		/* YY */ printm(((P1 *)_this)->numbers, "_unnamed_");
		/* merge: printm(snack, "fruit")(9, 6, 9) */
		reached[1][6] = 1;
		/* YY */ printm(((P1 *)_this)->snack, "fruit");
		/* merge: printm(package, "sizes")(9, 7, 9) */
		reached[1][7] = 1;
		/* YY */ printm(((P1 *)_this)->package, "sizes");
		/* merge: printf('\\n')(9, 8, 9) */
		reached[1][8] = 1;
		Printf("\n");
		_m = 3; goto P999; /* 6 */
	case 5: // STATE 9 - /home/dougct/Spin/Examples/test_mtype.pml:57 - [q!numbers,snack,three,9] (0:0:0 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		if (q_len(now.q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", now.q);
		sprintf(simtmp, "%d", ((P1 *)_this)->numbers); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P1 *)_this)->snack); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", 9); strcat(simvals, simtmp);		}
#endif
		
		qsend(now.q, 0, ((P1 *)_this)->numbers, ((P1 *)_this)->snack, 1, 9, 4);
		{ boq = now.q; };
		_m = 2; goto P999; /* 0 */
	case 6: // STATE 10 - /home/dougct/Spin/Examples/test_mtype.pml:60 - [assert(0)] (0:0:0 - 1)
		IfNotBlocked
		reached[1][10] = 1;
		spin_assert(0, "0", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 11 - /home/dougct/Spin/Examples/test_mtype.pml:61 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][11] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC recipient */
	case 8: // STATE 1 - /home/dougct/Spin/Examples/test_mtype.pml:15 - [printf('z: ')] (0:8:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		Printf("z: ");
		/* merge: printm(z, "fruit")(8, 2, 8) */
		reached[0][2] = 1;
		/* YY */ printm(((P0 *)_this)->z, "fruit");
		/* merge: printf('\\n')(8, 3, 8) */
		reached[0][3] = 1;
		Printf("\n");
		/* merge: printf('y: ')(8, 4, 8) */
		reached[0][4] = 1;
		Printf("y: ");
		/* merge: printm(y, 0)(8, 5, 8) */
		reached[0][5] = 1;
		/* YY */ printm(((P0 *)_this)->y, 0);
		/* merge: printf('\\n')(8, 6, 8) */
		reached[0][6] = 1;
		Printf("\n");
		_m = 3; goto P999; /* 5 */
	case 9: // STATE 8 - /home/dougct/Spin/Examples/test_mtype.pml:19 - [q?a,b,c,_] (0:0:4 - 1)
		reached[0][8] = 1;
		if (boq != now.q) continue;
		if (q_len(now.q) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->a;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->b;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->c;
		(trpt+1)->bup.ovals[3] = qrecv(now.q, XX-1, 3, 0);
		;
		((P0 *)_this)->a = qrecv(now.q, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("recipient:a", ((P0 *)_this)->a);
#endif
		;
		((P0 *)_this)->b = qrecv(now.q, XX-1, 1, 0);
#ifdef VAR_RANGES
		logval("recipient:b", ((P0 *)_this)->b);
#endif
		;
		((P0 *)_this)->c = qrecv(now.q, XX-1, 2, 0);
#ifdef VAR_RANGES
		logval("recipient:c", ((P0 *)_this)->c);
#endif
		;
		qrecv(now.q, XX-1, 3, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.q);
			sprintf(simtmp, "%d", ((P0 *)_this)->a); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->b); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->c); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.q))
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
	case 10: // STATE 9 - /home/dougct/Spin/Examples/test_mtype.pml:22 - [printm(a, 0)] (0:14:0 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		/* YY */ printm(((P0 *)_this)->a, 0);
		/* merge: printm(b, "fruit")(14, 10, 14) */
		reached[0][10] = 1;
		/* YY */ printm(((P0 *)_this)->b, "fruit");
		/* merge: printm(c, "sizes")(14, 11, 14) */
		reached[0][11] = 1;
		/* YY */ printm(((P0 *)_this)->c, "sizes");
		/* merge: printf('\\n')(14, 12, 14) */
		reached[0][12] = 1;
		Printf("\n");
		_m = 3; goto P999; /* 3 */
	case 11: // STATE 14 - /home/dougct/Spin/Examples/test_mtype.pml:27 - [q?c,a,b,_] (0:0:4 - 1)
		reached[0][14] = 1;
		if (boq != now.q) continue;
		if (q_len(now.q) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->c;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->a;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->b;
		(trpt+1)->bup.ovals[3] = qrecv(now.q, XX-1, 3, 0);
		;
		((P0 *)_this)->c = qrecv(now.q, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("recipient:c", ((P0 *)_this)->c);
#endif
		;
		((P0 *)_this)->a = qrecv(now.q, XX-1, 1, 0);
#ifdef VAR_RANGES
		logval("recipient:a", ((P0 *)_this)->a);
#endif
		;
		((P0 *)_this)->b = qrecv(now.q, XX-1, 2, 0);
#ifdef VAR_RANGES
		logval("recipient:b", ((P0 *)_this)->b);
#endif
		;
		qrecv(now.q, XX-1, 3, 1);
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.q);
			sprintf(simtmp, "%d", ((P0 *)_this)->c); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->a); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->b); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)_)); strcat(simvals, simtmp);
		}
#endif
		if (q_zero(now.q))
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
	case 12: // STATE 15 - /home/dougct/Spin/Examples/test_mtype.pml:30 - [printm(a, 0)] (0:20:0 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		/* YY */ printm(((P0 *)_this)->a, 0);
		/* merge: printm(b, "fruit")(20, 16, 20) */
		reached[0][16] = 1;
		/* YY */ printm(((P0 *)_this)->b, "fruit");
		/* merge: printm(c, "sizes")(20, 17, 20) */
		reached[0][17] = 1;
		/* YY */ printm(((P0 *)_this)->c, "sizes");
		/* merge: printf('\\n')(20, 18, 20) */
		reached[0][18] = 1;
		Printf("\n");
		_m = 3; goto P999; /* 3 */
	case 13: // STATE 20 - /home/dougct/Spin/Examples/test_mtype.pml:35 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][20] = 1;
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

