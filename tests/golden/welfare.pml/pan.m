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

		 /* PROC cr */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/welfare.pml:20 - [a[0] = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = now.a[0];
		now.a[0] = 1;
#ifdef VAR_RANGES
		logval("a[0]", now.a[0]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/welfare.pml:20 - [a[1] = 3] (0:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		(trpt+1)->bup.oval = now.a[1];
		now.a[1] = 3;
#ifdef VAR_RANGES
		logval("a[1]", now.a[1]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/welfare.pml:20 - [a[2] = 4] (0:0:1 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		(trpt+1)->bup.oval = now.a[2];
		now.a[2] = 4;
#ifdef VAR_RANGES
		logval("a[2]", now.a[2]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/welfare.pml:20 - [a[3] = 13] (0:0:1 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		(trpt+1)->bup.oval = now.a[3];
		now.a[3] = 13;
#ifdef VAR_RANGES
		logval("a[3]", now.a[3]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/welfare.pml:20 - [a[4] = 18] (0:0:1 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.oval = now.a[4];
		now.a[4] = 18;
#ifdef VAR_RANGES
		logval("a[4]", now.a[4]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 6 - /home/dougct/Spin/Examples/welfare.pml:21 - [b[0] = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.oval = now.b[0];
		now.b[0] = 1;
#ifdef VAR_RANGES
		logval("b[0]", now.b[0]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 7 - /home/dougct/Spin/Examples/welfare.pml:21 - [b[1] = 4] (0:0:1 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		(trpt+1)->bup.oval = now.b[1];
		now.b[1] = 4;
#ifdef VAR_RANGES
		logval("b[1]", now.b[1]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 8 - /home/dougct/Spin/Examples/welfare.pml:21 - [b[2] = 18] (0:0:1 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		(trpt+1)->bup.oval = now.b[2];
		now.b[2] = 18;
#ifdef VAR_RANGES
		logval("b[2]", now.b[2]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 9 - /home/dougct/Spin/Examples/welfare.pml:21 - [b[3] = 20] (0:0:1 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		(trpt+1)->bup.oval = now.b[3];
		now.b[3] = 20;
#ifdef VAR_RANGES
		logval("b[3]", now.b[3]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 10 - /home/dougct/Spin/Examples/welfare.pml:21 - [b[4] = 25] (0:0:1 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		(trpt+1)->bup.oval = now.b[4];
		now.b[4] = 25;
#ifdef VAR_RANGES
		logval("b[4]", now.b[4]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 11 - /home/dougct/Spin/Examples/welfare.pml:22 - [c[0] = 5] (0:0:1 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		(trpt+1)->bup.oval = now.c[0];
		now.c[0] = 5;
#ifdef VAR_RANGES
		logval("c[0]", now.c[0]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 12 - /home/dougct/Spin/Examples/welfare.pml:22 - [c[1] = 8] (0:0:1 - 1)
		IfNotBlocked
		reached[0][12] = 1;
		(trpt+1)->bup.oval = now.c[1];
		now.c[1] = 8;
#ifdef VAR_RANGES
		logval("c[1]", now.c[1]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 13 - /home/dougct/Spin/Examples/welfare.pml:22 - [c[2] = 12] (0:0:1 - 1)
		IfNotBlocked
		reached[0][13] = 1;
		(trpt+1)->bup.oval = now.c[2];
		now.c[2] = 12;
#ifdef VAR_RANGES
		logval("c[2]", now.c[2]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 14 - /home/dougct/Spin/Examples/welfare.pml:22 - [c[3] = 18] (0:0:1 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		(trpt+1)->bup.oval = now.c[3];
		now.c[3] = 18;
#ifdef VAR_RANGES
		logval("c[3]", now.c[3]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 15 - /home/dougct/Spin/Examples/welfare.pml:22 - [c[4] = 24] (0:0:1 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		(trpt+1)->bup.oval = now.c[4];
		now.c[4] = 24;
#ifdef VAR_RANGES
		logval("c[4]", now.c[4]);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 16 - /home/dougct/Spin/Examples/welfare.pml:25 - [((a[i]<b[j]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		if (!((now.a[ Index(((int)((P0 *)_this)->i), 5) ]<now.b[ Index(((int)((P0 *)_this)->j), 5) ])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 17 - /home/dougct/Spin/Examples/welfare.pml:25 - [i = (i+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][17] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->i);
		((P0 *)_this)->i = (((int)((P0 *)_this)->i)+1);
#ifdef VAR_RANGES
		logval("cr:i", ((int)((P0 *)_this)->i));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 18 - /home/dougct/Spin/Examples/welfare.pml:26 - [((b[j]<c[k]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][18] = 1;
		if (!((now.b[ Index(((int)((P0 *)_this)->j), 5) ]<now.c[ Index(((int)((P0 *)_this)->k), 5) ])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 21: // STATE 19 - /home/dougct/Spin/Examples/welfare.pml:26 - [j = (j+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][19] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->j);
		((P0 *)_this)->j = (((int)((P0 *)_this)->j)+1);
#ifdef VAR_RANGES
		logval("cr:j", ((int)((P0 *)_this)->j));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 22: // STATE 20 - /home/dougct/Spin/Examples/welfare.pml:27 - [((c[k]<a[i]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][20] = 1;
		if (!((now.c[ Index(((int)((P0 *)_this)->k), 5) ]<now.a[ Index(((int)((P0 *)_this)->i), 5) ])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 23: // STATE 21 - /home/dougct/Spin/Examples/welfare.pml:27 - [k = (k+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][21] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->k);
		((P0 *)_this)->k = (((int)((P0 *)_this)->k)+1);
#ifdef VAR_RANGES
		logval("cr:k", ((int)((P0 *)_this)->k));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 24: // STATE 27 - /home/dougct/Spin/Examples/welfare.pml:30 - [assert(((a[i]==b[j])&&(b[j]==c[k])))] (0:0:0 - 3)
		IfNotBlocked
		reached[0][27] = 1;
		spin_assert(((now.a[ Index(((int)((P0 *)_this)->i), 5) ]==now.b[ Index(((int)((P0 *)_this)->j), 5) ])&&(now.b[ Index(((int)((P0 *)_this)->j), 5) ]==now.c[ Index(((int)((P0 *)_this)->k), 5) ])), "((a[i]==b[j])&&(b[j]==c[k]))", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 25: // STATE 28 - /home/dougct/Spin/Examples/welfare.pml:31 - [assert((((i<5)&&(j<5))&&(k<5)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][28] = 1;
		spin_assert((((((int)((P0 *)_this)->i)<5)&&(((int)((P0 *)_this)->j)<5))&&(((int)((P0 *)_this)->k)<5)), "(((i<5)&&(j<5))&&(k<5))", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 26: // STATE 29 - /home/dougct/Spin/Examples/welfare.pml:32 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][29] = 1;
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

