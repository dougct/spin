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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/wordcount.pml:14 - [STDIN?c] (0:0:1 - 1)
		reached[0][1] = 1;
		if (q_len(now.STDIN) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = now.c;
		;
		now.c = qrecv(now.STDIN, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("c", now.c);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", now.STDIN);
			sprintf(simtmp, "%d", now.c); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/wordcount.pml:16 - [((c==-(1)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!((now.c== -(1))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 4 - /home/dougct/Spin/Examples/wordcount.pml:17 - [((c==10))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!((now.c==10)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 5 - /home/dougct/Spin/Examples/wordcount.pml:17 - [nc = (nc+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.oval = now.nc;
		now.nc = (now.nc+1);
#ifdef VAR_RANGES
		logval("nc", now.nc);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 6 - /home/dougct/Spin/Examples/wordcount.pml:17 - [nl = (nl+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.oval = now.nl;
		now.nl = (now.nl+1);
#ifdef VAR_RANGES
		logval("nl", now.nl);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 8 - /home/dougct/Spin/Examples/wordcount.pml:18 - [nc = (nc+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		(trpt+1)->bup.oval = now.nc;
		now.nc = (now.nc+1);
#ifdef VAR_RANGES
		logval("nc", now.nc);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 11 - /home/dougct/Spin/Examples/wordcount.pml:21 - [((((c==32)||(c==9))||(c==10)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		if (!((((now.c==32)||(now.c==9))||(now.c==10))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 12 - /home/dougct/Spin/Examples/wordcount.pml:22 - [inword = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][12] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->inword);
		((P0 *)_this)->inword = 0;
#ifdef VAR_RANGES
		logval(":init::inword", ((int)((P0 *)_this)->inword));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 14 - /home/dougct/Spin/Examples/wordcount.pml:25 - [(!(inword))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		if (!( !(((int)((P0 *)_this)->inword))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: inword */  (trpt+1)->bup.oval = ((P0 *)_this)->inword;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->inword = 0;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 15 - /home/dougct/Spin/Examples/wordcount.pml:26 - [nw = (nw+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		(trpt+1)->bup.oval = nw;
		nw = (nw+1);
#ifdef VAR_RANGES
		logval("nw", nw);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 16 - /home/dougct/Spin/Examples/wordcount.pml:26 - [inword = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->inword);
		((P0 *)_this)->inword = 1;
#ifdef VAR_RANGES
		logval(":init::inword", ((int)((P0 *)_this)->inword));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 25 - /home/dougct/Spin/Examples/wordcount.pml:31 - [assert((nc>=nl))] (0:0:0 - 3)
		IfNotBlocked
		reached[0][25] = 1;
		spin_assert((now.nc>=now.nl), "(nc>=nl)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 26 - /home/dougct/Spin/Examples/wordcount.pml:32 - [printf('%d\\t%d\\t%d\\n',nl,nw,nc)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][26] = 1;
		Printf("%d\t%d\t%d\n", now.nl, nw, now.nc);
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 27 - /home/dougct/Spin/Examples/wordcount.pml:33 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][27] = 1;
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

