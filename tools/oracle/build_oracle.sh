#!/usr/bin/env bash
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT/Src"
make clean >/dev/null 2>&1 || true
make CFLAGS="-O2 -DNXT" spin
mkdir -p "$ROOT/tools/oracle"
cp spin "$ROOT/tools/oracle/spin-oracle"
make clean >/dev/null 2>&1 || true
echo "oracle built: $ROOT/tools/oracle/spin-oracle"
