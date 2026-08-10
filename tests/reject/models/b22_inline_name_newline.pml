byte g;
inline foo() { g = 1 }
active proctype P() {
  foo
();
  g = 2
}
