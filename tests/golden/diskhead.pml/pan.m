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

		 /* CLAIM p */
	case 3: // STATE 1 - _spin_nvr.tmp:3 - [(!(!(client_busy[1])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported1 = 0;
			if (verbose && !reported1)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported1 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported1 = 0;
			if (verbose && !reported1)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported1 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[1][1] = 1;
		if (!( !( !(((int)now.client_busy[1])))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 8 - _spin_nvr.tmp:8 - [(!(!(client_busy[1])))] (0:0:0 - 1)
		
#if defined(VERI) && !defined(NP)
#if NCLAIMS>1
		{	static int reported8 = 0;
			if (verbose && !reported8)
			{	int nn = (int) ((Pclaim *)pptr(0))->_n;
				printf("depth %ld: Claim %s (%d), state %d (line %d)\n",
					depth, procname[spin_c_typ[nn]], nn, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported8 = 1;
				fflush(stdout);
		}	}
#else
		{	static int reported8 = 0;
			if (verbose && !reported8)
			{	printf("depth %d: Claim, state %d (line %d)\n",
					(int) depth, (int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);
				reported8 = 1;
				fflush(stdout);
		}	}
#endif
#endif
		reached[1][8] = 1;
		if (!( !( !(((int)now.client_busy[1])))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 13 - _spin_nvr.tmp:10 - [-end-] (0:0:0 - 1)
		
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
		reached[1][13] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC disk_sched */
	case 6: // STATE 1 - /home/dougct/Spin/Examples/LTL/diskhead.pml:38 - [(!(client_busy[0]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!( !(((int)now.client_busy[0]))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 2 - /home/dougct/Spin/Examples/LTL/diskhead.pml:15 - [client_busy[0] = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		(trpt+1)->bup.oval = ((int)now.client_busy[0]);
		now.client_busy[0] = 1;
#ifdef VAR_RANGES
		logval("client_busy[0]", ((int)now.client_busy[0]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 3 - /home/dougct/Spin/Examples/LTL/diskhead.pml:16 - [curproc = (0+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->curproc);
		((P0 *)_this)->curproc = (0+1);
#ifdef VAR_RANGES
		logval("disk_sched:curproc", ((int)((P0 *)_this)->curproc));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 4 - /home/dougct/Spin/Examples/LTL/diskhead.pml:18 - [(!(disk_busy))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!( !(((int)((P0 *)_this)->disk_busy))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: disk_busy */  (trpt+1)->bup.oval = ((P0 *)_this)->disk_busy;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->disk_busy = 0;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 5 - /home/dougct/Spin/Examples/LTL/diskhead.pml:8 - [disk_busy = curproc] (0:0:1 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->disk_busy);
		((P0 *)_this)->disk_busy = ((int)((P0 *)_this)->curproc);
#ifdef VAR_RANGES
		logval("disk_sched:disk_busy", ((int)((P0 *)_this)->disk_busy));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 6 - /home/dougct/Spin/Examples/LTL/diskhead.pml:9 - [assert((Interrupt_set==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		spin_assert((((int)now.Interrupt_set)==0), "(Interrupt_set==0)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 7 - /home/dougct/Spin/Examples/LTL/diskhead.pml:10 - [Interrupt_set = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		(trpt+1)->bup.oval = ((int)now.Interrupt_set);
		now.Interrupt_set = 1;
#ifdef VAR_RANGES
		logval("Interrupt_set", ((int)now.Interrupt_set));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 10 - /home/dougct/Spin/Examples/LTL/diskhead.pml:19 - [req_q!curproc] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		if (q_full(((P0 *)_this)->req_q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->req_q);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->curproc)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->req_q, 0, ((int)((P0 *)_this)->curproc), 1);
		_m = 2; goto P999; /* 0 */
	case 14: // STATE 14 - /home/dougct/Spin/Examples/LTL/diskhead.pml:39 - [(!(client_busy[1]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		if (!( !(((int)now.client_busy[1]))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 15 - /home/dougct/Spin/Examples/LTL/diskhead.pml:15 - [client_busy[1] = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		(trpt+1)->bup.oval = ((int)now.client_busy[1]);
		now.client_busy[1] = 1;
#ifdef VAR_RANGES
		logval("client_busy[1]", ((int)now.client_busy[1]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 16 - /home/dougct/Spin/Examples/LTL/diskhead.pml:16 - [curproc = (1+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->curproc);
		((P0 *)_this)->curproc = (1+1);
#ifdef VAR_RANGES
		logval("disk_sched:curproc", ((int)((P0 *)_this)->curproc));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 17 - /home/dougct/Spin/Examples/LTL/diskhead.pml:18 - [(!(disk_busy))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][17] = 1;
		if (!( !(((int)((P0 *)_this)->disk_busy))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: disk_busy */  (trpt+1)->bup.oval = ((P0 *)_this)->disk_busy;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->disk_busy = 0;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 18 - /home/dougct/Spin/Examples/LTL/diskhead.pml:8 - [disk_busy = curproc] (0:0:1 - 1)
		IfNotBlocked
		reached[0][18] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->disk_busy);
		((P0 *)_this)->disk_busy = ((int)((P0 *)_this)->curproc);
#ifdef VAR_RANGES
		logval("disk_sched:disk_busy", ((int)((P0 *)_this)->disk_busy));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 19 - /home/dougct/Spin/Examples/LTL/diskhead.pml:9 - [assert((Interrupt_set==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][19] = 1;
		spin_assert((((int)now.Interrupt_set)==0), "(Interrupt_set==0)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 20 - /home/dougct/Spin/Examples/LTL/diskhead.pml:10 - [Interrupt_set = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][20] = 1;
		(trpt+1)->bup.oval = ((int)now.Interrupt_set);
		now.Interrupt_set = 1;
#ifdef VAR_RANGES
		logval("Interrupt_set", ((int)now.Interrupt_set));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 21: // STATE 23 - /home/dougct/Spin/Examples/LTL/diskhead.pml:19 - [req_q!curproc] (0:0:0 - 1)
		IfNotBlocked
		reached[0][23] = 1;
		if (q_full(((P0 *)_this)->req_q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->req_q);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->curproc)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->req_q, 0, ((int)((P0 *)_this)->curproc), 1);
		_m = 2; goto P999; /* 0 */
	case 22: // STATE 27 - /home/dougct/Spin/Examples/LTL/diskhead.pml:40 - [(!(client_busy[2]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][27] = 1;
		if (!( !(((int)now.client_busy[2]))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 23: // STATE 28 - /home/dougct/Spin/Examples/LTL/diskhead.pml:15 - [client_busy[2] = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][28] = 1;
		(trpt+1)->bup.oval = ((int)now.client_busy[2]);
		now.client_busy[2] = 1;
#ifdef VAR_RANGES
		logval("client_busy[2]", ((int)now.client_busy[2]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 24: // STATE 29 - /home/dougct/Spin/Examples/LTL/diskhead.pml:16 - [curproc = (2+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][29] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->curproc);
		((P0 *)_this)->curproc = (2+1);
#ifdef VAR_RANGES
		logval("disk_sched:curproc", ((int)((P0 *)_this)->curproc));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 25: // STATE 30 - /home/dougct/Spin/Examples/LTL/diskhead.pml:18 - [(!(disk_busy))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][30] = 1;
		if (!( !(((int)((P0 *)_this)->disk_busy))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: disk_busy */  (trpt+1)->bup.oval = ((P0 *)_this)->disk_busy;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->disk_busy = 0;
		_m = 3; goto P999; /* 0 */
	case 26: // STATE 31 - /home/dougct/Spin/Examples/LTL/diskhead.pml:8 - [disk_busy = curproc] (0:0:1 - 1)
		IfNotBlocked
		reached[0][31] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->disk_busy);
		((P0 *)_this)->disk_busy = ((int)((P0 *)_this)->curproc);
#ifdef VAR_RANGES
		logval("disk_sched:disk_busy", ((int)((P0 *)_this)->disk_busy));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 27: // STATE 32 - /home/dougct/Spin/Examples/LTL/diskhead.pml:9 - [assert((Interrupt_set==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][32] = 1;
		spin_assert((((int)now.Interrupt_set)==0), "(Interrupt_set==0)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 28: // STATE 33 - /home/dougct/Spin/Examples/LTL/diskhead.pml:10 - [Interrupt_set = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][33] = 1;
		(trpt+1)->bup.oval = ((int)now.Interrupt_set);
		now.Interrupt_set = 1;
#ifdef VAR_RANGES
		logval("Interrupt_set", ((int)now.Interrupt_set));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 29: // STATE 36 - /home/dougct/Spin/Examples/LTL/diskhead.pml:19 - [req_q!curproc] (0:0:0 - 1)
		IfNotBlocked
		reached[0][36] = 1;
		if (q_full(((P0 *)_this)->req_q))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->req_q);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->curproc)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->req_q, 0, ((int)((P0 *)_this)->curproc), 1);
		_m = 2; goto P999; /* 0 */
	case 30: // STATE 40 - /home/dougct/Spin/Examples/LTL/diskhead.pml:41 - [(Interrupt_set)] (0:0:0 - 1)
		IfNotBlocked
		reached[0][40] = 1;
		if (!(((int)now.Interrupt_set)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 31: // STATE 41 - /home/dougct/Spin/Examples/LTL/diskhead.pml:25 - [Interrupt_set = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][41] = 1;
		(trpt+1)->bup.oval = ((int)now.Interrupt_set);
		now.Interrupt_set = 0;
#ifdef VAR_RANGES
		logval("Interrupt_set", ((int)now.Interrupt_set));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 32: // STATE 42 - /home/dougct/Spin/Examples/LTL/diskhead.pml:26 - [client_busy[(disk_busy-1)] = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][42] = 1;
		(trpt+1)->bup.oval = ((int)now.client_busy[ Index((((int)((P0 *)_this)->disk_busy)-1), 3) ]);
		now.client_busy[ Index((((P0 *)_this)->disk_busy-1), 3) ] = 0;
#ifdef VAR_RANGES
		logval("client_busy[(disk_sched:disk_busy-1)]", ((int)now.client_busy[ Index((((int)((P0 *)_this)->disk_busy)-1), 3) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 33: // STATE 43 - /home/dougct/Spin/Examples/LTL/diskhead.pml:28 - [req_q?curproc] (0:0:1 - 1)
		reached[0][43] = 1;
		if (q_len(((P0 *)_this)->req_q) == 0) continue;

		XX=1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->curproc);
		;
		((P0 *)_this)->curproc = qrecv(((P0 *)_this)->req_q, XX-1, 0, 1);
#ifdef VAR_RANGES
		logval("disk_sched:curproc", ((int)((P0 *)_this)->curproc));
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->req_q);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->curproc)); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 34: // STATE 44 - /home/dougct/Spin/Examples/LTL/diskhead.pml:8 - [disk_busy = curproc] (0:0:1 - 1)
		IfNotBlocked
		reached[0][44] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->disk_busy);
		((P0 *)_this)->disk_busy = ((int)((P0 *)_this)->curproc);
#ifdef VAR_RANGES
		logval("disk_sched:disk_busy", ((int)((P0 *)_this)->disk_busy));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 35: // STATE 45 - /home/dougct/Spin/Examples/LTL/diskhead.pml:9 - [assert((Interrupt_set==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][45] = 1;
		spin_assert((((int)now.Interrupt_set)==0), "(Interrupt_set==0)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 36: // STATE 46 - /home/dougct/Spin/Examples/LTL/diskhead.pml:10 - [Interrupt_set = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][46] = 1;
		(trpt+1)->bup.oval = ((int)now.Interrupt_set);
		now.Interrupt_set = 1;
#ifdef VAR_RANGES
		logval("Interrupt_set", ((int)now.Interrupt_set));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 37: // STATE 48 - /home/dougct/Spin/Examples/LTL/diskhead.pml:29 - [(empty(req_q))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][48] = 1;
		if (!((q_len(((P0 *)_this)->req_q)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 38: // STATE 49 - /home/dougct/Spin/Examples/LTL/diskhead.pml:29 - [disk_busy = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][49] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->disk_busy);
		((P0 *)_this)->disk_busy = 0;
#ifdef VAR_RANGES
		logval("disk_sched:disk_busy", ((int)((P0 *)_this)->disk_busy));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 39: // STATE 56 - /home/dougct/Spin/Examples/LTL/diskhead.pml:43 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][56] = 1;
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

