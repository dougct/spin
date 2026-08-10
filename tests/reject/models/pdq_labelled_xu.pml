chan q = [3] of { byte };
active proctype P() {
  byte v;
  Lx: xr q;
  q!1; q?v
}
