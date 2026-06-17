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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/hajek.pml:65 - [(run station(q0,q1))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!(addproc(II, 1, 0, now.q0, now.q1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/hajek.pml:66 - [(run station(q1,q0))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		if (!(addproc(II, 1, 0, now.q1, now.q0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 4 - /home/dougct/Spin/Examples/hajek.pml:68 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC station */
	case 6: // STATE 1 - /home/dougct/Spin/Examples/hajek.pml:17 - [(empty(inp))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((q_len(((P0 *)_this)->inp)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 2 - /home/dougct/Spin/Examples/hajek.pml:18 - [(1)] (28:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!(1))
			continue;
		/* merge: c = 1(0, 3, 28) */
		reached[0][3] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->c);
		((P0 *)_this)->c = 1;
#ifdef VAR_RANGES
		logval("station:c", ((int)((P0 *)_this)->c));
#endif
		;
		/* merge: goto pr(0, 4, 28) */
		reached[0][4] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 8: // STATE 5 - /home/dougct/Spin/Examples/hajek.pml:21 - [inp?v,din] (0:0:2 - 1)
		reached[0][5] = 1;
		if (q_len(((P0 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->v);
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->din);
		;
		((P0 *)_this)->v = qrecv(((P0 *)_this)->inp, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("station:v", ((int)((P0 *)_this)->v));
#endif
		;
		((P0 *)_this)->din = qrecv(((P0 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("station:din", ((int)((P0 *)_this)->din));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->inp);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->v)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->din)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 9: // STATE 6 - /home/dougct/Spin/Examples/hajek.pml:23 - [c = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->c);
		((P0 *)_this)->c = 0;
#ifdef VAR_RANGES
		logval("station:c", ((int)((P0 *)_this)->c));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 7 - /home/dougct/Spin/Examples/hajek.pml:24 - [c = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->c);
		((P0 *)_this)->c = 1;
#ifdef VAR_RANGES
		logval("station:c", ((int)((P0 *)_this)->c));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 10 - /home/dougct/Spin/Examples/hajek.pml:27 - [((c==0))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		if (!((((int)((P0 *)_this)->c)==0)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: c */  (trpt+1)->bup.oval = ((P0 *)_this)->c;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->c = 0;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 11 - /home/dougct/Spin/Examples/hajek.pml:29 - [(((!(everaccepted)&&v)||(v!=phased)))] (24:0:1 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		if (!((( !(((int)((P0 *)_this)->everaccepted))&&((int)((P0 *)_this)->v))||(((int)((P0 *)_this)->v)!=((int)((P0 *)_this)->phased)))))
			continue;
		/* merge: gotack = 1(0, 12, 24) */
		reached[0][12] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->gotack);
		((P0 *)_this)->gotack = 1;
#ifdef VAR_RANGES
		logval("station:gotack", ((int)((P0 *)_this)->gotack));
#endif
		;
		/* merge: .(goto)(0, 15, 24) */
		reached[0][15] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 13: // STATE 16 - /home/dougct/Spin/Examples/hajek.pml:34 - [(((v!=phased)||!(everaccepted)))] (0:0:2 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		if (!(((((int)((P0 *)_this)->v)!=((int)((P0 *)_this)->phased))|| !(((int)((P0 *)_this)->everaccepted)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: phased */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->phased;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->phased = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 1: everaccepted */  (trpt+1)->bup.ovals[1] = ((P0 *)_this)->everaccepted;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->everaccepted = 0;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 17 - /home/dougct/Spin/Examples/hajek.pml:35 - [(1)] (39:0:4 - 1)
		IfNotBlocked
		reached[0][17] = 1;
		if (!(1))
			continue;
		/* merge: assert((din==((prev_din+1)%8)))(39, 18, 39) */
		reached[0][18] = 1;
		spin_assert((((int)((P0 *)_this)->din)==((((int)((P0 *)_this)->prev_din)+1)%8)), "(din==((prev_din+1)%8))", II, tt, t);
		/* merge: prev_din = din(39, 19, 39) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->prev_din);
		((P0 *)_this)->prev_din = ((int)((P0 *)_this)->din);
#ifdef VAR_RANGES
		logval("station:prev_din", ((int)((P0 *)_this)->prev_din));
#endif
		;
		/* merge: everaccepted = 1(39, 20, 39) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->everaccepted);
		((P0 *)_this)->everaccepted = 1;
#ifdef VAR_RANGES
		logval("station:everaccepted", ((int)((P0 *)_this)->everaccepted));
#endif
		;
		/* merge: phased = v(39, 21, 39) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P0 *)_this)->phased);
		((P0 *)_this)->phased = ((int)((P0 *)_this)->v);
#ifdef VAR_RANGES
		logval("station:phased", ((int)((P0 *)_this)->phased));
#endif
		;
		/* merge: phase = (1-phase)(39, 22, 39) */
		reached[0][22] = 1;
		(trpt+1)->bup.ovals[3] = ((int)((P0 *)_this)->phase);
		((P0 *)_this)->phase = (1-((int)((P0 *)_this)->phase));
#ifdef VAR_RANGES
		logval("station:phase", ((int)((P0 *)_this)->phase));
#endif
		;
		/* merge: .(goto)(0, 25, 39) */
		reached[0][25] = 1;
		;
		/* merge: .(goto)(0, 29, 39) */
		reached[0][29] = 1;
		;
		_m = 3; goto P999; /* 7 */
	case 15: // STATE 26 - /home/dougct/Spin/Examples/hajek.pml:44 - [((c!=0))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][26] = 1;
		if (!((((int)((P0 *)_this)->c)!=0)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: c */  (trpt+1)->bup.oval = ((P0 *)_this)->c;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->c = 0;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 30 - /home/dougct/Spin/Examples/hajek.pml:48 - [(gotack)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][30] = 1;
		if (!(((int)((P0 *)_this)->gotack)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: gotack */  (trpt+1)->bup.oval = ((P0 *)_this)->gotack;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->gotack = 0;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 31 - /home/dougct/Spin/Examples/hajek.pml:50 - [(everfetched)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][31] = 1;
		if (!(((int)((P0 *)_this)->everfetched)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: everfetched */  (trpt+1)->bup.oval = ((P0 *)_this)->everfetched;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->everfetched = 0;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 32 - /home/dougct/Spin/Examples/hajek.pml:51 - [(1)] (41:0:2 - 1)
		IfNotBlocked
		reached[0][32] = 1;
		if (!(1))
			continue;
		/* merge: dout = ((dout+1)%8)(41, 33, 41) */
		reached[0][33] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->dout);
		((P0 *)_this)->dout = ((((int)((P0 *)_this)->dout)+1)%8);
#ifdef VAR_RANGES
		logval("station:dout", ((int)((P0 *)_this)->dout));
#endif
		;
		/* merge: .(goto)(41, 36, 41) */
		reached[0][36] = 1;
		;
		/* merge: everfetched = 1(41, 37, 41) */
		reached[0][37] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->everfetched);
		((P0 *)_this)->everfetched = 1;
#ifdef VAR_RANGES
		logval("station:everfetched", ((int)((P0 *)_this)->everfetched));
#endif
		;
		/* merge: .(goto)(0, 40, 41) */
		reached[0][40] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 19: // STATE 37 - /home/dougct/Spin/Examples/hajek.pml:55 - [everfetched = 1] (0:41:1 - 3)
		IfNotBlocked
		reached[0][37] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->everfetched);
		((P0 *)_this)->everfetched = 1;
#ifdef VAR_RANGES
		logval("station:everfetched", ((int)((P0 *)_this)->everfetched));
#endif
		;
		/* merge: .(goto)(0, 40, 41) */
		reached[0][40] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 20: // STATE 41 - /home/dougct/Spin/Examples/hajek.pml:58 - [out!phase,dout] (0:0:0 - 3)
		IfNotBlocked
		reached[0][41] = 1;
		if (q_full(((P0 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->out);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->phase)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->dout)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->out, 0, ((int)((P0 *)_this)->phase), ((int)((P0 *)_this)->dout), 2);
		_m = 2; goto P999; /* 0 */
	case 21: // STATE 42 - /home/dougct/Spin/Examples/hajek.pml:59 - [gotack = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][42] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->gotack);
		((P0 *)_this)->gotack = 0;
#ifdef VAR_RANGES
		logval("station:gotack", ((int)((P0 *)_this)->gotack));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 22: // STATE 46 - /home/dougct/Spin/Examples/hajek.pml:61 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][46] = 1;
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

