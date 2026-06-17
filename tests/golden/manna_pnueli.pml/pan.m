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

		 /* PROC client */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/manna_pnueli.pml:19 - [assert((_pid>0))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		spin_assert((((int)((P1 *)_this)->_pid)>0), "(_pid>0)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/manna_pnueli.pml:21 - [((respond!=_pid))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!((((int)now.respond)!=((int)((P1 *)_this)->_pid))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/manna_pnueli.pml:22 - [request = _pid] (0:0:1 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		(trpt+1)->bup.oval = ((int)now.request);
		now.request = ((int)((P1 *)_this)->_pid);
#ifdef VAR_RANGES
		logval("request", ((int)now.request));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 5 - /home/dougct/Spin/Examples/manna_pnueli.pml:24 - [cnt = (cnt+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		(trpt+1)->bup.oval = ((int)now.cnt);
		now.cnt = (((int)now.cnt)+1);
#ifdef VAR_RANGES
		logval("cnt", ((int)now.cnt));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 6 - /home/dougct/Spin/Examples/manna_pnueli.pml:25 - [assert((cnt==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][6] = 1;
		spin_assert((((int)now.cnt)==1), "(cnt==1)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 7 - /home/dougct/Spin/Examples/manna_pnueli.pml:26 - [cnt = (cnt-1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][7] = 1;
		(trpt+1)->bup.oval = ((int)now.cnt);
		now.cnt = (((int)now.cnt)-1);
#ifdef VAR_RANGES
		logval("cnt", ((int)now.cnt));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 8 - /home/dougct/Spin/Examples/manna_pnueli.pml:27 - [respond = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[1][8] = 1;
		(trpt+1)->bup.oval = ((int)now.respond);
		now.respond = 0;
#ifdef VAR_RANGES
		logval("respond", ((int)now.respond));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 12 - /home/dougct/Spin/Examples/manna_pnueli.pml:29 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][12] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC server */
	case 11: // STATE 1 - /home/dougct/Spin/Examples/manna_pnueli.pml:10 - [((request!=0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((((int)now.request)!=0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 2 - /home/dougct/Spin/Examples/manna_pnueli.pml:11 - [respond = request] (0:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		(trpt+1)->bup.oval = ((int)now.respond);
		now.respond = ((int)now.request);
#ifdef VAR_RANGES
		logval("respond", ((int)now.respond));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 3 - /home/dougct/Spin/Examples/manna_pnueli.pml:12 - [((respond==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (!((((int)now.respond)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 4 - /home/dougct/Spin/Examples/manna_pnueli.pml:13 - [request = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		(trpt+1)->bup.oval = ((int)now.request);
		now.request = 0;
#ifdef VAR_RANGES
		logval("request", ((int)now.request));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 8 - /home/dougct/Spin/Examples/manna_pnueli.pml:15 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][8] = 1;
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

