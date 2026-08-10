typedef T { byte a; byte b };
chan q = [2] of { T };
active proctype P() { T t; t.a = 1; t.b = 2; q!t; q?eval(t) }
