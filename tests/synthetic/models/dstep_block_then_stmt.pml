byte g;
active proctype P() { d_step { { g = 1; g = 2 } printf("x%d\n", g) } }
