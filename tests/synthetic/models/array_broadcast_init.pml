byte g = 4;
active proctype P() {
  { byte a[3] = g + 1;
    a[0] = 1 }
}
