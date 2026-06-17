#define IsLeapYear(y)	(((y%4 == 0) && (y%100 != 0)) || (y%400 == 0))
chan q = [ 0 ] of {
   short 
}
;
active proctype zune()
{
   short year = 1980;
   short days;
end:
   do
:: q?days->S:
      do
      :: days > 365->
         if
         :: IsLeapYear( year )->
            if
            :: days > 366->days = days - 366;
               year ++
            :: else
#ifdef FIX
               ->break
#endif
            fi
         :: else
            ->days = days - 365;
            year ++
         fi
      :: else
         ->break
      od;
E:
      printf( "Year: %d, Day %d\n", year, days )
   od;
   assert( days >= 1 && days <= 366 );
   assert( days < 366 || IsLeapYear( year ) ) 
}
init
{
   short days =( 2008 - 1980 ) * 365 +( 2008 - 1980 ) / 4;
   if
   :: q!days + 365
   :: q!days + 366
   :: q!days + 367
   fi 
}
ltl p1
{
   [](( zune@S )->( <> zune@E ) ) 
}
