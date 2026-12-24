#!/bin/sh
# Run every check in rule 7 (AGENTS.md). A failure doesn't stop it: at the end it
# says which checks failed, and exits 1 if any did. Opens no window.
set -u
cd "$(dirname "$0")/.." || exit 1

if [ $# -gt 0 ]; then
    echo "usage: check.sh" >&2
    exit 2
fi

failed=""
check() {
    name=$1
    shift
    echo "== $name: $*"
    "$@" || failed="$failed $name"
}

check build cargo build --workspace
check tests cargo test --workspace --no-fail-fast
# Without `-D warnings`, clippy exits 0 when it finds some.
check lints cargo clippy --workspace --all-targets -- -D warnings
check formatting cargo fmt --all --check
check crate-graph ./scripts/check-crate-graph.sh
# Without `--check`, this would open the game fullscreen.
check assets cargo run -- --check assets

if [ -n "$failed" ]; then
    echo "failed:$failed"
    exit 1
fi
echo "checks: ok"
