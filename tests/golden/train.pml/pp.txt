#define N	4
mtype =
{
   appr, leave, go, stop, Empty, Notempty, add, rem, hd 
}
;
chan g = [ N ] of {
   mtype,
   byte 
}
;
chan qg = [ 0 ] of {
   mtype,
   byte 
}
;
chan q = [ 0 ] of {
   mtype,
   byte 
}
;
chan t [ N ] = [ 0 ] of {
   mtype 
}
;
active [ N ] proctype train()
{
   assert( _pid >= 0 && _pid < N );
Safe:
   do
   :: g!appr( _pid );
Approaching:
      if
      :: t [ _pid ]?go->goto Start
      :: t [ _pid ]?stop
      fi;
Stopped:
      t [ _pid ]?go;
Start:
      1;
Crossed:
      g!leave( _pid )
   od 
}
active proctype gate()
{
   byte who;
Free:
   if
   :: qg?Empty( _ )->g?appr( who );
Add1:
      q!add( who )
   :: qg?Notempty( who )
   fi;
   t [ who ]!go;
Occupied:
   do
   :: g?appr( who )->t [ who ]!stop;
Add2:
      q!add( who )
   :: g?leave( who )->q!rem( who );
      goto Free
   od 
}
chan list = [ N ] of {
   byte 
}
;
active proctype queue()
{
   byte who, x;
Start:
   if
   :: nempty( list )->list?< who >;
      qg!Notempty( who )
   :: empty( list )->qg!Empty( 0 )
   fi;
   do
   :: q?add( who )->list!who
:: q?rem( who )->Shiftdown:
      list?x;
      assert( x == who );
      goto Start
   od 
}
ltl c1
{
   [] <>( gate@Occupied ) 
}
ltl c2
{
   [] <>( train [ 0 ]@Crossed ) 
}
ltl c3
{
   [] <>( train [ 0 ]@Crossed && train [ 1 ]@Stopped ) 
}
ltl c4
{
   [] <>( train [ 0 ]@Crossed && train [ 1 ]@Stopped && train [ 2 ]@Stopped && train [ 3 ]@Stopped ) 
}
ltl c5
{
   []( train [ 0 ]@Crossed + train [ 1 ]@Crossed + train [ 2 ]@Crossed + train [ 3 ]@Crossed <= 1 ) 
}
ltl c6
{
   []( len( list ) < N ) 
}
ltl c7
{
   []((( gate@Add1 || gate@Add2 ) )->( len( list ) < N ) ) 
}
ltl c8
{
   []( train [ 0 ]@Approaching )-><>( train [ 0 ]@Crossed ) 
}
