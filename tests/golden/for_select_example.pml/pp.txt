#define N 10
typedef m
{
   bit b;
   int x;
   chan c;
}
;
init
{
   int i, j;
   chan a [ N ] = [ 7 ] of {
      m 
   }
   ;
   chan b [ 4 ];
   m foo, bar, goo;
   if
   :: i = 8
   :: i = 9
   :: i = 10
   :: i = 11
   :: i = 12
   :: i = 13
   :: i = 14
   :: i = 15
   :: i = 16
   :: i = 17
   :: i = 18
   :: i = 19
   :: i = 20
   :: i = 21
   fi;
   printf( "i=%d\n", i );
   assert( i != 21 );
   foo.b = 1;
   foo.x = 3;
   foo.c = a [ 3 ];
   a [ 3 ]!foo;
   bar.b = 0;
   bar.x = 978;
   bar.c = a [ 6 ];
   a [ 3 ]!bar;
for( i:
   1 <292?> N )
   {
      printf( "i = %d\n", i ) 
   }
   for( i in a )
   {
      printf( "a[%d]\t", i );
      for( j in b )
      {
         printf( "b[%d], ", j );
      }
      printf( "\n" );
   }
   for( goo in a [ 3 ] )
   {
      printf( "goo: %d %d %d -- %d\t", goo.b, goo.x, goo.c, len( a [ 3 ] ) );
      for( foo in a [ 3 ] )
      {
         printf( "foo: %d %d %d -- %d\t", foo.b, foo.x, foo.c, len( a [ 3 ] ) );
      }
      printf( "\n" );
   }
   a [ 3 ]?goo;
   printf( "%d %d %d -- %d\n", goo.b, goo.x, goo.c, len( a [ 3 ] ) ) 
}
