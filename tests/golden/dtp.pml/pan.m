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

		 /* PROC receiver */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/dtp.pml:220 - [offset = 0] (0:46:7 - 1)
		IfNotBlocked
		reached[3][1] = 1;
		(trpt+1)->bup.ovals = grab_ints(7);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->offset;
		((P3 *)_this)->offset = 0;
#ifdef VAR_RANGES
		logval("receiver:offset", ((P3 *)_this)->offset);
#endif
		;
		/* merge: state = 0(46, 2, 46) */
		reached[3][2] = 1;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->state;
		((P3 *)_this)->state = 0;
#ifdef VAR_RANGES
		logval("receiver:state", ((P3 *)_this)->state);
#endif
		;
		/* merge: lasttyp = 0(46, 3, 46) */
		reached[3][3] = 1;
		(trpt+1)->bup.ovals[2] = ((P3 *)_this)->lasttyp;
		((P3 *)_this)->lasttyp = 0;
#ifdef VAR_RANGES
		logval("receiver:lasttyp", ((P3 *)_this)->lasttyp);
#endif
		;
		/* merge: retries = 0(46, 4, 46) */
		reached[3][4] = 1;
		(trpt+1)->bup.ovals[3] = ((P3 *)_this)->retries;
		((P3 *)_this)->retries = 0;
#ifdef VAR_RANGES
		logval("receiver:retries", ((P3 *)_this)->retries);
#endif
		;
		/* merge: lastack = 0(46, 5, 46) */
		reached[3][5] = 1;
		(trpt+1)->bup.ovals[4] = ((P3 *)_this)->lastack;
		((P3 *)_this)->lastack = 0;
#ifdef VAR_RANGES
		logval("receiver:lastack", ((P3 *)_this)->lastack);
#endif
		;
		/* merge: rtype = nak(46, 6, 46) */
		reached[3][6] = 1;
		(trpt+1)->bup.ovals[5] = ((P3 *)_this)->rtype;
		((P3 *)_this)->rtype = 4;
#ifdef VAR_RANGES
		logval("receiver:rtype", ((P3 *)_this)->rtype);
#endif
		;
		/* merge: readStat = 0(46, 7, 46) */
		reached[3][7] = 1;
		(trpt+1)->bup.ovals[6] = ((P3 *)_this)->readStat;
		((P3 *)_this)->readStat = 0;
#ifdef VAR_RANGES
		logval("receiver:readStat", ((P3 *)_this)->readStat);
#endif
		;
		/* merge: goto s4(46, 8, 46) */
		reached[3][8] = 1;
		;
		_m = 3; goto P999; /* 7 */
	case 4: // STATE 10 - /home/dougct/Spin/Examples/dtp.pml:234 - [((((readStat==-(1))||(readStat==-(2)))||(readStat==-(4))))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][10] = 1;
		if (!((((((P3 *)_this)->readStat== -(1))||(((P3 *)_this)->readStat== -(2)))||(((P3 *)_this)->readStat== -(4)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: readStat */  (trpt+1)->bup.oval = ((P3 *)_this)->readStat;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->readStat = 0;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 12 - /home/dougct/Spin/Examples/dtp.pml:235 - [((readStat==-(3)))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][12] = 1;
		if (!((((P3 *)_this)->readStat== -(3))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: readStat */  (trpt+1)->bup.oval = ((P3 *)_this)->readStat;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->readStat = 0;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 14 - /home/dougct/Spin/Examples/dtp.pml:236 - [((readStat>=0))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][14] = 1;
		if (!((((P3 *)_this)->readStat>=0)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: readStat */  (trpt+1)->bup.oval = ((P3 *)_this)->readStat;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->readStat = 0;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 18 - /home/dougct/Spin/Examples/dtp.pml:243 - [(1)] (28:0:1 - 1)
		IfNotBlocked
		reached[3][18] = 1;
		if (!(1))
			continue;
		/* merge: .(goto)(28, 20, 28) */
		reached[3][20] = 1;
		;
		/* merge: retries = (retries+1)(28, 21, 28) */
		reached[3][21] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->retries;
		((P3 *)_this)->retries = (((P3 *)_this)->retries+1);
#ifdef VAR_RANGES
		logval("receiver:retries", ((P3 *)_this)->retries);
#endif
		;
		_m = 3; goto P999; /* 2 */
	case 8: // STATE 23 - /home/dougct/Spin/Examples/dtp.pml:248 - [((retries>=7))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][23] = 1;
		if (!((((P3 *)_this)->retries>=7)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: retries */  (trpt+1)->bup.oval = ((P3 *)_this)->retries;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->retries = 0;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 24 - /home/dougct/Spin/Examples/dtp.pml:249 - [out!can,-(1)] (0:0:0 - 1)
		IfNotBlocked
		reached[3][24] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P3 *)_this)->out]&2)
		{	q_S_check(((P3 *)_this)->out, II);
		}
#endif
		if (q_full(((P3 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->out);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d",  -(1)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->out, 0, 8,  -(1), 2);
		_m = 2; goto P999; /* 0 */
	case 10: // STATE 26 - /home/dougct/Spin/Examples/dtp.pml:251 - [((retries<7))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][26] = 1;
		if (!((((P3 *)_this)->retries<7)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 30 - /home/dougct/Spin/Examples/dtp.pml:256 - [((retries==0))] (46:0:1 - 1)
		IfNotBlocked
		reached[3][30] = 1;
		if (!((((P3 *)_this)->retries==0)))
			continue;
		/* merge: state = 3(46, 31, 46) */
		reached[3][31] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->state;
		((P3 *)_this)->state = 3;
#ifdef VAR_RANGES
		logval("receiver:state", ((P3 *)_this)->state);
#endif
		;
		/* merge: .(goto)(46, 35, 46) */
		reached[3][35] = 1;
		;
		/* merge: goto s4(46, 36, 46) */
		reached[3][36] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 12: // STATE 35 - /home/dougct/Spin/Examples/dtp.pml:261 - [.(goto)] (0:46:0 - 2)
		IfNotBlocked
		reached[3][35] = 1;
		;
		/* merge: goto s4(46, 36, 46) */
		reached[3][36] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 13: // STATE 32 - /home/dougct/Spin/Examples/dtp.pml:258 - [((retries!=0))] (46:0:1 - 1)
		IfNotBlocked
		reached[3][32] = 1;
		if (!((((P3 *)_this)->retries!=0)))
			continue;
		/* merge: state = 0(46, 33, 46) */
		reached[3][33] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->state;
		((P3 *)_this)->state = 0;
#ifdef VAR_RANGES
		logval("receiver:state", ((P3 *)_this)->state);
#endif
		;
		/* merge: .(goto)(46, 35, 46) */
		reached[3][35] = 1;
		;
		/* merge: goto s4(46, 36, 46) */
		reached[3][36] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 14: // STATE 38 - /home/dougct/Spin/Examples/dtp.pml:266 - [((state==0))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][38] = 1;
		if (!((((P3 *)_this)->state==0)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.oval = ((P3 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->state = 0;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 40 - /home/dougct/Spin/Examples/dtp.pml:267 - [((state==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][40] = 1;
		if (!((((P3 *)_this)->state==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 42 - /home/dougct/Spin/Examples/dtp.pml:268 - [((state==2))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][42] = 1;
		if (!((((P3 *)_this)->state==2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 44 - /home/dougct/Spin/Examples/dtp.pml:269 - [((state>=3))] (0:0:1 - 1)
		IfNotBlocked
		reached[3][44] = 1;
		if (!((((P3 *)_this)->state>=3)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.oval = ((P3 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->state = 0;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 48 - /home/dougct/Spin/Examples/dtp.pml:273 - [out!rtype,offset] (0:0:0 - 3)
		IfNotBlocked
		reached[3][48] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P3 *)_this)->out]&2)
		{	q_S_check(((P3 *)_this)->out, II);
		}
#endif
		if (q_full(((P3 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->out);
		sprintf(simtmp, "%d", ((P3 *)_this)->rtype); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P3 *)_this)->offset); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->out, 0, ((P3 *)_this)->rtype, ((P3 *)_this)->offset, 2);
		_m = 2; goto P999; /* 0 */
	case 19: // STATE 49 - /home/dougct/Spin/Examples/dtp.pml:274 - [state = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[3][49] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->state;
		((P3 *)_this)->state = 1;
#ifdef VAR_RANGES
		logval("receiver:state", ((P3 *)_this)->state);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 51 - /home/dougct/Spin/Examples/dtp.pml:279 - [inp?type,seqno] (68:0:4 - 1)
		reached[3][51] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P3 *)_this)->inp]&1)
		{	q_R_check(((P3 *)_this)->inp, II);
		}
#endif
		if (q_len(((P3 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->type;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->seqno;
		;
		((P3 *)_this)->type = qrecv(((P3 *)_this)->inp, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("receiver:type", ((P3 *)_this)->type);
#endif
		;
		((P3 *)_this)->seqno = qrecv(((P3 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("receiver:seqno", ((P3 *)_this)->seqno);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->inp);
			sprintf(simtmp, "%d", ((P3 *)_this)->type); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P3 *)_this)->seqno); strcat(simvals, simtmp);
		}
#endif
		;
		/* merge: rtype = nak(68, 52, 68) */
		reached[3][52] = 1;
		(trpt+1)->bup.ovals[2] = ((P3 *)_this)->rtype;
		((P3 *)_this)->rtype = 4;
#ifdef VAR_RANGES
		logval("receiver:rtype", ((P3 *)_this)->rtype);
#endif
		;
		/* merge: typ = ack(68, 53, 68) */
		reached[3][53] = 1;
		(trpt+1)->bup.ovals[3] = ((P3 *)_this)->typ;
		((P3 *)_this)->typ = 9;
#ifdef VAR_RANGES
		logval("receiver:typ", ((P3 *)_this)->typ);
#endif
		;
		_m = 4; goto P999; /* 2 */
	case 21: // STATE 54 - /home/dougct/Spin/Examples/dtp.pml:284 - [(((type==-(1))||(type==-(2))))] (71:0:0 - 1)
		IfNotBlocked
		reached[3][54] = 1;
		if (!(((((P3 *)_this)->type== -(1))||(((P3 *)_this)->type== -(2)))))
			continue;
		/* merge: goto s7(0, 55, 71) */
		reached[3][55] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 22: // STATE 56 - /home/dougct/Spin/Examples/dtp.pml:286 - [(((type==-(3))||(type==crcck)))] (22:0:1 - 1)
		IfNotBlocked
		reached[3][56] = 1;
		if (!(((((P3 *)_this)->type== -(3))||(((P3 *)_this)->type==7))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto s3(0, 57, 22) */
		reached[3][57] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 23: // STATE 58 - /home/dougct/Spin/Examples/dtp.pml:287 - [((type==-(4)))] (114:0:1 - 1)
		IfNotBlocked
		reached[3][58] = 1;
		if (!((((P3 *)_this)->type== -(4))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto s11(0, 59, 114) */
		reached[3][59] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 24: // STATE 60 - /home/dougct/Spin/Examples/dtp.pml:288 - [((type==last8))] (76:0:1 - 1)
		IfNotBlocked
		reached[3][60] = 1;
		if (!((((P3 *)_this)->type==5)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto s8(0, 61, 76) */
		reached[3][61] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 25: // STATE 62 - /home/dougct/Spin/Examples/dtp.pml:289 - [((type==query8))] (80:0:1 - 1)
		IfNotBlocked
		reached[3][62] = 1;
		if (!((((P3 *)_this)->type==3)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto s9(0, 63, 80) */
		reached[3][63] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 26: // STATE 64 - /home/dougct/Spin/Examples/dtp.pml:290 - [((type==data8))] (97:0:1 - 1)
		IfNotBlocked
		reached[3][64] = 1;
		if (!((((P3 *)_this)->type==6)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto s10(0, 65, 97) */
		reached[3][65] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 27: // STATE 66 - /home/dougct/Spin/Examples/dtp.pml:298 - [(!(((((((((type==-(1))||(type==-(2)))||(type==-(3)))||(type==crcck))||(type==-(4)))||(type==last8))||(type==query8))||(type==data8))))] (114:0:1 - 1)
		IfNotBlocked
		reached[3][66] = 1;
		if (!( !(((((((((((P3 *)_this)->type== -(1))||(((P3 *)_this)->type== -(2)))||(((P3 *)_this)->type== -(3)))||(((P3 *)_this)->type==7))||(((P3 *)_this)->type== -(4)))||(((P3 *)_this)->type==5))||(((P3 *)_this)->type==3))||(((P3 *)_this)->type==6)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto s11(0, 67, 114) */
		reached[3][67] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 28: // STATE 71 - /home/dougct/Spin/Examples/dtp.pml:303 - [readStat = type] (0:0:1 - 2)
		IfNotBlocked
		reached[3][71] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->readStat;
		((P3 *)_this)->readStat = ((P3 *)_this)->type;
#ifdef VAR_RANGES
		logval("receiver:readStat", ((P3 *)_this)->readStat);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 29: // STATE 73 - /home/dougct/Spin/Examples/dtp.pml:308 - [typ = zak] (0:80:2 - 1)
		IfNotBlocked
		reached[3][73] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->typ;
		((P3 *)_this)->typ = 1;
#ifdef VAR_RANGES
		logval("receiver:typ", ((P3 *)_this)->typ);
#endif
		;
		/* merge: state = 2(80, 74, 80) */
		reached[3][74] = 1;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->state;
		((P3 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("receiver:state", ((P3 *)_this)->state);
#endif
		;
		/* merge: goto s9(80, 75, 80) */
		reached[3][75] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 30: // STATE 77 - /home/dougct/Spin/Examples/dtp.pml:315 - [rtype = nak] (0:97:2 - 1)
		IfNotBlocked
		reached[3][77] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->rtype;
		((P3 *)_this)->rtype = 4;
#ifdef VAR_RANGES
		logval("receiver:rtype", ((P3 *)_this)->rtype);
#endif
		;
		/* merge: respreq = 1(97, 78, 97) */
		reached[3][78] = 1;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->respreq;
		((P3 *)_this)->respreq = 1;
#ifdef VAR_RANGES
		logval("receiver:respreq", ((P3 *)_this)->respreq);
#endif
		;
		/* merge: goto s10(97, 79, 97) */
		reached[3][79] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 31: // STATE 81 - /home/dougct/Spin/Examples/dtp.pml:323 - [((seqno>offset))] (22:0:1 - 1)
		IfNotBlocked
		reached[3][81] = 1;
		if (!((((P3 *)_this)->seqno>((P3 *)_this)->offset)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: seqno */  (trpt+1)->bup.oval = ((P3 *)_this)->seqno;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->seqno = 0;
		/* merge: goto s3(0, 82, 22) */
		reached[3][82] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 32: // STATE 83 - /home/dougct/Spin/Examples/dtp.pml:325 - [((seqno==offset))] (94:0:2 - 1)
		IfNotBlocked
		reached[3][83] = 1;
		if (!((((P3 *)_this)->seqno==((P3 *)_this)->offset)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: seqno */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->seqno;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->seqno = 0;
		/* merge: cnt = 1(0, 84, 94) */
		reached[3][84] = 1;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->cnt;
		((P3 *)_this)->cnt = 1;
#ifdef VAR_RANGES
		logval("receiver:cnt", ((P3 *)_this)->cnt);
#endif
		;
		/* merge: .(goto)(0, 88, 94) */
		reached[3][88] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 33: // STATE 85 - /home/dougct/Spin/Examples/dtp.pml:327 - [((seqno<offset))] (94:0:2 - 1)
		IfNotBlocked
		reached[3][85] = 1;
		if (!((((P3 *)_this)->seqno<((P3 *)_this)->offset)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: seqno */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->seqno;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->seqno = 0;
		/* merge: cnt = 0(0, 86, 94) */
		reached[3][86] = 1;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->cnt;
		((P3 *)_this)->cnt = 0;
#ifdef VAR_RANGES
		logval("receiver:cnt", ((P3 *)_this)->cnt);
#endif
		;
		/* merge: .(goto)(0, 88, 94) */
		reached[3][88] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 34: // STATE 89 - /home/dougct/Spin/Examples/dtp.pml:331 - [((cnt<0))] (16:0:1 - 1)
		IfNotBlocked
		reached[3][89] = 1;
		if (!((((P3 *)_this)->cnt<0)))
			continue;
		/* merge: readStat = cnt(16, 90, 16) */
		reached[3][90] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->readStat;
		((P3 *)_this)->readStat = ((P3 *)_this)->cnt;
#ifdef VAR_RANGES
		logval("receiver:readStat", ((P3 *)_this)->readStat);
#endif
		;
		/* merge: goto s2(16, 91, 16) */
		reached[3][91] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 35: // STATE 95 - /home/dougct/Spin/Examples/dtp.pml:337 - [.(goto)] (0:104:1 - 1)
		IfNotBlocked
		reached[3][95] = 1;
		;
		/* merge: offset = (offset+cnt)(104, 96, 104) */
		reached[3][96] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->offset;
		((P3 *)_this)->offset = (((P3 *)_this)->offset+((P3 *)_this)->cnt);
#ifdef VAR_RANGES
		logval("receiver:offset", ((P3 *)_this)->offset);
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 36: // STATE 92 - /home/dougct/Spin/Examples/dtp.pml:334 - [((cnt>=0))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][92] = 1;
		if (!((((P3 *)_this)->cnt>=0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 37: // STATE 93 - /home/dougct/Spin/Examples/dtp.pml:335 - [(1)] (104:0:1 - 1)
		IfNotBlocked
		reached[3][93] = 1;
		if (!(1))
			continue;
		/* merge: .(goto)(104, 95, 104) */
		reached[3][95] = 1;
		;
		/* merge: offset = (offset+cnt)(104, 96, 104) */
		reached[3][96] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->offset;
		((P3 *)_this)->offset = (((P3 *)_this)->offset+((P3 *)_this)->cnt);
#ifdef VAR_RANGES
		logval("receiver:offset", ((P3 *)_this)->offset);
#endif
		;
		_m = 3; goto P999; /* 2 */
	case 38: // STATE 98 - /home/dougct/Spin/Examples/dtp.pml:340 - [(respreq)] (0:0:0 - 1)
		IfNotBlocked
		reached[3][98] = 1;
		if (!(((P3 *)_this)->respreq))
			continue;
		_m = 3; goto P999; /* 0 */
	case 39: // STATE 99 - /home/dougct/Spin/Examples/dtp.pml:341 - [out!typ,offset] (0:0:0 - 1)
		IfNotBlocked
		reached[3][99] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P3 *)_this)->out]&2)
		{	q_S_check(((P3 *)_this)->out, II);
		}
#endif
		if (q_full(((P3 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->out);
		sprintf(simtmp, "%d", ((P3 *)_this)->typ); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P3 *)_this)->offset); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->out, 0, ((P3 *)_this)->typ, ((P3 *)_this)->offset, 2);
		_m = 2; goto P999; /* 0 */
	case 40: // STATE 100 - /home/dougct/Spin/Examples/dtp.pml:342 - [lastack = offset] (0:113:2 - 1)
		IfNotBlocked
		reached[3][100] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->lastack;
		((P3 *)_this)->lastack = ((P3 *)_this)->offset;
#ifdef VAR_RANGES
		logval("receiver:lastack", ((P3 *)_this)->lastack);
#endif
		;
		/* merge: lasttyp = typ(113, 101, 113) */
		reached[3][101] = 1;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->lasttyp;
		((P3 *)_this)->lasttyp = ((P3 *)_this)->typ;
#ifdef VAR_RANGES
		logval("receiver:lasttyp", ((P3 *)_this)->lasttyp);
#endif
		;
		/* merge: .(goto)(0, 105, 113) */
		reached[3][105] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 41: // STATE 102 - /home/dougct/Spin/Examples/dtp.pml:344 - [(!(respreq))] (0:0:0 - 1)
		IfNotBlocked
		reached[3][102] = 1;
		if (!( !(((P3 *)_this)->respreq)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 42: // STATE 106 - /home/dougct/Spin/Examples/dtp.pml:349 - [((typ==zak))] (46:0:2 - 1)
		IfNotBlocked
		reached[3][106] = 1;
		if (!((((P3 *)_this)->typ==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: typ */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->typ;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->typ = 0;
		/* merge: retries = -(2)(46, 107, 46) */
		reached[3][107] = 1;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->retries;
		((P3 *)_this)->retries =  -(2);
#ifdef VAR_RANGES
		logval("receiver:retries", ((P3 *)_this)->retries);
#endif
		;
		/* merge: .(goto)(46, 111, 46) */
		reached[3][111] = 1;
		;
		/* merge: goto s4(46, 112, 46) */
		reached[3][112] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 43: // STATE 111 - /home/dougct/Spin/Examples/dtp.pml:354 - [.(goto)] (0:46:0 - 2)
		IfNotBlocked
		reached[3][111] = 1;
		;
		/* merge: goto s4(46, 112, 46) */
		reached[3][112] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 44: // STATE 108 - /home/dougct/Spin/Examples/dtp.pml:351 - [((typ!=zak))] (46:0:2 - 1)
		IfNotBlocked
		reached[3][108] = 1;
		if (!((((P3 *)_this)->typ!=1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: typ */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->typ;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->typ = 0;
		/* merge: retries = 2(46, 109, 46) */
		reached[3][109] = 1;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->retries;
		((P3 *)_this)->retries = 2;
#ifdef VAR_RANGES
		logval("receiver:retries", ((P3 *)_this)->retries);
#endif
		;
		/* merge: .(goto)(46, 111, 46) */
		reached[3][111] = 1;
		;
		/* merge: goto s4(46, 112, 46) */
		reached[3][112] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 45: // STATE 114 - /home/dougct/Spin/Examples/dtp.pml:358 - [out!can,-(1)] (0:0:0 - 4)
		IfNotBlocked
		reached[3][114] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P3 *)_this)->out]&2)
		{	q_S_check(((P3 *)_this)->out, II);
		}
#endif
		if (q_full(((P3 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->out);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d",  -(1)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->out, 0, 8,  -(1), 2);
		_m = 2; goto P999; /* 0 */
	case 46: // STATE 116 - /home/dougct/Spin/Examples/dtp.pml:363 - [inp?type,seqno] (0:0:3 - 1)
		reached[3][116] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P3 *)_this)->inp]&1)
		{	q_R_check(((P3 *)_this)->inp, II);
		}
#endif
		if (q_len(((P3 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->type;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->seqno;
		;
		((P3 *)_this)->type = qrecv(((P3 *)_this)->inp, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("receiver:type", ((P3 *)_this)->type);
#endif
		;
		((P3 *)_this)->seqno = qrecv(((P3 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("receiver:seqno", ((P3 *)_this)->seqno);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->inp);
			sprintf(simtmp, "%d", ((P3 *)_this)->type); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P3 *)_this)->seqno); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: seqno */  (trpt+1)->bup.ovals[2] = ((P3 *)_this)->seqno;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->seqno = 0;
		_m = 4; goto P999; /* 0 */
	case 47: // STATE 117 - /home/dougct/Spin/Examples/dtp.pml:365 - [((type==-(1)))] (132:0:0 - 1)
		IfNotBlocked
		reached[3][117] = 1;
		if (!((((P3 *)_this)->type== -(1))))
			continue;
		/* merge: goto s13(0, 118, 132) */
		reached[3][118] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 48: // STATE 119 - /home/dougct/Spin/Examples/dtp.pml:366 - [((type==-(3)))] (132:0:0 - 1)
		IfNotBlocked
		reached[3][119] = 1;
		if (!((((P3 *)_this)->type== -(3))))
			continue;
		/* merge: goto s13(0, 120, 132) */
		reached[3][120] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 49: // STATE 121 - /home/dougct/Spin/Examples/dtp.pml:367 - [((type==-(2)))] (114:0:1 - 1)
		IfNotBlocked
		reached[3][121] = 1;
		if (!((((P3 *)_this)->type== -(2))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto s11(0, 122, 114) */
		reached[3][122] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 50: // STATE 123 - /home/dougct/Spin/Examples/dtp.pml:368 - [((type==-(4)))] (114:0:1 - 1)
		IfNotBlocked
		reached[3][123] = 1;
		if (!((((P3 *)_this)->type== -(4))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto s11(0, 124, 114) */
		reached[3][124] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 51: // STATE 125 - /home/dougct/Spin/Examples/dtp.pml:372 - [(((((type==query8)||(type==last8))||(type==data8))||(type==crcck)))] (134:0:1 - 1)
		IfNotBlocked
		reached[3][125] = 1;
		if (!(((((((P3 *)_this)->type==3)||(((P3 *)_this)->type==5))||(((P3 *)_this)->type==6))||(((P3 *)_this)->type==7))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto s14(0, 126, 134) */
		reached[3][126] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 52: // STATE 127 - /home/dougct/Spin/Examples/dtp.pml:380 - [(!(((((((((type==-(1))||(type==-(3)))||(type==-(2)))||(type==-(4)))||(type==query8))||(type==last8))||(type==data8))||(type==crcck))))] (138:0:1 - 1)
		IfNotBlocked
		reached[3][127] = 1;
		if (!( !(((((((((((P3 *)_this)->type== -(1))||(((P3 *)_this)->type== -(3)))||(((P3 *)_this)->type== -(2)))||(((P3 *)_this)->type== -(4)))||(((P3 *)_this)->type==3))||(((P3 *)_this)->type==5))||(((P3 *)_this)->type==6))||(((P3 *)_this)->type==7)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		/* merge: goto S(0, 128, 138) */
		reached[3][128] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 53: // STATE 132 - /home/dougct/Spin/Examples/dtp.pml:385 - [readStat = type] (0:0:1 - 3)
		IfNotBlocked
		reached[3][132] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->readStat;
		((P3 *)_this)->readStat = ((P3 *)_this)->type;
#ifdef VAR_RANGES
		logval("receiver:readStat", ((P3 *)_this)->readStat);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 54: // STATE 134 - /home/dougct/Spin/Examples/dtp.pml:389 - [out!lasttyp,lastack] (0:0:0 - 1)
		IfNotBlocked
		reached[3][134] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P3 *)_this)->out]&2)
		{	q_S_check(((P3 *)_this)->out, II);
		}
#endif
		if (q_full(((P3 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P3 *)_this)->out);
		sprintf(simtmp, "%d", ((P3 *)_this)->lasttyp); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P3 *)_this)->lastack); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P3 *)_this)->out, 0, ((P3 *)_this)->lasttyp, ((P3 *)_this)->lastack, 2);
		_m = 2; goto P999; /* 0 */
	case 55: // STATE 135 - /home/dougct/Spin/Examples/dtp.pml:390 - [retries = -(2)] (0:0:1 - 1)
		IfNotBlocked
		reached[3][135] = 1;
		(trpt+1)->bup.oval = ((P3 *)_this)->retries;
		((P3 *)_this)->retries =  -(2);
#ifdef VAR_RANGES
		logval("receiver:retries", ((P3 *)_this)->retries);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 56: // STATE 137 - /home/dougct/Spin/Examples/dtp.pml:393 - [assert(0)] (0:0:0 - 6)
		IfNotBlocked
		reached[3][137] = 1;
		spin_assert(0, "0", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 57: // STATE 139 - /home/dougct/Spin/Examples/dtp.pml:395 - [inp?type,seqno] (0:0:4 - 1)
		reached[3][139] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P3 *)_this)->inp]&1)
		{	q_R_check(((P3 *)_this)->inp, II);
		}
#endif
		if (q_len(((P3 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P3 *)_this)->type;
		(trpt+1)->bup.ovals[1] = ((P3 *)_this)->seqno;
		;
		((P3 *)_this)->type = qrecv(((P3 *)_this)->inp, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("receiver:type", ((P3 *)_this)->type);
#endif
		;
		((P3 *)_this)->seqno = qrecv(((P3 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("receiver:seqno", ((P3 *)_this)->seqno);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P3 *)_this)->inp);
			sprintf(simtmp, "%d", ((P3 *)_this)->type); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P3 *)_this)->seqno); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: type */  (trpt+1)->bup.ovals[2] = ((P3 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->type = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 2: seqno */  (trpt+1)->bup.ovals[3] = ((P3 *)_this)->seqno;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P3 *)_this)->seqno = 0;
		_m = 4; goto P999; /* 0 */
	case 58: // STATE 143 - /home/dougct/Spin/Examples/dtp.pml:396 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[3][143] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC sender */
	case 59: // STATE 1 - /home/dougct/Spin/Examples/dtp.pml:54 - [offset = 0] (0:14:8 - 1)
		IfNotBlocked
		reached[2][1] = 1;
		(trpt+1)->bup.ovals = grab_ints(8);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->offset;
		((P2 *)_this)->offset = 0;
#ifdef VAR_RANGES
		logval("sender:offset", ((P2 *)_this)->offset);
#endif
		;
		/* merge: retries = 0(14, 2, 14) */
		reached[2][2] = 1;
		(trpt+1)->bup.ovals[1] = ((P2 *)_this)->retries;
		((P2 *)_this)->retries = 0;
#ifdef VAR_RANGES
		logval("sender:retries", ((P2 *)_this)->retries);
#endif
		;
		/* merge: maxretries = 6(14, 3, 14) */
		reached[2][3] = 1;
		(trpt+1)->bup.ovals[2] = ((P2 *)_this)->maxretries;
		((P2 *)_this)->maxretries = 6;
#ifdef VAR_RANGES
		logval("sender:maxretries", ((P2 *)_this)->maxretries);
#endif
		;
		/* merge: rcvrrdy = 0(14, 4, 14) */
		reached[2][4] = 1;
		(trpt+1)->bup.ovals[3] = ((int)((P2 *)_this)->rcvrrdy);
		((P2 *)_this)->rcvrrdy = 0;
#ifdef VAR_RANGES
		logval("sender:rcvrrdy", ((int)((P2 *)_this)->rcvrrdy));
#endif
		;
		/* merge: state = 2(14, 5, 14) */
		reached[2][5] = 1;
		(trpt+1)->bup.ovals[4] = ((P2 *)_this)->state;
		((P2 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("sender:state", ((P2 *)_this)->state);
#endif
		;
		/* merge: datat = data8(14, 6, 14) */
		reached[2][6] = 1;
		(trpt+1)->bup.ovals[5] = ((P2 *)_this)->datat;
		((P2 *)_this)->datat = 6;
#ifdef VAR_RANGES
		logval("sender:datat", ((P2 *)_this)->datat);
#endif
		;
		/* merge: queryt = query8(14, 7, 14) */
		reached[2][7] = 1;
		(trpt+1)->bup.ovals[6] = ((P2 *)_this)->queryt;
		((P2 *)_this)->queryt = 3;
#ifdef VAR_RANGES
		logval("sender:queryt", ((P2 *)_this)->queryt);
#endif
		;
		/* merge: lastt = last8(14, 8, 14) */
		reached[2][8] = 1;
		(trpt+1)->bup.ovals[7] = ((P2 *)_this)->lastt;
		((P2 *)_this)->lastt = 5;
#ifdef VAR_RANGES
		logval("sender:lastt", ((P2 *)_this)->lastt);
#endif
		;
		/* merge: goto s1(14, 9, 14) */
		reached[2][9] = 1;
		;
		_m = 3; goto P999; /* 8 */
	case 60: // STATE 11 - /home/dougct/Spin/Examples/dtp.pml:67 - [((len(inp)>0))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][11] = 1;
		if (!((
#ifndef XUSAFE
		(!(q_claim[((P2 *)_this)->inp]&1) || q_R_check(((P2 *)_this)->inp, II)) &&
		(!(q_claim[((P2 *)_this)->inp]&2) || q_S_check(((P2 *)_this)->inp, II)) &&
#endif
		q_len(((P2 *)_this)->inp)>0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 61: // STATE 12 - /home/dougct/Spin/Examples/dtp.pml:67 - [state = 2] (0:0:1 - 1)
		IfNotBlocked
		reached[2][12] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->state;
		((P2 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("sender:state", ((P2 *)_this)->state);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 62: // STATE 13 - /home/dougct/Spin/Examples/dtp.pml:68 - [((len(inp)==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][13] = 1;
		if (!((
#ifndef XUSAFE
		(!(q_claim[((P2 *)_this)->inp]&1) || q_R_check(((P2 *)_this)->inp, II)) &&
		(!(q_claim[((P2 *)_this)->inp]&2) || q_S_check(((P2 *)_this)->inp, II)) &&
#endif
		q_len(((P2 *)_this)->inp)==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 63: // STATE 17 - /home/dougct/Spin/Examples/dtp.pml:74 - [((state==0))] (0:0:1 - 1)
		IfNotBlocked
		reached[2][17] = 1;
		if (!((((P2 *)_this)->state==0)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: state */  (trpt+1)->bup.oval = ((P2 *)_this)->state;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->state = 0;
		_m = 3; goto P999; /* 0 */
	case 64: // STATE 19 - /home/dougct/Spin/Examples/dtp.pml:75 - [((state==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][19] = 1;
		if (!((((P2 *)_this)->state==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 65: // STATE 21 - /home/dougct/Spin/Examples/dtp.pml:76 - [((state==2))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][21] = 1;
		if (!((((P2 *)_this)->state==2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 66: // STATE 23 - /home/dougct/Spin/Examples/dtp.pml:77 - [((state>=3))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][23] = 1;
		if (!((((P2 *)_this)->state>=3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 67: // STATE 27 - /home/dougct/Spin/Examples/dtp.pml:81 - [out!queryt,offset] (14:0:1 - 3)
		IfNotBlocked
		reached[2][27] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->out]&2)
		{	q_S_check(((P2 *)_this)->out, II);
		}
#endif
		if (q_full(((P2 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->out);
		sprintf(simtmp, "%d", ((P2 *)_this)->queryt); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P2 *)_this)->offset); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->out, 0, ((P2 *)_this)->queryt, ((P2 *)_this)->offset, 2);
		/* merge: state = 2(0, 28, 14) */
		reached[2][28] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->state;
		((P2 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("sender:state", ((P2 *)_this)->state);
#endif
		;
		/* merge: goto s1(0, 29, 14) */
		reached[2][29] = 1;
		;
		_m = 2; goto P999; /* 2 */
	case 68: // STATE 30 - /home/dougct/Spin/Examples/dtp.pml:88 - [((offset<3))] (39:0:1 - 1)
		IfNotBlocked
		reached[2][30] = 1;
		if (!((((P2 *)_this)->offset<3)))
			continue;
		/* merge: type = datat(0, 31, 39) */
		reached[2][31] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->type;
		((P2 *)_this)->type = ((P2 *)_this)->datat;
#ifdef VAR_RANGES
		logval("sender:type", ((P2 *)_this)->type);
#endif
		;
		/* merge: .(goto)(0, 35, 39) */
		reached[2][35] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 69: // STATE 32 - /home/dougct/Spin/Examples/dtp.pml:89 - [((offset>2))] (39:0:1 - 1)
		IfNotBlocked
		reached[2][32] = 1;
		if (!((((P2 *)_this)->offset>2)))
			continue;
		/* merge: type = lastt(0, 33, 39) */
		reached[2][33] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->type;
		((P2 *)_this)->type = ((P2 *)_this)->lastt;
#ifdef VAR_RANGES
		logval("sender:type", ((P2 *)_this)->type);
#endif
		;
		/* merge: .(goto)(0, 35, 39) */
		reached[2][35] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 70: // STATE 36 - /home/dougct/Spin/Examples/dtp.pml:92 - [((retries>0))] (42:0:1 - 1)
		IfNotBlocked
		reached[2][36] = 1;
		if (!((((P2 *)_this)->retries>0)))
			continue;
		/* merge: type = queryt(42, 37, 42) */
		reached[2][37] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->type;
		((P2 *)_this)->type = ((P2 *)_this)->queryt;
#ifdef VAR_RANGES
		logval("sender:type", ((P2 *)_this)->type);
#endif
		;
		/* merge: .(goto)(42, 40, 42) */
		reached[2][40] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 71: // STATE 40 - /home/dougct/Spin/Examples/dtp.pml:95 - [.(goto)] (0:42:0 - 2)
		IfNotBlocked
		reached[2][40] = 1;
		;
		_m = 3; goto P999; /* 0 */
	case 72: // STATE 38 - /home/dougct/Spin/Examples/dtp.pml:93 - [((retries<=0))] (42:0:0 - 1)
		IfNotBlocked
		reached[2][38] = 1;
		if (!((((P2 *)_this)->retries<=0)))
			continue;
		/* merge: .(goto)(42, 40, 42) */
		reached[2][40] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 73: // STATE 42 - /home/dougct/Spin/Examples/dtp.pml:96 - [out!type,offset] (0:0:0 - 1)
		IfNotBlocked
		reached[2][42] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->out]&2)
		{	q_S_check(((P2 *)_this)->out, II);
		}
#endif
		if (q_full(((P2 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->out);
		sprintf(simtmp, "%d", ((P2 *)_this)->type); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P2 *)_this)->offset); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->out, 0, ((P2 *)_this)->type, ((P2 *)_this)->offset, 2);
		_m = 2; goto P999; /* 0 */
	case 74: // STATE 44 - /home/dougct/Spin/Examples/dtp.pml:100 - [out!can,-(1)] (0:0:0 - 3)
		IfNotBlocked
		reached[2][44] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->out]&2)
		{	q_S_check(((P2 *)_this)->out, II);
		}
#endif
		if (q_full(((P2 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->out);
		sprintf(simtmp, "%d", 8); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d",  -(1)); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->out, 0, 8,  -(1), 2);
		_m = 2; goto P999; /* 0 */
	case 75: // STATE 46 - /home/dougct/Spin/Examples/dtp.pml:105 - [offset = (offset+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[2][46] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->offset;
		((P2 *)_this)->offset = (((P2 *)_this)->offset+1);
#ifdef VAR_RANGES
		logval("sender:offset", ((P2 *)_this)->offset);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 76: // STATE 47 - /home/dougct/Spin/Examples/dtp.pml:108 - [(((type==queryt)||(type==lastt)))] (14:0:2 - 1)
		IfNotBlocked
		reached[2][47] = 1;
		if (!(((((P2 *)_this)->type==((P2 *)_this)->queryt)||(((P2 *)_this)->type==((P2 *)_this)->lastt))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->type = 0;
		/* merge: state = 2(14, 48, 14) */
		reached[2][48] = 1;
		(trpt+1)->bup.ovals[1] = ((P2 *)_this)->state;
		((P2 *)_this)->state = 2;
#ifdef VAR_RANGES
		logval("sender:state", ((P2 *)_this)->state);
#endif
		;
		/* merge: .(goto)(14, 51, 14) */
		reached[2][51] = 1;
		;
		/* merge: goto s1(14, 52, 14) */
		reached[2][52] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 77: // STATE 51 - /home/dougct/Spin/Examples/dtp.pml:112 - [.(goto)] (0:14:0 - 2)
		IfNotBlocked
		reached[2][51] = 1;
		;
		/* merge: goto s1(14, 52, 14) */
		reached[2][52] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 78: // STATE 49 - /home/dougct/Spin/Examples/dtp.pml:110 - [(!(((type==queryt)||(type==lastt))))] (14:0:1 - 1)
		IfNotBlocked
		reached[2][49] = 1;
		if (!( !(((((P2 *)_this)->type==((P2 *)_this)->queryt)||(((P2 *)_this)->type==((P2 *)_this)->lastt)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: type */  (trpt+1)->bup.oval = ((P2 *)_this)->type;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->type = 0;
		/* merge: .(goto)(14, 51, 14) */
		reached[2][51] = 1;
		;
		/* merge: goto s1(14, 52, 14) */
		reached[2][52] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 79: // STATE 54 - /home/dougct/Spin/Examples/dtp.pml:117 - [inp?t,seqno] (0:0:2 - 1)
		reached[2][54] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->inp]&1)
		{	q_R_check(((P2 *)_this)->inp, II);
		}
#endif
		if (q_len(((P2 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->t;
		(trpt+1)->bup.ovals[1] = ((P2 *)_this)->seqno;
		;
		((P2 *)_this)->t = qrecv(((P2 *)_this)->inp, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("sender:t", ((P2 *)_this)->t);
#endif
		;
		((P2 *)_this)->seqno = qrecv(((P2 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("sender:seqno", ((P2 *)_this)->seqno);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->inp);
			sprintf(simtmp, "%d", ((P2 *)_this)->t); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P2 *)_this)->seqno); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 80: // STATE 55 - /home/dougct/Spin/Examples/dtp.pml:119 - [((t==zak))] (72:0:1 - 1)
		IfNotBlocked
		reached[2][55] = 1;
		if (!((((P2 *)_this)->t==1)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: t */  (trpt+1)->bup.oval = ((P2 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->t = 0;
		/* merge: goto s8(0, 56, 72) */
		reached[2][56] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 81: // STATE 57 - /home/dougct/Spin/Examples/dtp.pml:120 - [((t==ack))] (75:0:1 - 1)
		IfNotBlocked
		reached[2][57] = 1;
		if (!((((P2 *)_this)->t==9)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: t */  (trpt+1)->bup.oval = ((P2 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->t = 0;
		/* merge: goto s9(0, 58, 75) */
		reached[2][58] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 82: // STATE 59 - /home/dougct/Spin/Examples/dtp.pml:121 - [((t==nak))] (111:0:1 - 1)
		IfNotBlocked
		reached[2][59] = 1;
		if (!((((P2 *)_this)->t==4)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: t */  (trpt+1)->bup.oval = ((P2 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->t = 0;
		/* merge: goto s12(0, 60, 111) */
		reached[2][60] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 83: // STATE 61 - /home/dougct/Spin/Examples/dtp.pml:122 - [((t==-(2)))] (125:0:1 - 1)
		IfNotBlocked
		reached[2][61] = 1;
		if (!((((P2 *)_this)->t== -(2))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: t */  (trpt+1)->bup.oval = ((P2 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->t = 0;
		/* merge: goto F(0, 62, 125) */
		reached[2][62] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 84: // STATE 63 - /home/dougct/Spin/Examples/dtp.pml:123 - [((t==-(3)))] (124:0:1 - 1)
		IfNotBlocked
		reached[2][63] = 1;
		if (!((((P2 *)_this)->t== -(3))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: t */  (trpt+1)->bup.oval = ((P2 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->t = 0;
		/* merge: goto s13(0, 64, 124) */
		reached[2][64] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 85: // STATE 65 - /home/dougct/Spin/Examples/dtp.pml:124 - [((t==crcck))] (124:0:1 - 1)
		IfNotBlocked
		reached[2][65] = 1;
		if (!((((P2 *)_this)->t==7)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: t */  (trpt+1)->bup.oval = ((P2 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->t = 0;
		/* merge: goto s13(0, 66, 124) */
		reached[2][66] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 86: // STATE 67 - /home/dougct/Spin/Examples/dtp.pml:130 - [(!(((((((t==zak)||(t==ack))||(t==nak))||(t==-(2)))||(t==-(3)))||(t==crcck))))] (44:0:1 - 1)
		IfNotBlocked
		reached[2][67] = 1;
		if (!( !(((((((((P2 *)_this)->t==1)||(((P2 *)_this)->t==9))||(((P2 *)_this)->t==4))||(((P2 *)_this)->t== -(2)))||(((P2 *)_this)->t== -(3)))||(((P2 *)_this)->t==7)))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: t */  (trpt+1)->bup.oval = ((P2 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->t = 0;
		/* merge: goto s5(0, 68, 44) */
		reached[2][68] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 87: // STATE 72 - /home/dougct/Spin/Examples/dtp.pml:136 - [offset = seqno] (0:0:1 - 2)
		IfNotBlocked
		reached[2][72] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->offset;
		((P2 *)_this)->offset = ((P2 *)_this)->seqno;
#ifdef VAR_RANGES
		logval("sender:offset", ((P2 *)_this)->offset);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 88: // STATE 73 - /home/dougct/Spin/Examples/dtp.pml:137 - [out!zak,offset] (0:0:0 - 1)
		IfNotBlocked
		reached[2][73] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->out]&2)
		{	q_S_check(((P2 *)_this)->out, II);
		}
#endif
		if (q_full(((P2 *)_this)->out))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P2 *)_this)->out);
		sprintf(simtmp, "%d", 1); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P2 *)_this)->offset); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P2 *)_this)->out, 0, 1, ((P2 *)_this)->offset, 2);
		_m = 2; goto P999; /* 0 */
	case 89: // STATE 75 - /home/dougct/Spin/Examples/dtp.pml:141 - [toff = seqno] (0:0:1 - 1)
		IfNotBlocked
		reached[2][75] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->toff;
		((P2 *)_this)->toff = ((P2 *)_this)->seqno;
#ifdef VAR_RANGES
		logval("sender:toff", ((P2 *)_this)->toff);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 90: // STATE 77 - /home/dougct/Spin/Examples/dtp.pml:146 - [retries = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[2][77] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->retries;
		((P2 *)_this)->retries = 0;
#ifdef VAR_RANGES
		logval("sender:retries", ((P2 *)_this)->retries);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 91: // STATE 78 - /home/dougct/Spin/Examples/dtp.pml:148 - [((offset>toff))] (14:0:1 - 1)
		IfNotBlocked
		reached[2][78] = 1;
		if (!((((P2 *)_this)->offset>((P2 *)_this)->toff)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: toff */  (trpt+1)->bup.oval = ((P2 *)_this)->toff;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->toff = 0;
		/* merge: goto s1(0, 79, 14) */
		reached[2][79] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 92: // STATE 80 - /home/dougct/Spin/Examples/dtp.pml:150 - [((offset<=toff))] (96:0:2 - 1)
		IfNotBlocked
		reached[2][80] = 1;
		if (!((((P2 *)_this)->offset<=((P2 *)_this)->toff)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: offset */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->offset;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->offset = 0;
		/* merge: offset = toff(96, 81, 96) */
		reached[2][81] = 1;
		(trpt+1)->bup.ovals[1] = ((P2 *)_this)->offset;
		((P2 *)_this)->offset = ((P2 *)_this)->toff;
#ifdef VAR_RANGES
		logval("sender:offset", ((P2 *)_this)->offset);
#endif
		;
		/* merge: goto s11(96, 82, 96) */
		reached[2][82] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 93: // STATE 86 - /home/dougct/Spin/Examples/dtp.pml:159 - [(!(rcvrrdy))] (14:0:5 - 1)
		IfNotBlocked
		reached[2][86] = 1;
		if (!( !(((int)((P2 *)_this)->rcvrrdy))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: rcvrrdy */  (trpt+1)->bup.ovals = grab_ints(5);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->rcvrrdy;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->rcvrrdy = 0;
		/* merge: rcvrrdy = 1(14, 87, 14) */
		reached[2][87] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P2 *)_this)->rcvrrdy);
		((P2 *)_this)->rcvrrdy = 1;
#ifdef VAR_RANGES
		logval("sender:rcvrrdy", ((int)((P2 *)_this)->rcvrrdy));
#endif
		;
		/* merge: maxretries = 5(14, 88, 14) */
		reached[2][88] = 1;
		(trpt+1)->bup.ovals[2] = ((P2 *)_this)->maxretries;
		((P2 *)_this)->maxretries = 5;
#ifdef VAR_RANGES
		logval("sender:maxretries", ((P2 *)_this)->maxretries);
#endif
		;
		/* merge: retries = 0(14, 89, 14) */
		reached[2][89] = 1;
		(trpt+1)->bup.ovals[3] = ((P2 *)_this)->retries;
		((P2 *)_this)->retries = 0;
#ifdef VAR_RANGES
		logval("sender:retries", ((P2 *)_this)->retries);
#endif
		;
		/* merge: .(goto)(14, 93, 14) */
		reached[2][93] = 1;
		;
		/* merge: state = 1(14, 94, 14) */
		reached[2][94] = 1;
		(trpt+1)->bup.ovals[4] = ((P2 *)_this)->state;
		((P2 *)_this)->state = 1;
#ifdef VAR_RANGES
		logval("sender:state", ((P2 *)_this)->state);
#endif
		;
		/* merge: goto s1(14, 95, 14) */
		reached[2][95] = 1;
		;
		_m = 3; goto P999; /* 6 */
	case 94: // STATE 90 - /home/dougct/Spin/Examples/dtp.pml:164 - [(rcvrrdy)] (0:0:0 - 1)
		IfNotBlocked
		reached[2][90] = 1;
		if (!(((int)((P2 *)_this)->rcvrrdy)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 95: // STATE 91 - /home/dougct/Spin/Examples/dtp.pml:165 - [(1)] (14:0:1 - 1)
		IfNotBlocked
		reached[2][91] = 1;
		if (!(1))
			continue;
		/* merge: .(goto)(14, 93, 14) */
		reached[2][93] = 1;
		;
		/* merge: state = 1(14, 94, 14) */
		reached[2][94] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->state;
		((P2 *)_this)->state = 1;
#ifdef VAR_RANGES
		logval("sender:state", ((P2 *)_this)->state);
#endif
		;
		/* merge: goto s1(14, 95, 14) */
		reached[2][95] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 96: // STATE 94 - /home/dougct/Spin/Examples/dtp.pml:167 - [state = 1] (0:14:1 - 3)
		IfNotBlocked
		reached[2][94] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->state;
		((P2 *)_this)->state = 1;
#ifdef VAR_RANGES
		logval("sender:state", ((P2 *)_this)->state);
#endif
		;
		/* merge: goto s1(14, 95, 14) */
		reached[2][95] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 97: // STATE 97 - /home/dougct/Spin/Examples/dtp.pml:173 - [toff = seqno] (0:0:1 - 1)
		IfNotBlocked
		reached[2][97] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->toff;
		((P2 *)_this)->toff = ((P2 *)_this)->seqno;
#ifdef VAR_RANGES
		logval("sender:toff", ((P2 *)_this)->toff);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 98: // STATE 98 - /home/dougct/Spin/Examples/dtp.pml:175 - [((toff>=offset))] (85:0:0 - 1)
		IfNotBlocked
		reached[2][98] = 1;
		if (!((((P2 *)_this)->toff>=((P2 *)_this)->offset)))
			continue;
		/* merge: goto s10(0, 99, 85) */
		reached[2][99] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 99: // STATE 100 - /home/dougct/Spin/Examples/dtp.pml:177 - [((toff<offset))] (107:0:2 - 1)
		IfNotBlocked
		reached[2][100] = 1;
		if (!((((P2 *)_this)->toff<((P2 *)_this)->offset)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: offset */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->offset;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->offset = 0;
		/* merge: .(goto)(107, 102, 107) */
		reached[2][102] = 1;
		;
		/* merge: retries = (retries+1)(107, 103, 107) */
		reached[2][103] = 1;
		(trpt+1)->bup.ovals[1] = ((P2 *)_this)->retries;
		((P2 *)_this)->retries = (((P2 *)_this)->retries+1);
#ifdef VAR_RANGES
		logval("sender:retries", ((P2 *)_this)->retries);
#endif
		;
		_m = 3; goto P999; /* 2 */
	case 100: // STATE 103 - /home/dougct/Spin/Examples/dtp.pml:179 - [retries = (retries+1)] (0:107:1 - 2)
		IfNotBlocked
		reached[2][103] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->retries;
		((P2 *)_this)->retries = (((P2 *)_this)->retries+1);
#ifdef VAR_RANGES
		logval("sender:retries", ((P2 *)_this)->retries);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 101: // STATE 104 - /home/dougct/Spin/Examples/dtp.pml:181 - [((retries>=maxretries))] (44:0:2 - 1)
		IfNotBlocked
		reached[2][104] = 1;
		if (!((((P2 *)_this)->retries>=((P2 *)_this)->maxretries)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: retries */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->retries;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->retries = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 1: maxretries */  (trpt+1)->bup.ovals[1] = ((P2 *)_this)->maxretries;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->maxretries = 0;
		/* merge: goto s5(0, 105, 44) */
		reached[2][105] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 102: // STATE 106 - /home/dougct/Spin/Examples/dtp.pml:183 - [((retries<maxretries))] (96:0:1 - 1)
		IfNotBlocked
		reached[2][106] = 1;
		if (!((((P2 *)_this)->retries<((P2 *)_this)->maxretries)))
			continue;
		/* merge: .(goto)(96, 108, 96) */
		reached[2][108] = 1;
		;
		/* merge: offset = toff(96, 109, 96) */
		reached[2][109] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->offset;
		((P2 *)_this)->offset = ((P2 *)_this)->toff;
#ifdef VAR_RANGES
		logval("sender:offset", ((P2 *)_this)->offset);
#endif
		;
		/* merge: goto s11(96, 110, 96) */
		reached[2][110] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 103: // STATE 109 - /home/dougct/Spin/Examples/dtp.pml:185 - [offset = toff] (0:96:1 - 2)
		IfNotBlocked
		reached[2][109] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->offset;
		((P2 *)_this)->offset = ((P2 *)_this)->toff;
#ifdef VAR_RANGES
		logval("sender:offset", ((P2 *)_this)->offset);
#endif
		;
		/* merge: goto s11(96, 110, 96) */
		reached[2][110] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 104: // STATE 112 - /home/dougct/Spin/Examples/dtp.pml:192 - [((retries>=maxretries))] (44:0:2 - 1)
		IfNotBlocked
		reached[2][112] = 1;
		if (!((((P2 *)_this)->retries>=((P2 *)_this)->maxretries)))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: retries */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->retries;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->retries = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 1: maxretries */  (trpt+1)->bup.ovals[1] = ((P2 *)_this)->maxretries;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->maxretries = 0;
		/* merge: goto s5(0, 113, 44) */
		reached[2][113] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 105: // STATE 114 - /home/dougct/Spin/Examples/dtp.pml:194 - [((retries<maxretries))] (0:0:0 - 1)
		IfNotBlocked
		reached[2][114] = 1;
		if (!((((P2 *)_this)->retries<((P2 *)_this)->maxretries)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 106: // STATE 115 - /home/dougct/Spin/Examples/dtp.pml:196 - [(rcvrrdy)] (14:0:1 - 1)
		IfNotBlocked
		reached[2][115] = 1;
		if (!(((int)((P2 *)_this)->rcvrrdy)))
			continue;
		/* merge: state = 1(14, 116, 14) */
		reached[2][116] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->state;
		((P2 *)_this)->state = 1;
#ifdef VAR_RANGES
		logval("sender:state", ((P2 *)_this)->state);
#endif
		;
		/* merge: .(goto)(14, 120, 14) */
		reached[2][120] = 1;
		;
		/* merge: goto s1(14, 121, 14) */
		reached[2][121] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 107: // STATE 117 - /home/dougct/Spin/Examples/dtp.pml:197 - [(!(rcvrrdy))] (14:0:1 - 1)
		IfNotBlocked
		reached[2][117] = 1;
		if (!( !(((int)((P2 *)_this)->rcvrrdy))))
			continue;
		/* merge: state = 0(14, 118, 14) */
		reached[2][118] = 1;
		(trpt+1)->bup.oval = ((P2 *)_this)->state;
		((P2 *)_this)->state = 0;
#ifdef VAR_RANGES
		logval("sender:state", ((P2 *)_this)->state);
#endif
		;
		/* merge: .(goto)(14, 120, 14) */
		reached[2][120] = 1;
		;
		/* merge: goto s1(14, 121, 14) */
		reached[2][121] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 108: // STATE 121 - /home/dougct/Spin/Examples/dtp.pml:199 - [goto s1] (0:14:0 - 3)
		IfNotBlocked
		reached[2][121] = 1;
		;
		_m = 3; goto P999; /* 0 */
	case 109: // STATE 125 - /home/dougct/Spin/Examples/dtp.pml:204 - [assert(0)] (0:0:0 - 4)
		IfNotBlocked
		reached[2][125] = 1;
		spin_assert(0, "0", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 110: // STATE 127 - /home/dougct/Spin/Examples/dtp.pml:207 - [inp?t,seqno] (0:0:4 - 1)
		reached[2][127] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P2 *)_this)->inp]&1)
		{	q_R_check(((P2 *)_this)->inp, II);
		}
#endif
		if (q_len(((P2 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P2 *)_this)->t;
		(trpt+1)->bup.ovals[1] = ((P2 *)_this)->seqno;
		;
		((P2 *)_this)->t = qrecv(((P2 *)_this)->inp, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("sender:t", ((P2 *)_this)->t);
#endif
		;
		((P2 *)_this)->seqno = qrecv(((P2 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("sender:seqno", ((P2 *)_this)->seqno);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P2 *)_this)->inp);
			sprintf(simtmp, "%d", ((P2 *)_this)->t); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P2 *)_this)->seqno); strcat(simvals, simtmp);
		}
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: t */  (trpt+1)->bup.ovals[2] = ((P2 *)_this)->t;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->t = 0;
		if (TstOnly) return 1; /* TT */
		/* dead 2: seqno */  (trpt+1)->bup.ovals[3] = ((P2 *)_this)->seqno;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P2 *)_this)->seqno = 0;
		_m = 4; goto P999; /* 0 */
	case 111: // STATE 131 - /home/dougct/Spin/Examples/dtp.pml:208 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[2][131] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC channel */
	case 112: // STATE 1 - /home/dougct/Spin/Examples/dtp.pml:32 - [inp?a,b] (0:0:2 - 1)
		reached[1][1] = 1;
		
#if !defined(XUSAFE) && !defined(NOREDUCE)
		if (q_claim[((P1 *)_this)->inp]&1)
		{	q_R_check(((P1 *)_this)->inp, II);
		}
#endif
		if (q_len(((P1 *)_this)->inp) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P1 *)_this)->a;
		(trpt+1)->bup.ovals[1] = ((P1 *)_this)->b;
		;
		((P1 *)_this)->a = qrecv(((P1 *)_this)->inp, XX-1, 0, 0);
#ifdef VAR_RANGES
		logval("channel:a", ((P1 *)_this)->a);
#endif
		;
		((P1 *)_this)->b = qrecv(((P1 *)_this)->inp, XX-1, 1, 1);
#ifdef VAR_RANGES
		logval("channel:b", ((P1 *)_this)->b);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P1 *)_this)->inp);
			sprintf(simtmp, "%d", ((P1 *)_this)->a); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P1 *)_this)->b); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 113: // STATE 2 - /home/dougct/Spin/Examples/dtp.pml:34 - [out!a,b] (0:0:0 - 1)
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
		sprintf(simtmp, "%d", ((P1 *)_this)->a); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P1 *)_this)->b); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, ((P1 *)_this)->a, ((P1 *)_this)->b, 2);
		_m = 2; goto P999; /* 0 */
	case 114: // STATE 3 - /home/dougct/Spin/Examples/dtp.pml:35 - [(((cnt==0)&&(a!=zak)))] (5:0:2 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		if (!(((((int)((P1 *)_this)->cnt)==0)&&(((P1 *)_this)->a!=1))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: a */  (trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((P1 *)_this)->a;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->a = 0;
		/* merge: cnt = (cnt+1)(0, 4, 5) */
		reached[1][4] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->cnt);
		((P1 *)_this)->cnt = (((int)((P1 *)_this)->cnt)+1);
#ifdef VAR_RANGES
		logval("channel:cnt", ((int)((P1 *)_this)->cnt));
#endif
		;
		_m = 3; goto P999; /* 1 */
	case 115: // STATE 5 - /home/dougct/Spin/Examples/dtp.pml:35 - [out!crcck,b] (0:0:0 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		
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
		sprintf(simtmp, "%d", 7); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P1 *)_this)->b); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P1 *)_this)->out, 0, 7, ((P1 *)_this)->b, 2);
		_m = 2; goto P999; /* 0 */
	case 116: // STATE 11 - /home/dougct/Spin/Examples/dtp.pml:43 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][11] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC :init: */
	case 117: // STATE 1 - /home/dougct/Spin/Examples/dtp.pml:21 - [(run sender(RtoS,StoC))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!(addproc(II, 1, 2, now.RtoS, now.StoC)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 118: // STATE 2 - /home/dougct/Spin/Examples/dtp.pml:22 - [(run channel(StoC,CtoR))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!(addproc(II, 1, 1, now.StoC, now.CtoR)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 119: // STATE 3 - /home/dougct/Spin/Examples/dtp.pml:23 - [(run receiver(CtoR,RtoS))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (!(addproc(II, 1, 3, now.CtoR, now.RtoS)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 120: // STATE 5 - /home/dougct/Spin/Examples/dtp.pml:25 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][5] = 1;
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

