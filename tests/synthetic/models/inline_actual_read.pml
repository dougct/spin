inline foo(a) { d_step { a = 1; a = 2 } }
byte g;
active proctype P() { foo(g); skip }
