#!/usr/bin/env bash
# Opens a window of `std.vytra` on macOS and presses keys in it, as `vytra.sh` does on Linux.
# Needs a debug build, and a terminal that may control the computer (Privacy & Security,
# Accessibility). Buttons get the focus with Tab only if the keyboard navigation of macOS is on.
# If it fails and AION_TEST_PICTURE names a file, it gets a picture of the screen.
set -euo pipefail

here=$(cd "$(dirname "$0")/../.." && pwd)
aion=${AION:-$here/target/debug/aion}
folder=$(mktemp -d)
output=$folder/output
running=

clean() {
    if [ -n "$running" ]; then kill "$running" 2> /dev/null || true; fi
    rm -r "$folder"
}
trap clean EXIT

fail() {
    if [ -n "${AION_TEST_PICTURE:-}" ]; then screencapture -x "$AION_TEST_PICTURE" || true; fi
    echo "error: $1" >&2
    cat "$output" "$output.errors" >&2
    exit 1
}

wait_for() {
    for _ in $(seq 150); do
        if grep -qxF -- "$1" "$output"; then return; fi
        sleep 0.1
    done
    fail "the program did not write \`$1\`"
}

events() { osascript -e "tell application \"System Events\" to $1"; }

open_window() {
    for _ in $(seq 100); do
        if [ "$(events "name of windows of (processes whose unix id is $running)" 2>&1)" = "AION test" ]; then
            events "set frontmost of (first process whose unix id is $running) to true"
            sleep 1
            return
        fi
        kill -0 "$running" 2> /dev/null || break
        sleep 0.2
    done
    events "name of windows of (processes whose unix id is $running)" >&2 || true
    fail "there is no window"
}

"$aion" build "$here/scripts/test/window.aion" -o "$folder/form" > /dev/null
"$folder/form" > "$output" 2> "$output.errors" &
running=$!

tab=48 enter=36
open_window
events "key code $tab"
events 'keystroke "ana \"x\" \\ <b>"'
events "key code $enter"
wait_for 'name ANA "X" \ <B>'
# The button that is off is skipped. Each of two quick presses counts.
events "key code $tab"
events 'keystroke "  "'
wait_for 'count 2'
events 'keystroke "w" using command down'
wait_for 'closed 1.5'

# A second window, whose program ends with the error of an action.
open_window
events "key code $tab"
events "key code $tab"
events 'keystroke "     "'
wait_for 'count 5'
status=0
wait "$running" || status=$?
running=
[ "$status" -eq 101 ] || fail "an error must end the program with 101, and not $status"
grep -q 'too many' "$output.errors" || fail "the error is not shown"
if grep -qE '^(other|off)' "$output"; then fail "the keys went to another element"; fi
echo "The windows are fine"
