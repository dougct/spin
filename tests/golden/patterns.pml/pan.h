#ifndef PAN_H
#define PAN_H

#define SpinVersion	"Spin Version 6.5.2 -- 18 September 2025"
#define PanSource	"/home/dougct/Spin/Examples/LTL/patterns.pml"

#define G_long	8
#define G_int	4

#define ulong	unsigned long
#define ushort	unsigned short
#ifdef WIN64
	#define ONE_L	(1L)
/*	#define long	long long */
#else
	#define ONE_L	(1L)
#endif

#ifdef BFS_PAR
	#define NRUNS	0
	#ifndef BFS
		#define BFS
	#endif
	#ifndef PUTPID
		#define PUTPID
	#endif

	#if !defined(USE_TDH) && !defined(NO_TDH)
		#define USE_TDH
	#endif
	#if defined(USE_TDH) && !defined(NO_HC)
		#define HC /* default for USE_TDH */
	#endif
	#ifndef BFS_MAXPROCS
		#define BFS_MAXPROCS	64	/* max nr of cores to use */
	#endif
	#define BFS_GLOB	0	/* global lock */
	#define BFS_ORD		1	/* used with -DCOLLAPSE */
	#define BFS_MEM		2	/* malloc from shared heap */
	#define BFS_PRINT	3	/* protect printfs */
	#define BFS_STATE	4	/* hashtable */

	#define BFS_INQ 	2	/* state is in q */

	#ifdef BFS_FIFO
	  #define BFS_ID(a,b)	(BFS_STATE + (int) ((a)*BFS_MAXPROCS+(b)))
	  #define BFS_MAXLOCKS	(BFS_STATE + (BFS_MAXPROCS*BFS_MAXPROCS))
	#else
	  #ifndef BFS_W
		#define BFS_W	10
	  #endif
	  #define BFS_MASK	((1<<BFS_W) - 1)
	  #define BFS_ID	(BFS_STATE + (int) (j1_spin & (BFS_MASK)))
	  #define BFS_MAXLOCKS	(BFS_STATE + (1<<BFS_W))
	#endif
	#undef NCORE
	extern int Cores, who_am_i;
	#ifndef SAFETY
	  #if !defined(BFS_STAGGER) && !defined(BFS_DISK)
		#define BFS_STAGGER	64 /* randomizer, was 16 */
	  #endif
	  #ifndef L_BOUND
		#define L_BOUND 	10 /* default */
	  #endif
	  extern int L_bound;
	#endif
	#if defined(BFS_DISK) && defined(BFS_STAGGER)
		#error BFS_DISK and BFS_STAGGER are not compatible
	#endif
#endif

#if defined(BFS)
	#ifndef SAFETY
		#define SAFETY
	#endif
	#ifndef XUSAFE
		#define XUSAFE
	#endif
#endif
#ifndef uchar
	#define uchar	unsigned char
#endif
#ifndef uint
	#define uint	unsigned int
#endif
#define DELTA	500
#ifdef MA
	#if NCORE>1 && !defined(SEP_STATE)
		#define SEP_STATE
	#endif
	#if MA==1
		#undef MA
		#define MA	100
	#endif
#endif
#ifdef W_XPT
	#if W_XPT==1
		#undef W_XPT
		#define W_XPT 1000000
	#endif
#endif
#ifndef NFAIR
	#define NFAIR	2	/* must be >= 2 */
#endif
#define HAS_LTL	1
#define HAS_CODE	1
#if defined(RANDSTORE) && !defined(RANDSTOR)
	#define RANDSTOR	RANDSTORE
#endif
#define MERGED	1
#if !defined(HAS_LAST) && defined(BCS)
	#define HAS_LAST	1 /* use it, but */
	#ifndef STORE_LAST
		#define NO_LAST	1 /* don't store it */
	#endif
#endif
#if defined(BCS) && defined(BITSTATE)
	#ifndef NO_CTX
		#define STORE_CTX	1
	#endif
#endif
#ifdef NP
	#define HAS_NP	2
	#define VERI	51	/* np_ */
#endif
#if defined(NOCLAIM) && defined(NP)
	#undef NOCLAIM
#endif
#ifndef NOCLAIM
	#define NCLAIMS	50
	#ifndef NP
		#define VERI	50
	#endif
#endif

typedef struct S_F_MAP {
	char *fnm;
	int from;
	int upto;
} S_F_MAP;

#define _nstates50	793	/* cc5 */
#define minseq50	11074
#define maxseq50	11865
#define _endstate50	792

#define _nstates49	243	/* cc4 */
#define minseq49	10832
#define maxseq49	11073
#define _endstate49	242

#define _nstates48	33	/* cc3 */
#define minseq48	10800
#define maxseq48	10831
#define _endstate48	32

#define _nstates47	241	/* cc2 */
#define minseq47	10560
#define maxseq47	10799
#define _endstate47	240

#define _nstates46	39	/* cc1 */
#define minseq46	10522
#define maxseq46	10559
#define _endstate46	38

#define _nstates45	702	/* rc10 */
#define minseq45	9821
#define maxseq45	10521
#define _endstate45	701

#define _nstates44	147	/* rc9 */
#define minseq44	9675
#define maxseq44	9820
#define _endstate44	146

#define _nstates43	30	/* rc8 */
#define minseq43	9646
#define maxseq43	9674
#define _endstate43	29

#define _nstates42	145	/* rc7 */
#define minseq42	9502
#define maxseq42	9645
#define _endstate42	144

#define _nstates41	30	/* rc6 */
#define minseq41	9473
#define maxseq41	9501
#define _endstate41	29

#define _nstates40	1220	/* rc5 */
#define minseq40	8254
#define maxseq40	9472
#define _endstate40	1219

#define _nstates39	173	/* rc4 */
#define minseq39	8082
#define maxseq39	8253
#define _endstate39	172

#define _nstates38	94	/* rc3 */
#define minseq38	7989
#define maxseq38	8081
#define _endstate38	93

#define _nstates37	176	/* rc2 */
#define minseq37	7814
#define maxseq37	7988
#define _endstate37	175

#define _nstates36	39	/* rc1 */
#define minseq36	7776
#define maxseq36	7813
#define _endstate36	38

#define _nstates35	44	/* pc10 */
#define minseq35	7733
#define maxseq35	7775
#define _endstate35	43

#define _nstates34	77	/* pc9 */
#define minseq34	7657
#define maxseq34	7732
#define _endstate34	76

#define _nstates33	4698	/* pc8 */
#define minseq33	2960
#define maxseq33	7656
#define _endstate33	4697

#define _nstates32	64	/* pc7 */
#define minseq32	2897
#define maxseq32	2959
#define _endstate32	63

#define _nstates31	69	/* pc6 */
#define minseq31	2829
#define maxseq31	2896
#define _endstate31	68

#define _nstates30	141	/* pc5 */
#define minseq30	2689
#define maxseq30	2828
#define _endstate30	140

#define _nstates29	66	/* pc4 */
#define minseq29	2624
#define maxseq29	2688
#define _endstate29	65

#define _nstates28	1421	/* pc3 */
#define minseq28	1204
#define maxseq28	2623
#define _endstate28	1420

#define _nstates27	53	/* pc2 */
#define minseq27	1152
#define maxseq27	1203
#define _endstate27	52

#define _nstates26	119	/* pc1 */
#define minseq26	1034
#define maxseq26	1151
#define _endstate26	118

#define _nstates25	137	/* r5 */
#define minseq25	898
#define maxseq25	1033
#define _endstate25	136

#define _nstates24	51	/* r4 */
#define minseq24	848
#define maxseq24	897
#define _endstate24	50

#define _nstates23	23	/* r3 */
#define minseq23	826
#define maxseq23	847
#define _endstate23	22

#define _nstates22	40	/* r2 */
#define minseq22	787
#define maxseq22	825
#define _endstate22	39

#define _nstates21	14	/* r1 */
#define minseq21	774
#define maxseq21	786
#define _endstate21	13

#define _nstates20	53	/* p5 */
#define minseq20	722
#define maxseq20	773
#define _endstate20	52

#define _nstates19	45	/* p4 */
#define minseq19	678
#define maxseq19	721
#define _endstate19	44

#define _nstates18	214	/* p3 */
#define minseq18	465
#define maxseq18	677
#define _endstate18	213

#define _nstates17	31	/* p2 */
#define minseq17	435
#define maxseq17	464
#define _endstate17	30

#define _nstates16	39	/* p1 */
#define minseq16	397
#define maxseq16	434
#define _endstate16	38

#define _nstates15	53	/* u5 */
#define minseq15	345
#define maxseq15	396
#define _endstate15	52

#define _nstates14	27	/* u4 */
#define minseq14	319
#define maxseq14	344
#define _endstate14	26

#define _nstates13	21	/* u3 */
#define minseq13	299
#define maxseq13	318
#define _endstate13	20

#define _nstates12	18	/* u2 */
#define minseq12	282
#define maxseq12	298
#define _endstate12	17

#define _nstates11	11	/* u1 */
#define minseq11	272
#define maxseq11	281
#define _endstate11	10

#define _nstates10	21	/* e5 */
#define minseq10	252
#define maxseq10	271
#define _endstate10	20

#define _nstates9	53	/* e4 */
#define minseq9	200
#define maxseq9	251
#define _endstate9	52

#define _nstates8	30	/* e3 */
#define minseq8	171
#define maxseq8	199
#define _endstate8	29

#define _nstates7	39	/* e2 */
#define minseq7	133
#define maxseq7	170
#define _endstate7	38

#define _nstates6	7	/* e1 */
#define minseq6	127
#define maxseq6	132
#define _endstate6	6

#define _nstates5	53	/* a5 */
#define minseq5	75
#define maxseq5	126
#define _endstate5	52

#define _nstates4	27	/* a4 */
#define minseq4	49
#define maxseq4	74
#define _endstate4	26

#define _nstates3	21	/* a3 */
#define minseq3	29
#define maxseq3	48
#define _endstate3	20

#define _nstates2	18	/* a2 */
#define minseq2	12
#define maxseq2	28
#define _endstate2	17

#define _nstates1	11	/* a1 */
#define minseq1	2
#define maxseq1	11
#define _endstate1	10

#define _nstates0	3	/* :init: */
#define minseq0	0
#define maxseq0	1
#define _endstate0	2

extern short src_ln50[];
extern short src_ln49[];
extern short src_ln48[];
extern short src_ln47[];
extern short src_ln46[];
extern short src_ln45[];
extern short src_ln44[];
extern short src_ln43[];
extern short src_ln42[];
extern short src_ln41[];
extern short src_ln40[];
extern short src_ln39[];
extern short src_ln38[];
extern short src_ln37[];
extern short src_ln36[];
extern short src_ln35[];
extern short src_ln34[];
extern short src_ln33[];
extern short src_ln32[];
extern short src_ln31[];
extern short src_ln30[];
extern short src_ln29[];
extern short src_ln28[];
extern short src_ln27[];
extern short src_ln26[];
extern short src_ln25[];
extern short src_ln24[];
extern short src_ln23[];
extern short src_ln22[];
extern short src_ln21[];
extern short src_ln20[];
extern short src_ln19[];
extern short src_ln18[];
extern short src_ln17[];
extern short src_ln16[];
extern short src_ln15[];
extern short src_ln14[];
extern short src_ln13[];
extern short src_ln12[];
extern short src_ln11[];
extern short src_ln10[];
extern short src_ln9[];
extern short src_ln8[];
extern short src_ln7[];
extern short src_ln6[];
extern short src_ln5[];
extern short src_ln4[];
extern short src_ln3[];
extern short src_ln2[];
extern short src_ln1[];
extern short src_ln0[];
extern S_F_MAP src_file50[];
extern S_F_MAP src_file49[];
extern S_F_MAP src_file48[];
extern S_F_MAP src_file47[];
extern S_F_MAP src_file46[];
extern S_F_MAP src_file45[];
extern S_F_MAP src_file44[];
extern S_F_MAP src_file43[];
extern S_F_MAP src_file42[];
extern S_F_MAP src_file41[];
extern S_F_MAP src_file40[];
extern S_F_MAP src_file39[];
extern S_F_MAP src_file38[];
extern S_F_MAP src_file37[];
extern S_F_MAP src_file36[];
extern S_F_MAP src_file35[];
extern S_F_MAP src_file34[];
extern S_F_MAP src_file33[];
extern S_F_MAP src_file32[];
extern S_F_MAP src_file31[];
extern S_F_MAP src_file30[];
extern S_F_MAP src_file29[];
extern S_F_MAP src_file28[];
extern S_F_MAP src_file27[];
extern S_F_MAP src_file26[];
extern S_F_MAP src_file25[];
extern S_F_MAP src_file24[];
extern S_F_MAP src_file23[];
extern S_F_MAP src_file22[];
extern S_F_MAP src_file21[];
extern S_F_MAP src_file20[];
extern S_F_MAP src_file19[];
extern S_F_MAP src_file18[];
extern S_F_MAP src_file17[];
extern S_F_MAP src_file16[];
extern S_F_MAP src_file15[];
extern S_F_MAP src_file14[];
extern S_F_MAP src_file13[];
extern S_F_MAP src_file12[];
extern S_F_MAP src_file11[];
extern S_F_MAP src_file10[];
extern S_F_MAP src_file9[];
extern S_F_MAP src_file8[];
extern S_F_MAP src_file7[];
extern S_F_MAP src_file6[];
extern S_F_MAP src_file5[];
extern S_F_MAP src_file4[];
extern S_F_MAP src_file3[];
extern S_F_MAP src_file2[];
extern S_F_MAP src_file1[];
extern S_F_MAP src_file0[];

#define T_ID	unsigned short
#define _T5	4778
#define _T2	4779
#define WS		8 /* word size in bytes */
#define SYNC	0
#define ASYNC	0

#ifndef NCORE
	#ifdef DUAL_CORE
		#define NCORE	2
	#elif QUAD_CORE
		#define NCORE	4
	#else
		#define NCORE	1
	#endif
#endif

typedef struct P50 { /* cc5 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P50;
#define Air50	(sizeof(P50) - 4)

typedef struct P49 { /* cc4 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P49;
#define Air49	(sizeof(P49) - 4)

typedef struct P48 { /* cc3 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P48;
#define Air48	(sizeof(P48) - 4)

typedef struct P47 { /* cc2 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P47;
#define Air47	(sizeof(P47) - 4)

typedef struct P46 { /* cc1 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P46;
#define Air46	(sizeof(P46) - 4)

typedef struct P45 { /* rc10 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P45;
#define Air45	(sizeof(P45) - 4)

typedef struct P44 { /* rc9 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P44;
#define Air44	(sizeof(P44) - 4)

typedef struct P43 { /* rc8 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P43;
#define Air43	(sizeof(P43) - 4)

typedef struct P42 { /* rc7 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P42;
#define Air42	(sizeof(P42) - 4)

typedef struct P41 { /* rc6 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P41;
#define Air41	(sizeof(P41) - 4)

typedef struct P40 { /* rc5 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P40;
#define Air40	(sizeof(P40) - 4)

typedef struct P39 { /* rc4 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P39;
#define Air39	(sizeof(P39) - 4)

typedef struct P38 { /* rc3 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P38;
#define Air38	(sizeof(P38) - 4)

typedef struct P37 { /* rc2 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P37;
#define Air37	(sizeof(P37) - 4)

typedef struct P36 { /* rc1 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P36;
#define Air36	(sizeof(P36) - 4)

typedef struct P35 { /* pc10 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P35;
#define Air35	(sizeof(P35) - 4)

typedef struct P34 { /* pc9 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P34;
#define Air34	(sizeof(P34) - 4)

typedef struct P33 { /* pc8 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P33;
#define Air33	(sizeof(P33) - 4)

typedef struct P32 { /* pc7 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P32;
#define Air32	(sizeof(P32) - 4)

typedef struct P31 { /* pc6 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P31;
#define Air31	(sizeof(P31) - 4)

typedef struct P30 { /* pc5 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P30;
#define Air30	(sizeof(P30) - 4)

typedef struct P29 { /* pc4 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P29;
#define Air29	(sizeof(P29) - 4)

typedef struct P28 { /* pc3 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P28;
#define Air28	(sizeof(P28) - 4)

typedef struct P27 { /* pc2 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P27;
#define Air27	(sizeof(P27) - 4)

typedef struct P26 { /* pc1 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P26;
#define Air26	(sizeof(P26) - 4)

typedef struct P25 { /* r5 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P25;
#define Air25	(sizeof(P25) - 4)

typedef struct P24 { /* r4 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P24;
#define Air24	(sizeof(P24) - 4)

typedef struct P23 { /* r3 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P23;
#define Air23	(sizeof(P23) - 4)

typedef struct P22 { /* r2 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P22;
#define Air22	(sizeof(P22) - 4)

typedef struct P21 { /* r1 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P21;
#define Air21	(sizeof(P21) - 4)

typedef struct P20 { /* p5 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P20;
#define Air20	(sizeof(P20) - 4)

typedef struct P19 { /* p4 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P19;
#define Air19	(sizeof(P19) - 4)

typedef struct P18 { /* p3 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P18;
#define Air18	(sizeof(P18) - 4)

typedef struct P17 { /* p2 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P17;
#define Air17	(sizeof(P17) - 4)

typedef struct P16 { /* p1 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P16;
#define Air16	(sizeof(P16) - 4)

typedef struct P15 { /* u5 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P15;
#define Air15	(sizeof(P15) - 4)

typedef struct P14 { /* u4 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P14;
#define Air14	(sizeof(P14) - 4)

typedef struct P13 { /* u3 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P13;
#define Air13	(sizeof(P13) - 4)

typedef struct P12 { /* u2 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P12;
#define Air12	(sizeof(P12) - 4)

typedef struct P11 { /* u1 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P11;
#define Air11	(sizeof(P11) - 4)

typedef struct P10 { /* e5 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P10;
#define Air10	(sizeof(P10) - 4)

typedef struct P9 { /* e4 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P9;
#define Air9	(sizeof(P9) - 4)

typedef struct P8 { /* e3 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P8;
#define Air8	(sizeof(P8) - 4)

typedef struct P7 { /* e2 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P7;
#define Air7	(sizeof(P7) - 4)

typedef struct P6 { /* e1 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P6;
#define Air6	(sizeof(P6) - 4)

typedef struct P5 { /* a5 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P5;
#define Air5	(sizeof(P5) - 4)

typedef struct P4 { /* a4 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P4;
#define Air4	(sizeof(P4) - 4)

typedef struct P3 { /* a3 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P3;
#define Air3	(sizeof(P3) - 4)

typedef struct P2 { /* a2 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P2;
#define Air2	(sizeof(P2) - 4)

typedef struct P1 { /* a1 */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P1;
#define Air1	(sizeof(P1) - 4)

#define Pinit	((P0 *)_this)
typedef struct P0 { /* :init: */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P0;
#define Air0	(sizeof(P0) - 4)

typedef struct P51 { /* np_ */
	unsigned _pid : 8;  /* 0..255 */
	unsigned _t   : 7; /* proctype */
	unsigned _p   : 14; /* state    */
#ifdef HAS_PRIORITY
	unsigned _priority : 8; /* 0..255 */
#endif
} P51;
#define Air51	(sizeof(P51) - 4)


#ifndef NOCLAIM
 #ifndef NP
	#undef VERI
	#define VERI	52
 #endif
	#define Pclaim	P52

typedef struct P52 {
	unsigned _pid : 8; /* always zero */
	unsigned _t   : 7; /* active-claim type  */
	unsigned _p   : 14; /* active-claim state */
	unsigned _n   : 7; /* active-claim index */
	uchar c_cur[NCLAIMS]; /* claim-states */
} P52;
	#define Air52	(0)

#endif
#if defined(BFS) && defined(REACH)
	#undef REACH
#endif
#ifdef VERI
	#define BASE	1
#else
	#define BASE	0
#endif
typedef struct Trans {
	short atom;	/* if &2 = atomic trans; if &8 local */
#ifdef HAS_UNLESS
	short escp[HAS_UNLESS];	/* lists the escape states */
	short e_trans;	/* if set, this is an escp-trans */
#endif
	short tpe[2];	/* class of operation (for reduction) */
	short qu[6];	/* for conditional selections: qid's  */
	uchar ty[6];	/* ditto: type's */
#ifdef NIBIS
	short om;	/* completion status of preselects */
#endif
	char *tp;	/* src txt of statement */
	int st;		/* the nextstate */
	int t_id;	/* transition id, unique within proc */
	int forw;	/* index forward transition */
	int back;	/* index return  transition */
	struct Trans *nxt;
} Trans;

#ifdef TRIX
	#define qptr(x)	(channels[x]->body)
	#define pptr(x)	(processes[x]->body)
#else
	#define qptr(x)	(((uchar *)&now)+(int)q_offset[x])
	#define pptr(x)	(((uchar *)&now)+(int)proc_offset[x])
#endif
extern uchar *Pptr(int);
extern uchar *Qptr(int);
#define q_sz(x)	(((Q0 *)qptr(x))->Qlen)

#ifdef TRIX
	#ifdef VECTORSZ
		#undef VECTORSZ
	#endif
	#if WS==4
		#define VECTORSZ	2056	/* ((MAXPROC+MAXQ+4)*sizeof(uchar *)) */
	#else
		#define VECTORSZ	4112	/* the formula causes probs in preprocessing */
	#endif
#else
	#ifndef VECTORSZ
		#define VECTORSZ	1024	/* sv size in bytes */
	#endif
#endif

#define MAXQ   	255
#define MAXPROC	255

#ifdef VERBOSE
	#ifndef CHECK
		#define CHECK
	#endif
	#ifndef DEBUG
		#define DEBUG
	#endif
#endif
#ifdef SAFETY
	#ifndef NOFAIR
		#define NOFAIR
	#endif
#endif
#ifdef NOREDUCE
	#ifndef XUSAFE
		#define XUSAFE
	#endif
	#if !defined(SAFETY) && !defined(MA)
		#define FULLSTACK
	#endif
#else
	#ifdef BITSTATE
		#if defined(SAFETY) && WS<=4
			#define CNTRSTACK
		#else
			#define FULLSTACK
		#endif
	#else
		#define FULLSTACK
	#endif
#endif
#ifdef BITSTATE
	#ifndef NOCOMP
		#define NOCOMP
	#endif
	#if !defined(LC) && defined(SC)
		#define LC
	#endif
#endif
#if defined(COLLAPSE2) || defined(COLLAPSE3) || defined(COLLAPSE4)
	/* accept the above for backward compatibility */
	#define COLLAPSE
#endif
#ifdef HC
	#undef HC
	#define HC4
#endif
#if defined(HC0) || defined(HC1) || defined(HC2) || defined(HC3) || defined(HC4)
	#define HC	4
#endif

typedef struct _Stack  {	 /* for queues and processes */
#if VECTORSZ>32000
	int o_delta;
	#ifndef TRIX
		int o_offset;
		int o_skip;
	#endif
	int o_delqs;
#else
	short o_delta;
	#ifndef TRIX
		short o_offset;
		short o_skip;
	#endif
	short o_delqs;
#endif
	short o_boq;
#ifdef TRIX
	short parent;
	char *b_ptr;
#else
	char *body;
#endif
#ifndef XUSAFE
	char *o_name;
#endif
	struct _Stack *nxt;
	struct _Stack *lst;
} _Stack;

typedef struct Svtack { /* for complete state vector */
#if VECTORSZ>32000
	int o_delta;
	int m_delta;
#else
	short o_delta;	 /* current size of frame */
	short m_delta;	 /* maximum size of frame */
#endif
#if SYNC
	short o_boq;
#endif
#define StackSize	(WS)
	char *body;
	struct Svtack *nxt;
	struct Svtack *lst;
} Svtack;

typedef struct State {
	uchar _nr_pr;
	uchar _nr_qs;
	uchar   _a_t;	/* cycle detection */
#ifndef NOFAIR
	uchar   _cnt[NFAIR];	/* counters, weak fairness */
#endif
#ifndef NOVSZ
#if VECTORSZ<65536
	unsigned short _vsz;
#else
	ulong  _vsz;
#endif
#endif
#ifdef HAS_LAST
	uchar  _last;	/* pid executed in last step */
#endif
#if defined(BITSTATE) && defined(BCS) && defined(STORE_CTX)
	uchar  _ctx;	/* nr of context switches so far */
#endif
#if defined(BFS_PAR) && defined(L_BOUND)
	uchar  _l_bnd;	/* bounded liveness */
	uchar *_l_sds;	/* seed state */
#endif
#ifdef EVENT_TRACE
	#if nstates_event<256
		uchar _event;
	#else
		unsigned short _event;
	#endif
#endif
	int P;
	int Q;
	int R;
	int S;
	int T;
	int Z;
#ifdef TRIX
	/* room for 512 proc+chan ptrs, + safety margin */
	char *_ids_[MAXPROC+MAXQ+4];
#else
	uchar sv[VECTORSZ];
#endif
} State;

#ifdef TRIX
typedef struct TRIX_v6 {
	uchar *body; /* aligned */
#ifndef BFS
	short modified;
#endif
	short psize;
	short parent_pid;
	struct TRIX_v6 *nxt;
} TRIX_v6;
#endif

#define HAS_TRACK	0
#define FORWARD_MOVES	"pan.m"
#define BACKWARD_MOVES	"pan.b"
#define TRANSITIONS	"pan.t"
#define _NP_	51
#define _nstates51	3 /* np_ */
#define _endstate51	2 /* np_ */

#define _start51	0 /* np_ */
#define _start50	30
#define _start49	13
#define _start48	10
#define _start47	11
#define _start46	7
#define _start45	34
#define _start44	13
#define _start43	10
#define _start42	11
#define _start41	7
#define _start40	16
#define _start39	7
#define _start38	7
#define _start37	10
#define _start36	5
#define _start35	12
#define _start34	11
#define _start33	42
#define _start32	9
#define _start31	9
#define _start30	20
#define _start29	11
#define _start28	54
#define _start27	9
#define _start26	18
#define _start25	18
#define _start24	9
#define _start23	7
#define _start22	7
#define _start21	5
#define _start20	12
#define _start19	12
#define _start18	17
#define _start17	10
#define _start16	10
#define _start15	12
#define _start14	7
#define _start13	8
#define _start12	5
#define _start11	6
#define _start10	8
#define _start9	12
#define _start8	7
#define _start7	10
#define _start6	3
#define _start5	12
#define _start4	7
#define _start3	8
#define _start2	5
#define _start1	6
#define _start0	1
#ifdef NP
	#define ACCEPT_LAB	1 /* at least 1 in np_ */
#else
	#define ACCEPT_LAB	236 /* user-defined accept labels */
#endif
#ifdef MEMCNT
	#ifdef MEMLIM
		#warning -DMEMLIM takes precedence over -DMEMCNT
		#undef MEMCNT
	#else
		#if MEMCNT<20
			#warning using minimal value -DMEMCNT=20 (=1MB)
			#define MEMLIM	(1)
			#undef MEMCNT
		#else
			#if MEMCNT==20
				#define MEMLIM	(1)
				#undef MEMCNT
			#else
			 #if MEMCNT>=50
				#error excessive value for MEMCNT
			 #else
				#define MEMLIM	(1<<(MEMCNT-20))
			 #endif
			#endif
		#endif
	#endif
#endif
#if NCORE>1 && !defined(MEMLIM)
	#define MEMLIM	(2048)	/* need a default, using 2 GB */
#endif
#define PROG_LAB	0 /* progress labels */
#define NQS	0
typedef struct Q0 {	/* generic q */
	uchar Qlen;	/* q_size */
	uchar _t;
} Q0;

/** function prototypes **/
char *emalloc(ulong);
char *Malloc(ulong);
int Boundcheck(int, int, int, int, Trans *);
int addqueue(int, int, int);
/* int atoi(char *); */
/* int abort(void); */
int close(int);
int delproc(int, int);
int endstate(void);
int find_claim(char *);
int h_store(char *, int);
int pan_rand(void);
int q_cond(short, Trans *);
int q_full(int);
int q_len(int);
int q_zero(int);
int qrecv(int, int, int, int);
int unsend(int);
/* void *sbrk(int); */
void spin_assert(int, char *, int, int, Trans *);
#ifdef BFS_PAR
void bfs_printf(const char *, ...);
volatile uchar *sh_pre_malloc(ulong);
#endif
void c_chandump(int);
void c_globals(void);
void c_locals(int, int);
void checkcycles(void);
void crack(int, int, Trans *, short *);
void d_sfh(uchar *, int);
void d_hash(uchar *, int);
void m_hash(uchar *, int);
void s_hash(uchar *, int);
void delq(int);
void dot_crack(int, int, Trans *);
void do_reach(void);
void pan_exit(int);
void exit(int);
#ifdef BFS_PAR
	void bfs_setup_mem(void);
#endif
#ifdef BITSTATE
	void sinit(void);
#else
	void hinit(void);
#endif
void imed(Trans *, int, int, int);
void new_state(void);
void p_restor(int);
void putpeg(int, int);
void putrail(void);
void q_restor(void);
void retrans(int, int, int, short *, uchar *, uchar *);
void select_claim(int);
void settable(void);
void setq_claim(int, int, char *, int, char *);
void sv_restor(void);
void sv_save(void);
void tagtable(int, int, int, short *, uchar *);
void do_dfs(int, int, int, short *, uchar *, uchar *);
void unrecv(int, int, int, int, int);
void usage(FILE *);
void wrap_stats(void);

#ifdef MA
	int g_store(char *, int, uchar);
#endif
#if defined(FULLSTACK) && defined(BITSTATE)
	int  onstack_now(void);
	void onstack_init(void);
	void onstack_put(void);
	void onstack_zap(void);
#endif
#ifndef XUSAFE
	int q_S_check(int, int);
	int q_R_check(int, int);
	extern uchar q_claim[MAXQ+1];
	extern char *q_name[MAXQ+1];
	extern char *p_name[MAXPROC+1];
#endif

#ifndef NO_V_PROVISO
	#define V_PROVISO
#endif
#if !defined(NO_RESIZE) && !defined(AUTO_RESIZE) && !defined(BITSTATE) && !defined(SPACE) && !defined(USE_TDH) && NCORE==1
	#define AUTO_RESIZE
#endif

typedef struct Trail Trail;
typedef struct H_el  H_el;

struct H_el {
	H_el *nxt;
	#ifdef FULLSTACK
		unsigned int tagged;
		#if defined(BITSTATE) && !defined(NOREDUCE) && !defined(SAFETY)
			unsigned int proviso;
		#endif
	#endif
	#if defined(CHECK) || (defined(COLLAPSE) && !defined(FULLSTACK))
		ulong st_id;
	#endif
	#if !defined(SAFETY) || defined(REACH)
		uint D;
	#endif
	#ifdef BCS
		#ifndef CONSERVATIVE
			#define CONSERVATIVE	1 /* good for up to 8 processes */
		#endif
		#ifdef CONSERVATIVE
			#if CONSERVATIVE <= 0 || CONSERVATIVE>32
			#error sensible values for CONSERVATIVE are 1..32 (256/8 = 32)
			#endif
			uchar ctx_pid[CONSERVATIVE];
		#endif
		uchar ctx_low;
	#endif
	#if NCORE>1
		/* could cost 1 extra word: 4 bytes if 32-bit and 8 bytes if 64-bit */
		#ifdef V_PROVISO
			uchar	cpu_id;		/* id of cpu that created the state */
		#endif
	#endif
	#ifdef COLLAPSE
		#if VECTORSZ<65536
			ushort ln;
		#else
			ulong ln;
		#endif
	#endif
	#if defined(AUTO_RESIZE) && !defined(BITSTATE)
		ulong m_K1;
	#endif
	ulong state;
};

#ifdef BFS_PAR
typedef struct BFS_Trail BFS_Trail;
struct BFS_Trail {
	H_el *ostate;
	int   st;
	int   o_tt;
	T_ID  t_id;
	uchar pr;
	uchar o_pm;
	uchar tau;
};
	#if SYNC>0
		#undef BFS_NOTRAIL
	#endif
#endif

#ifdef RHASH
	#ifndef PERMUTED
	#define PERMUTED
	#endif
#endif

struct Trail {
	int   st;	/* current state */
	int   o_tt;
#ifdef PERMUTED
	uint  seed;
	uchar oII;
#endif
	uchar pr;	/* process id */
	uchar tau;	/* 8 bit-flags */
	uchar o_pm;	/* 8 more bit-flags */

	#if 0
	Meaning of bit-flags on tau and o_pm:
	tau&1   -> timeout enabled
	tau&2   -> request to enable timeout 1 level up (in claim)
	tau&4   -> current transition is a  claim move
	tau&8   -> current transition is an atomic move
	tau&16  -> last move was truncated on stack
	tau&32  -> current transition is a preselected move
	tau&64  -> at least one next state is not on the stack
	tau&128 -> current transition is a stutter move
	o_pm&1	-> the current pid moved -- implements else
	o_pm&2	-> this is an acceptance state
	o_pm&4	-> this is a  progress state
	o_pm&8	-> fairness alg rule 1 undo mark
	o_pm&16	-> fairness alg rule 3 undo mark
	o_pm&32	-> fairness alg rule 2 undo mark
	o_pm&64 -> the current proc applied rule2
	o_pm&128 -> a fairness, dummy move - all procs blocked
	#endif

	#ifdef NSUCC
	 uchar n_succ;	/* nr of successor states */
	#endif
	#if defined(FULLSTACK) && defined(MA) && !defined(BFS)
	 uchar proviso;
	#endif
	#ifndef BFS
	 uchar  o_n, o_ot;	/* to save locals */
	#endif
	uchar  o_m;
	#ifdef EVENT_TRACE
		#if nstates_event<256
		 uchar o_event;
		#else
		 unsigned short o_event;
		#endif
	#endif
	#ifndef BFS
		short o_To;
		#if defined(T_RAND) || defined(RANDOMIZE)
		 short oo_i;
		#endif
	#endif
	#if defined(HAS_UNLESS) && !defined(BFS)
	 int e_state;	/* if escape trans - state of origin */
	#endif
	#if (defined(FULLSTACK) && !defined(MA)) || defined(BFS) || (NCORE>1)
	 H_el *ostate;	/* pointer to stored state */
	#endif
	#if defined(CNTRSTACK) && !defined(BFS)
	 long	j6, j7;
	#endif
	Trans *o_t;
	#if !defined(BFS) && !defined(TRIX_ORIG)
	 char *p_bup;
	 char *q_bup;
	#endif
	#ifdef BCS
	 unsigned short sched_limit;
	 unsigned char  bcs; /* phase 1 or 2, or forced 4 */
	 unsigned char  b_pno; /* preferred pid */
	#endif
	#ifdef P_RAND
	 unsigned char p_left;	/* nr of procs left to explore */
	 short p_skip;	/* to find starting point in list */
	#endif
	#ifdef HAS_SORTED
	 short ipt;
	#endif
	#ifdef HAS_PRIORITY
	 short o_priority;
	#endif
	union {
	 int oval;
	 int *ovals;
	} bup;
}; /* end of struct Trail */

#ifdef BFS
	#define Q_PROVISO
	#ifndef INLINE_REV
		#define INLINE_REV
	#endif

typedef struct SV_Hold {
	State *sv;
 #ifndef BFS_PAR
	int  sz;
 #endif
	struct SV_Hold *nxt;
} SV_Hold;
#if !defined(BFS_PAR) || NRUNS>0
	typedef struct EV_Hold {
	 #if !defined(BFS_PAR) || (!defined(NOCOMP) && !defined(HC) && NRUNS>0)
		char *sv;	/* Mask */
	 #endif
	 #if VECTORSZ<65536
		ushort sz;	/* vsize */
	 #else
		ulong  sz;
	 #endif
	 #ifdef BFS_PAR
		uchar owner;
	 #endif
		uchar nrpr;
		uchar nrqs;
		#if !defined(BFS_PAR) || (!defined(TRIX) && NRUNS>0)
			char *po, *qo;
			char *ps, *qs;
		#endif
		struct EV_Hold *nxt;
	} EV_Hold;
#endif
typedef struct BFS_State {
 #ifdef BFS_PAR
	BFS_Trail *t_info;
	State	*osv;
 #else
	Trail	*frame;
	SV_Hold *onow;
 #endif
 #if !defined(BFS_PAR) || NRUNS>0
	EV_Hold *omask;
 #endif
 #if defined(Q_PROVISO) && !defined(NOREDUCE)
	H_el *lstate;
 #endif
 #if !defined(BFS_PAR) || SYNC>0
	short boq;
 #endif
 #ifdef VERBOSE
	ulong nr;
 #endif
 #ifndef BFS_PAR
	struct BFS_State *nxt;
 #endif
} BFS_State;
#endif

void qsend(int, int, int);

#define Addproc(x,y)	addproc(256, y, x)
#define LOCAL	1
#define Q_FULL_F	2
#define Q_EMPT_F	3
#define Q_EMPT_T	4
#define Q_FULL_T	5
#define TIMEOUT_F	6
#define GLOBAL	7
#define BAD	8
#define ALPHA_F	9
#define NTRANS	4780
#if defined(BFS_PAR) || NCORE>1
	void e_critical(int);
	void x_critical(int);
	#ifdef BFS_PAR
		void bfs_main(int, int);
		void bfs_report_mem(void);
	#endif
#endif


/* end of PAN_H */
#endif
