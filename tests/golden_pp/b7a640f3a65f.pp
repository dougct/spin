#define true	1
#define false	0
#define Aturn	false
#define Bturn	true
bit x, y, t;
bit ain, bin;
proctype A()
{
   x = 1;
   t = Bturn;
   ( y == 0 || t == Aturn );
   ain = 1;
   assert( bin == 0 );
   ain = 0;
   x = 0 
}
proctype B()
{
   y = 1;
   t = Aturn;
   ( x == 0 || t == Bturn );
   bin = 1;
   assert( ain == 0 );
   bin = 0;
   y = 0 
}
init
{
   run A();
   run B() 
}
