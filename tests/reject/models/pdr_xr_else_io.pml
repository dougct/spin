chan q = [1] of { byte };
active proctype P() {
  byte v;
  xr q;
  if
  :: q?v
  :: else -> skip
  fi
}
