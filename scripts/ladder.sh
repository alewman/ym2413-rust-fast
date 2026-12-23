#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# The gate: every rung of this transcription, in order (docs/status.md has the counts). It
# stops at the first that fails.
#
#   scripts/ladder.sh            # format, lint, the save-state test, rungs 1-3
#   scripts/ladder.sh --faults   # and rung 4, the seeded faults (slow)
#
# Needs: the reference (scripts/fetch_ym2413python.sh: ym2413-python at the pin, under
# external/). JOBS sets the parallelism (scripts/env.sh). Everything runs under nice.
set -euo pipefail
FAULTS=0
for arg in "$@"; do
    case $arg in
        --faults) FAULTS=1 ;;
        *) echo "usage: scripts/ladder.sh [--faults]" >&2; exit 2 ;;
    esac
done
source "$(dirname "$0")/env.sh"
cd "$ROOT"
current=""
step() { current=$1; printf '\n== %s\n' "$1"; }
trap 'status=$?; [ "$status" = 0 ] || echo "LADDER RED: $current (exit $status)"' EXIT

step "format, lint and the save-state test, as continuous integration runs them"
nice cargo fmt --check
nice cargo clippy --release -q --all-targets --features serde -- -D warnings
nice cargo test --release -q --features serde --test save_state
step "1. the reference's tests, transcribed"
"$ROOT/scripts/rung1.sh"
step "2. register-stream lockstep, both chips"
"$ROOT/scripts/rung2.sh"
step "3. the reference's validation streams"
"$ROOT/scripts/rung3.sh"
if [ "$FAULTS" = 1 ]; then
    step "4. seeded faults (each must be caught)"
    "$ROOT/scripts/rung4.sh"
fi
step "ladder passed"
