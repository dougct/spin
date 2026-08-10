byte g;
active proctype P() { d_step { { g = 1 } unless { g > 0 -> g = 2 } } }
