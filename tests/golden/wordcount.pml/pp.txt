chan STDIN;
int c, nl, nw, nc;
init
{
   bit inword = 0;
   do
   :: STDIN?c->
      if
      :: c == - 1->break
      :: c == 10->nc ++;
         nl ++
      :: else
         ->nc ++
      fi;
      if
      :: c == 32 || c == 9 || c == 10->inword = 0
      :: else
         ->
         if
         ::!inword->nw ++;
            inword = 1
         :: else
         fi
      fi
   od;
   assert( nc >= nl );
   printf( "%d\t%d\t%d\n", nl, nw, nc ) 
}
