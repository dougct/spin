#if 0
Cambridge Ring Protocol [ Needham 82 ] basic protocol - no LTL properties LOSS RELAXED states depth 0 0 482, 61 9, 232 no reduction 1 0 993, 547 10, 234 no reduction 0 1 629, 79 18, 268 no reduction 1 1 1, 252, 660 17, 117 no reduction
#endif
#define LOSS	1
#define RELAXED	1
#if RELAXED==1
#define stimeout	empty(sender)
#define rtimeout	empty(recv)
#else
#define stimeout	timeout
#define rtimeout	timeout
#endif
#define QSZ	6	/* length of message queues - should be 6 */
mtype =
{
   RDY, NOTRDY, DATA, NODATA, RESET 
}
;
chan sender = [ QSZ ] of {
   mtype,
   byte 
}
;
chan recv = [ QSZ ] of {
   mtype,
   byte 
}
;
active proctype Sender()
{
   short n = - 1;
   byte t, m;
   xr sender;
   xs recv;
I:
   do
#if LOSS==1
:: sender?_, _->progress2:
   1
#endif
:: sender?RESET, 0->ackreset:
   recv!RESET, 0;
   n = - 1;
   goto I
:: sender?RDY, m->assert( m ==( n + 1 ) % 4 );
advance:
   n =( n + 1 ) % 4;
   if
   :: atomic {
         printf( "MSC: NEW\n" );
         recv!DATA, n;
         goto E 
      }
   :: recv!NODATA, n;
      goto N
   fi
:: sender?NOTRDY, m->expected:
   assert( m ==( n + 1 ) % 4 );
   goto I
:: goto reset
od;
E:
do
#if LOSS==1
:: sender?_, _->progress0:
1
#endif
:: sender?RESET, 0->goto ackreset
:: sender?RDY, m->
if
::( m == n )->goto retrans
::( m ==( n + 1 ) % 4 )->goto advance
fi
:: sender?NOTRDY, m->goto expected
:: stimeout->printf( "MSC: STO\n" );
retrans:
recv!DATA, n
:: goto reset
od;
N:
do
#if LOSS==1
:: sender?_, _->progress1:
1
#endif
:: sender?RESET, 0->goto ackreset
:: sender?RDY, m->assert( m == n )->recv!NODATA, n
:: recv!DATA, n;
goto E
:: goto reset
od;
reset:
recv!RESET, 0;
do
#if LOSS==1
:: sender?_, _->progress3:
1
#endif
:: sender?t, m->
if
:: t == RESET->n = - 1;
goto I
:: else
fi
::( (timeout) )->goto reset
od 
}
active proctype Receiver()
{
byte t, n, m, Nexp;
xr recv;
xs sender;
I:
do
#if LOSS==1
:: recv?_, _->progress2:
1
#endif
:: recv?RESET, 0->ackreset:
sender!RESET, 0;
n = 0;
Nexp = 0;
goto I
:: atomic {
recv?DATA( m )->assert( m == n );
advance:
printf( "MSC: EXP\n" );
n =( n + 1 ) % 4;
assert( m == Nexp );
Nexp =( m + 1 ) % 4;
if
:: sender!RDY, n;
goto E
:: sender!NOTRDY, n;
goto N
fi 
}
:: recv?NODATA( m )->assert( m == n )
:: empty( recv )->sender!RDY, n;
goto E
:: goto reset
od;
E:
do
#if LOSS==1
:: recv?_, _->progress1:
1
#endif
:: recv?RESET, 0->goto ackreset
:: atomic {
recv?DATA( m )->
if
::(( m + 1 ) % 4 == n )->printf( "MSC: REP\n" );
goto retrans
::( m == n )->goto advance
fi 
}
:: recv?NODATA( m )->assert( m == n );
goto I
:: rtimeout->printf( "MSC: RTO\n" );
retrans:
sender!RDY, n;
goto E
:: goto reset
od;
N:
do
#if LOSS==1
:: recv?_, _->progress0:
1
#endif
:: recv?RESET, 0->goto ackreset
:: recv?DATA( m )->assert(( m + 1 ) % 4 == n );
printf( "MSC: REP\n" );
sender!NOTRDY, n
:: sender!RDY, n->goto E
:: goto reset
od;
progress:
reset:
sender!RESET, 0;
do
#if LOSS==1
:: recv?_, _->progress3:
1
#endif
:: recv?t, m->
if
:: t == RESET->n = 0;
Nexp = 0;
goto I
:: else
fi
::( (timeout) )->goto reset
od 
}
