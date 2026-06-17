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

		 /* PROC user */
	case 3: // STATE 1 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:10 - [x = me] (0:0:1 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.oval = ((int)now.x);
		now.x = ((int)((P0 *)_this)->me);
#ifdef VAR_RANGES
		logval("x", ((int)now.x));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:12 - [(((y!=0)&&(y!=me)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		if (!(((((int)now.y)!=0)&&(((int)now.y)!=((int)((P0 *)_this)->me)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 5: // STATE 4 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:13 - [(((y==0)||(y==me)))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		if (!(((((int)now.y)==0)||(((int)now.y)==((int)((P0 *)_this)->me)))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 6: // STATE 7 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:15 - [z = me] (0:0:1 - 2)
		IfNotBlocked
		reached[0][7] = 1;
		(trpt+1)->bup.oval = ((int)now.z);
		now.z = ((int)((P0 *)_this)->me);
#ifdef VAR_RANGES
		logval("z", ((int)now.z));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 7: // STATE 8 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:17 - [((x!=me))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		if (!((((int)now.x)!=((int)((P0 *)_this)->me))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 8: // STATE 10 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:18 - [((x==me))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		if (!((((int)now.x)==((int)((P0 *)_this)->me))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 9: // STATE 13 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:20 - [y = me] (0:0:1 - 2)
		IfNotBlocked
		reached[0][13] = 1;
		(trpt+1)->bup.oval = ((int)now.y);
		now.y = ((int)((P0 *)_this)->me);
#ifdef VAR_RANGES
		logval("y", ((int)now.y));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 10: // STATE 14 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:22 - [((z!=me))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		if (!((((int)now.z)!=((int)((P0 *)_this)->me))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 11: // STATE 16 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:23 - [((z==me))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][16] = 1;
		if (!((((int)now.z)==((int)((P0 *)_this)->me))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 12: // STATE 19 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:25 - [cnt = (cnt+1)] (0:0:1 - 2)
		IfNotBlocked
		reached[0][19] = 1;
		(trpt+1)->bup.oval = ((int)now.cnt);
		now.cnt = (((int)now.cnt)+1);
#ifdef VAR_RANGES
		logval("cnt", ((int)now.cnt));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 13: // STATE 20 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:26 - [assert((cnt==1))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][20] = 1;
		spin_assert((((int)now.cnt)==1), "(cnt==1)", II, tt, t);
		_m = 3; goto P999; /* 0 */
	case 14: // STATE 21 - /home/dougct/Spin/Examples/Exercises/ex_3c.pml:27 - [cnt = (cnt-1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][21] = 1;
		(trpt+1)->bup.oval = ((int)now.cnt);
		now.cnt = (((int)now.cnt)-1);
#ifdef VAR_RANGES
		logval("cnt", ((int)now.cnt));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case  _T5:	/* np_ */
		if (!((!(trpt->o_pm&4) && !(trpt->tau&128))))
			continue;
		/* else fall through */
	case  _T2:	/* true */
		_m = 3; goto P999;
#undef rand
	}

