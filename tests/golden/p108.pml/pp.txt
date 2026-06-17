proctype ack( short a, b;
chan ch1 )
{
   chan ch2 = [ 1 ] of {
      short 
   }
   ;
   short ans;
   if
   ::( a == 0 )->ans = b + 1
   ::( a != 0 )->
      if
      ::( b == 0 )->run ack( a - 1, 1, ch2 )
      ::( b != 0 )->run ack( a, b - 1, ch2 );
         ch2?ans;
         run ack( a - 1, ans, ch2 )
      fi;
      ch2?ans
   fi;
   ch1!ans 
}
init
{
   chan ch = [ 1 ] of {
      short 
   }
   ;
   short ans;
   run ack( 3, 3, ch );
   ch?ans;
   printf( "ack(3,3) = %d\n", ans );
   assert( 0 ) 
}
