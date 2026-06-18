#define N	7			/* Number of Proc */
#define L	10			/* Size of buffer queues */
#define RANDOM	(seed * 3 + 14) % 100	/* Calculate "random" number */
chan q [ N ] = [ L ] of {
   byte 
}
;
proctype left( chan out )
{
   byte counter, seed;
   xs out;
   counter = 0;
   seed = 15;
   do
   :: out!seed->counter = counter + 1;
      if
      :: counter == N->break
      :: counter != N->1
      fi;
      seed = RANDOM
   od 
}
proctype middle( chan inp, out;
byte procnum )
{
   byte counter, myval, nextval;
   xs out;
   xr inp;
   counter = N - procnum;
   inp?myval;
   do
   :: counter > 0->inp?nextval;
      if
      :: nextval >= myval->out!nextval
      :: nextval < myval->out!myval;
         myval = nextval
      fi;
      counter = counter - 1
   :: counter == 0->break
   od 
}
proctype right( chan inp )
{
   byte biggest;
   xr inp;
   inp?biggest 
}
init
{
   byte proc = 1;
   atomic {
      run left( q [ 0 ] );
      do
      :: proc < N->run middle( q [ proc - 1 ], q [ proc ], proc );
         proc = proc + 1
      :: proc == N->break
      od;
      run right( q [ N - 1 ] ) 
   }
}
