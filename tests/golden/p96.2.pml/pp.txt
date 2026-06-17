#define true	1
#define false	0
#define Aturn	1
#define Bturn	0
bit x, y, t;
proctype A()
{
   x = 1;
   t = Bturn;
   ( y == 0 || t == Aturn );
   x = 0 
}
proctype B()
{
   y = 1;
   t = Aturn;
   ( x == 0 || t == Bturn );
   y = 0 
}
init
{
   run A();
   run B() 
}
