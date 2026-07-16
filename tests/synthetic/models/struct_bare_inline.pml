typedef T { byte x };
active proctype P() {
  { T foo;
    foo.x = 1 }
}
