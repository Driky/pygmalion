#!/bin/sh
# Runs the parts of the check side by side. Parts can be named: ./check.sh timing access
cd "$(dirname "$0")" && mkdir -p out
cargo build --release -p panels --features check || exit 1
[ $# -gt 0 ] || set -- fit-En fit-De fit-Fr fit-Ja pictures timing access clicks drag floating spoken
for p in "$@"; do PART=$p ./target/release/panels check "$PWD/out" > "out/$p.txt" 2>&1 & done
wait
for p in "$@"; do echo "== $p"; cut -c1-600 "out/$p.txt"; done
