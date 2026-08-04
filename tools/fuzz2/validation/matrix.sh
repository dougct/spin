#!/bin/sh
# matrix.sh -- fileset-only comparison across modes x models
set -u
W="$(cd "$(dirname "$0")/../../.." && pwd)"
O="$W/tools/oracle/spin-oracle"
P="${FUZZ2_PORT:-$W/target/release/spin}"
D=/tmp/mx
rm -rf "$D"; mkdir -p "$D"
i=0
for m in "$@"; do
  MODEL=$(cd "$(dirname "$m")" && pwd)/$(basename "$m")
  for f in "-Z" "-a" "-d" "-C" "-C -g" "-I" "-pp"; do
    i=$((i+1))
    mkdir -p "$D/$i/o" "$D/$i/r"
    for s in o r; do
      B="$O"; [ "$s" = r ] && B="$P"
      if [ "$f" = "-pp" ]; then
        ( cd "$D/$i/$s" && "$B" -pp < "$MODEL" >stdout.txt 2>stderr.txt; echo $? >exit.txt )
      else
        ( cd "$D/$i/$s" && "$B" $f "$MODEL" >stdout.txt 2>stderr.txt; echo $? >exit.txt )
      fi
    done
    OF=$(ls "$D/$i/o" | tr '\n' ' ')
    RF=$(ls "$D/$i/r" | tr '\n' ' ')
    EO=$(cat "$D/$i/o/exit.txt"); ER=$(cat "$D/$i/r/exit.txt")
    ST="ok"
    [ "$EO" != "$ER" ] && ST="EXIT($EO/$ER)"
    [ "$OF" != "$RF" ] && ST="$ST FILESET"
    diff -q "$D/$i/o/stdout.txt" "$D/$i/r/stdout.txt" >/dev/null 2>&1 || ST="$ST STDOUT"
    diff -q "$D/$i/o/stderr.txt" "$D/$i/r/stderr.txt" >/dev/null 2>&1 || ST="$ST STDERR"
    printf '%-28s %-7s %s\n' "$(basename "$m")" "$f" "$ST"
    if [ "$OF" != "$RF" ]; then
      printf '    o: %s\n    r: %s\n' "$OF" "$RF"
    fi
  done
done
echo "(scratch: $D)"
