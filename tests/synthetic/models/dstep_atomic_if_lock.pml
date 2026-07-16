byte word; byte old_value;
active proctype P() {
  atomic {
    if
    :: old_value == 2
    :: else -> assert(old_value == 1);
       d_step { old_value = word; word = 2 }
    fi
  }
  do
  :: old_value == 0 -> break
  :: else -> skip
  od
}
