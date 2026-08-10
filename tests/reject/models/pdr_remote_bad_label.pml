byte g;
proctype Q() { g = 1 }
active proctype P() { run Q(); (Q[0]@NOSUCH) -> skip }
