#!/bin/bash
# usage: outage.sh <name of a branch>
# Takes the network from a player's computer for a while, with sessions of both kinds.
here=$(cd "$(dirname "$0")" && pwd)
name=$1
library=4de42fed009da7e999326ab27df36185c9b2b562
work=$(mktemp -d)
commit=$(python3 -I "$here/../versions.py" commit "$name") || exit 0
git clone -q https://github.com/solar984/rdp "$work/rdp" || exit 0
git -C "$work/rdp" checkout -q "$library" || exit 0
cmake -S "$work/rdp/rdplib" -B "$work/build" -DCMAKE_BUILD_TYPE=Release >/dev/null || exit 0
cmake --build "$work/build" -j4 >/dev/null || exit 0
cc -O2 -Wall -o "$work/server" "$here/../rdplab/server.c" -I"$work/rdp/rdplib/include" -I"$work/rdp/rdplib/src" \
  "$(find "$work/build" -name 'librdplib*.a' | head -1)" -lpthread -lm || exit 0
git checkout -q --detach "$commit" || exit 0
mkdir -p crates/eq-network-transport/examples
cp "$here/outage.rs" crates/eq-network-transport/examples/
cargo build --release -q -p eq-network-transport --features test-link --example outage || exit 0
echo "=== $name at $(git rev-parse HEAD)"
play=$PWD/target/release/examples/outage
sudo ip netns add player
sudo ip link add home0 type veth peer name wifi0 netns player
sudo ip addr add 10.9.0.1/24 dev home0
sudo ip link set home0 up
join() {
  sudo ip -n player addr add 10.9.0.2/24 dev wifi0
  sudo ip -n player link set wifi0 up
  sudo ip -n player route replace default via 10.9.0.1
}
leave() {
  sudo ip -n player addr flush dev wifi0
  sudo ip -n player link set wifi0 down
}
port=9200
join
for kind in ${KINDS:-titanium mac}; do
  for away in 1 5 9; do
    port=$((port + 1))
    if [ "${kind%-thread}" = titanium ]; then
      "$play" serve "10.9.0.1:$port" 30 &
    else
      "$work/server" "$port" 30 >/dev/null &
    fi
    sleep 0.5
    (sleep 5; leave; sleep "$away"; join) &
    echo "no network for $away s"
    sudo ip netns exec player "$play" "$kind" "10.9.0.1:$port" 22
    wait
  done
done
echo "=== done after $SECONDS s"
