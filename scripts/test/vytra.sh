#!/usr/bin/env bash
# Opens a window of `std.vytra` on a screen that nobody sees, and presses keys in it.
#
#     scripts/test/vytra.sh [program]
#
# Needs xvfb-run, openbox, xdotool and WebKitGTK 6.0. `program` is what `--build` wrote:
#
#     scripts/test/vytra.sh --build program
set -euo pipefail

here=$(cd "$(dirname "$0")/../.." && pwd)
aion=${AION:-$here/target/debug/aion}

build() {
    "$aion" build "$here/scripts/test/window.aion" -o "$1" > /dev/null
}

fail() {
    echo "error: $1" >&2
    cat "$output" "$output.errors" >&2
    exit 1
}

# Waits until the program has written a line.
wait_for() {
    for _ in $(seq 100); do
        if grep -qxF -- "$1" "$output"; then return; fi
        sleep 0.1
    done
    fail "the program did not write \`$1\`"
}

open_window() {
    for _ in $(seq 100); do
        # Only a window that is shown.
        window=$(xdotool search --onlyvisible --name '^AION test$' 2> /dev/null | tail -1 || true)
        if [ -n "$window" ]; then
            xdotool windowactivate --sync "$window"
            sleep 0.5
            return
        fi
        kill -0 "$running" 2> /dev/null || break
        sleep 0.1
    done
    fail "there is no window"
}

if [ "${1:-}" = --build ]; then
    build "$2"
    exit
fi
if [ -z "${AION_TEST_SCREEN:-}" ]; then
    program=${1:-}
    if [ -z "$program" ]; then
        program=$(mktemp -d)/form
        build "$program"
    fi
    # A screen without a window manager gives no window the keys.
    exec env AION_TEST_SCREEN=1 GDK_BACKEND=x11 xvfb-run -a -s "-screen 0 900x700x24" "$0" "$program"
fi

output=$(mktemp)
openbox > /dev/null 2>&1 &
# A decimal comma must not reach the numbers of the program.
LC_ALL=${AION_TEST_LOCALE:-C.UTF-8} "$1" > "$output" 2> "$output.errors" &
running=$!

open_window
xdotool key Tab
xdotool type --delay 5 'ana "x" \ <b>'
xdotool key Return
wait_for 'name ANA "X" \ <B>'
# The button that is off is skipped. Each of two quick presses counts.
xdotool key Tab key space key space
wait_for 'count 2'
xdotool key alt+F4
wait_for 'closed 1.5'

# A second window, whose program ends with the error of an action.
open_window
xdotool key Tab key Tab
for _ in 1 2 3 4 5; do xdotool key space; done
wait_for 'count 5'
status=0
wait "$running" || status=$?
[ "$status" -eq 101 ] || fail "an error must end the program with 101, and not $status"
grep -q 'too many' "$output.errors" || fail "the error is not shown"
if grep -qE '^(other|off)' "$output"; then fail "the keys went to another element"; fi
echo "The windows are fine"
