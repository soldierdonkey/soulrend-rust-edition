#!/bin/sh
# Check the crate graph's rules (docs/spec/architecture.md#crate-graph) with
# `cargo tree`. Prints each broken rule and exits 1 if any is broken.
set -u
cd "$(dirname "$0")/.." || exit 1
status=0

# Normal dependencies (not dev or build) of a crate, as bare names, on every
# system and with every feature.
deps() {
    cargo tree -p "$1" -e normal --target all --all-features --prefix none --format '{p}' | awk '{print $1}' | sort -u
}

forbid() {
    crate=$1
    shift
    found=$(deps "$crate")
    if [ -z "$found" ]; then
        echo "broken: cargo tree listed nothing for $crate"
        status=1
        return
    fi
    for name in "$@"; do
        if printf '%s\n' "$found" | grep -qx "$name"; then
            echo "broken: $crate depends on $name"
            status=1
        fi
    done
}

# data and sim run with no window, so headless tools and tests can use them.
# raw-window-handle is how most graphics and window libraries meet, so it finds
# those not named here, wgpu's own parts included.
graphics="wgpu winit raw-window-handle"
forbid data $graphics sim render game
forbid sim $graphics render game
# render draws; it doesn't know the menus or the state machine.
forbid render game

[ $status -eq 0 ] && echo "crate graph: ok"
exit $status
