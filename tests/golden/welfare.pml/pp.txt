int a [ 5 ], b [ 5 ], c [ 5 ] active proctype cr()
{
   byte i, j, k a [ 0 ] = 1;
   a [ 1 ] = 3;
   a [ 2 ] = 4;
   a [ 3 ] = 13;
   a [ 4 ] = 18 b [ 0 ] = 1;
   b [ 1 ] = 4;
   b [ 2 ] = 18;
   b [ 3 ] = 20;
   b [ 4 ] = 25 c [ 0 ] = 5;
   c [ 1 ] = 8;
   c [ 2 ] = 12;
   c [ 3 ] = 18;
   c [ 4 ] = 24
   do
   :: a [ i ] < b [ j ]->i ++
   :: b [ j ] < c [ k ]->j ++
   :: c [ k ] < a [ i ]->k ++
   :: else
      ->break
   od;
   assert( a [ i ] == b [ j ] && b [ j ] == c [ k ] ) assert( i < 5 && j < 5 && k < 5 ) 
}
