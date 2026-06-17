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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:78 - [((depth<4))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		if (!((((int)((P1 *)_this)->depth)<4)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:80 - [nodes[this].op = NoOp] (0:0:1 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].op;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].op = 3;
#ifdef VAR_RANGES
		logval("nodes[:init::this].op", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].op);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:81 - [nodes[this].op = UnOp] (0:0:1 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].op;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].op = 2;
#ifdef VAR_RANGES
		logval("nodes[:init::this].op", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].op);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:82 - [next = (next+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->next);
		((P1 *)_this)->next = (((int)((P1 *)_this)->next)+1);
#ifdef VAR_RANGES
		logval(":init::next", ((int)((P1 *)_this)->next));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:83 - [nodes[this].f = next] (0:0:1 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		(trpt+1)->bup.oval = ((int)now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].f);
		now.nodes[ Index(((P1 *)_this)->this, 31) ].f = ((int)((P1 *)_this)->next);
#ifdef VAR_RANGES
		logval("nodes[:init::this].f", ((int)now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].f));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 6 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:85 - [nodes[this].act = Always] (0:0:1 - 1)
		IfNotBlocked
		reached[1][6] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = 12;
#ifdef VAR_RANGES
		logval("nodes[:init::this].act", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 7 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:86 - [nodes[this].act = Eventually] (0:0:1 - 1)
		IfNotBlocked
		reached[1][7] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = 11;
#ifdef VAR_RANGES
		logval("nodes[:init::this].act", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 8 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:87 - [nodes[this].act = Next] (0:0:1 - 1)
		IfNotBlocked
		reached[1][8] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = 10;
#ifdef VAR_RANGES
		logval("nodes[:init::this].act", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 9 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:88 - [nodes[this].act = Not] (0:0:1 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = 9;
#ifdef VAR_RANGES
		logval("nodes[:init::this].act", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 12 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:90 - [nodes[this].op = BiOp] (0:0:1 - 1)
		IfNotBlocked
		reached[1][12] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].op;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].op = 1;
#ifdef VAR_RANGES
		logval("nodes[:init::this].op", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].op);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 13 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:91 - [next = (next+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][13] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->next);
		((P1 *)_this)->next = (((int)((P1 *)_this)->next)+1);
#ifdef VAR_RANGES
		logval(":init::next", ((int)((P1 *)_this)->next));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 14 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:91 - [nodes[this].f = next] (0:0:1 - 1)
		IfNotBlocked
		reached[1][14] = 1;
		(trpt+1)->bup.oval = ((int)now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].f);
		now.nodes[ Index(((P1 *)_this)->this, 31) ].f = ((int)((P1 *)_this)->next);
#ifdef VAR_RANGES
		logval("nodes[:init::this].f", ((int)now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].f));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 15 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:92 - [next = (next+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][15] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->next);
		((P1 *)_this)->next = (((int)((P1 *)_this)->next)+1);
#ifdef VAR_RANGES
		logval(":init::next", ((int)((P1 *)_this)->next));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 16: // STATE 16 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:92 - [nodes[this].g = next] (0:0:1 - 1)
		IfNotBlocked
		reached[1][16] = 1;
		(trpt+1)->bup.oval = ((int)now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].g);
		now.nodes[ Index(((P1 *)_this)->this, 31) ].g = ((int)((P1 *)_this)->next);
#ifdef VAR_RANGES
		logval("nodes[:init::this].g", ((int)now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].g));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 17 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:94 - [nodes[this].act = Until] (0:0:1 - 1)
		IfNotBlocked
		reached[1][17] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = 8;
#ifdef VAR_RANGES
		logval("nodes[:init::this].act", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 18 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:95 - [nodes[this].act = And] (0:0:1 - 1)
		IfNotBlocked
		reached[1][18] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = 7;
#ifdef VAR_RANGES
		logval("nodes[:init::this].act", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 19: // STATE 19 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:96 - [nodes[this].act = Or] (0:0:1 - 1)
		IfNotBlocked
		reached[1][19] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = 6;
#ifdef VAR_RANGES
		logval("nodes[:init::this].act", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 20: // STATE 20 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:97 - [nodes[this].act = Implies] (0:0:1 - 1)
		IfNotBlocked
		reached[1][20] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = 5;
#ifdef VAR_RANGES
		logval("nodes[:init::this].act", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 21: // STATE 21 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:98 - [nodes[this].act = Equiv] (0:0:1 - 1)
		IfNotBlocked
		reached[1][21] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].act = 4;
#ifdef VAR_RANGES
		logval("nodes[:init::this].act", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].act);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 22: // STATE 26 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:103 - [((this==next))] (53:0:0 - 1)
		IfNotBlocked
		reached[1][26] = 1;
		if (!((((int)((P1 *)_this)->this)==((int)((P1 *)_this)->next))))
			continue;
		/* merge: goto :b0(53, 27, 53) */
		reached[1][27] = 1;
		;
		/* merge: assert((this!=31))(53, 51, 53) */
		reached[1][51] = 1;
		spin_assert((((int)((P1 *)_this)->this)!=31), "(this!=31)", II, tt, t);
		/* merge: printf('ltl { ')(53, 52, 53) */
		reached[1][52] = 1;
		Printf("ltl { ");
		_m = 3; goto P999; /* 3 */
	case 23: // STATE 31 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:108 - [((dpth==this))] (48:0:4 - 1)
		IfNotBlocked
		reached[1][31] = 1;
		if (!((((int)((P1 *)_this)->dpth)==((int)((P1 *)_this)->this))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: dpth */  (trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P1 *)_this)->dpth;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->dpth = 0;
		/* merge: dpth = next(48, 32, 48) */
		reached[1][32] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P1 *)_this)->dpth);
		((P1 *)_this)->dpth = ((int)((P1 *)_this)->next);
#ifdef VAR_RANGES
		logval(":init::dpth", ((int)((P1 *)_this)->dpth));
#endif
		;
		/* merge: depth = (depth+1)(48, 33, 48) */
		reached[1][33] = 1;
		(trpt+1)->bup.ovals[2] = ((int)((P1 *)_this)->depth);
		((P1 *)_this)->depth = (((int)((P1 *)_this)->depth)+1);
#ifdef VAR_RANGES
		logval(":init::depth", ((int)((P1 *)_this)->depth));
#endif
		;
		/* merge: .(goto)(48, 36, 48) */
		reached[1][36] = 1;
		;
		/* merge: this = (this+1)(48, 37, 48) */
		reached[1][37] = 1;
		(trpt+1)->bup.ovals[3] = ((int)((P1 *)_this)->this);
		((P1 *)_this)->this = (((int)((P1 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval(":init::this", ((int)((P1 *)_this)->this));
#endif
		;
		/* merge: .(goto)(0, 49, 48) */
		reached[1][49] = 1;
		;
		_m = 3; goto P999; /* 5 */
	case 24: // STATE 37 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:112 - [this = (this+1)] (0:48:1 - 3)
		IfNotBlocked
		reached[1][37] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->this);
		((P1 *)_this)->this = (((int)((P1 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval(":init::this", ((int)((P1 *)_this)->this));
#endif
		;
		/* merge: .(goto)(0, 49, 48) */
		reached[1][49] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 25: // STATE 39 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:116 - [((this<=next))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][39] = 1;
		if (!((((int)((P1 *)_this)->this)<=((int)((P1 *)_this)->next))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 26: // STATE 40 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:116 - [nodes[this].op = NoOp] (0:0:1 - 1)
		IfNotBlocked
		reached[1][40] = 1;
		(trpt+1)->bup.oval = now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].op;
		now.nodes[ Index(((P1 *)_this)->this, 31) ].op = 3;
#ifdef VAR_RANGES
		logval("nodes[:init::this].op", now.nodes[ Index(((int)((P1 *)_this)->this), 31) ].op);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 27: // STATE 41 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:116 - [this = (this+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][41] = 1;
		(trpt+1)->bup.oval = ((int)((P1 *)_this)->this);
		((P1 *)_this)->this = (((int)((P1 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval(":init::this", ((int)((P1 *)_this)->this));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 28: // STATE 51 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:121 - [assert((this!=31))] (0:53:0 - 7)
		IfNotBlocked
		reached[1][51] = 1;
		spin_assert((((int)((P1 *)_this)->this)!=31), "(this!=31)", II, tt, t);
		/* merge: printf('ltl { ')(53, 52, 53) */
		reached[1][52] = 1;
		Printf("ltl { ");
		_m = 3; goto P999; /* 1 */
	case 29: // STATE 53 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:124 - [(run view(0,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[1][53] = 1;
		if (!(addproc(II, 1, 0, 0, ((int)((P1 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P1 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P1 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 30: // STATE 54 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:125 - [((_nr_pr==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][54] = 1;
		if (!((((int)now._nr_pr)==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 31: // STATE 55 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:126 - [printf(' }\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[1][55] = 1;
		Printf(" }\n");
		_m = 3; goto P999; /* 0 */
	case 32: // STATE 56 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:128 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][56] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC view */
	case 33: // STATE 1 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:42 - [((this<=next))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		if (!((((int)((P0 *)_this)->this)<=((int)((P0 *)_this)->next))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 34: // STATE 2 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:44 - [((nodes[this].op==UnOp))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].op==2)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 35: // STATE 3 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:46 - [((nodes[this].act==Always))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].act==12)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 36: // STATE 4 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:46 - [printf('[]')] (0:6:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		Printf("[]");
		/* merge: printf(' (')(6, 5, 6) */
		reached[0][5] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 1 */
	case 37: // STATE 6 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:46 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 38: // STATE 7 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:46 - [(run view(nodes[this].f,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].f), ((int)((P0 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P0 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 39: // STATE 8 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:46 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 40: // STATE 9 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:46 - [printf(') ')] (0:106:2 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		Printf(") ");
		/* merge: .(goto)(106, 32, 106) */
		reached[0][32] = 1;
		;
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 41: // STATE 10 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:47 - [((nodes[this].act==Eventually))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].act==11)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 42: // STATE 11 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:47 - [printf('<>')] (0:13:0 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		Printf("<>");
		/* merge: printf(' (')(13, 12, 13) */
		reached[0][12] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 1 */
	case 43: // STATE 13 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:47 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][13] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 44: // STATE 14 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:47 - [(run view(nodes[this].f,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].f), ((int)((P0 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P0 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 45: // STATE 15 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:47 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][15] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 46: // STATE 16 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:47 - [printf(') ')] (0:106:2 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		Printf(") ");
		/* merge: .(goto)(106, 32, 106) */
		reached[0][32] = 1;
		;
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 47: // STATE 17 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:48 - [((nodes[this].act==Next))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][17] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].act==10)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 48: // STATE 18 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:48 - [printf('X')] (0:20:0 - 1)
		IfNotBlocked
		reached[0][18] = 1;
		Printf("X");
		/* merge: printf(' (')(20, 19, 20) */
		reached[0][19] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 1 */
	case 49: // STATE 20 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:48 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][20] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 50: // STATE 21 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:48 - [(run view(nodes[this].f,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][21] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].f), ((int)((P0 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P0 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 51: // STATE 22 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:48 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][22] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 52: // STATE 23 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:48 - [printf(') ')] (0:106:2 - 1)
		IfNotBlocked
		reached[0][23] = 1;
		Printf(") ");
		/* merge: .(goto)(106, 32, 106) */
		reached[0][32] = 1;
		;
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 53: // STATE 24 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:49 - [((nodes[this].act==Not))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][24] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].act==9)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 54: // STATE 25 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:49 - [printf('!')] (0:27:0 - 1)
		IfNotBlocked
		reached[0][25] = 1;
		Printf("!");
		/* merge: printf(' (')(27, 26, 27) */
		reached[0][26] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 1 */
	case 55: // STATE 27 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:49 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][27] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 56: // STATE 28 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:49 - [(run view(nodes[this].f,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][28] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].f), ((int)((P0 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P0 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 57: // STATE 29 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:49 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][29] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 58: // STATE 30 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:49 - [printf(') ')] (0:106:2 - 1)
		IfNotBlocked
		reached[0][30] = 1;
		Printf(") ");
		/* merge: .(goto)(106, 32, 106) */
		reached[0][32] = 1;
		;
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 59: // STATE 33 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:52 - [((nodes[this].op==BiOp))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][33] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].op==1)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 60: // STATE 34 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [((nodes[this].act==Until))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][34] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].act==8)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 61: // STATE 35 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [printf(' (')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][35] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 0 */
	case 62: // STATE 36 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][36] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 63: // STATE 37 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [(run view(nodes[this].f,next))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][37] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].f), ((int)((P0 *)_this)->next))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 64: // STATE 38 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][38] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 65: // STATE 39 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [printf(') ')] (0:42:0 - 1)
		IfNotBlocked
		reached[0][39] = 1;
		Printf(") ");
		/* merge: printf('U')(42, 40, 42) */
		reached[0][40] = 1;
		Printf("U");
		/* merge: printf(' (')(42, 41, 42) */
		reached[0][41] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 2 */
	case 66: // STATE 42 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][42] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 67: // STATE 43 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [(run view(nodes[this].g,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][43] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].g), ((int)((P0 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P0 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 68: // STATE 44 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][44] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 69: // STATE 45 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:54 - [printf(') ')] (0:106:2 - 1)
		IfNotBlocked
		reached[0][45] = 1;
		Printf(") ");
		/* merge: .(goto)(106, 95, 106) */
		reached[0][95] = 1;
		;
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 70: // STATE 46 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [((nodes[this].act==And))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][46] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].act==7)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 71: // STATE 47 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [printf(' (')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][47] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 0 */
	case 72: // STATE 48 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][48] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 73: // STATE 49 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [(run view(nodes[this].f,next))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][49] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].f), ((int)((P0 *)_this)->next))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 74: // STATE 50 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][50] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 75: // STATE 51 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [printf(') ')] (0:54:0 - 1)
		IfNotBlocked
		reached[0][51] = 1;
		Printf(") ");
		/* merge: printf('&&')(54, 52, 54) */
		reached[0][52] = 1;
		Printf("&&");
		/* merge: printf(' (')(54, 53, 54) */
		reached[0][53] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 2 */
	case 76: // STATE 54 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][54] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 77: // STATE 55 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [(run view(nodes[this].g,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][55] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].g), ((int)((P0 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P0 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 78: // STATE 56 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][56] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 79: // STATE 57 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:55 - [printf(') ')] (0:106:2 - 1)
		IfNotBlocked
		reached[0][57] = 1;
		Printf(") ");
		/* merge: .(goto)(106, 95, 106) */
		reached[0][95] = 1;
		;
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 80: // STATE 58 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [((nodes[this].act==Or))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][58] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].act==6)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 81: // STATE 59 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [printf(' (')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][59] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 0 */
	case 82: // STATE 60 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][60] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 83: // STATE 61 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [(run view(nodes[this].f,next))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][61] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].f), ((int)((P0 *)_this)->next))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 84: // STATE 62 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][62] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 85: // STATE 63 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [printf(') ')] (0:66:0 - 1)
		IfNotBlocked
		reached[0][63] = 1;
		Printf(") ");
		/* merge: printf('||')(66, 64, 66) */
		reached[0][64] = 1;
		Printf("||");
		/* merge: printf(' (')(66, 65, 66) */
		reached[0][65] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 2 */
	case 86: // STATE 66 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][66] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 87: // STATE 67 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [(run view(nodes[this].g,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][67] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].g), ((int)((P0 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P0 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 88: // STATE 68 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][68] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 89: // STATE 69 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:56 - [printf(') ')] (0:106:2 - 1)
		IfNotBlocked
		reached[0][69] = 1;
		Printf(") ");
		/* merge: .(goto)(106, 95, 106) */
		reached[0][95] = 1;
		;
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 90: // STATE 70 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [((nodes[this].act==Implies))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][70] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].act==5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 91: // STATE 71 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [printf(' (')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][71] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 0 */
	case 92: // STATE 72 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][72] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 93: // STATE 73 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [(run view(nodes[this].f,next))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][73] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].f), ((int)((P0 *)_this)->next))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 94: // STATE 74 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][74] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 95: // STATE 75 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [printf(') ')] (0:78:0 - 1)
		IfNotBlocked
		reached[0][75] = 1;
		Printf(") ");
		/* merge: printf('->')(78, 76, 78) */
		reached[0][76] = 1;
		Printf("->");
		/* merge: printf(' (')(78, 77, 78) */
		reached[0][77] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 2 */
	case 96: // STATE 78 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][78] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 97: // STATE 79 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [(run view(nodes[this].g,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][79] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].g), ((int)((P0 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P0 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 98: // STATE 80 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][80] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 99: // STATE 81 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:57 - [printf(') ')] (0:106:2 - 1)
		IfNotBlocked
		reached[0][81] = 1;
		Printf(") ");
		/* merge: .(goto)(106, 95, 106) */
		reached[0][95] = 1;
		;
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 100: // STATE 82 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [((nodes[this].act==Equiv))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][82] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].act==4)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 101: // STATE 83 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [printf(' (')] (0:0:0 - 1)
		IfNotBlocked
		reached[0][83] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 0 */
	case 102: // STATE 84 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][84] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 103: // STATE 85 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [(run view(nodes[this].f,next))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][85] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].f), ((int)((P0 *)_this)->next))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 104: // STATE 86 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][86] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 105: // STATE 87 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [printf(') ')] (0:90:0 - 1)
		IfNotBlocked
		reached[0][87] = 1;
		Printf(") ");
		/* merge: printf('<->')(90, 88, 90) */
		reached[0][88] = 1;
		Printf("<->");
		/* merge: printf(' (')(90, 89, 90) */
		reached[0][89] = 1;
		Printf(" (");
		_m = 3; goto P999; /* 2 */
	case 106: // STATE 90 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [n = _nr_pr] (0:0:1 - 1)
		IfNotBlocked
		reached[0][90] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->n);
		((P0 *)_this)->n = ((int)now._nr_pr);
#ifdef VAR_RANGES
		logval("view:n", ((int)((P0 *)_this)->n));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 107: // STATE 91 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [(run view(nodes[this].g,next))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][91] = 1;
		if (!(addproc(II, 1, 0, ((int)now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].g), ((int)((P0 *)_this)->next))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: next */  (trpt+1)->bup.oval = ((P0 *)_this)->next;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->next = 0;
		_m = 3; goto P999; /* 0 */
	case 108: // STATE 92 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [((n==_nr_pr))] (0:0:1 - 1)
		IfNotBlocked
		reached[0][92] = 1;
		if (!((((int)((P0 *)_this)->n)==((int)now._nr_pr))))
			continue;
		if (TstOnly) return 1; /* TT */
		/* dead 1: n */  (trpt+1)->bup.oval = ((P0 *)_this)->n;
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->n = 0;
		_m = 3; goto P999; /* 0 */
	case 109: // STATE 93 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:58 - [printf(') ')] (0:106:2 - 1)
		IfNotBlocked
		reached[0][93] = 1;
		Printf(") ");
		/* merge: .(goto)(106, 95, 106) */
		reached[0][95] = 1;
		;
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 4 */
	case 110: // STATE 96 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:61 - [((nodes[this].op==NoOp))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][96] = 1;
		if (!((now.nodes[ Index(((int)((P0 *)_this)->this), 31) ].op==3)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 111: // STATE 97 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:62 - [printf('p%d ',this)] (0:106:2 - 1)
		IfNotBlocked
		reached[0][97] = 1;
		Printf("p%d ", ((int)((P0 *)_this)->this));
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 112: // STATE 99 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:64 - [assert(0)] (0:106:2 - 1)
		IfNotBlocked
		reached[0][99] = 1;
		spin_assert(0, "0", II, tt, t);
		/* merge: .(goto)(106, 101, 106) */
		reached[0][101] = 1;
		;
		/* merge: this = (this+1)(106, 102, 106) */
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 113: // STATE 102 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:66 - [this = (this+1)] (0:106:2 - 14)
		IfNotBlocked
		reached[0][102] = 1;
		(trpt+1)->bup.ovals = grab_ints(2);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->this);
		((P0 *)_this)->this = (((int)((P0 *)_this)->this)+1);
#ifdef VAR_RANGES
		logval("view:this", ((int)((P0 *)_this)->this));
#endif
		;
		if (TstOnly) return 1; /* TT */
		/* dead 2: this */  
#ifdef HAS_CODE
		if (!readtrail)
#endif
			((P0 *)_this)->this = 0;
		/* merge: .(goto)(0, 105, 106) */
		reached[0][105] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 114: // STATE 106 - /home/dougct/Spin/Examples/LTL/ltl_gen.pml:69 - [-end-] (0:0:0 - 3)
		IfNotBlocked
		reached[0][106] = 1;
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

