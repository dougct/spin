#ifdef PEG
struct T_SRC {
	char *fl; int ln;
} T_SRC[NTRANS];

void
tr_2_src(int m, char *file, int ln)
{	T_SRC[m].fl = file;
	T_SRC[m].ln = ln;
}

void
putpeg(int n, int m)
{	printf("%5d	trans %4d ", m, n);
	printf("%s:%d\n",
		T_SRC[n].fl, T_SRC[n].ln);
}
#endif

void
settable(void)
{	Trans *T;
	Trans *settr(int, int, int, int, int, char *, int, int, int);

	trans = (Trans ***) emalloc(8*sizeof(Trans **));

	/* proctype 6: :init: */

	trans[6] = (Trans **) emalloc(9*sizeof(Trans *));

	T = trans[ 6][7] = settr(264,2,0,0,0,"ATOMIC", 0, 2, 0);
	T->nxt	= settr(264,2,1,0,0,"ATOMIC", 0, 2, 0);
	trans[6][1]	= settr(258,2,2,3,3,"(run cpu0())", 0, 2, 0);
	trans[6][2]	= settr(259,2,3,4,4,"(run cpu1())", 0, 2, 0);
	trans[6][3]	= settr(260,2,4,5,5,"(run cache0())", 0, 2, 0);
	trans[6][4]	= settr(261,2,5,6,6,"(run cache1())", 0, 2, 0);
	trans[6][5]	= settr(262,2,6,7,7,"(run bus())", 0, 2, 0);
	trans[6][6]	= settr(263,0,8,8,8,"(run busarbiter())", 0, 2, 0);
	trans[6][8]	= settr(265,0,0,9,9,"-end-", 0, 3500, 0);

	/* proctype 5: bus */

	trans[5] = (Trans **) emalloc(29*sizeof(Trans *));

	trans[5][26]	= settr(255,0,25,1,0,".(goto)", 0, 2, 0);
	T = trans[5][25] = settr(254,0,0,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,1,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,3,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,5,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,7,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,9,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,11,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,13,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,15,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,17,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,19,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(254,0,21,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(254,0,23,0,0,"DO", 0, 2, 0);
	trans[5][1]	= settr(230,0,2,10,10,"tobus0?CtoB", 0, 505, 0);
	trans[5][2]	= settr(231,0,25,11,11,"frombus1!BtoC", 0, 11, 0);
	trans[5][3]	= settr(232,0,4,12,12,"tobus1?CtoB", 0, 510, 0);
	trans[5][4]	= settr(233,0,25,13,13,"frombus0!BtoC", 0, 6, 0);
	trans[5][5]	= settr(234,0,6,14,14,"tobus0?done", 0, 505, 0);
	trans[5][6]	= settr(235,0,25,15,15,"frombus1!BtoC", 0, 11, 0);
	trans[5][7]	= settr(236,0,8,16,16,"tobus1?done", 0, 510, 0);
	trans[5][8]	= settr(237,0,25,17,17,"frombus0!BtoC", 0, 6, 0);
	trans[5][9]	= settr(238,0,10,18,18,"tobus0?MXdone", 0, 505, 0);
	trans[5][10]	= settr(239,0,25,19,19,"frombus1!done", 0, 11, 0);
	trans[5][11]	= settr(240,0,12,20,20,"tobus1?MXdone", 0, 510, 0);
	trans[5][12]	= settr(241,0,25,21,21,"frombus0!done", 0, 6, 0);
	trans[5][13]	= settr(242,0,14,22,22,"tobus0?RD", 0, 505, 0);
	trans[5][14]	= settr(243,0,25,23,23,"frombus1!RD", 0, 11, 0);
	trans[5][15]	= settr(244,0,16,24,24,"tobus1?RD", 0, 510, 0);
	trans[5][16]	= settr(245,0,25,25,25,"frombus0!RD", 0, 6, 0);
	trans[5][17]	= settr(246,0,18,26,26,"tobus0?MX", 0, 505, 0);
	trans[5][18]	= settr(247,0,25,27,27,"frombus1!MX", 0, 11, 0);
	trans[5][19]	= settr(248,0,20,28,28,"tobus1?MX", 0, 510, 0);
	trans[5][20]	= settr(249,0,25,29,29,"frombus0!MX", 0, 6, 0);
	trans[5][21]	= settr(250,0,22,30,30,"tobus0?RX", 0, 505, 0);
	trans[5][22]	= settr(251,0,25,31,31,"frombus1!RX", 0, 11, 0);
	trans[5][23]	= settr(252,0,24,32,32,"tobus1?RX", 0, 510, 0);
	trans[5][24]	= settr(253,0,25,33,33,"frombus0!RX", 0, 6, 0);
	trans[5][27]	= settr(256,0,28,1,0,"break", 0, 2, 0);
	trans[5][28]	= settr(257,0,0,34,34,"-end-", 0, 3500, 0);

	/* proctype 4: busarbiter */

	trans[4] = (Trans **) emalloc(11*sizeof(Trans *));

	trans[4][8]	= settr(227,0,7,1,0,".(goto)", 0, 2, 0);
	T = trans[4][7] = settr(226,0,0,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(226,0,1,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(226,0,4,0,0,"DO", 0, 2, 0);
	trans[4][1]	= settr(220,0,2,35,35,"claim0?req0", 0, 513, 0);
	trans[4][2]	= settr(221,0,3,36,36,"grant0!grant", 0, 7, 0);
	trans[4][3]	= settr(222,0,7,37,37,"release0?done", 0, 515, 0);
	trans[4][4]	= settr(223,0,5,38,38,"claim1?req1", 0, 514, 0);
	trans[4][5]	= settr(224,0,6,39,39,"grant1!grant", 0, 12, 0);
	trans[4][6]	= settr(225,0,7,40,40,"release1?done", 0, 516, 0);
	trans[4][9]	= settr(228,0,10,1,0,"break", 0, 2, 0);
	trans[4][10]	= settr(229,0,0,41,41,"-end-", 0, 3500, 0);

	/* proctype 3: cache1 */

	trans[3] = (Trans **) emalloc(101*sizeof(Trans *));

	trans[3][48]	= settr(167,0,47,1,0,".(goto)", 0, 2, 0);
	T = trans[3][47] = settr(166,0,0,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(166,0,1,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(166,0,9,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(166,0,12,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(166,0,23,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(166,0,31,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(166,0,39,0,0,"DO", 0, 2, 0);
	trans[3][1]	= settr(120,0,7,42,42,"frombus1?RD", 0, 511, 0);
	T = trans[3][7] = settr(126,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(126,0,2,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(126,0,5,0,0,"IF", 0, 2, 0);
	trans[3][2]	= settr(121,0,4,43,43,"((state==1))", 0, 2, 0); /* m: 3 -> 4,0 */
	reached3[3] = 1;
	trans[3][3]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[3][4]	= settr(123,0,47,44,44,"tobus1!CtoB", 0, 10, 0);
	trans[3][8]	= settr(127,0,47,1,0,".(goto)", 0, 2, 0);
	trans[3][5]	= settr(124,0,6,45,0,"((state!=1))", 0, 2, 0);
	trans[3][6]	= settr(125,0,47,46,46,"tobus1!done", 0, 10, 0);
	trans[3][9]	= settr(128,0,11,47,47,"frombus1?MX", 0, 511, 0); /* m: 10 -> 11,0 */
	reached3[10] = 1;
	trans[3][10]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[3][11]	= settr(130,0,47,48,48,"tobus1!MXdone", 0, 10, 0);
	trans[3][12]	= settr(131,0,21,49,49,"frombus1?RX", 0, 511, 0);
	T = trans[3][21] = settr(140,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(140,0,13,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(140,0,16,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(140,0,19,0,0,"IF", 0, 2, 0);
	trans[3][13]	= settr(132,0,15,50,50,"((state==1))", 0, 2, 0); /* m: 14 -> 15,0 */
	reached3[14] = 1;
	trans[3][14]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[3][15]	= settr(134,0,47,51,51,"tobus1!CtoB", 0, 10, 0);
	trans[3][22]	= settr(141,0,47,1,0,".(goto)", 0, 2, 0);
	trans[3][16]	= settr(135,0,18,52,52,"((state==2))", 0, 2, 0); /* m: 17 -> 18,0 */
	reached3[17] = 1;
	trans[3][17]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[3][18]	= settr(137,0,47,53,53,"tobus1!done", 0, 10, 0);
	trans[3][19]	= settr(138,0,20,54,0,"((state==3))", 0, 2, 0);
	trans[3][20]	= settr(139,0,47,55,55,"tobus1!done", 0, 10, 0);
	trans[3][23]	= settr(142,0,29,56,56,"fromcpu1?r", 0, 509, 0);
	T = trans[3][29] = settr(148,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(148,0,24,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(148,0,26,0,0,"IF", 0, 2, 0);
	trans[3][24]	= settr(143,0,25,57,0,"((state!=3))", 0, 2, 0);
	trans[3][25]	= settr(144,0,47,58,58,"tocpu1!done", 0, 8, 0);
	trans[3][30]	= settr(149,0,47,1,0,".(goto)", 0, 2, 0);
	trans[3][26]	= settr(145,0,50,59,59,"((state==3))", 0, 2, 0); /* m: 27 -> 50,0 */
	reached3[27] = 1;
	trans[3][27]	= settr(0,0,0,0,0,"which = RD",0,0,0);
	trans[3][28]	= settr(147,0,50,1,0,"goto buscycle", 0, 2, 0);
	trans[3][31]	= settr(150,0,37,60,60,"fromcpu1?w", 0, 509, 0);
	T = trans[3][37] = settr(156,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(156,0,32,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(156,0,34,0,0,"IF", 0, 2, 0);
	trans[3][32]	= settr(151,0,33,61,0,"((state==1))", 0, 2, 0);
	trans[3][33]	= settr(152,0,47,62,62,"tocpu1!done", 0, 8, 0);
	trans[3][38]	= settr(157,0,47,1,0,".(goto)", 0, 2, 0);
	trans[3][34]	= settr(153,0,50,63,63,"((state!=1))", 0, 2, 0); /* m: 35 -> 50,0 */
	reached3[35] = 1;
	trans[3][35]	= settr(0,0,0,0,0,"which = MX",0,0,0);
	trans[3][36]	= settr(155,0,50,1,0,"goto buscycle", 0, 2, 0);
	trans[3][39]	= settr(158,0,45,64,64,"fromcpu1?raw", 0, 509, 0);
	T = trans[3][45] = settr(164,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(164,0,40,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(164,0,42,0,0,"IF", 0, 2, 0);
	trans[3][40]	= settr(159,0,41,65,0,"((state==1))", 0, 2, 0);
	trans[3][41]	= settr(160,0,47,66,66,"tocpu1!done", 0, 8, 0);
	trans[3][46]	= settr(165,0,47,1,0,".(goto)", 0, 2, 0);
	trans[3][42]	= settr(161,0,50,67,67,"((state!=1))", 0, 2, 0); /* m: 43 -> 50,0 */
	reached3[43] = 1;
	trans[3][43]	= settr(0,0,0,0,0,"which = RX",0,0,0);
	trans[3][44]	= settr(163,0,50,1,0,"goto buscycle", 0, 2, 0);
	trans[3][49]	= settr(168,0,50,1,0,"break", 0, 2, 0);
	trans[3][50]	= settr(169,0,84,68,68,"claim1!req1", 0, 14, 0);
	trans[3][85]	= settr(204,0,84,1,0,".(goto)", 0, 2, 0);
	T = trans[3][84] = settr(203,0,0,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(203,0,51,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(203,0,59,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(203,0,62,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(203,0,73,0,0,"DO", 0, 2, 0);
	trans[3][51]	= settr(170,0,57,69,69,"frombus1?RD", 0, 511, 0);
	T = trans[3][57] = settr(176,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(176,0,52,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(176,0,55,0,0,"IF", 0, 2, 0);
	trans[3][52]	= settr(171,0,54,70,70,"((state==1))", 0, 2, 0); /* m: 53 -> 54,0 */
	reached3[53] = 1;
	trans[3][53]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[3][54]	= settr(173,0,84,71,71,"tobus1!CtoB", 0, 10, 0);
	trans[3][58]	= settr(177,0,84,1,0,".(goto)", 0, 2, 0);
	trans[3][55]	= settr(174,0,56,72,0,"((state!=1))", 0, 2, 0);
	trans[3][56]	= settr(175,0,84,73,73,"tobus1!done", 0, 10, 0);
	trans[3][59]	= settr(178,0,61,74,74,"frombus1?MX", 0, 511, 0); /* m: 60 -> 61,0 */
	reached3[60] = 1;
	trans[3][60]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[3][61]	= settr(180,0,84,75,75,"tobus1!MXdone", 0, 10, 0);
	trans[3][62]	= settr(181,0,71,76,76,"frombus1?RX", 0, 511, 0);
	T = trans[3][71] = settr(190,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(190,0,63,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(190,0,66,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(190,0,69,0,0,"IF", 0, 2, 0);
	trans[3][63]	= settr(182,0,65,77,77,"((state==1))", 0, 2, 0); /* m: 64 -> 65,0 */
	reached3[64] = 1;
	trans[3][64]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[3][65]	= settr(184,0,84,78,78,"tobus1!CtoB", 0, 10, 0);
	trans[3][72]	= settr(191,0,84,1,0,".(goto)", 0, 2, 0);
	trans[3][66]	= settr(185,0,68,79,79,"((state==2))", 0, 2, 0); /* m: 67 -> 68,0 */
	reached3[67] = 1;
	trans[3][67]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[3][68]	= settr(187,0,84,80,80,"tobus1!done", 0, 10, 0);
	trans[3][69]	= settr(188,0,70,81,0,"((state==3))", 0, 2, 0);
	trans[3][70]	= settr(189,0,84,82,82,"tobus1!done", 0, 10, 0);
	trans[3][73]	= settr(192,0,80,83,83,"grant1?grant", 0, 512, 0);
	T = trans[3][80] = settr(199,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(199,0,74,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(199,0,76,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(199,0,78,0,0,"IF", 0, 2, 0);
	trans[3][74]	= settr(193,0,82,84,84,"((which==RD))", 0, 2, 0); /* m: 75 -> 82,0 */
	reached3[75] = 1;
	trans[3][75]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[3][81]	= settr(200,0,82,1,0,".(goto)", 0, 2, 0);
	trans[3][76]	= settr(195,0,82,85,85,"((which==MX))", 0, 2, 0); /* m: 77 -> 82,0 */
	reached3[77] = 1;
	trans[3][77]	= settr(0,0,0,0,0,"state = 1",0,0,0);
	trans[3][78]	= settr(197,0,82,86,86,"((which==RX))", 0, 2, 0); /* m: 79 -> 82,0 */
	reached3[79] = 1;
	trans[3][79]	= settr(0,0,0,0,0,"state = 1",0,0,0);
	trans[3][82]	= settr(201,0,87,87,87,"tocpu1!done", 0, 8, 0);
	trans[3][83]	= settr(202,0,87,1,0,"goto :b5", 0, 2, 0);
	trans[3][86]	= settr(205,0,87,1,0,"break", 0, 2, 0);
	trans[3][87]	= settr(206,0,97,88,88,"release1!done", 0, 16, 0);
	T = trans[3][97] = settr(216,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(216,0,88,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(216,0,91,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(216,0,94,0,0,"IF", 0, 2, 0);
	trans[3][88]	= settr(207,0,89,89,89,"((which==RD))", 0, 2, 0);
	trans[3][89]	= settr(208,0,90,90,90,"tobus1!RD", 0, 10, 0);
	trans[3][90]	= settr(209,0,47,91,91,"frombus1?BtoC", 0, 511, 0);
	trans[3][98]	= settr(217,0,47,1,0,".(goto)", 0, 2, 0);
	trans[3][91]	= settr(210,0,92,92,92,"((which==MX))", 0, 2, 0);
	trans[3][92]	= settr(211,0,93,93,93,"tobus1!MX", 0, 10, 0);
	trans[3][93]	= settr(212,0,47,94,94,"frombus1?done", 0, 511, 0);
	trans[3][94]	= settr(213,0,95,95,95,"((which==RX))", 0, 2, 0);
	trans[3][95]	= settr(214,0,96,96,96,"tobus1!RX", 0, 10, 0);
	trans[3][96]	= settr(215,0,47,97,97,"frombus1?BtoC", 0, 511, 0);
	trans[3][99]	= settr(218,0,47,1,0,"goto resume", 0, 2, 0);
	trans[3][100]	= settr(0,0,0,0,0,"-end-",0,0,0);

	/* proctype 2: cache0 */

	trans[2] = (Trans **) emalloc(101*sizeof(Trans *));

	trans[2][48]	= settr(67,0,47,1,0,".(goto)", 0, 2, 0);
	T = trans[2][47] = settr(66,0,0,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(66,0,1,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(66,0,9,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(66,0,12,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(66,0,23,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(66,0,31,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(66,0,39,0,0,"DO", 0, 2, 0);
	trans[2][1]	= settr(20,0,7,98,98,"frombus0?RD", 0, 506, 0);
	T = trans[2][7] = settr(26,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(26,0,2,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(26,0,5,0,0,"IF", 0, 2, 0);
	trans[2][2]	= settr(21,0,4,99,99,"((state==1))", 0, 2, 0); /* m: 3 -> 4,0 */
	reached2[3] = 1;
	trans[2][3]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[2][4]	= settr(23,0,47,100,100,"tobus0!CtoB", 0, 5, 0);
	trans[2][8]	= settr(27,0,47,1,0,".(goto)", 0, 2, 0);
	trans[2][5]	= settr(24,0,6,101,0,"((state!=1))", 0, 2, 0);
	trans[2][6]	= settr(25,0,47,102,102,"tobus0!done", 0, 5, 0);
	trans[2][9]	= settr(28,0,11,103,103,"frombus0?MX", 0, 506, 0); /* m: 10 -> 11,0 */
	reached2[10] = 1;
	trans[2][10]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[2][11]	= settr(30,0,47,104,104,"tobus0!MXdone", 0, 5, 0);
	trans[2][12]	= settr(31,0,21,105,105,"frombus0?RX", 0, 506, 0);
	T = trans[2][21] = settr(40,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(40,0,13,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(40,0,16,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(40,0,19,0,0,"IF", 0, 2, 0);
	trans[2][13]	= settr(32,0,15,106,106,"((state==1))", 0, 2, 0); /* m: 14 -> 15,0 */
	reached2[14] = 1;
	trans[2][14]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[2][15]	= settr(34,0,47,107,107,"tobus0!CtoB", 0, 5, 0);
	trans[2][22]	= settr(41,0,47,1,0,".(goto)", 0, 2, 0);
	trans[2][16]	= settr(35,0,18,108,108,"((state==2))", 0, 2, 0); /* m: 17 -> 18,0 */
	reached2[17] = 1;
	trans[2][17]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[2][18]	= settr(37,0,47,109,109,"tobus0!done", 0, 5, 0);
	trans[2][19]	= settr(38,0,20,110,0,"((state==3))", 0, 2, 0);
	trans[2][20]	= settr(39,0,47,111,111,"tobus0!done", 0, 5, 0);
	trans[2][23]	= settr(42,0,29,112,112,"fromcpu0?r", 0, 504, 0);
	T = trans[2][29] = settr(48,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(48,0,24,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(48,0,26,0,0,"IF", 0, 2, 0);
	trans[2][24]	= settr(43,0,25,113,0,"((state!=3))", 0, 2, 0);
	trans[2][25]	= settr(44,0,47,114,114,"tocpu0!done", 0, 3, 0);
	trans[2][30]	= settr(49,0,47,1,0,".(goto)", 0, 2, 0);
	trans[2][26]	= settr(45,0,50,115,115,"((state==3))", 0, 2, 0); /* m: 27 -> 50,0 */
	reached2[27] = 1;
	trans[2][27]	= settr(0,0,0,0,0,"which = RD",0,0,0);
	trans[2][28]	= settr(47,0,50,1,0,"goto buscycle", 0, 2, 0);
	trans[2][31]	= settr(50,0,37,116,116,"fromcpu0?w", 0, 504, 0);
	T = trans[2][37] = settr(56,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(56,0,32,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(56,0,34,0,0,"IF", 0, 2, 0);
	trans[2][32]	= settr(51,0,33,117,0,"((state==1))", 0, 2, 0);
	trans[2][33]	= settr(52,0,47,118,118,"tocpu0!done", 0, 3, 0);
	trans[2][38]	= settr(57,0,47,1,0,".(goto)", 0, 2, 0);
	trans[2][34]	= settr(53,0,50,119,119,"((state!=1))", 0, 2, 0); /* m: 35 -> 50,0 */
	reached2[35] = 1;
	trans[2][35]	= settr(0,0,0,0,0,"which = MX",0,0,0);
	trans[2][36]	= settr(55,0,50,1,0,"goto buscycle", 0, 2, 0);
	trans[2][39]	= settr(58,0,45,120,120,"fromcpu0?raw", 0, 504, 0);
	T = trans[2][45] = settr(64,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(64,0,40,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(64,0,42,0,0,"IF", 0, 2, 0);
	trans[2][40]	= settr(59,0,41,121,0,"((state==1))", 0, 2, 0);
	trans[2][41]	= settr(60,0,47,122,122,"tocpu0!done", 0, 3, 0);
	trans[2][46]	= settr(65,0,47,1,0,".(goto)", 0, 2, 0);
	trans[2][42]	= settr(61,0,50,123,123,"((state!=1))", 0, 2, 0); /* m: 43 -> 50,0 */
	reached2[43] = 1;
	trans[2][43]	= settr(0,0,0,0,0,"which = RX",0,0,0);
	trans[2][44]	= settr(63,0,50,1,0,"goto buscycle", 0, 2, 0);
	trans[2][49]	= settr(68,0,50,1,0,"break", 0, 2, 0);
	trans[2][50]	= settr(69,0,84,124,124,"claim0!req0", 0, 13, 0);
	trans[2][85]	= settr(104,0,84,1,0,".(goto)", 0, 2, 0);
	T = trans[2][84] = settr(103,0,0,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(103,0,51,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(103,0,59,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(103,0,62,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(103,0,73,0,0,"DO", 0, 2, 0);
	trans[2][51]	= settr(70,0,57,125,125,"frombus0?RD", 0, 506, 0);
	T = trans[2][57] = settr(76,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(76,0,52,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(76,0,55,0,0,"IF", 0, 2, 0);
	trans[2][52]	= settr(71,0,54,126,126,"((state==1))", 0, 2, 0); /* m: 53 -> 54,0 */
	reached2[53] = 1;
	trans[2][53]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[2][54]	= settr(73,0,84,127,127,"tobus0!CtoB", 0, 5, 0);
	trans[2][58]	= settr(77,0,84,1,0,".(goto)", 0, 2, 0);
	trans[2][55]	= settr(74,0,56,128,0,"((state!=1))", 0, 2, 0);
	trans[2][56]	= settr(75,0,84,129,129,"tobus0!done", 0, 5, 0);
	trans[2][59]	= settr(78,0,61,130,130,"frombus0?MX", 0, 506, 0); /* m: 60 -> 61,0 */
	reached2[60] = 1;
	trans[2][60]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[2][61]	= settr(80,0,84,131,131,"tobus0!MXdone", 0, 5, 0);
	trans[2][62]	= settr(81,0,71,132,132,"frombus0?RX", 0, 506, 0);
	T = trans[2][71] = settr(90,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(90,0,63,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(90,0,66,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(90,0,69,0,0,"IF", 0, 2, 0);
	trans[2][63]	= settr(82,0,65,133,133,"((state==1))", 0, 2, 0); /* m: 64 -> 65,0 */
	reached2[64] = 1;
	trans[2][64]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[2][65]	= settr(84,0,84,134,134,"tobus0!CtoB", 0, 5, 0);
	trans[2][72]	= settr(91,0,84,1,0,".(goto)", 0, 2, 0);
	trans[2][66]	= settr(85,0,68,135,135,"((state==2))", 0, 2, 0); /* m: 67 -> 68,0 */
	reached2[67] = 1;
	trans[2][67]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[2][68]	= settr(87,0,84,136,136,"tobus0!done", 0, 5, 0);
	trans[2][69]	= settr(88,0,70,137,0,"((state==3))", 0, 2, 0);
	trans[2][70]	= settr(89,0,84,138,138,"tobus0!done", 0, 5, 0);
	trans[2][73]	= settr(92,0,80,139,139,"grant0?grant", 0, 507, 0);
	T = trans[2][80] = settr(99,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(99,0,74,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(99,0,76,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(99,0,78,0,0,"IF", 0, 2, 0);
	trans[2][74]	= settr(93,0,82,140,140,"((which==RD))", 0, 2, 0); /* m: 75 -> 82,0 */
	reached2[75] = 1;
	trans[2][75]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[2][81]	= settr(100,0,82,1,0,".(goto)", 0, 2, 0);
	trans[2][76]	= settr(95,0,82,141,141,"((which==MX))", 0, 2, 0); /* m: 77 -> 82,0 */
	reached2[77] = 1;
	trans[2][77]	= settr(0,0,0,0,0,"state = 1",0,0,0);
	trans[2][78]	= settr(97,0,82,142,142,"((which==RX))", 0, 2, 0); /* m: 79 -> 82,0 */
	reached2[79] = 1;
	trans[2][79]	= settr(0,0,0,0,0,"state = 1",0,0,0);
	trans[2][82]	= settr(101,0,87,143,143,"tocpu0!done", 0, 3, 0);
	trans[2][83]	= settr(102,0,87,1,0,"goto :b3", 0, 2, 0);
	trans[2][86]	= settr(105,0,87,1,0,"break", 0, 2, 0);
	trans[2][87]	= settr(106,0,97,144,144,"release0!done", 0, 15, 0);
	T = trans[2][97] = settr(116,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(116,0,88,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(116,0,91,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(116,0,94,0,0,"IF", 0, 2, 0);
	trans[2][88]	= settr(107,0,89,145,145,"((which==RD))", 0, 2, 0);
	trans[2][89]	= settr(108,0,90,146,146,"tobus0!RD", 0, 5, 0);
	trans[2][90]	= settr(109,0,47,147,147,"frombus0?BtoC", 0, 506, 0);
	trans[2][98]	= settr(117,0,47,1,0,".(goto)", 0, 2, 0);
	trans[2][91]	= settr(110,0,92,148,148,"((which==MX))", 0, 2, 0);
	trans[2][92]	= settr(111,0,93,149,149,"tobus0!MX", 0, 5, 0);
	trans[2][93]	= settr(112,0,47,150,150,"frombus0?done", 0, 506, 0);
	trans[2][94]	= settr(113,0,95,151,151,"((which==RX))", 0, 2, 0);
	trans[2][95]	= settr(114,0,96,152,152,"tobus0!RX", 0, 5, 0);
	trans[2][96]	= settr(115,0,47,153,153,"frombus0?BtoC", 0, 506, 0);
	trans[2][99]	= settr(118,0,47,1,0,"goto resume", 0, 2, 0);
	trans[2][100]	= settr(0,0,0,0,0,"-end-",0,0,0);

	/* proctype 1: cpu1 */

	trans[1] = (Trans **) emalloc(11*sizeof(Trans *));

	trans[1][8]	= settr(17,0,7,1,0,".(goto)", 0, 2, 0);
	T = trans[1][7] = settr(16,0,0,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(16,0,1,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(16,0,3,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(16,0,5,0,0,"DO", 0, 2, 0);
	trans[1][1]	= settr(10,0,2,154,154,"fromcpu1!r", 0, 9, 0);
	trans[1][2]	= settr(11,0,7,155,155,"tocpu1?done", 0, 508, 0);
	trans[1][3]	= settr(12,0,4,156,156,"fromcpu1!w", 0, 9, 0);
	trans[1][4]	= settr(13,0,7,157,157,"tocpu1?done", 0, 508, 0);
	trans[1][5]	= settr(14,0,6,158,158,"fromcpu1!raw", 0, 9, 0);
	trans[1][6]	= settr(15,0,7,159,159,"tocpu1?done", 0, 508, 0);
	trans[1][9]	= settr(18,0,10,1,0,"break", 0, 2, 0);
	trans[1][10]	= settr(19,0,0,160,160,"-end-", 0, 3500, 0);

	/* proctype 0: cpu0 */

	trans[0] = (Trans **) emalloc(11*sizeof(Trans *));

	trans[0][8]	= settr(7,0,7,1,0,".(goto)", 0, 2, 0);
	T = trans[0][7] = settr(6,0,0,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(6,0,1,0,0,"DO", 0, 2, 0);
	T = T->nxt	= settr(6,0,3,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(6,0,5,0,0,"DO", 0, 2, 0);
	trans[0][1]	= settr(0,0,2,161,161,"fromcpu0!r", 0, 4, 0);
	trans[0][2]	= settr(1,0,7,162,162,"tocpu0?done", 0, 503, 0);
	trans[0][3]	= settr(2,0,4,163,163,"fromcpu0!w", 0, 4, 0);
	trans[0][4]	= settr(3,0,7,164,164,"tocpu0?done", 0, 503, 0);
	trans[0][5]	= settr(4,0,6,165,165,"fromcpu0!raw", 0, 4, 0);
	trans[0][6]	= settr(5,0,7,166,166,"tocpu0?done", 0, 503, 0);
	trans[0][9]	= settr(8,0,10,1,0,"break", 0, 2, 0);
	trans[0][10]	= settr(9,0,0,167,167,"-end-", 0, 3500, 0);
	/* np_ demon: */
	trans[_NP_] = (Trans **) emalloc(3*sizeof(Trans *));
	T = trans[_NP_][0] = settr(9997,0,1,_T5,0,"(np_)", 1,2,0);
	    T->nxt	  = settr(9998,0,0,_T2,0,"(1)",   0,2,0);
	T = trans[_NP_][1] = settr(9999,0,1,_T5,0,"(np_)", 1,2,0);
}

Trans *
settr(	int t_id, int a, int b, int c, int d,
	char *t, int g, int tpe0, int tpe1)
{	Trans *tmp = (Trans *) emalloc(sizeof(Trans));

	tmp->atom  = a&(6|32);	/* only (2|8|32) have meaning */
	if (!g) tmp->atom |= 8;	/* no global references */
	tmp->st    = b;
	tmp->tpe[0] = tpe0;
	tmp->tpe[1] = tpe1;
	tmp->tp    = t;
	tmp->t_id  = t_id;
	tmp->forw  = c;
	tmp->back  = d;
	return tmp;
}

Trans *
cpytr(Trans *a)
{	Trans *tmp = (Trans *) emalloc(sizeof(Trans));

	int i;
	tmp->atom  = a->atom;
	tmp->st    = a->st;
#ifdef HAS_UNLESS
	tmp->e_trans = a->e_trans;
	for (i = 0; i < HAS_UNLESS; i++)
		tmp->escp[i] = a->escp[i];
#endif
	tmp->tpe[0] = a->tpe[0];
	tmp->tpe[1] = a->tpe[1];
	for (i = 0; i < 6; i++)
	{	tmp->qu[i] = a->qu[i];
		tmp->ty[i] = a->ty[i];
	}
	tmp->tp    = (char *) emalloc(strlen(a->tp)+1);
	strcpy(tmp->tp, a->tp);
	tmp->t_id  = a->t_id;
	tmp->forw  = a->forw;
	tmp->back  = a->back;
	return tmp;
}

#ifndef NOREDUCE
int
srinc_set(int n)
{	if (n <= 2) return LOCAL;
	if (n <= 2+  DELTA) return Q_FULL_F; /* 's' or nfull  */
	if (n <= 2+2*DELTA) return Q_EMPT_F; /* 'r' or nempty */
	if (n <= 2+3*DELTA) return Q_EMPT_T; /* empty */
	if (n <= 2+4*DELTA) return Q_FULL_T; /* full  */
	if (n ==   5*DELTA) return GLOBAL;
	if (n ==   6*DELTA) return TIMEOUT_F;
	if (n ==   7*DELTA) return ALPHA_F;
	Uerror("cannot happen srinc_class");
	return BAD;
}
int
srunc(int n, int m)
{	switch(m) {
	case Q_FULL_F: return n-2;
	case Q_EMPT_F: return n-2-DELTA;
	case Q_EMPT_T: return n-2-2*DELTA;
	case Q_FULL_T: return n-2-3*DELTA;
	case ALPHA_F:
	case TIMEOUT_F: return 257; /* non-zero, and > MAXQ */
	}
	Uerror("cannot happen srunc");
	return 0;
}
#endif
int cnt;
#ifdef HAS_UNLESS
int
isthere(Trans *a, int b)
{	Trans *t;
	for (t = a; t; t = t->nxt)
		if (t->t_id == b)
			return 1;
	return 0;
}
#endif
#ifndef NOREDUCE
int
mark_safety(Trans *t) /* for conditional safety */
{	int g = 0, i, j, k;

	if (!t) return 0;
	if (t->qu[0])
		return (t->qu[1])?2:1;	/* marked */

	for (i = 0; i < 2; i++)
	{	j = srinc_set(t->tpe[i]);
		if (j >= GLOBAL && j != ALPHA_F)
			return -1;
		if (j != LOCAL)
		{	k = srunc(t->tpe[i], j);
			if (g == 0
			||  t->qu[0] != k
			||  t->ty[0] != j)
			{	t->qu[g] = k;
				t->ty[g] = j;
				g++;
	}	}	}
	return g;
}
#endif
void
retrans(int n, int m, int is, short srcln[], uchar reach[], uchar lpstate[])
	/* process n, with m states, is=initial state */
{	Trans *T0, *T1, *T2, *T3;
	Trans *T4, *T5; /* t_reverse or has_unless */
	int i;
#if defined(HAS_UNLESS) || !defined(NOREDUCE)
	int k;
#endif
#ifndef NOREDUCE
	int g, h, j, aa;
#endif
#ifdef HAS_UNLESS
	int p;
#endif
	if (state_tables >= 4)
	{	printf("STEP 1 %s\n", 
			procname[n]);
		for (i = 1; i < m; i++)
		for (T0 = trans[n][i]; T0; T0 = T0->nxt)
			crack(n, i, T0, srcln);
		return;
	}
	do {
		for (i = 1, cnt = 0; i < m; i++)
		{	T2 = trans[n][i];
			T1 = T2?T2->nxt:(Trans *)0;
/* prescan: */		for (T0 = T1; T0; T0 = T0->nxt)
/* choice in choice */	{	if (T0->st && trans[n][T0->st]
				&&  trans[n][T0->st]->nxt)
					break;
			}
#if 0
		if (T0)
		printf("\tstate %d / %d: choice in choice\n",
		i, T0->st);
#endif
			if (T0)
			for (T0 = T1; T0; T0 = T0->nxt)
			{	T3 = trans[n][T0->st];
				if (!T3->nxt)
				{	T2->nxt = cpytr(T0);
					T2 = T2->nxt;
					imed(T2, T0->st, n, i);
					continue;
				}
				do {	T3 = T3->nxt;
					T2->nxt = cpytr(T3);
					T2 = T2->nxt;
					imed(T2, T0->st, n, i);
				} while (T3->nxt);
				cnt++;
			}
		}
	} while (cnt);
	if (state_tables >= 3)
	{	printf("STEP 2 %s\n", 
			procname[n]);
		for (i = 1; i < m; i++)
		for (T0 = trans[n][i]; T0; T0 = T0->nxt)
			crack(n, i, T0, srcln);
		return;
	}
	for (i = 1; i < m; i++)
	{	if (trans[n][i] && trans[n][i]->nxt) /* optimize */
		{	T1 = trans[n][i]->nxt;
#if 0
			printf("\t\tpull %d (%d) to %d\n",
			T1->st, T1->forw, i);
#endif
			srcln[i] = srcln[T1->st];	/* Oyvind Teig, 5.2.0 */

			if (!trans[n][T1->st]) continue;
			T0 = cpytr(trans[n][T1->st]);
			trans[n][i] = T0;
			reach[T1->st] = 1;
			imed(T0, T1->st, n, i);
			for (T1 = T1->nxt; T1; T1 = T1->nxt)
			{
#if 0
			printf("\t\tpull %d (%d) to %d\n",
				T1->st, T1->forw, i);
#endif
		/*		srcln[i] = srcln[T1->st];  gh: not useful */
				if (!trans[n][T1->st]) continue;
				T0->nxt = cpytr(trans[n][T1->st]);
				T0 = T0->nxt;
				reach[T1->st] = 1;
				imed(T0, T1->st, n, i);
	}	}	}
	if (state_tables >= 2)
	{	printf("STEP 3 %s\n", 
			procname[n]);
		for (i = 1; i < m; i++)
		for (T0 = trans[n][i]; T0; T0 = T0->nxt)
			crack(n, i, T0, srcln);
		return;
	}
#ifdef HAS_UNLESS
	for (i = 1; i < m; i++)
	{	if (!trans[n][i]) continue;
		/* check for each state i if an
		 * escape to some state p is defined
		 * if so, copy and mark p's transitions
		 * and prepend them to the transition-
		 * list of state i
		 */
	 if (!like_java) /* the default */
	 {	for (T0 = trans[n][i]; T0; T0 = T0->nxt)
		for (k = HAS_UNLESS-1; k >= 0; k--)
		{	if (p = T0->escp[k])
			for (T1 = trans[n][p]; T1; T1 = T1->nxt)
			{	if (isthere(trans[n][i], T1->t_id))
					continue;
				T2 = cpytr(T1);
				T2->e_trans = p;
				T2->nxt = trans[n][i];
				trans[n][i] = T2;
		}	}
	 } else /* outermost unless checked first */
	 {	T4 = T3 = (Trans *) 0;
		for (T0 = trans[n][i]; T0; T0 = T0->nxt)
		for (k = HAS_UNLESS-1; k >= 0; k--)
		{	if (p = T0->escp[k])
			for (T1 = trans[n][p]; T1; T1 = T1->nxt)
			{	if (isthere(trans[n][i], T1->t_id))
					continue;
				T2 = cpytr(T1);
				T2->nxt = (Trans *) 0;
				T2->e_trans = p;
				if (T3)	T3->nxt = T2;
				else	T4 = T2;
				T3 = T2;
		}	}
		if (T4)
		{	T3->nxt = trans[n][i];
			trans[n][i] = T4;
		}
	 }
	}
#endif
#ifndef NOREDUCE
	for (i = 1; i < m; i++)
	{	if (a_cycles)
		{ /* moves through these states are visible */
	#if PROG_LAB>0 && defined(HAS_NP)
			if (progstate[n][i])
				goto degrade;
			for (T1 = trans[n][i]; T1; T1 = T1->nxt)
				if (progstate[n][T1->st])
					goto degrade;
	#endif
			if (accpstate[n][i] || visstate[n][i])
				goto degrade;
			for (T1 = trans[n][i]; T1; T1 = T1->nxt)
				if (accpstate[n][T1->st])
					goto degrade;
		}
		T1 = trans[n][i];
		if (!T1) continue;
		g = mark_safety(T1);	/* V3.3.1 */
		if (g < 0) goto degrade; /* global */
		/* check if mixing of guards preserves reduction */
		if (T1->nxt)
		{	k = 0;
			for (T0 = T1; T0; T0 = T0->nxt)
			{	if (!(T0->atom&8))
					goto degrade;
				for (aa = 0; aa < 2; aa++)
				{	j = srinc_set(T0->tpe[aa]);
					if (j >= GLOBAL && j != ALPHA_F)
						goto degrade;
					if (T0->tpe[aa]
					&&  T0->tpe[aa]
					!=  T1->tpe[0])
						k = 1;
			}	}
			/* g = 0;	V3.3.1 */
			if (k)	/* non-uniform selection */
			for (T0 = T1; T0; T0 = T0->nxt)
			for (aa = 0; aa < 2; aa++)
			{	j = srinc_set(T0->tpe[aa]);
				if (j != LOCAL)
				{	k = srunc(T0->tpe[aa], j);
					for (h = 0; h < 6; h++)
						if (T1->qu[h] == k
						&&  T1->ty[h] == j)
							break;
					if (h >= 6)
					{	T1->qu[g%6] = k;
						T1->ty[g%6] = j;
						g++;
			}	}	}
			if (g > 6)
			{	T1->qu[0] = 0;	/* turn it off */
				printf("pan: warning, line %d, ",
					srcln[i]);
			 	printf("too many stmnt types (%d)",
					g);
			  	printf(" in selection\n");
			  goto degrade;
			}
		}
		/* mark all options global if >=1 is global */
		for (T1 = trans[n][i]; T1; T1 = T1->nxt)
			if (!(T1->atom&8)) break;
		if (T1)
degrade:	for (T1 = trans[n][i]; T1; T1 = T1->nxt)
			T1->atom &= ~8;	/* mark as unsafe */
		/* can only mix 'r's or 's's if on same chan */
		/* and not mixed with other local operations */
		T1 = trans[n][i];
		if (!T1 || T1->qu[0]) continue;
		j = T1->tpe[0];
		if (T1->nxt && T1->atom&8)
		{ if (j == 5*DELTA)
		  {	printf("warning: line %d ", srcln[i]);
			printf("mixed condition ");
			printf("(defeats reduction)\n");
			goto degrade;
		  }
		  for (T0 = T1; T0; T0 = T0->nxt)
		  for (aa = 0; aa < 2; aa++)
		  if  (T0->tpe[aa] && T0->tpe[aa] != j)
		  {	printf("warning: line %d ", srcln[i]);
			printf("[%d-%d] mixed %stion ",
				T0->tpe[aa], j, 
				(j==5*DELTA)?"condi":"selec");
			printf("(defeats reduction)\n");
			printf("	'%s' <-> '%s'\n",
				T1->tp, T0->tp);
			goto degrade;
		} }
	}
#endif
	for (i = 1; i < m; i++)
	{	T2 = trans[n][i];
		if (!T2
		||  T2->nxt
		||  strncmp(T2->tp, ".(goto)", 7)
		||  !stopstate[n][i])
			continue;
		stopstate[n][T2->st] = 1;
	}
	if (state_tables && !verbose)
	{	if (dodot)
		{	char buf[256], *q = buf, *p = procname[n];
			while (*p != '\0')
			{	if (*p != ':')
				{	*q++ = *p;
				}
				p++;
			}
			*q = '\0';
			printf("digraph ");
			switch (Btypes[n]) {
			case I_PROC:  printf("init {\n"); break;
			case N_CLAIM: printf("claim_%s {\n", buf); break;
			case E_TRACE: printf("notrace {\n"); break;
			case N_TRACE: printf("trace {\n"); break;
			default:      printf("p_%s {\n", buf); break;
			}
			printf("size=\"8,10\";\n");
			printf("  GT [shape=box,style=dotted,label=\"%s\"];\n", buf);
			printf("  GT -> S%d;\n", is);
		} else
		{	switch (Btypes[n]) {
			case I_PROC:  printf("init\n"); break;
			case N_CLAIM: printf("claim %s\n", procname[n]); break;
			case E_TRACE: printf("notrace assertion\n"); break;
			case N_TRACE: printf("trace assertion\n"); break;
			default:      printf("proctype %s\n", procname[n]); break;
		}	}
		for (i = 1; i < m; i++)
		{	reach[i] = 1;
		}
		tagtable(n, m, is, srcln, reach);
		if (dodot) printf("}\n");
	} else
	for (i = 1; i < m; i++)
	{	int nrelse;
		if (Btypes[n] != N_CLAIM)
		{	for (T0 = trans[n][i]; T0; T0 = T0->nxt)
			{	if (T0->st == i
				&& strcmp(T0->tp, "(1)") == 0)
				{	printf("error: proctype '%s' ",
						procname[n]);
		  			printf("line %d, state %d: has un",
						srcln[i], i);
					printf("conditional self-loop\n");
					pan_exit(1);
		}	}	}
		nrelse = 0;
		for (T0 = trans[n][i]; T0; T0 = T0->nxt)
		{	if (strcmp(T0->tp, "else") == 0)
				nrelse++;
		}
		if (nrelse > 1)
		{	printf("error: proctype '%s' state",
				procname[n]);
		  	printf(" %d, inherits %d", i, nrelse);
		  	printf(" 'else' stmnts\n");
			pan_exit(1);
	}	}
#if !defined(LOOPSTATE) && !defined(BFS_PAR)
	if (state_tables)
#endif
	do_dfs(n, m, is, srcln, reach, lpstate);

	if (!t_reverse)
	{	return;
	}
	/* process n, with m states, is=initial state -- reverse list */
	if (!state_tables && Btypes[n] != N_CLAIM)
	{	for (i = 1; i < m; i++)
		{	Trans *Tx = (Trans *) 0; /* list of escapes */
			Trans *Ty = (Trans *) 0; /* its tail element */
			T1 = (Trans *) 0; /* reversed list */
			T2 = (Trans *) 0; /* its tail */
			T3 = (Trans *) 0; /* remembers possible 'else' */

			/* find unless-escapes, they should go first */
			T4 = T5 = T0 = trans[n][i];
	#ifdef HAS_UNLESS
			while (T4 && T4->e_trans) /* escapes are first in orig list */
			{	T5 = T4;	  /* remember predecessor */
				T4 = T4->nxt;
			}
	#endif
			/* T4 points to first non-escape, T5 to its parent, T0 to original list */
			if (T4 != T0)		 /* there was at least one escape */
			{	T3 = T5->nxt;		 /* start of non-escapes */
				T5->nxt = (Trans *) 0;	 /* separate */
				Tx = T0;		 /* start of the escapes */
				Ty = T5;		 /* its tail */
				T0 = T3;		 /* the rest, to be reversed */
			}
			/* T0 points to first non-escape, Tx to the list of escapes, Ty to its tail */

			/* first tail-add non-escape transitions, reversed */
			T3 = (Trans *) 0;
			for (T5 = T0; T5; T5 = T4)
			{	T4 = T5->nxt;
	#ifdef HAS_UNLESS
				if (T5->e_trans)
				{	printf("error: cannot happen!\n");
					continue;
				}
	#endif
				if (strcmp(T5->tp, "else") == 0)
				{	T3 = T5;
					T5->nxt = (Trans *) 0;
				} else
				{	T5->nxt = T1;
					if (!T1) { T2 = T5; }
					T1 = T5;
			}	}
			/* T3 points to a possible else, which is removed from the list */
			/* T1 points to the reversed list so far (without escapes) */
			/* T2 points to the tail element -- where the else should go */
			if (T2 && T3)
			{	T2->nxt = T3;	/* add else */
			} else
			{	if (T3) /* there was an else, but there's no tail */
				{	if (!T1)	/* and no reversed list */
					{	T1 = T3; /* odd, but possible */
					} else		/* even stranger */
					{	T1->nxt = T3;
			}	}	}

			/* add in the escapes, to that they appear at the front */
			if (Tx && Ty) { Ty->nxt = T1; T1 = Tx; }

			trans[n][i] = T1;
			/* reversed, with escapes first and else last */
	}	}
	if (state_tables && verbose)
	{	printf("FINAL proctype %s\n", 
			procname[n]);
		for (i = 1; i < m; i++)
		for (T0 = trans[n][i]; T0; T0 = T0->nxt)
			crack(n, i, T0, srcln);
	}
}
void
imed(Trans *T, int v, int n, int j)	/* set intermediate state */
{	progstate[n][T->st] |= progstate[n][v];
	accpstate[n][T->st] |= accpstate[n][v];
	stopstate[n][T->st] |= stopstate[n][v];
	mapstate[n][j] = T->st;
}
void
tagtable(int n, int m, int is, short srcln[], uchar reach[])
{	Trans *z;

	if (is >= m || !trans[n][is]
	||  is <= 0 || reach[is] == 0)
		return;
	reach[is] = 0;
	if (state_tables)
	for (z = trans[n][is]; z; z = z->nxt)
	{	if (dodot)
			dot_crack(n, is, z);
		else
			crack(n, is, z, srcln);
	}

	for (z = trans[n][is]; z; z = z->nxt)
	{
#ifdef HAS_UNLESS
		int i, j;
#endif
		tagtable(n, m, z->st, srcln, reach);
#ifdef HAS_UNLESS
		for (i = 0; i < HAS_UNLESS; i++)
		{	j = trans[n][is]->escp[i];
			if (!j) break;
			tagtable(n, m, j, srcln, reach);
		}
#endif
	}
}

extern Trans *t_id_lkup[];

void
dfs_table(int n, int m, int is, short srcln[], uchar reach[], uchar lpstate[])
{	Trans *z;

	if (is >= m || is <= 0 || !trans[n][is])
		return;
	if ((reach[is] & (4|8|16)) != 0)
	{	if ((reach[is] & (8|16)) == 16)	/* on stack, not yet recorded */
		{	lpstate[is] = 1;
			reach[is] |= 8; /* recorded */
			if (state_tables && verbose)
			{	printf("state %d line %d is a loopstate\n", is, srcln[is]);
		}	}
		return;
	}
	reach[is] |= (4|16);	/* visited | onstack */
	for (z = trans[n][is]; z; z = z->nxt)
	{	t_id_lkup[z->t_id] = z;
#ifdef HAS_UNLESS
		int i, j;
#endif
		dfs_table(n, m, z->st, srcln, reach, lpstate);
#ifdef HAS_UNLESS
		for (i = 0; i < HAS_UNLESS; i++)
		{	j = trans[n][is]->escp[i];
			if (!j) break;
			dfs_table(n, m, j, srcln, reach, lpstate);
		}
#endif
	}
	reach[is] &= ~16; /* no longer on stack */
}
void
do_dfs(int n, int m, int is, short srcln[], uchar reach[], uchar lpstate[])
{	int i;
	dfs_table(n, m, is, srcln, reach, lpstate);
	for (i = 0; i < m; i++)
		reach[i] &= ~(4|8|16);
}
void
crack(int n, int j, Trans *z, short srcln[])
{	int i;

	if (!z) return;
	printf("	state %3d -(tr %3d)-> state %3d  ",
		j, z->forw, z->st);
	printf("[id %3d tp %3d", z->t_id, z->tpe[0]);
	if (z->tpe[1]) printf(",%d", z->tpe[1]);
#ifdef HAS_UNLESS
	if (z->e_trans)
		printf(" org %3d", z->e_trans);
	else if (state_tables >= 2)
	for (i = 0; i < HAS_UNLESS; i++)
	{	if (!z->escp[i]) break;
		printf(" esc %d", z->escp[i]);
	}
#endif
	printf("]");
	printf(" [%s%s%s%s%s] %s:%d => ",
		z->atom&6?"A":z->atom&32?"D":"-",
		accpstate[n][j]?"a" :"-",
		stopstate[n][j]?"e" : "-",
		progstate[n][j]?"p" : "-",
		z->atom & 8 ?"L":"G",
		PanSource, srcln[j]);
	for (i = 0; z->tp[i]; i++)
		if (z->tp[i] == '\n')
			printf("\\n");
		else
			putchar(z->tp[i]);
	if (verbose && z->qu[0])
	{	printf("\t[");
		for (i = 0; i < 6; i++)
			if (z->qu[i])
				printf("(%d,%d)",
				z->qu[i], z->ty[i]);
		printf("]");
	}
	printf("\n");
	fflush(stdout);
}
/* spin -a m.pml; cc -o pan pan.c; ./pan -D | dot -Tps > foo.ps; ps2pdf foo.ps */
void
dot_crack(int n, int j, Trans *z)
{	int i;

	if (!z) return;
	printf("	S%d -> S%d  [color=black", j, z->st);

	if (z->atom&6) printf(",style=dashed");
	else if (z->atom&32) printf(",style=dotted");
	else if (z->atom&8) printf(",style=solid");
	else printf(",style=bold");

	printf(",label=\"");
	for (i = 0; z->tp[i]; i++)
	{	if (z->tp[i] == '\\'
		&&  z->tp[i+1] == 'n')
		{	i++; printf(" ");
		} else
		{	putchar(z->tp[i]);
	}	}
	printf("\"];\n");
	if (accpstate[n][j]) printf("  S%d [color=red,style=bold];\n", j);
	else if (progstate[n][j]) printf("  S%d [color=green,style=bold];\n", j);
	if (stopstate[n][j]) printf("  S%d [color=blue,style=bold,shape=box];\n", j);
}

#ifdef VAR_RANGES
#define BYTESIZE	32	/* 2^8 : 2^3 = 256:8 = 32 */

typedef struct Vr_Ptr {
	char	*nm;
	uchar	vals[BYTESIZE];
	struct Vr_Ptr *nxt;
} Vr_Ptr;
Vr_Ptr *ranges = (Vr_Ptr *) 0;

void
logval(char *s, int v)
{	Vr_Ptr *tmp;

	if (v<0 || v > 255) return;
	for (tmp = ranges; tmp; tmp = tmp->nxt)
		if (!strcmp(tmp->nm, s))
			goto found;
	tmp = (Vr_Ptr *) emalloc(sizeof(Vr_Ptr));
	tmp->nxt = ranges;
	ranges = tmp;
	tmp->nm = s;
found:
	tmp->vals[(v)/8] |= 1<<((v)%8);
}

void
dumpval(uchar X[], int range)
{	int w, x, i, j = -1;

	for (w = i = 0; w < range; w++)
	for (x = 0; x < 8; x++, i++)
	{
from:		if ((X[w] & (1<<x)))
		{	printf("%d", i);
			j = i;
			goto upto;
	}	}
	return;
	for (w = 0; w < range; w++)
	for (x = 0; x < 8; x++, i++)
	{
upto:		if (!(X[w] & (1<<x)))
		{	if (i-1 == j)
				printf(", ");
			else
				printf("-%d, ", i-1);
			goto from;
	}	}
	if (j >= 0 && j != 255)
		printf("-255");
}

void
dumpranges(void)
{	Vr_Ptr *tmp;
	printf("\nValues assigned within ");
	printf("interval [0..255]:\n");
	for (tmp = ranges; tmp; tmp = tmp->nxt)
	{	printf("\t%s\t: ", tmp->nm);
		dumpval(tmp->vals, BYTESIZE);
		printf("\n");
	}
}
#endif
