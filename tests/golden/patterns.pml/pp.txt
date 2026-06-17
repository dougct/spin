init
{
   printf( "hello ltl\n" ) 
}
int P, Q, R, S, T, Z;
#if 0
#endif
ltl a1
{
   [](!P ) 
}
ltl a2
{
   <> R->(!P U R ) 
}
ltl a3
{
   []( Q->[](!P ) ) 
}
ltl a4
{
   [](( Q &&!R && <> R )->(!P U R ) ) 
}
ltl a5
{
   []( Q &&!R->(!P W R ) ) 
}
ltl e1
{
   <>( P ) 
}
ltl e2
{
   !R W( P &&!R ) 
}
ltl e3
{
   [](!Q || <>( Q && <> P ) ) 
}
ltl e4
{
   []( Q &&!R->(!R W( P &&!R ) ) ) 
}
ltl e5
{
   []( Q &&!R->(!R U( P &&!R ) ) ) 
}
ltl be1
{
   (!P W( P W(!P W( P W []!P ) ) ) ) 
}
ltl be2
{
   <> R->((!P &&!R U( R ||(( P &&!R ) U( R ||((!P &&!R U( R ||(( P &&!R ) U( R ||(!P U R ) ) ) ) ) ) ) ) ) ) ) 
}
ltl be3
{
   <> Q->(!Q U( Q &&(!P W( P W(!P W( P W []!P ) ) ) ) ) ) 
}
ltl be4
{
   [](( Q && <> R->((!P &&!R U( R ||(( P &&!R ) U( R ||((!P &&!R U( R ||(( P &&!R ) U( R ||(!P U R ) ) ) ) ) ) ) ) ) ) ) ) ) 
}
ltl be5
{
   []( Q->((!P &&!R U( R ||(( P &&!R ) U( R ||((!P &&!R U( R ||(( P &&!R ) U( R ||(!P W R || [] P ) ) ) ) ) ) ) ) ) ) ) ) 
}
ltl u1
{
   []( P ) 
}
ltl u2
{
   <> R->( P U R ) 
}
ltl u3
{
   []( Q->[]( P ) ) 
}
ltl u4
{
   [](( Q &&!R && <> R->( P U R ) ) ) 
}
ltl u5
{
   []( Q &&!R->( P W R ) ) 
}
ltl p1
{
   !P W S 
}
ltl p2
{
   <> R->(!P U( S || R ) ) 
}
ltl p3
{
   []!Q || <>( Q &&(!P W S ) ) 
}
ltl p4
{
   [](( Q &&!R && <> R )->(!P U( S || R ) ) ) 
}
ltl p5
{
   []( Q &&!R->(!P W( S || R ) ) ) 
}
ltl r1
{
   []( P-><> S ) 
}
ltl r2
{
   <> R->( P->(!R U( S &&!R ) ) ) U R 
}
ltl r3
{
   []( Q->[]( P-><> S ) ) 
}
ltl r4
{
   [](( Q &&!R && <> R )->( P->(!R U( S &&!R ) ) ) U R ) 
}
ltl r5
{
   []( Q &&!R->(( P->(!R U( S &&!R ) ) ) W R ) ) 
}
ltl pc1
{
   <> P->(!P U( S &&!P && X(!P U T ) ) ) 
}
ltl pc2
{
   <> R->(!P U( R ||( S &&!P && X(!P U T ) ) ) ) 
}
ltl pc3
{
   ( []!Q ||(!Q U( Q && <> P->(!P U( S &&!P && X(!P U T ) ) ) ) ) ) 
}
ltl pc4
{
   [](( Q && <> R->(!P U( R ||( S &&!P && X(!P U T ) ) ) ) ) ) 
}
ltl pc5
{
   []( Q->( <> P->(!P U( R ||( S &&!P && X(!P U T ) ) ) ) ) ) 
}
ltl pc6
{
   ( <>( S && X <> T )->((!S ) U P ) ) 
}
ltl pc7
{
   <> R->((!( S &&(!R && X(!R U( T &&!R ) ) ) ) U( R || P ) ) ) 
}
ltl pc8
{
   ( []!Q ||((!Q ) U( Q &&(( <>( S && X <> T ) )->((!S ) U P ) ) ) ) ) 
}
ltl pc9
{
   [](( Q && <> R )->((!( S &&(!R ) && X(!R U( T &&!R ) ) ) ) U( R || P ) ) ) 
}
ltl pc10
{
   []( Q->(!( S &&(!R & X(!R U( T &&!R ) ) ) U( R || P ) || [](!( S && X <> T ) ) ) ) ) 
}
ltl rc1
{
   []( S && X <> T->X( <>( T && <> P ) ) ) 
}
ltl rc2
{
   <> R->( S && X(!R U T->X(!R U( T && <> P ) ) ) U R ) 
}
ltl rc3
{
   []( Q->[]( S && X <> T->X(!T U( T && <> P ) ) ) ) 
}
ltl rc4
{
   [](( Q && <> R )->( S && X(!R U T )->X(!R U( T && <> P ) ) U R ) ) 
}
ltl rc5
{
   []( Q->( S && X(!R U T->X(!R U( T && <> P ) ) ) U( R || []( S && X(!R U T->X(!R U( T && <> P ) ) ) ) ) ) ) 
}
ltl rc6
{
   []( P-><>( S && X <> T ) ) 
}
ltl rc7
{
   <> R->( P->(!R U( S &&!R && X(!R U T ) ) ) U R ) 
}
ltl rc8
{
   []( Q->[]( P->( S && X <> T ) ) ) 
}
ltl rc9
{
   [](( Q && <> R )->( P->(!R U( S &&!R && X(!R U T ) ) ) ) U R ) 
}
ltl rc10
{
   []( Q->( P->(!R U( S &&!R && X(!R U T ) ) ) U( R || []( P->( S && X <> T ) ) ) ) ) 
}
ltl cc1
{
   []( P-><>( S &&!Z && X(!Z U T ) ) ) 
}
ltl cc2
{
   <> R->( P->(!R U( S &&!R &&!Z && X((!R &&!Z U T ) ) ) ) U R ) 
}
ltl cc3
{
   []( Q->[]( P->( S &&!Z && X(!Z U T ) ) ) ) 
}
ltl cc4
{
   [](( Q && <> R )->( P->(!R U( S &&!R &&!Z && X((!R &&!Z U T ) ) ) ) U R ) ) 
}
ltl cc5
{
   []( Q->( P->(!R U( S &&!R &&!Z && X((!R &&!Z U T ) ) ) ) U( R || []( P->( S &&!Z && X(!Z U T ) ) ) ) ) ) 
}
