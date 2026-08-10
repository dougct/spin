byte x;
active proctype P() {
  if
  :: else -> x = 1
  :: else -> x = 2
  :: x > 5 -> x = 3
  fi
}
