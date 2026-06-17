active proctype loop()
{
   byte a, b;
   do
   :: a =( a + 1 ) % 3;
      if
      :: b = 2 * a;
         1
      :: b = 2 * a;
accept:
         1
      fi;
progress:
      b --
   od 
}
