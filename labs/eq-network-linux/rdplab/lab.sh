#!/bin/bash
# usage: lab.sh <name of a branch> [closing]
# Builds TAKP's transport library and a server on it, and runs eq-network's
# Mac sessions of that branch against it.
here=$(cd "$(dirname "$0")" && pwd)
name=$1
library=4de42fed009da7e999326ab27df36185c9b2b562
work=$(mktemp -d)
commit=$(python3 -I "$here/../versions.py" commit "$name") || exit 0
git clone -q https://github.com/solar984/rdp "$work/rdp" || exit 0
git -C "$work/rdp" checkout -q "$library" || exit 0
cmake -S "$work/rdp/rdplib" -B "$work/build" -DCMAKE_BUILD_TYPE=Release >/dev/null || exit 0
cmake --build "$work/build" -j4 >/dev/null || exit 0
cc -O2 -Wall -o "$work/server" "$here/server.c" -I"$work/rdp/rdplib/include" -I"$work/rdp/rdplib/src" \
  "$(find "$work/build" -name 'librdplib*.a' | head -1)" -lpthread -lm || exit 0
git checkout -q --detach "$commit" || exit 0
if python3 -I "$here/../versions.py" is-broken "$name"; then
  python3 -I "$here/../versions.py" break "$name" || exit 0
fi
mkdir -p crates/eq-network-transport/examples
cp "$here/rdplab.rs" crates/eq-network-transport/examples/
cargo build --release -q -p eq-network-transport --example rdplab || exit 0
echo "=== $name at $(git rev-parse HEAD), library $library"
ulimit -n 65536
port=9100
run() { # <scenario> <sessions> <seconds> <loss %> <ms one way>
  port=$((port + 1))
  "$work/server" "$port" $(($3 + $2 / 250 + 5)) > "$work/server.log" &
  sleep 0.5
  target/release/examples/rdplab "127.0.0.1:$port" "$@"
  wait
  python3 -I "$here/tally.py" "$work/server.log"
}
if [ "$2" = closing ]; then
  for SEED in 0 1 2 3 4; do
    export SEED
    run handoff 1000 45 1 40
  done
  for SEED in 0 1; do
    export SEED
    run handoff 1000 45 5 40
    run camp 1000 45 5 40
  done
else
  run selection 500 45 5 40
  for SEED in 0 1 2 3; do
    export SEED
    run burst 300 30 5 75
  done
fi
echo "=== done after $SECONDS s"
