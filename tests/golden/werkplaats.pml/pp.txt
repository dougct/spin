#if 0
given 2 jobs:
j1, j2 and 3 machines:
m1, m2, m3 job j1 needs:
2 hours on m3, followed by 2 hours on m2, followed by 4 hours on m1 job j2 needs:
3 hours on m2, followed by 1 hour on m3 Q1 Can both jobs be completed in 7 hours or less?[ A:
no, j1 already needs 8 hours -- total time will be 8 <292?> 11 hours ] Q2 What is the shortest time to complete both jobs?[ A:
9 ] Q3 Add a third job j3, which needs:
2 hours on m2, followed by 3 hours on m1, followed by 2 hours on m3 What is the shortest time to complete all three jobs?[ A:
10 ] Q4 Add another extra copy of machine m1 What is the shortest time to complete all three jobs now?[ A:
9 ]
#endif
#ifndef MAXTIME
#define MAXTIME	9
#endif
spin: nofilename:29, Error: character quote missing: '
