active proctype P()
{
   bit a, b, c
   if
   :: a = 0
   :: a = 1
   fi
   if
   :: b = 0
   :: b = 1
   fi
   if
   :: c = 0
   :: c = 1
   fi assert(!(( a || c ) &&(!a ||!c ) &&( a ||!b ) &&(!a || b ) &&( b ||!c ) &&(!b ||!c ) ) ) 
}
