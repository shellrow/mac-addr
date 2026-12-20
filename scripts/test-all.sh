#!/usr/bin/env bash
set -euo pipefail

run_pair() {
    echo "=== cargo build and test $* ==="
    cargo build "$@"
    cargo test "$@"
}

run_pair --no-default-features
for features in alloc serde alloc,serde; do
    run_pair --no-default-features --features "$features"
done

run_pair
run_pair --features alloc
run_pair --features serde
run_pair --all-features
