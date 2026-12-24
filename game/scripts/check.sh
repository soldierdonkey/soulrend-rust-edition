#!/bin/sh
# Run every check in rule 7 (AGENTS.md). A failure doesn't stop it: at the end it
# says which checks failed, and exits 1 if any did. Opens no window.
#
# --no-graphics is for CI, which has no graphics driver: the game is built so that
# it can't open a graphics device, and the tests marked with
# `#[cfg_attr(no_graphics, ignore = "draws")]` are ignored. It builds everything
# again, so give it its own CARGO_TARGET_DIR on a machine you work on.
set -u
cd "$(dirname "$0")/.." || exit 1

case "$*" in
"") ;;
--no-graphics) export RUSTFLAGS="--cfg no_graphics" ;;
*)
    echo "usage: check.sh [--no-graphics]" >&2
    exit 2
    ;;
esac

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
