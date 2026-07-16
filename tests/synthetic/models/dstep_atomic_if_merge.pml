active proctype P() {
  byte l2; bool l1;
  do
  :: (l2 <= 5) ->
    atomic {
      if
      :: (l2 > 1) -> skip
      :: (l2 < 3) -> d_step { l1 = 1 }
      fi
    }
  :: else -> break
  od
}
