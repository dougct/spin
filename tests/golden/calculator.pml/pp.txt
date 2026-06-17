// reverse polish
#define N 12
mtype =
{
   operator, value 
}
chan f = [ N ] of {
   mtype,
   int 
}
proctype calc( chan you )
{
   int s, lft, rgt
   chan me = [ 0 ] of {
      int 
   }
   if
   :: f?operator( s ) run calc( me );
      me?lft run calc( me );
      me?rgt
      if
      :: s == 43->you!( lft + rgt )
      :: s == 45->you!( lft - rgt )
      :: s == 42->you!( lft * rgt )
      :: s == 47->assert( rgt != 0 ) you!( lft / rgt )
      :: else
         ->assert( 0 )
      fi
   :: f?value( s )->you!s
   fi 
}
init
{
   chan me = [ 0 ] of {
      int 
   }
   int result f!operator( 43 ) f!operator( 47 ) f!value( 84 ) f!value( 2 ) f!operator( 45 ) f!value( 36 ) f!operator( 42 ) f!value( 3 ) f!value( 4 ) run calc( me );
   me?result printf( "result: %d\n", result ) 
}
