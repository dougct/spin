chan q = [1] of { byte };
active proctype P() {
  byte v;
  if
  :: q?v
  :: else -> skip
  fi
}
