active proctype P() {
  byte x;
L:
  { x = 1
  } unless { x == 2 -> x = 3 }
}
