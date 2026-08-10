byte g;
proctype Q() { L: g = 1 }
active proctype P() { run Q(); d_step { for (g : 1 .. 2) { g = Q[0]@L } } }
