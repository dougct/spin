byte turn [ 2 ];
byte mutex;
active [ 2 ] proctype P()
{
   byte i = _pid;
   do
   :: turn [ i ] = 1;
      turn [ i ] = turn [ 1 - i ] + 1;
      ( turn [ 1 - i ] == 0 ) ||( turn [ i ] < turn [ 1 - i ] )->mutex ++;
CS:
      mutex --;
      turn [ i ] = 0
   od 
}
ltl invariant
{
   [](( P@CS )->( mutex == 1 ) ) 
}
