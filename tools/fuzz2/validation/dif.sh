#!/bin/sh
# dif.sh <tag> <model-file> [args...]  -- run oracle & port side by side, diff everything.
# The literal token @M@ in args is replaced by the absolute model path.
set -u
W="$(cd "$(dirname "$0")/../../.." && pwd)"
O="$W/tools/oracle/spin-oracle"
P="${FUZZ2_PORT:-$W/target/release/spin}"
TAG="$1"; shift
MODEL="$1"; shift
MODEL=$(cd "$(dirname "$MODEL")" && pwd)/$(basename "$MODEL")
D=/tmp/dif-$TAG
rm -rf "$D"; mkdir -p "$D/o" "$D/r"
for s in o r; do
  B="$O"; [ "$s" = r ] && B="$P"
  ARGS=""
  for a in "$@"; do
    case "$a" in @M@) a="$MODEL";; esac
    ARGS="$ARGS $a"
  done
  ( cd "$D/$s" && eval "\"$B\" $ARGS" >stdout.txt 2>stderr.txt; echo $? >exit.txt )
done
echo "### $TAG : args=$* model=$MODEL"
echo "exit   : $(cat "$D/o/exit.txt") vs $(cat "$D/r/exit.txt")"
echo "o files: $(ls "$D/o" | tr '\n' ' ')"
echo "r files: $(ls "$D/r" | tr '\n' ' ')"
diff -ru "$D/o" "$D/r" > "$D/diff.txt" 2>&1
if [ -s "$D/diff.txt" ]; then
  echo "--- DIFF (first ${DIFLINES:-60} lines) ---"
  head -"${DIFLINES:-60}" "$D/diff.txt"
  echo "--- (total $(wc -l < "$D/diff.txt") diff lines; full: $D/diff.txt) ---"
else
  echo "IDENTICAL"
fi
