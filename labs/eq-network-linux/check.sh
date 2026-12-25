#!/bin/bash
# usage: check.sh <name of a branch or of a broken version>
# Prints the exit code of every step; never fails itself.
here=$(cd "$(dirname "$0")" && pwd)
name=$1
t() {
  echo "=== $*"
  "$@"
  echo "=== exit $? after $SECONDS s: $*"
}
commit=$(python3 -I "$here/versions.py" commit "$name") || exit 0
git checkout -q --force --detach "$commit" || exit 0
echo "=== $name at $(git rev-parse HEAD), $(rustc --version)"
if python3 -I "$here/versions.py" is-broken "$name"; then
  python3 -I "$here/versions.py" break "$name" || exit 0
  git diff --stat
  t cargo test -p "$(python3 -I "$here/versions.py" crate "$name")" --all-targets --all-features --no-fail-fast
  exit 0
fi
t cargo fmt --all -- --check
t cargo clippy --workspace --all-targets --all-features -- -D warnings
t cargo clippy --workspace --all-targets -- -D warnings
t cargo test --workspace --all-targets --no-fail-fast
t cargo test --workspace --all-targets --all-features --no-fail-fast
t cargo test --workspace --doc --all-features
t env CUSTOM_LIBFUZZER_PATH=./libfuzzer.a cargo check --manifest-path fuzz/Cargo.toml
t env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
t env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
git status --short
