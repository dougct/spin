chan q;
int a;
init
{
   printf( "hello world\n" ) 
}
ltl c6
{
   [](( len( q ) < 2 )->( len( q ) > 0 ) ) 
}
