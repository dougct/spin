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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/for_example.pml:12 - [foo.b = 1] (0:4:3 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.i = 12(4, 2, 4) */
		reached[0][2] = 1;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->foo.i;
		((P0 *)_this)->foo.i = 12;
#ifdef VAR_RANGES
		logval(":init::foo.i", ((P0 *)_this)->foo.i);
#endif
		;
		/* merge: foo.c = x(4, 3, 4) */
		reached[0][3] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->x;
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 2 */
	case 4: // STATE 4 - /home/dougct/Spin/Examples/for_example.pml:15 - [x!foo.b,foo.i,foo.c] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (q_full(((P0 *)_this)->x))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->x);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->foo.b)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.i); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.c); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->x, 0, ((int)((P0 *)_this)->foo.b), ((P0 *)_this)->foo.i, ((P0 *)_this)->foo.c, 3);
		_m = 2; goto P999; /* 0 */
	case 5: // STATE 5 - /home/dougct/Spin/Examples/for_example.pml:17 - [foo.b = 0] (0:8:3 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 0;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.i = 10(8, 6, 8) */
		reached[0][6] = 1;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->foo.i;
		((P0 *)_this)->foo.i = 10;
#ifdef VAR_RANGES
		logval(":init::foo.i", ((P0 *)_this)->foo.i);
#endif
		;
		/* merge: foo.c = 0(8, 7, 8) */
		reached[0][7] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = 0;
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 2 */
	case 6: // STATE 8 - /home/dougct/Spin/Examples/for_example.pml:20 - [x!foo.b,foo.i,foo.c] (0:0:0 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		if (q_full(((P0 *)_this)->x))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->x);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->foo.b)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.i); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.c); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->x, 0, ((int)((P0 *)_this)->foo.b), ((P0 *)_this)->foo.i, ((P0 *)_this)->foo.c, 3);
		_m = 2; goto P999; /* 0 */
	case 7: // STATE 9 - /home/dougct/Spin/Examples/for_example.pml:20 - [x!foo.b,foo.i,foo.c] (0:0:0 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		if (q_full(((P0 *)_this)->x))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->x);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->foo.b)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.i); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.c); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->x, 0, ((int)((P0 *)_this)->foo.b), ((P0 *)_this)->foo.i, ((P0 *)_this)->foo.c, 3);
		_m = 2; goto P999; /* 0 */
	case 8: // STATE 10 - /home/dougct/Spin/Examples/for_example.pml:22 - [i = 1] (0:20:2 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 1;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: f0r_t3mp_2_ = 0(20, 11, 20) */
		reached[0][11] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->_f0r_t3mp_2_);
		((P0 *)_this)->_f0r_t3mp_2_ = 0;
#ifdef VAR_RANGES
		logval(":init::f0r_t3mp_2_", ((int)((P0 *)_this)->_f0r_t3mp_2_));
#endif
		;
		/* merge: .(goto)(0, 21, 20) */
		reached[0][21] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 9: // STATE 12 - /home/dougct/Spin/Examples/for_example.pml:23 - [((f0r_t3mp_2_<len(x)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][12] = 1;
		if (!((((int)((P0 *)_this)->_f0r_t3mp_2_)<q_len(((P0 *)_this)->x))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 13 - /home/dougct/Spin/Examples/for_example.pml:23 - [x?foo.b,foo.i,foo.c] (0:0:3 - 1)
		reached[0][13] = 1;
		if (q_len(((P0 *)_this)->x) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->foo.b);
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->foo.i;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.c;
		;
		((P0 *)_this)->foo.b = qrecv(((P0 *)_this)->x, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		((P0 *)_this)->foo.i = qrecv(((P0 *)_this)->x, XX-1, 1, 0);
#ifdef VAR_RANGES
		logval(":init::foo.i", ((P0 *)_this)->foo.i);
#endif
		;
		((P0 *)_this)->foo.c = qrecv(((P0 *)_this)->x, XX-1, 2, 1);
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->x);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->foo.b)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->foo.i); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->foo.c); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 11: // STATE 14 - /home/dougct/Spin/Examples/for_example.pml:23 - [x!foo.b,foo.i,foo.c] (0:0:0 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		if (q_full(((P0 *)_this)->x))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->x);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->foo.b)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.i); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.c); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->x, 0, ((int)((P0 *)_this)->foo.b), ((P0 *)_this)->foo.i, ((P0 *)_this)->foo.c, 3);
		_m = 2; goto P999; /* 0 */
	case 12: // STATE 15 - /home/dougct/Spin/Examples/for_example.pml:24 - [printf('%d: %d %d %d (len(x)=%d)\\n',i,foo.b,foo.i,foo.c,len(x))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		Printf("%d: %d %d %d (len(x)=%d)\n", ((P0 *)_this)->i, ((int)((P0 *)_this)->foo.b), ((P0 *)_this)->foo.i, ((P0 *)_this)->foo.c, q_len(((P0 *)_this)->x));
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 16 - /home/dougct/Spin/Examples/for_example.pml:26 - [i = (i+1)] (0:20:2 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = (((P0 *)_this)->i+1);
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: f0r_t3mp_2_ = (f0r_t3mp_2_+1)(20, 17, 20) */
		reached[0][17] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->_f0r_t3mp_2_);
		((P0 *)_this)->_f0r_t3mp_2_ = (((int)((P0 *)_this)->_f0r_t3mp_2_)+1);
#ifdef VAR_RANGES
		logval(":init::f0r_t3mp_2_", ((int)((P0 *)_this)->_f0r_t3mp_2_));
#endif
		;
		/* merge: .(goto)(0, 21, 20) */
		reached[0][21] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 14: // STATE 23 - /home/dougct/Spin/Examples/for_example.pml:28 - [-end-] (0:0:0 - 3)
		IfNotBlocked
		reached[0][23] = 1;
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

