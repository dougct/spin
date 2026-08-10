byte g;
proctype Q() { L: g = 1 }
active proctype P() { run Q(); d_step { (Q[1]@L) -> g = 2 } }
