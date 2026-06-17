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
	case 3: // STATE 1 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 8] (0:22:4 - 1)
		IfNotBlocked
		reached[0][1] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 8;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 4: // STATE 2 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 9] (0:22:4 - 1)
		IfNotBlocked
		reached[0][2] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 9;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 5: // STATE 3 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 10] (0:22:4 - 1)
		IfNotBlocked
		reached[0][3] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 10;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 6: // STATE 4 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 11] (0:22:4 - 1)
		IfNotBlocked
		reached[0][4] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 11;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 7: // STATE 5 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 12] (0:22:4 - 1)
		IfNotBlocked
		reached[0][5] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 12;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 8: // STATE 6 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 13] (0:22:4 - 1)
		IfNotBlocked
		reached[0][6] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 13;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 9: // STATE 7 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 14] (0:22:4 - 1)
		IfNotBlocked
		reached[0][7] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 14;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 10: // STATE 8 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 15] (0:22:4 - 1)
		IfNotBlocked
		reached[0][8] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 15;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 11: // STATE 9 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 16] (0:22:4 - 1)
		IfNotBlocked
		reached[0][9] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 16;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 12: // STATE 10 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 17] (0:22:4 - 1)
		IfNotBlocked
		reached[0][10] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 17;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 13: // STATE 11 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 18] (0:22:4 - 1)
		IfNotBlocked
		reached[0][11] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 18;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 14: // STATE 12 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 19] (0:22:4 - 1)
		IfNotBlocked
		reached[0][12] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 19;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 15: // STATE 13 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 20] (0:22:4 - 1)
		IfNotBlocked
		reached[0][13] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 20;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 16: // STATE 14 - /home/dougct/Spin/Examples/for_select_example.pml:17 - [i = 21] (0:22:4 - 1)
		IfNotBlocked
		reached[0][14] = 1;
		(trpt+1)->bup.ovals = grab_ints(4);
		(trpt+1)->bup.ovals[0] = ((P0 *)_this)->i;
		((P0 *)_this)->i = 21;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(22, 16, 22) */
		reached[0][16] = 1;
		;
		/* merge: printf('i=%d\\n',i)(22, 17, 22) */
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals[1] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[3] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 6 */
	case 17: // STATE 17 - /home/dougct/Spin/Examples/for_select_example.pml:18 - [printf('i=%d\\n',i)] (0:22:3 - 15)
		IfNotBlocked
		reached[0][17] = 1;
		Printf("i=%d\n", ((P0 *)_this)->i);
		/* merge: assert((i!=21))(22, 18, 22) */
		reached[0][18] = 1;
		spin_assert((((P0 *)_this)->i!=21), "(i!=21)", II, tt, t);
		/* merge: foo.b = 1(22, 19, 22) */
		reached[0][19] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->foo.b);
		((P0 *)_this)->foo.b = 1;
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		/* merge: foo.x = 3(22, 20, 22) */
		reached[0][20] = 1;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->foo.x;
		((P0 *)_this)->foo.x = 3;
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		/* merge: foo.c = a[3](22, 21, 22) */
		reached[0][21] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.c;
		((P0 *)_this)->foo.c = ((P0 *)_this)->a[3];
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		_m = 3; goto P999; /* 4 */
	case 18: // STATE 22 - /home/dougct/Spin/Examples/for_select_example.pml:24 - [a[3]!foo.b,foo.x,foo.c] (0:0:0 - 1)
		IfNotBlocked
		reached[0][22] = 1;
		if (q_full(((P0 *)_this)->a[3]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->a[3]);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->foo.b)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.x); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.c); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->a[3], 0, ((int)((P0 *)_this)->foo.b), ((P0 *)_this)->foo.x, ((P0 *)_this)->foo.c, 3);
		_m = 2; goto P999; /* 0 */
	case 19: // STATE 23 - /home/dougct/Spin/Examples/for_select_example.pml:26 - [bar.b = 0] (0:26:3 - 1)
		IfNotBlocked
		reached[0][23] = 1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->bar.b);
		((P0 *)_this)->bar.b = 0;
#ifdef VAR_RANGES
		logval(":init::bar.b", ((int)((P0 *)_this)->bar.b));
#endif
		;
		/* merge: bar.x = 978(26, 24, 26) */
		reached[0][24] = 1;
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->bar.x;
		((P0 *)_this)->bar.x = 978;
#ifdef VAR_RANGES
		logval(":init::bar.x", ((P0 *)_this)->bar.x);
#endif
		;
		/* merge: bar.c = a[6](26, 25, 26) */
		reached[0][25] = 1;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->bar.c;
		((P0 *)_this)->bar.c = ((P0 *)_this)->a[6];
#ifdef VAR_RANGES
		logval(":init::bar.c", ((P0 *)_this)->bar.c);
#endif
		;
		_m = 3; goto P999; /* 2 */
	case 20: // STATE 26 - /home/dougct/Spin/Examples/for_select_example.pml:29 - [a[3]!bar.b,bar.x,bar.c] (0:0:0 - 1)
		IfNotBlocked
		reached[0][26] = 1;
		if (q_full(((P0 *)_this)->a[3]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->a[3]);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->bar.b)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->bar.x); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->bar.c); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->a[3], 0, ((int)((P0 *)_this)->bar.b), ((P0 *)_this)->bar.x, ((P0 *)_this)->bar.c, 3);
		_m = 2; goto P999; /* 0 */
	case 21: // STATE 27 - /home/dougct/Spin/Examples/for_select_example.pml:34 - [i = 1] (0:0:1 - 1)
		IfNotBlocked
		reached[0][27] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->i;
		((P0 *)_this)->i = 1;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 22: // STATE 28 - /home/dougct/Spin/Examples/for_select_example.pml:34 - [((i<=10))] (33:0:1 - 1)
		IfNotBlocked
		reached[0][28] = 1;
		if (!((((P0 *)_this)->i<=10)))
			continue;
		/* merge: printf('i = %d\\n',i)(33, 29, 33) */
		reached[0][29] = 1;
		Printf("i = %d\n", ((P0 *)_this)->i);
		/* merge: i = (i+1)(33, 30, 33) */
		reached[0][30] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->i;
		((P0 *)_this)->i = (((P0 *)_this)->i+1);
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(0, 34, 33) */
		reached[0][34] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 23: // STATE 36 - /home/dougct/Spin/Examples/for_select_example.pml:37 - [i = 0] (0:52:1 - 3)
		IfNotBlocked
		reached[0][36] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->i;
		((P0 *)_this)->i = 0;
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(0, 53, 52) */
		reached[0][53] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 24: // STATE 37 - /home/dougct/Spin/Examples/for_select_example.pml:37 - [((i<=9))] (45:0:1 - 1)
		IfNotBlocked
		reached[0][37] = 1;
		if (!((((P0 *)_this)->i<=9)))
			continue;
		/* merge: printf('a[%d]\\t',i)(45, 38, 45) */
		reached[0][38] = 1;
		Printf("a[%d]\t", ((P0 *)_this)->i);
		/* merge: j = 0(45, 39, 45) */
		reached[0][39] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->j;
		((P0 *)_this)->j = 0;
#ifdef VAR_RANGES
		logval(":init::j", ((P0 *)_this)->j);
#endif
		;
		/* merge: .(goto)(0, 46, 45) */
		reached[0][46] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 25: // STATE 40 - /home/dougct/Spin/Examples/for_select_example.pml:39 - [((j<=3))] (45:0:1 - 1)
		IfNotBlocked
		reached[0][40] = 1;
		if (!((((P0 *)_this)->j<=3)))
			continue;
		/* merge: printf('b[%d], ',j)(45, 41, 45) */
		reached[0][41] = 1;
		Printf("b[%d], ", ((P0 *)_this)->j);
		/* merge: j = (j+1)(45, 42, 45) */
		reached[0][42] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->j;
		((P0 *)_this)->j = (((P0 *)_this)->j+1);
#ifdef VAR_RANGES
		logval(":init::j", ((P0 *)_this)->j);
#endif
		;
		/* merge: .(goto)(0, 46, 45) */
		reached[0][46] = 1;
		;
		_m = 3; goto P999; /* 3 */
	case 26: // STATE 48 - /home/dougct/Spin/Examples/for_select_example.pml:42 - [printf('\\n')] (0:52:1 - 3)
		IfNotBlocked
		reached[0][48] = 1;
		Printf("\n");
		/* merge: i = (i+1)(52, 49, 52) */
		reached[0][49] = 1;
		(trpt+1)->bup.oval = ((P0 *)_this)->i;
		((P0 *)_this)->i = (((P0 *)_this)->i+1);
#ifdef VAR_RANGES
		logval(":init::i", ((P0 *)_this)->i);
#endif
		;
		/* merge: .(goto)(0, 53, 52) */
		reached[0][53] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 27: // STATE 55 - /home/dougct/Spin/Examples/for_select_example.pml:45 - [f0r_t3mp_2_ = 0] (0:75:1 - 3)
		IfNotBlocked
		reached[0][55] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->_f0r_t3mp_2_);
		((P0 *)_this)->_f0r_t3mp_2_ = 0;
#ifdef VAR_RANGES
		logval(":init::f0r_t3mp_2_", ((int)((P0 *)_this)->_f0r_t3mp_2_));
#endif
		;
		/* merge: .(goto)(0, 76, 75) */
		reached[0][76] = 1;
		;
		_m = 3; goto P999; /* 1 */
	case 28: // STATE 56 - /home/dougct/Spin/Examples/for_select_example.pml:45 - [((f0r_t3mp_2_<len(a[3])))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][56] = 1;
		if (!((((int)((P0 *)_this)->_f0r_t3mp_2_)<q_len(((P0 *)_this)->a[3]))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 29: // STATE 57 - /home/dougct/Spin/Examples/for_select_example.pml:45 - [a[3]?goo.b,goo.x,goo.c] (0:0:3 - 1)
		reached[0][57] = 1;
		if (q_len(((P0 *)_this)->a[3]) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->goo.b);
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->goo.x;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->goo.c;
		;
		((P0 *)_this)->goo.b = qrecv(((P0 *)_this)->a[3], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval(":init::goo.b", ((int)((P0 *)_this)->goo.b));
#endif
		;
		((P0 *)_this)->goo.x = qrecv(((P0 *)_this)->a[3], XX-1, 1, 0);
#ifdef VAR_RANGES
		logval(":init::goo.x", ((P0 *)_this)->goo.x);
#endif
		;
		((P0 *)_this)->goo.c = qrecv(((P0 *)_this)->a[3], XX-1, 2, 1);
#ifdef VAR_RANGES
		logval(":init::goo.c", ((P0 *)_this)->goo.c);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->a[3]);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->goo.b)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->goo.x); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->goo.c); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 30: // STATE 58 - /home/dougct/Spin/Examples/for_select_example.pml:45 - [a[3]!goo.b,goo.x,goo.c] (0:0:0 - 1)
		IfNotBlocked
		reached[0][58] = 1;
		if (q_full(((P0 *)_this)->a[3]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->a[3]);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->goo.b)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->goo.x); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->goo.c); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->a[3], 0, ((int)((P0 *)_this)->goo.b), ((P0 *)_this)->goo.x, ((P0 *)_this)->goo.c, 3);
		_m = 2; goto P999; /* 0 */
	case 31: // STATE 59 - /home/dougct/Spin/Examples/for_select_example.pml:46 - [printf('goo: %d %d %d -- %d\\t',goo.b,goo.x,goo.c,len(a[3]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][59] = 1;
		Printf("goo: %d %d %d -- %d\t", ((int)((P0 *)_this)->goo.b), ((P0 *)_this)->goo.x, ((P0 *)_this)->goo.c, q_len(((P0 *)_this)->a[3]));
		_m = 3; goto P999; /* 0 */
	case 32: // STATE 60 - /home/dougct/Spin/Examples/for_select_example.pml:48 - [f0r_t3mp_2_4_ = 0] (0:0:1 - 1)
		IfNotBlocked
		reached[0][60] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->_2_4__f0r_t3mp_2_4_);
		((P0 *)_this)->_2_4__f0r_t3mp_2_4_ = 0;
#ifdef VAR_RANGES
		logval(":init::f0r_t3mp_2_4_", ((int)((P0 *)_this)->_2_4__f0r_t3mp_2_4_));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 33: // STATE 61 - /home/dougct/Spin/Examples/for_select_example.pml:48 - [((f0r_t3mp_2_4_<len(a[3])))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][61] = 1;
		if (!((((int)((P0 *)_this)->_2_4__f0r_t3mp_2_4_)<q_len(((P0 *)_this)->a[3]))))
			continue;
		_m = 3; goto P999; /* 0 */
	case 34: // STATE 62 - /home/dougct/Spin/Examples/for_select_example.pml:48 - [a[3]?foo.b,foo.x,foo.c] (0:0:3 - 1)
		reached[0][62] = 1;
		if (q_len(((P0 *)_this)->a[3]) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->foo.b);
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->foo.x;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->foo.c;
		;
		((P0 *)_this)->foo.b = qrecv(((P0 *)_this)->a[3], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval(":init::foo.b", ((int)((P0 *)_this)->foo.b));
#endif
		;
		((P0 *)_this)->foo.x = qrecv(((P0 *)_this)->a[3], XX-1, 1, 0);
#ifdef VAR_RANGES
		logval(":init::foo.x", ((P0 *)_this)->foo.x);
#endif
		;
		((P0 *)_this)->foo.c = qrecv(((P0 *)_this)->a[3], XX-1, 2, 1);
#ifdef VAR_RANGES
		logval(":init::foo.c", ((P0 *)_this)->foo.c);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->a[3]);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->foo.b)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->foo.x); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->foo.c); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 35: // STATE 63 - /home/dougct/Spin/Examples/for_select_example.pml:48 - [a[3]!foo.b,foo.x,foo.c] (0:0:0 - 1)
		IfNotBlocked
		reached[0][63] = 1;
		if (q_full(((P0 *)_this)->a[3]))
			continue;
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[64];
			sprintf(simvals, "%d!", ((P0 *)_this)->a[3]);
		sprintf(simtmp, "%d", ((int)((P0 *)_this)->foo.b)); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.x); strcat(simvals, simtmp);		strcat(simvals, ",");
		sprintf(simtmp, "%d", ((P0 *)_this)->foo.c); strcat(simvals, simtmp);		}
#endif
		
		qsend(((P0 *)_this)->a[3], 0, ((int)((P0 *)_this)->foo.b), ((P0 *)_this)->foo.x, ((P0 *)_this)->foo.c, 3);
		_m = 2; goto P999; /* 0 */
	case 36: // STATE 64 - /home/dougct/Spin/Examples/for_select_example.pml:49 - [printf('foo: %d %d %d -- %d\\t',foo.b,foo.x,foo.c,len(a[3]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][64] = 1;
		Printf("foo: %d %d %d -- %d\t", ((int)((P0 *)_this)->foo.b), ((P0 *)_this)->foo.x, ((P0 *)_this)->foo.c, q_len(((P0 *)_this)->a[3]));
		_m = 3; goto P999; /* 0 */
	case 37: // STATE 65 - /home/dougct/Spin/Examples/for_select_example.pml:48 - [f0r_t3mp_2_4_ = (f0r_t3mp_2_4_+1)] (0:0:1 - 1)
		IfNotBlocked
		reached[0][65] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->_2_4__f0r_t3mp_2_4_);
		((P0 *)_this)->_2_4__f0r_t3mp_2_4_ = (((int)((P0 *)_this)->_2_4__f0r_t3mp_2_4_)+1);
#ifdef VAR_RANGES
		logval(":init::f0r_t3mp_2_4_", ((int)((P0 *)_this)->_2_4__f0r_t3mp_2_4_));
#endif
		;
		_m = 3; goto P999; /* 0 */
	case 38: // STATE 71 - /home/dougct/Spin/Examples/for_select_example.pml:52 - [printf('\\n')] (0:75:1 - 3)
		IfNotBlocked
		reached[0][71] = 1;
		Printf("\n");
		/* merge: f0r_t3mp_2_ = (f0r_t3mp_2_+1)(75, 72, 75) */
		reached[0][72] = 1;
		(trpt+1)->bup.oval = ((int)((P0 *)_this)->_f0r_t3mp_2_);
		((P0 *)_this)->_f0r_t3mp_2_ = (((int)((P0 *)_this)->_f0r_t3mp_2_)+1);
#ifdef VAR_RANGES
		logval(":init::f0r_t3mp_2_", ((int)((P0 *)_this)->_f0r_t3mp_2_));
#endif
		;
		/* merge: .(goto)(0, 76, 75) */
		reached[0][76] = 1;
		;
		_m = 3; goto P999; /* 2 */
	case 39: // STATE 78 - /home/dougct/Spin/Examples/for_select_example.pml:55 - [a[3]?goo.b,goo.x,goo.c] (0:0:3 - 3)
		reached[0][78] = 1;
		if (q_len(((P0 *)_this)->a[3]) == 0) continue;

		XX=1;
		(trpt+1)->bup.ovals = grab_ints(3);
		(trpt+1)->bup.ovals[0] = ((int)((P0 *)_this)->goo.b);
		(trpt+1)->bup.ovals[1] = ((P0 *)_this)->goo.x;
		(trpt+1)->bup.ovals[2] = ((P0 *)_this)->goo.c;
		;
		((P0 *)_this)->goo.b = qrecv(((P0 *)_this)->a[3], XX-1, 0, 0);
#ifdef VAR_RANGES
		logval(":init::goo.b", ((int)((P0 *)_this)->goo.b));
#endif
		;
		((P0 *)_this)->goo.x = qrecv(((P0 *)_this)->a[3], XX-1, 1, 0);
#ifdef VAR_RANGES
		logval(":init::goo.x", ((P0 *)_this)->goo.x);
#endif
		;
		((P0 *)_this)->goo.c = qrecv(((P0 *)_this)->a[3], XX-1, 2, 1);
#ifdef VAR_RANGES
		logval(":init::goo.c", ((P0 *)_this)->goo.c);
#endif
		;
		
#ifdef HAS_CODE
		if (readtrail && gui) {
			char simtmp[32];
			sprintf(simvals, "%d?", ((P0 *)_this)->a[3]);
			sprintf(simtmp, "%d", ((int)((P0 *)_this)->goo.b)); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->goo.x); strcat(simvals, simtmp);
			strcat(simvals, ",");
			sprintf(simtmp, "%d", ((P0 *)_this)->goo.c); strcat(simvals, simtmp);
		}
#endif
		;
		_m = 4; goto P999; /* 0 */
	case 40: // STATE 79 - /home/dougct/Spin/Examples/for_select_example.pml:56 - [printf('%d %d %d -- %d\\n',goo.b,goo.x,goo.c,len(a[3]))] (0:0:0 - 1)
		IfNotBlocked
		reached[0][79] = 1;
		Printf("%d %d %d -- %d\n", ((int)((P0 *)_this)->goo.b), ((P0 *)_this)->goo.x, ((P0 *)_this)->goo.c, q_len(((P0 *)_this)->a[3]));
		_m = 3; goto P999; /* 0 */
	case 41: // STATE 80 - /home/dougct/Spin/Examples/for_select_example.pml:57 - [-end-] (0:0:0 - 1)
		IfNotBlocked
		reached[0][80] = 1;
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

