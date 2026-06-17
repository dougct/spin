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

	trans = (Trans ***) emalloc(5*sizeof(Trans **));

	/* proctype 3: receiver */

	trans[3] = (Trans **) emalloc(144*sizeof(Trans *));

	T = trans[ 3][9] = settr(155,2,0,0,0,"ATOMIC", 0, 2, 0);
	T->nxt	= settr(155,2,1,0,0,"ATOMIC", 0, 2, 0);
	trans[3][1]	= settr(147,4,46,3,3,"offset = 0", 0, 2, 0); /* m: 2 -> 0,46 */
	reached3[2] = 1;
	trans[3][2]	= settr(0,0,0,0,0,"state = 0",0,0,0);
	trans[3][3]	= settr(0,0,0,0,0,"lasttyp = 0",0,0,0);
	trans[3][4]	= settr(0,0,0,0,0,"retries = 0",0,0,0);
	trans[3][5]	= settr(0,0,0,0,0,"lastack = 0",0,0,0);
	trans[3][6]	= settr(0,0,0,0,0,"rtype = nak",0,0,0);
	trans[3][7]	= settr(0,0,0,0,0,"readStat = 0",0,0,0);
	trans[3][8]	= settr(154,0,46,1,0,"goto s4", 0, 2, 0);
	T = trans[3][16] = settr(162,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(162,0,10,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(162,0,12,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(162,0,14,0,0,"IF", 0, 2, 0);
	trans[3][10]	= settr(156,0,137,4,4,"((((readStat==-(1))||(readStat==-(2)))||(readStat==-(4))))", 0, 2, 0);
	trans[3][11]	= settr(157,0,137,1,0,"goto F", 0, 2, 0);
	trans[3][17]	= settr(163,0,22,1,0,".(goto)", 0, 2, 0);
	trans[3][12]	= settr(158,0,22,5,5,"((readStat==-(3)))", 0, 2, 0);
	trans[3][13]	= settr(159,0,22,1,0,"goto s3", 0, 2, 0);
	trans[3][14]	= settr(160,0,46,6,6,"((readStat>=0))", 0, 2, 0);
	trans[3][15]	= settr(161,0,46,1,0,"goto s4", 0, 2, 0);
	T = trans[ 3][22] = settr(168,2,0,0,0,"ATOMIC", 0, 2, 0);
	T->nxt	= settr(168,2,19,0,0,"ATOMIC", 0, 2, 0);
	T = trans[3][19] = settr(165,2,0,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(165,2,18,0,0,"IF", 0, 2, 0);
	trans[3][18]	= settr(164,4,28,7,7,"(1)", 0, 2, 0); /* m: 20 -> 28,0 */
	reached3[20] = 1;
	trans[3][20]	= settr(166,2,21,1,0,".(goto)", 0, 2, 0); /* m: 21 -> 0,28 */
	reached3[21] = 1;
	trans[3][21]	= settr(0,0,0,0,0,"retries = (retries+1)",0,0,0);
	T = trans[3][28] = settr(174,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(174,0,23,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(174,0,26,0,0,"IF", 0, 2, 0);
	trans[3][23]	= settr(169,0,24,8,8,"((retries>=7))", 0, 2, 0);
	trans[3][24]	= settr(170,0,137,9,9,"out!can,-(1)", 1, 12, 0);
	trans[3][25]	= settr(171,0,137,1,0,"goto F", 0, 2, 0);
	trans[3][29]	= settr(175,0,37,1,0,".(goto)", 0, 2, 0);
	trans[3][26]	= settr(172,0,27,10,0,"((retries<7))", 0, 2, 0);
	trans[3][27]	= settr(173,0,37,1,0,"(1)", 0, 2, 0);
	T = trans[ 3][37] = settr(183,2,0,0,0,"ATOMIC", 0, 2, 0);
	T->nxt	= settr(183,2,34,0,0,"ATOMIC", 0, 2, 0);
	T = trans[3][34] = settr(180,2,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(180,2,30,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(180,2,32,0,0,"IF", 0, 2, 0);
	trans[3][30]	= settr(176,4,46,11,11,"((retries==0))", 0, 2, 0); /* m: 31 -> 46,0 */
	reached3[31] = 1;
	trans[3][31]	= settr(0,0,0,0,0,"state = 3",0,0,0);
	trans[3][35]	= settr(181,4,46,12,12,".(goto)", 0, 2, 0); /* m: 36 -> 0,46 */
	reached3[36] = 1;
	trans[3][32]	= settr(178,4,46,13,13,"((retries!=0))", 0, 2, 0); /* m: 33 -> 46,0 */
	reached3[33] = 1;
	trans[3][33]	= settr(0,0,0,0,0,"state = 0",0,0,0);
	trans[3][36]	= settr(182,0,46,1,0,"goto s4", 0, 2, 0);
	T = trans[3][46] = settr(192,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(192,0,38,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(192,0,40,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(192,0,42,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(192,0,44,0,0,"IF", 0, 2, 0);
	trans[3][38]	= settr(184,0,48,14,14,"((state==0))", 0, 2, 0);
	trans[3][39]	= settr(185,0,48,1,0,"goto s5", 0, 2, 0);
	trans[3][47]	= settr(193,0,48,1,0,".(goto)", 0, 2, 0);
	trans[3][40]	= settr(186,0,70,15,0,"((state==1))", 0, 2, 0);
	trans[3][41]	= settr(187,0,70,1,0,"goto s6", 0, 2, 0);
	trans[3][42]	= settr(188,0,131,16,0,"((state==2))", 0, 2, 0);
	trans[3][43]	= settr(189,0,131,1,0,"goto s12", 0, 2, 0);
	trans[3][44]	= settr(190,0,138,17,17,"((state>=3))", 0, 2, 0);
	trans[3][45]	= settr(191,0,138,1,0,"goto S", 0, 2, 0);
	trans[3][48]	= settr(194,0,49,18,18,"out!rtype,offset", 1, 12, 0);
	trans[3][49]	= settr(195,0,46,19,19,"state = 1", 0, 2, 0);
	trans[3][50]	= settr(196,0,46,1,0,"goto s4", 0, 2, 0);
	/* mark-down line 286 status 772 = 0 */
	T = trans[ 3][70] = settr(216,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(216,2,51,0,0,"ATOMIC", 1, 511, 0);
	trans[3][51]	= settr(197,2,68,20,20,"inp?type,seqno", 1, 511, 0); /* m: 52 -> 68,0 */
	reached3[52] = 1;
	trans[3][52]	= settr(0,0,0,0,0,"rtype = nak",0,0,0);
	trans[3][53]	= settr(0,0,0,0,0,"typ = ack",0,0,0);
	T = trans[3][68] = settr(214,2,0,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(214,2,54,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(214,2,56,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(214,2,58,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(214,2,60,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(214,2,62,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(214,2,64,0,0,"IF", 1, 511, 0);
	    T->nxt	= settr(214,2,66,0,0,"IF", 1, 511, 0);
	trans[3][54]	= settr(200,4,71,21,21,"(((type==-(1))||(type==-(2))))", 1, 511, 0); /* m: 55 -> 71,0 */
	reached3[55] = 1;
	trans[3][55]	= settr(201,0,71,1,0,"goto s7", 1, 511, 0);
	trans[3][69]	= settr(215,0,71,1,0,".(goto)", 1, 511, 0);
	trans[3][56]	= settr(202,4,22,22,22,"(((type==-(3))||(type==crcck)))", 1, 511, 0); /* m: 57 -> 22,0 */
	reached3[57] = 1;
	trans[3][57]	= settr(203,0,22,1,0,"goto s3", 1, 511, 0);
	trans[3][58]	= settr(204,4,114,23,23,"((type==-(4)))", 1, 511, 0); /* m: 59 -> 114,0 */
	reached3[59] = 1;
	trans[3][59]	= settr(205,0,114,1,0,"goto s11", 1, 511, 0);
	trans[3][60]	= settr(206,4,76,24,24,"((type==last8))", 1, 511, 0); /* m: 61 -> 76,0 */
	reached3[61] = 1;
	trans[3][61]	= settr(207,0,76,1,0,"goto s8", 1, 511, 0);
	trans[3][62]	= settr(208,4,80,25,25,"((type==query8))", 1, 511, 0); /* m: 63 -> 80,0 */
	reached3[63] = 1;
	trans[3][63]	= settr(209,0,80,1,0,"goto s9", 1, 511, 0);
	trans[3][64]	= settr(210,4,97,26,26,"((type==data8))", 1, 511, 0); /* m: 65 -> 97,0 */
	reached3[65] = 1;
	trans[3][65]	= settr(211,0,97,1,0,"goto s10", 1, 511, 0);
	trans[3][66]	= settr(212,4,114,27,27,"(!(((((((((type==-(1))||(type==-(2)))||(type==-(3)))||(type==crcck))||(type==-(4)))||(type==last8))||(type==query8))||(type==data8))))", 1, 511, 0); /* m: 67 -> 114,0 */
	reached3[67] = 1;
	trans[3][67]	= settr(213,0,114,1,0,"goto s11", 1, 511, 0);
	trans[3][71]	= settr(217,0,16,28,28,"readStat = type", 0, 2, 0);
	trans[3][72]	= settr(218,0,16,1,0,"goto s2", 0, 2, 0);
	T = trans[ 3][76] = settr(222,2,0,0,0,"ATOMIC", 0, 2, 0);
	T->nxt	= settr(222,2,73,0,0,"ATOMIC", 0, 2, 0);
	trans[3][73]	= settr(219,4,80,29,29,"typ = zak", 0, 2, 0); /* m: 74 -> 0,80 */
	reached3[74] = 1;
	trans[3][74]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[3][75]	= settr(221,0,80,1,0,"goto s9", 0, 2, 0);
	T = trans[ 3][80] = settr(226,2,0,0,0,"ATOMIC", 0, 2, 0);
	T->nxt	= settr(226,2,77,0,0,"ATOMIC", 0, 2, 0);
	trans[3][77]	= settr(223,4,97,30,30,"rtype = nak", 0, 2, 0); /* m: 78 -> 0,97 */
	reached3[78] = 1;
	trans[3][78]	= settr(0,0,0,0,0,"respreq = 1",0,0,0);
	trans[3][79]	= settr(225,0,97,1,0,"goto s10", 0, 2, 0);
	/* mark-down line 324 status 772 = 0 */
	T = trans[ 3][97] = settr(243,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(243,2,87,0,0,"ATOMIC", 1, 2, 0);
	T = trans[3][87] = settr(233,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(233,2,81,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(233,2,83,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(233,2,85,0,0,"IF", 1, 2, 0);
	trans[3][81]	= settr(227,4,22,31,31,"((seqno>offset))", 1, 2, 0); /* m: 82 -> 22,0 */
	reached3[82] = 1;
	trans[3][82]	= settr(228,0,22,1,0,"goto s3", 1, 2, 0);
	trans[3][88]	= settr(234,2,94,1,0,".(goto)", 1, 2, 0);
	trans[3][83]	= settr(229,2,94,32,32,"((seqno==offset))", 1, 2, 0); /* m: 84 -> 94,0 */
	reached3[84] = 1;
	trans[3][84]	= settr(0,0,0,0,0,"cnt = 1",0,0,0);
	trans[3][85]	= settr(231,2,94,33,33,"((seqno<offset))", 1, 2, 0); /* m: 86 -> 94,0 */
	reached3[86] = 1;
	trans[3][86]	= settr(0,0,0,0,0,"cnt = 0",0,0,0);
	T = trans[3][94] = settr(240,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(240,2,89,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(240,2,92,0,0,"IF", 1, 2, 0);
	trans[3][89]	= settr(235,4,16,34,34,"((cnt<0))", 1, 2, 0); /* m: 90 -> 16,0 */
	reached3[90] = 1;
	trans[3][90]	= settr(0,0,0,0,0,"readStat = cnt",0,0,0);
	trans[3][91]	= settr(237,0,16,1,0,"goto s2", 1, 2, 0);
	trans[3][95]	= settr(241,4,104,35,35,".(goto)", 1, 2, 0); /* m: 96 -> 0,104 */
	reached3[96] = 1;
	trans[3][92]	= settr(238,2,93,36,0,"((cnt>=0))", 1, 2, 0);
	trans[3][93]	= settr(239,4,104,37,37,"(1)", 1, 2, 0); /* m: 95 -> 104,0 */
	reached3[95] = 1;
	trans[3][96]	= settr(0,0,0,0,0,"offset = (offset+cnt)",0,0,0);
	T = trans[3][104] = settr(250,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(250,0,98,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(250,0,102,0,0,"IF", 0, 2, 0);
	trans[3][98]	= settr(244,0,99,38,0,"(respreq)", 0, 2, 0);
	trans[3][99]	= settr(245,0,100,39,39,"out!typ,offset", 1, 12, 0);
	trans[3][100]	= settr(246,0,113,40,40,"lastack = offset", 0, 2, 0); /* m: 101 -> 0,113 */
	reached3[101] = 1;
	trans[3][101]	= settr(0,0,0,0,0,"lasttyp = typ",0,0,0);
	trans[3][105]	= settr(251,0,113,1,0,".(goto)", 0, 2, 0);
	trans[3][102]	= settr(248,0,103,41,0,"(!(respreq))", 0, 2, 0);
	trans[3][103]	= settr(249,0,113,1,0,"(1)", 0, 2, 0);
	/* mark-down line 354 status 772 = 0 */
	T = trans[ 3][113] = settr(259,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(259,2,110,0,0,"ATOMIC", 1, 2, 0);
	T = trans[3][110] = settr(256,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(256,2,106,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(256,2,108,0,0,"IF", 1, 2, 0);
	trans[3][106]	= settr(252,4,46,42,42,"((typ==zak))", 1, 2, 0); /* m: 107 -> 46,0 */
	reached3[107] = 1;
	trans[3][107]	= settr(0,0,0,0,0,"retries = -(2)",0,0,0);
	trans[3][111]	= settr(257,4,46,43,43,".(goto)", 1, 2, 0); /* m: 112 -> 0,46 */
	reached3[112] = 1;
	trans[3][108]	= settr(254,4,46,44,44,"((typ!=zak))", 1, 2, 0); /* m: 109 -> 46,0 */
	reached3[109] = 1;
	trans[3][109]	= settr(0,0,0,0,0,"retries = 2",0,0,0);
	trans[3][112]	= settr(258,0,46,1,0,"goto s4", 1, 2, 0);
	trans[3][114]	= settr(260,0,137,45,45,"out!can,-(1)", 1, 12, 0);
	trans[3][115]	= settr(261,0,137,1,0,"goto F", 0, 2, 0);
	/* mark-down line 367 status 772 = 0 */
	T = trans[ 3][131] = settr(277,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(277,2,116,0,0,"ATOMIC", 1, 511, 0);
	trans[3][116]	= settr(262,2,129,46,46,"inp?type,seqno", 1, 511, 0);
	T = trans[3][129] = settr(275,2,0,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(275,2,117,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(275,2,119,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(275,2,121,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(275,2,123,0,0,"IF", 1, 511, 0);
	T = T->nxt	= settr(275,2,125,0,0,"IF", 1, 511, 0);
	    T->nxt	= settr(275,2,127,0,0,"IF", 1, 511, 0);
	trans[3][117]	= settr(263,4,132,47,47,"((type==-(1)))", 1, 511, 0); /* m: 118 -> 132,0 */
	reached3[118] = 1;
	trans[3][118]	= settr(264,0,132,1,0,"goto s13", 1, 511, 0);
	trans[3][130]	= settr(276,0,132,1,0,".(goto)", 1, 511, 0);
	trans[3][119]	= settr(265,4,132,48,48,"((type==-(3)))", 1, 511, 0); /* m: 120 -> 132,0 */
	reached3[120] = 1;
	trans[3][120]	= settr(266,0,132,1,0,"goto s13", 1, 511, 0);
	trans[3][121]	= settr(267,4,114,49,49,"((type==-(2)))", 1, 511, 0); /* m: 122 -> 114,0 */
	reached3[122] = 1;
	trans[3][122]	= settr(268,0,114,1,0,"goto s11", 1, 511, 0);
	trans[3][123]	= settr(269,4,114,50,50,"((type==-(4)))", 1, 511, 0); /* m: 124 -> 114,0 */
	reached3[124] = 1;
	trans[3][124]	= settr(270,0,114,1,0,"goto s11", 1, 511, 0);
	trans[3][125]	= settr(271,4,134,51,51,"(((((type==query8)||(type==last8))||(type==data8))||(type==crcck)))", 1, 511, 0); /* m: 126 -> 134,0 */
	reached3[126] = 1;
	trans[3][126]	= settr(272,0,134,1,0,"goto s14", 1, 511, 0);
	trans[3][127]	= settr(273,4,138,52,52,"(!(((((((((type==-(1))||(type==-(3)))||(type==-(2)))||(type==-(4)))||(type==query8))||(type==last8))||(type==data8))||(type==crcck))))", 1, 511, 0); /* m: 128 -> 138,0 */
	reached3[128] = 1;
	trans[3][128]	= settr(274,0,138,1,0,"goto S", 1, 511, 0);
	trans[3][132]	= settr(278,0,16,53,53,"readStat = type", 0, 2, 0);
	trans[3][133]	= settr(279,0,16,1,0,"goto s2", 0, 2, 0);
	trans[3][134]	= settr(280,0,135,54,54,"out!lasttyp,lastack", 1, 12, 0);
	trans[3][135]	= settr(281,0,46,55,55,"retries = -(2)", 0, 2, 0);
	trans[3][136]	= settr(282,0,46,1,0,"goto s4", 0, 2, 0);
	trans[3][137]	= settr(283,0,138,56,0,"assert(0)", 0, 2, 0);
	trans[3][138]	= settr(284,0,140,1,0,"(1)", 0, 2, 0);
	trans[3][141]	= settr(287,0,140,1,0,".(goto)", 0, 2, 0);
	T = trans[3][140] = settr(286,0,0,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(286,0,139,0,0,"DO", 0, 2, 0);
	trans[3][139]	= settr(285,0,140,57,57,"inp?type,seqno", 0, 511, 0);
	trans[3][142]	= settr(288,0,143,1,0,"break", 0, 2, 0);
	trans[3][143]	= settr(289,0,0,58,58,"-end-", 0, 3500, 0);

	/* proctype 2: sender */

	trans[2] = (Trans **) emalloc(132*sizeof(Trans *));

	T = trans[ 2][10] = settr(25,2,0,0,0,"ATOMIC", 0, 2, 0);
	T->nxt	= settr(25,2,1,0,0,"ATOMIC", 0, 2, 0);
	trans[2][1]	= settr(16,4,14,59,59,"offset = 0", 0, 2, 0); /* m: 2 -> 0,14 */
	reached2[2] = 1;
	trans[2][2]	= settr(0,0,0,0,0,"retries = 0",0,0,0);
	trans[2][3]	= settr(0,0,0,0,0,"maxretries = 6",0,0,0);
	trans[2][4]	= settr(0,0,0,0,0,"rcvrrdy = 0",0,0,0);
	trans[2][5]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[2][6]	= settr(0,0,0,0,0,"datat = data8",0,0,0);
	trans[2][7]	= settr(0,0,0,0,0,"queryt = query8",0,0,0);
	trans[2][8]	= settr(0,0,0,0,0,"lastt = last8",0,0,0);
	trans[2][9]	= settr(24,0,14,1,0,"goto s1", 0, 2, 0);
	T = trans[2][14] = settr(29,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(29,0,11,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(29,0,13,0,0,"IF", 0, 2, 0);
	trans[2][11]	= settr(26,0,12,60,0,"((len(inp)>0))", 1, 2, 0);
	trans[2][12]	= settr(27,0,25,61,61,"state = 2", 0, 2, 0);
	trans[2][15]	= settr(30,0,25,1,0,".(goto)", 0, 2, 0);
	trans[2][13]	= settr(28,0,25,62,0,"((len(inp)==0))", 1, 2, 0);
	trans[2][16]	= settr(31,0,25,1,0,"goto s2", 0, 2, 0);
	T = trans[2][25] = settr(40,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(40,0,17,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(40,0,19,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(40,0,21,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(40,0,23,0,0,"IF", 0, 2, 0);
	trans[2][17]	= settr(32,0,27,63,63,"((state==0))", 0, 2, 0);
	trans[2][18]	= settr(33,0,27,1,0,"goto s3", 0, 2, 0);
	trans[2][26]	= settr(41,0,27,1,0,".(goto)", 0, 2, 0);
	trans[2][19]	= settr(34,0,41,64,0,"((state==1))", 0, 2, 0);
	trans[2][20]	= settr(35,0,41,1,0,"goto s4", 0, 2, 0);
	trans[2][21]	= settr(36,0,71,65,0,"((state==2))", 0, 2, 0);
	trans[2][22]	= settr(37,0,71,1,0,"goto s7", 0, 2, 0);
	trans[2][23]	= settr(38,0,14,66,0,"((state>=3))", 0, 2, 0);
	trans[2][24]	= settr(39,0,14,1,0,"goto s1", 0, 2, 0);
	trans[2][27]	= settr(42,0,14,67,67,"out!queryt,offset", 0, 10, 0); /* m: 28 -> 14,0 */
	reached2[28] = 1;
	trans[2][28]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[2][29]	= settr(44,0,14,1,0,"goto s1", 0, 2, 0);
	T = trans[ 2][41] = settr(56,2,0,0,0,"ATOMIC", 0, 2, 0);
	T->nxt	= settr(56,2,34,0,0,"ATOMIC", 0, 2, 0);
	T = trans[2][34] = settr(49,2,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(49,2,30,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(49,2,32,0,0,"IF", 0, 2, 0);
	trans[2][30]	= settr(45,2,39,68,68,"((offset<3))", 0, 2, 0); /* m: 31 -> 39,0 */
	reached2[31] = 1;
	trans[2][31]	= settr(0,0,0,0,0,"type = datat",0,0,0);
	trans[2][35]	= settr(50,2,39,1,0,".(goto)", 0, 2, 0);
	trans[2][32]	= settr(47,2,39,69,69,"((offset>2))", 0, 2, 0); /* m: 33 -> 39,0 */
	reached2[33] = 1;
	trans[2][33]	= settr(0,0,0,0,0,"type = lastt",0,0,0);
	T = trans[2][39] = settr(54,2,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(54,2,36,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(54,2,38,0,0,"IF", 0, 2, 0);
	trans[2][36]	= settr(51,4,42,70,70,"((retries>0))", 0, 2, 0); /* m: 37 -> 42,0 */
	reached2[37] = 1;
	trans[2][37]	= settr(0,0,0,0,0,"type = queryt",0,0,0);
	trans[2][40]	= settr(55,0,42,71,71,".(goto)", 0, 2, 0);
	trans[2][38]	= settr(53,4,42,72,72,"((retries<=0))", 0, 2, 0); /* m: 40 -> 42,0 */
	reached2[40] = 1;
	trans[2][42]	= settr(57,0,53,73,73,"out!type,offset", 0, 10, 0);
	trans[2][43]	= settr(58,0,53,1,0,"goto s6", 0, 2, 0);
	trans[2][44]	= settr(59,0,125,74,74,"out!can,-(1)", 0, 10, 0);
	trans[2][45]	= settr(60,0,125,1,0,"goto F", 0, 2, 0);
	/* mark-down line 112 status 772 = 0 */
	T = trans[ 2][53] = settr(68,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(68,2,46,0,0,"ATOMIC", 1, 2, 0);
	trans[2][46]	= settr(61,2,50,75,75,"offset = (offset+1)", 1, 2, 0);
	T = trans[2][50] = settr(65,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(65,2,47,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(65,2,49,0,0,"IF", 1, 2, 0);
	trans[2][47]	= settr(62,4,14,76,76,"(((type==queryt)||(type==lastt)))", 1, 2, 0); /* m: 48 -> 14,0 */
	reached2[48] = 1;
	trans[2][48]	= settr(0,0,0,0,0,"state = 2",0,0,0);
	trans[2][51]	= settr(66,4,14,77,77,".(goto)", 1, 2, 0); /* m: 52 -> 0,14 */
	reached2[52] = 1;
	trans[2][49]	= settr(64,4,14,78,78,"(!(((type==queryt)||(type==lastt))))", 1, 2, 0); /* m: 51 -> 14,0 */
	reached2[51] = 1;
	trans[2][52]	= settr(67,0,14,1,0,"goto s1", 1, 2, 0);
	T = trans[ 2][71] = settr(86,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(86,2,54,0,0,"ATOMIC", 1, 509, 0);
	trans[2][54]	= settr(69,2,69,79,79,"inp?t,seqno", 1, 509, 0);
	T = trans[2][69] = settr(84,2,0,0,0,"IF", 1, 509, 0);
	T = T->nxt	= settr(84,2,55,0,0,"IF", 1, 509, 0);
	T = T->nxt	= settr(84,2,57,0,0,"IF", 1, 509, 0);
	T = T->nxt	= settr(84,2,59,0,0,"IF", 1, 509, 0);
	T = T->nxt	= settr(84,2,61,0,0,"IF", 1, 509, 0);
	T = T->nxt	= settr(84,2,63,0,0,"IF", 1, 509, 0);
	T = T->nxt	= settr(84,2,65,0,0,"IF", 1, 509, 0);
	    T->nxt	= settr(84,2,67,0,0,"IF", 1, 509, 0);
	trans[2][55]	= settr(70,4,72,80,80,"((t==zak))", 1, 509, 0); /* m: 56 -> 72,0 */
	reached2[56] = 1;
	trans[2][56]	= settr(71,0,72,1,0,"goto s8", 1, 509, 0);
	trans[2][70]	= settr(85,0,72,1,0,".(goto)", 1, 509, 0);
	trans[2][57]	= settr(72,4,75,81,81,"((t==ack))", 1, 509, 0); /* m: 58 -> 75,0 */
	reached2[58] = 1;
	trans[2][58]	= settr(73,0,75,1,0,"goto s9", 1, 509, 0);
	trans[2][59]	= settr(74,4,111,82,82,"((t==nak))", 1, 509, 0); /* m: 60 -> 111,0 */
	reached2[60] = 1;
	trans[2][60]	= settr(75,0,111,1,0,"goto s12", 1, 509, 0);
	trans[2][61]	= settr(76,4,125,83,83,"((t==-(2)))", 1, 509, 0); /* m: 62 -> 125,0 */
	reached2[62] = 1;
	trans[2][62]	= settr(77,0,125,1,0,"goto F", 1, 509, 0);
	trans[2][63]	= settr(78,4,124,84,84,"((t==-(3)))", 1, 509, 0); /* m: 64 -> 124,0 */
	reached2[64] = 1;
	trans[2][64]	= settr(79,0,124,1,0,"goto s13", 1, 509, 0);
	trans[2][65]	= settr(80,4,124,85,85,"((t==crcck))", 1, 509, 0); /* m: 66 -> 124,0 */
	reached2[66] = 1;
	trans[2][66]	= settr(81,0,124,1,0,"goto s13", 1, 509, 0);
	trans[2][67]	= settr(82,4,44,86,86,"(!(((((((t==zak)||(t==ack))||(t==nak))||(t==-(2)))||(t==-(3)))||(t==crcck))))", 1, 509, 0); /* m: 68 -> 44,0 */
	reached2[68] = 1;
	trans[2][68]	= settr(83,0,44,1,0,"goto s5", 1, 509, 0);
	trans[2][72]	= settr(87,0,73,87,87,"offset = seqno", 0, 2, 0);
	trans[2][73]	= settr(88,0,126,88,88,"out!zak,offset", 0, 10, 0);
	trans[2][74]	= settr(89,0,126,1,0,"goto S", 0, 2, 0);
	trans[2][75]	= settr(90,0,85,89,89,"toff = seqno", 0, 2, 0);
	trans[2][76]	= settr(91,0,85,1,0,"goto s10", 0, 2, 0);
	/* mark-down line 149 status 772 = 0 */
	T = trans[ 2][85] = settr(100,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(100,2,77,0,0,"ATOMIC", 1, 2, 0);
	trans[2][77]	= settr(92,2,83,90,90,"retries = 0", 1, 2, 0);
	T = trans[2][83] = settr(98,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(98,2,78,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(98,2,80,0,0,"IF", 1, 2, 0);
	trans[2][78]	= settr(93,4,14,91,91,"((offset>toff))", 1, 2, 0); /* m: 79 -> 14,0 */
	reached2[79] = 1;
	trans[2][79]	= settr(94,0,14,1,0,"goto s1", 1, 2, 0);
	trans[2][84]	= settr(99,0,96,1,0,".(goto)", 1, 2, 0);
	trans[2][80]	= settr(95,4,96,92,92,"((offset<=toff))", 1, 2, 0); /* m: 81 -> 96,0 */
	reached2[81] = 1;
	trans[2][81]	= settr(0,0,0,0,0,"offset = toff",0,0,0);
	trans[2][82]	= settr(97,0,96,1,0,"goto s11", 1, 2, 0);
	/* mark-down line 168 status 772 = 0 */
	T = trans[ 2][96] = settr(111,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(111,2,92,0,0,"ATOMIC", 1, 2, 0);
	T = trans[2][92] = settr(107,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(107,2,86,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(107,2,90,0,0,"IF", 1, 2, 0);
	trans[2][86]	= settr(101,4,14,93,93,"(!(rcvrrdy))", 1, 2, 0); /* m: 87 -> 14,0 */
	reached2[87] = 1;
	trans[2][87]	= settr(0,0,0,0,0,"rcvrrdy = 1",0,0,0);
	trans[2][88]	= settr(0,0,0,0,0,"maxretries = 5",0,0,0);
	trans[2][89]	= settr(0,0,0,0,0,"retries = 0",0,0,0);
	trans[2][93]	= settr(108,2,94,1,0,".(goto)", 1, 2, 0); /* m: 94 -> 0,14 */
	reached2[94] = 1;
	trans[2][90]	= settr(105,2,91,94,0,"(rcvrrdy)", 1, 2, 0);
	trans[2][91]	= settr(106,4,14,95,95,"(1)", 1, 2, 0); /* m: 94 -> 14,0 */
	reached2[94] = 1;
	trans[2][94]	= settr(109,4,14,96,96,"state = 1", 1, 2, 0); /* m: 95 -> 0,14 */
	reached2[95] = 1;
	trans[2][95]	= settr(110,0,14,1,0,"goto s1", 1, 2, 0);
	/* mark-down line 176 status 772 = 0 */
	T = trans[ 2][111] = settr(126,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(126,2,97,0,0,"ATOMIC", 1, 2, 0);
	trans[2][97]	= settr(112,2,101,97,97,"toff = seqno", 1, 2, 0);
	T = trans[2][101] = settr(116,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(116,2,98,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(116,2,100,0,0,"IF", 1, 2, 0);
	trans[2][98]	= settr(113,4,85,98,98,"((toff>=offset))", 1, 2, 0); /* m: 99 -> 85,0 */
	reached2[99] = 1;
	trans[2][99]	= settr(114,0,85,1,0,"goto s10", 1, 2, 0);
	trans[2][102]	= settr(117,2,103,1,0,".(goto)", 1, 2, 0); /* m: 103 -> 0,107 */
	reached2[103] = 1;
	trans[2][100]	= settr(115,2,107,99,99,"((toff<offset))", 1, 2, 0); /* m: 103 -> 107,0 */
	reached2[103] = 1;
	trans[2][103]	= settr(118,2,107,100,100,"retries = (retries+1)", 1, 2, 0);
	T = trans[2][107] = settr(122,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(122,2,104,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(122,2,106,0,0,"IF", 1, 2, 0);
	trans[2][104]	= settr(119,4,44,101,101,"((retries>=maxretries))", 1, 2, 0); /* m: 105 -> 44,0 */
	reached2[105] = 1;
	trans[2][105]	= settr(120,0,44,1,0,"goto s5", 1, 2, 0);
	trans[2][108]	= settr(123,2,109,1,0,".(goto)", 1, 2, 0); /* m: 109 -> 0,96 */
	reached2[109] = 1;
	trans[2][106]	= settr(121,4,96,102,102,"((retries<maxretries))", 1, 2, 0); /* m: 109 -> 96,0 */
	reached2[109] = 1;
	trans[2][109]	= settr(124,4,96,103,103,"offset = toff", 1, 2, 0); /* m: 110 -> 0,96 */
	reached2[110] = 1;
	trans[2][110]	= settr(125,0,96,1,0,"goto s11", 1, 2, 0);
	/* mark-down line 193 status 772 = 0 */
	T = trans[ 2][124] = settr(139,2,0,0,0,"ATOMIC", 1, 2, 0);
	T->nxt	= settr(139,2,122,0,0,"ATOMIC", 1, 2, 0);
	T = trans[2][122] = settr(137,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(137,2,112,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(137,2,114,0,0,"IF", 1, 2, 0);
	trans[2][112]	= settr(127,4,44,104,104,"((retries>=maxretries))", 1, 2, 0); /* m: 113 -> 44,0 */
	reached2[113] = 1;
	trans[2][113]	= settr(128,0,44,1,0,"goto s5", 1, 2, 0);
	trans[2][123]	= settr(138,0,125,1,0,".(goto)", 1, 2, 0);
	trans[2][114]	= settr(129,2,119,105,0,"((retries<maxretries))", 1, 2, 0);
	T = trans[2][119] = settr(134,2,0,0,0,"IF", 1, 2, 0);
	T = T->nxt	= settr(134,2,115,0,0,"IF", 1, 2, 0);
	    T->nxt	= settr(134,2,117,0,0,"IF", 1, 2, 0);
	trans[2][115]	= settr(130,4,14,106,106,"(rcvrrdy)", 1, 2, 0); /* m: 116 -> 14,0 */
	reached2[116] = 1;
	trans[2][116]	= settr(0,0,0,0,0,"state = 1",0,0,0);
	trans[2][120]	= settr(135,2,121,1,0,".(goto)", 1, 2, 0); /* m: 121 -> 0,14 */
	reached2[121] = 1;
	trans[2][117]	= settr(132,4,14,107,107,"(!(rcvrrdy))", 1, 2, 0); /* m: 118 -> 14,0 */
	reached2[118] = 1;
	trans[2][118]	= settr(0,0,0,0,0,"state = 0",0,0,0);
	trans[2][121]	= settr(136,0,14,108,108,"goto s1", 1, 2, 0);
	trans[2][125]	= settr(140,0,126,109,0,"assert(0)", 0, 2, 0);
	trans[2][126]	= settr(141,0,128,1,0,"(1)", 0, 2, 0);
	trans[2][129]	= settr(144,0,128,1,0,".(goto)", 0, 2, 0);
	T = trans[2][128] = settr(143,0,0,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(143,0,127,0,0,"DO", 0, 2, 0);
	trans[2][127]	= settr(142,0,128,110,110,"inp?t,seqno", 1, 509, 0);
	trans[2][130]	= settr(145,0,131,1,0,"break", 0, 2, 0);
	trans[2][131]	= settr(146,0,0,111,111,"-end-", 0, 3500, 0);

	/* proctype 1: channel */

	trans[1] = (Trans **) emalloc(12*sizeof(Trans *));

	trans[1][9]	= settr(13,0,8,1,0,".(goto)", 0, 2, 0);
	T = trans[1][8] = settr(12,0,0,0,0,"DO", 0, 2, 0);
	    T->nxt	= settr(12,0,1,0,0,"DO", 0, 2, 0);
	trans[1][1]	= settr(5,0,6,112,112,"inp?a,b", 0, 507, 0);
	T = trans[1][6] = settr(10,0,0,0,0,"IF", 0, 2, 0);
	T = T->nxt	= settr(10,0,2,0,0,"IF", 0, 2, 0);
	    T->nxt	= settr(10,0,3,0,0,"IF", 0, 2, 0);
	trans[1][2]	= settr(6,0,8,113,113,"out!a,b", 0, 8, 0);
	trans[1][7]	= settr(11,0,8,1,0,".(goto)", 0, 2, 0);
	trans[1][3]	= settr(7,0,5,114,114,"(((cnt==0)&&(a!=zak)))", 0, 2, 0); /* m: 4 -> 5,0 */
	reached1[4] = 1;
	trans[1][4]	= settr(0,0,0,0,0,"cnt = (cnt+1)",0,0,0);
	trans[1][5]	= settr(9,0,8,115,115,"out!crcck,b", 0, 8, 0);
	trans[1][10]	= settr(14,0,11,1,0,"break", 0, 2, 0);
	trans[1][11]	= settr(15,0,0,116,116,"-end-", 0, 3500, 0);

	/* proctype 0: :init: */

	trans[0] = (Trans **) emalloc(6*sizeof(Trans *));

	T = trans[ 0][4] = settr(3,2,0,0,0,"ATOMIC", 0, 2, 0);
	T->nxt	= settr(3,2,1,0,0,"ATOMIC", 0, 2, 0);
	trans[0][1]	= settr(0,2,2,117,117,"(run sender(RtoS,StoC))", 0, 2, 0);
	trans[0][2]	= settr(1,2,3,118,118,"(run channel(StoC,CtoR))", 0, 2, 0);
	trans[0][3]	= settr(2,0,5,119,119,"(run receiver(CtoR,RtoS))", 0, 2, 0);
	trans[0][5]	= settr(4,0,0,120,120,"-end-", 0, 3500, 0);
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
