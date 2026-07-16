typedef T { byte v; chan c = [1] of { byte } };
T foo[2];
active proctype P() {
  foo[1].c ! foo[0].v
}
