mtype =
{
   free, busy, idle, waiting, running 
}
;
show
mtype h_state = idle;
show
mtype l_state = idle;
show
mtype mutex = free;
active proctype high()
{
end:
   do
   :: h_state = waiting;
      atomic {
         mutex == free->mutex = busy 
      }
      ;
      h_state = running;
      atomic {
         h_state = idle;
         mutex = free 
      }
   od 
}
active proctype low() provided( h_state == idle )
{
end:
   do
   :: l_state = waiting;
      atomic {
         mutex == free->mutex = busy 
      }
      ;
      l_state = running;
      atomic {
         l_state = idle;
         mutex = free 
      }
   od 
}
