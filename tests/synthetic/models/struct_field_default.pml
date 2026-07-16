typedef T { byte x = 3; short y = 7 };
active proctype P() {
  T foo; foo.x = foo.y
}
