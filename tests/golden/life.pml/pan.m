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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/life.pml:85 - [board[(((((1-which)*5)*5)+(2*5))+1)] = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[1][1] = 1;
		(trpt+1)->bup.oval = ((int)now.board[ Index((((((1-now.which)*5)*5)+(2*5))+1), 72) ]);
		now.board[ Index((((((1-now.which)*5)*5)+(2*5))+1), 72) ] = 1;
#ifdef VAR_RANGES
		logval("board[(((((1-which)*5)*5)+(2*5))+1)]", ((int)now.board[ Index((((((1-now.which)*5)*5)+(2*5))+1), 72) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/life.pml:86 - [board[(((((1-which)*5)*5)+(2*5))+2)] = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[1][2] = 1;
		(trpt+1)->bup.oval = ((int)now.board[ Index((((((1-now.which)*5)*5)+(2*5))+2), 72) ]);
		now.board[ Index((((((1-now.which)*5)*5)+(2*5))+2), 72) ] = 1;
#ifdef VAR_RANGES
		logval("board[(((((1-which)*5)*5)+(2*5))+2)]", ((int)now.board[ Index((((((1-now.which)*5)*5)+(2*5))+2), 72) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/life.pml:87 - [board[(((((1-which)*5)*5)+(2*5))+3)] = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[1][3] = 1;
		(trpt+1)->bup.oval = ((int)now.board[ Index((((((1-now.which)*5)*5)+(2*5))+3), 72) ]);
		now.board[ Index((((((1-now.which)*5)*5)+(2*5))+3), 72) ] = 1;
#ifdef VAR_RANGES
		logval("board[(((((1-which)*5)*5)+(2*5))+3)]", ((int)now.board[ Index((((((1-now.which)*5)*5)+(2*5))+3), 72) ]));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/life.pml:90 - [x = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[1][4] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->x;
		((P1 *)_this)->x = 1;
#ifdef VAR_RANGES
		logval(":init::x", ((P1 *)_this)->x);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/life.pml:92 - [((x<5))] (12:0:1 - 1)
		IfNotBlocked
		reached[1][5] = 1;
		if (!((((P1 *)_this)->x<5)))
			continue;
		/* merge: y = 1(0, 6, 12) */
		reached[1][6] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->y;
		((P1 *)_this)->y = 1;
#ifdef VAR_RANGES
		logval(":init::y", ((P1 *)_this)->y);
#endif
		;
		/* merge: .(goto)(0, 13, 12) */
		reached[1][13] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 8: // STATE 7 - /home/dougct/Spin/Examples/life.pml:95 - [((y<5))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][7] = 1;
		if (!((((P1 *)_this)->y<5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 8 - /home/dougct/Spin/Examples/life.pml:95 - [(run cell(x,y))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][8] = 1;
		if (!(addproc(II, 1, 0, ((P1 *)_this)->x, ((P1 *)_this)->y)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 9 - /home/dougct/Spin/Examples/life.pml:95 - [y = (y+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][9] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->y;
		((P1 *)_this)->y = (((P1 *)_this)->y+1);
#ifdef VAR_RANGES
		logval(":init::y", ((P1 *)_this)->y);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 15 - /home/dougct/Spin/Examples/life.pml:98 - [x = (x+1)] (0:18:1 - 3)
		IfNotBlocked
		reached[1][15] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->x;
		((P1 *)_this)->x = (((P1 *)_this)->x+1);
#ifdef VAR_RANGES
		logval(":init::x", ((P1 *)_this)->x);
#endif
		;
		/* merge: .(goto)(0, 19, 18) */
		reached[1][19] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 12: // STATE 22 - /home/dougct/Spin/Examples/life.pml:104 - [((moveall==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][22] = 1;
		if (!((now.moveall==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 23 - /home/dougct/Spin/Examples/life.pml:105 - [which = (1-which)] (0:0:1 - 1)
		IfNotBlocked
		reached[1][23] = 1;
		(trpt+1)->bup.oval = now.which;
		now.which = (1-now.which);
#ifdef VAR_RANGES
		logval("which", now.which);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 24 - /home/dougct/Spin/Examples/life.pml:13 - [x = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[1][24] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->x;
		((P1 *)_this)->x = 0;
#ifdef VAR_RANGES
		logval(":init::x", ((P1 *)_this)->x);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 15: // STATE 25 - /home/dougct/Spin/Examples/life.pml:15 - [((x<5))] (39:0:1 - 1)
		IfNotBlocked
		reached[1][25] = 1;
		if (!((((P1 *)_this)->x<5)))
			continue;
		/* merge: y = 0(39, 26, 39) */
		reached[1][26] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->y;
		((P1 *)_this)->y = 0;
#ifdef VAR_RANGES
		logval(":init::y", ((P1 *)_this)->y);
#endif
		;
		/* merge: printf('|')(39, 27, 39) */
		reached[1][27] = 1;
		Printf("|");
		/* merge: .(goto)(0, 40, 39) */
		reached[1][40] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 16: // STATE 28 - /home/dougct/Spin/Examples/life.pml:18 - [((y<5))] (0:0:0 - 1)
		IfNotBlocked
		reached[1][28] = 1;
		if (!((((P1 *)_this)->y<5)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 17: // STATE 29 - /home/dougct/Spin/Examples/life.pml:20 - [(board[((((which*5)*5)+(x*5))+y)])] (0:0:0 - 1)
		IfNotBlocked
		reached[1][29] = 1;
		if (!(((int)now.board[ Index(((((now.which*5)*5)+(((P1 *)_this)->x*5))+((P1 *)_this)->y), 72) ])))
			continue;
		_m = 3; goto P999; /* 0 */
	case 18: // STATE 30 - /home/dougct/Spin/Examples/life.pml:20 - [printf('+')] (0:39:1 - 1)
		IfNotBlocked
		reached[1][30] = 1;
		Printf("+");
		/* merge: .(goto)(39, 34, 39) */
		reached[1][34] = 1;
		;
		/* merge: y = (y+1)(39, 35, 39) */
		reached[1][35] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->y;
		((P1 *)_this)->y = (((P1 *)_this)->y+1);
#ifdef VAR_RANGES
		logval(":init::y", ((P1 *)_this)->y);
#endif
		;
		/* merge: .(goto)(0, 40, 39) */
		reached[1][40] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 19: // STATE 32 - /home/dougct/Spin/Examples/life.pml:21 - [printf('.')] (0:39:1 - 1)
		IfNotBlocked
		reached[1][32] = 1;
		Printf(".");
		/* merge: .(goto)(39, 34, 39) */
		reached[1][34] = 1;
		;
		/* merge: y = (y+1)(39, 35, 39) */
		reached[1][35] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->y;
		((P1 *)_this)->y = (((P1 *)_this)->y+1);
#ifdef VAR_RANGES
		logval(":init::y", ((P1 *)_this)->y);
#endif
		;
		/* merge: .(goto)(0, 40, 39) */
		reached[1][40] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 20: // STATE 35 - /home/dougct/Spin/Examples/life.pml:23 - [y = (y+1)] (0:39:1 - 3)
		IfNotBlocked
		reached[1][35] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->y;
		((P1 *)_this)->y = (((P1 *)_this)->y+1);
#ifdef VAR_RANGES
		logval(":init::y", ((P1 *)_this)->y);
#endif
		;
		/* merge: .(goto)(0, 40, 39) */
		reached[1][40] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 21: // STATE 37 - /home/dougct/Spin/Examples/life.pml:25 - [printf('|\\n')] (0:46:1 - 1)
		IfNotBlocked
		reached[1][37] = 1;
		Printf("|\n");
		/* merge: goto :b7(46, 38, 46) */
		reached[1][38] = 1;
		;
		/* merge: x = (x+1)(46, 42, 46) */
		reached[1][42] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->x;
		((P1 *)_this)->x = (((P1 *)_this)->x+1);
#ifdef VAR_RANGES
		logval(":init::x", ((P1 *)_this)->x);
#endif
		;
		/* merge: .(goto)(0, 47, 46) */
		reached[1][47] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 22: // STATE 42 - /home/dougct/Spin/Examples/life.pml:28 - [x = (x+1)] (0:46:1 - 3)
		IfNotBlocked
		reached[1][42] = 1;
		(trpt+1)->bup.oval = ((P1 *)_this)->x;
		((P1 *)_this)->x = (((P1 *)_this)->x+1);
#ifdef VAR_RANGES
		logval(":init::x", ((P1 *)_this)->x);
#endif
		;
		/* merge: .(goto)(0, 47, 46) */
		reached[1][47] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 23: // STATE 44 - /home/dougct/Spin/Examples/life.pml:30 - [printf(' -----\\n')] (0:0:0 - 1)
		IfNotBlocked
		reached[1][44] = 1;
		Printf(" -----\n");
		_m = 3; goto P999; /* 0 */
	case 24: // STATE 50 - /home/dougct/Spin/Examples/life.pml:107 - [moveall = ((5-1)*(5-1))] (0:0:1 - 3)
		IfNotBlocked
		reached[1][50] = 1;
		(trpt+1)->bup.oval = now.moveall;
		now.moveall = ((5-1)*(5-1));
#ifdef VAR_RANGES
		logval("moveall", now.moveall);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 25: // STATE 54 - /home/dougct/Spin/Examples/life.pml:109 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[1][54] = 1;
		if (!delproc(1, II)) continue;
		_m = 3; goto P999; /* 0 */

		 /* PROC cell */
	case 26: // STATE 40 - /home/dougct/Spin/Examples/life.pml:39 - [D_STEP39]
		if (!(boq == -1 && (now.moveall>0)))
			continue;

		reached[0][40] = 1;
		reached[0][t->st] = 1;
		reached[0][tt] = 1;

		if (TstOnly) return 1;

		sv_save();
		S_000_0: /* 2 */
		if (!((now.moveall>0)))
			Uerror("block in d_step seq");
S_001_0: /* 2 */
		now.moveall = (now.moveall-1);
#ifdef VAR_RANGES
		logval("moveall", now.moveall);
#endif
		;
S_002_0: /* 2 */
		((P0 *)_this)->cnt = 0;
#ifdef VAR_RANGES
		logval("cell:cnt", ((P0 *)_this)->cnt);
#endif
		;
S_003_0: /* 2 */
		((P0 *)_this)->i =  -(1);
#ifdef VAR_RANGES
		logval("cell:i", ((P0 *)_this)->i);
#endif
		;
S_022_0: /* 2 */
S_021_0: /* 2 */
S_004_0: /* 2 */
		if (!((((P0 *)_this)->i<=1)))
			goto S_021_1;
S_005_0: /* 2 */
		((P0 *)_this)->j =  -(1);
#ifdef VAR_RANGES
		logval("cell:j", ((P0 *)_this)->j);
#endif
		;
S_016_0: /* 2 */
S_015_0: /* 2 */
S_006_0: /* 2 */
		if (!((((P0 *)_this)->j<=1)))
			goto S_015_1;
S_010_0: /* 2 */
S_007_0: /* 2 */
		if (!((((((P0 *)_this)->i!=0)||(((P0 *)_this)->j!=0))&&((int)now.board[ Index(((((now.which*5)*5)+((((P0 *)_this)->x+((P0 *)_this)->i)*5))+(((P0 *)_this)->y+((P0 *)_this)->j)), 72) ]))))
			goto S_010_1;
S_008_0: /* 2 */
		((P0 *)_this)->cnt = (((P0 *)_this)->cnt+1);
#ifdef VAR_RANGES
		logval("cell:cnt", ((P0 *)_this)->cnt);
#endif
		;
		goto S_011_0;
S_010_1: /* 3 */
S_009_0: /* 2 */
		/* else */;
		goto S_011_0;
S_010_2: /* 3 */
		Uerror("blocking sel in d_step (nr.0, near line 49)");
S_011_0: /* 2 */
S_012_0: /* 2 */
		((P0 *)_this)->j = (((P0 *)_this)->j+1);
#ifdef VAR_RANGES
		logval("cell:j", ((P0 *)_this)->j);
#endif
		;
		goto S_016_0; /* ';' */
S_015_1: /* 3 */
S_013_0: /* 2 */
		/* else */;
S_014_0: /* 2 */
		goto S_018_0;	/* 'goto' */
S_015_2: /* 3 */
		Uerror("blocking sel in d_step (nr.1, near line 47)");
S_017_0: /* 2 */
		goto S_018_0;	/* 'break' */
S_018_0: /* 2 */
		((P0 *)_this)->i = (((P0 *)_this)->i+1);
#ifdef VAR_RANGES
		logval("cell:i", ((P0 *)_this)->i);
#endif
		;
		goto S_022_0; /* ';' */
S_021_1: /* 3 */
S_019_0: /* 2 */
		/* else */;
S_020_0: /* 2 */
		goto S_024_0;	/* 'goto' */
S_021_2: /* 3 */
		Uerror("blocking sel in d_step (nr.2, near line 44)");
S_023_0: /* 2 */
		goto S_024_0;	/* 'break' */
S_024_0: /* 2 */
		now.board[ Index((((((1-now.which)*5)*5)+(((P0 *)_this)->x*5))+((P0 *)_this)->y), 72) ] = ((int)now.board[ Index(((((now.which*5)*5)+(((P0 *)_this)->x*5))+((P0 *)_this)->y), 72) ]);
#ifdef VAR_RANGES
		logval("board[(((((1-which)*5)*5)+(cell:x*5))+cell:y)]", ((int)now.board[ Index((((((1-now.which)*5)*5)+(((P0 *)_this)->x*5))+((P0 *)_this)->y), 72) ]));
#endif
		;
S_037_0: /* 2 */
S_025_0: /* 2 */
		if (!(((int)now.board[ Index(((((now.which*5)*5)+(((P0 *)_this)->x*5))+((P0 *)_this)->y), 72) ])))
			goto S_037_1;
S_029_0: /* 2 */
S_026_0: /* 2 */
		if (!(((((P0 *)_this)->cnt<2)||(((P0 *)_this)->cnt>3))))
			goto S_029_1;
S_027_0: /* 2 */
		now.board[ Index((((((1-now.which)*5)*5)+(((P0 *)_this)->x*5))+((P0 *)_this)->y), 72) ] = 0;
#ifdef VAR_RANGES
		logval("board[(((((1-which)*5)*5)+(cell:x*5))+cell:y)]", ((int)now.board[ Index((((((1-now.which)*5)*5)+(((P0 *)_this)->x*5))+((P0 *)_this)->y), 72) ]));
#endif
		;
		goto S_030_0;
S_029_1: /* 3 */
S_028_0: /* 2 */
		/* else */;
		goto S_030_0;
S_029_2: /* 3 */
		Uerror("blocking sel in d_step (nr.3, near line 67)");
S_030_0: /* 2 */
		goto S_038_0;
S_037_1: /* 3 */
S_031_0: /* 2 */
		/* else */;
S_035_0: /* 2 */
S_032_0: /* 2 */
		if (!((((P0 *)_this)->cnt==3)))
			goto S_035_1;
S_033_0: /* 2 */
		now.board[ Index((((((1-now.which)*5)*5)+(((P0 *)_this)->x*5))+((P0 *)_this)->y), 72) ] = 1;
#ifdef VAR_RANGES
		logval("board[(((((1-which)*5)*5)+(cell:x*5))+cell:y)]", ((int)now.board[ Index((((((1-now.which)*5)*5)+(((P0 *)_this)->x*5))+((P0 *)_this)->y), 72) ]));
#endif
		;
		goto S_036_0;
S_035_1: /* 3 */
S_034_0: /* 2 */
		/* else */;
		goto S_036_0;
S_035_2: /* 3 */
		Uerror("blocking sel in d_step (nr.4, near line 73)");
S_036_0: /* 2 */
		goto S_038_0;
S_037_2: /* 3 */
		Uerror("blocking sel in d_step (nr.5, near line 62)");
S_038_0: /* 2 */
		goto S_040_0;
S_040_0: /* 1 */

#if defined(C_States) && (HAS_TRACK==1)
		c_update((uchar *) &(now.c_state[0]));
#endif
		_m = 3; goto P999;

	case 27: // STATE 41 - /home/dougct/Spin/Examples/life.pml:79 - [((moveall==0))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][41] = 1;
		if (!((now.moveall==0)))
			continue;
		_m = 3; goto P999; /* 0 */
	case 28: // STATE 45 - /home/dougct/Spin/Examples/life.pml:81 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][45] = 1;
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

