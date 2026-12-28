#!/usr/bin/env bash
# Opens a window of `std.vytra` on macOS and presses keys in it, as `vytra.sh` does on Linux.
# Needs a debug build, and a terminal that may control the computer (Privacy & Security,
# Accessibility). Buttons get the focus with Tab only if the keyboard navigation of macOS is on.
# If ISIMUD_TEST_PICTURES names a folder, it gets pictures of the screen.
set -euo pipefail

here=$(cd "$(dirname "$0")/../.." && pwd)
isimud=${Isimud:-$here/target/debug/isimud}
folder=$(mktemp -d)
output=$folder/output
running=

clean() {
    if [ -n "$running" ]; then kill "$running" 2> /dev/null || true; fi
    rm -r "$folder"
}
trap clean EXIT

picture() {
    if [ -n "${ISIMUD_TEST_PICTURES:-}" ]; then screencapture -x "$ISIMUD_TEST_PICTURES/$1.png" || true; fi
}

fail() {
    picture failed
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

press() {
    local key
    for key in "$@"; do events "key code $key"; done
}

open_window() {
    for _ in $(seq 100); do
        if [ "$(events "name of windows of (processes whose unix id is $running)" 2>&1)" = "Isimud test" ]; then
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

"$isimud" build "$here/scripts/test/window.imud" -o "$folder/form" > /dev/null
"$folder/form" > "$output" 2> "$output.errors" &
running=$!

tab=48 enter=36 space=49 escape=53 right=124
# A window with every component, by the keyboard: past the parts of the sidebar, to the tabs.
open_window
press "$tab" "$tab" "$tab" "$right"
wait_for 'tab 1'
press "$tab" "$space"
wait_for 'loud true'
# Past the choice. The view changes with the work of a thread.
press "$tab" "$tab" "$space"
wait_for 'started'
wait_for 'worked'
# What is behind a question gets no keys, and the focus comes back to where it was.
press "$tab" "$space"
wait_for 'asking'
press "$space"
wait_for 'yes'
press "$escape"
wait_for 'gave up'
press "$tab" "$tab" "$space"
wait_for 'item'
# The toast goes away by itself.
wait_for 'heard'
echo text > "$folder/pick.txt"
events "key code $tab using shift down"
press "$space"
sleep 3
# A slash opens the line for the path, which then takes the rest.
events 'keystroke "/"'
sleep 2
events "keystroke \"${folder#/}/pick.txt\""
sleep 1
press "$enter"
sleep 1
press "$enter"
wait_for "picked $(cd "$folder" && pwd -P)/pick.txt"
picture parts
events 'keystroke "w" using command down'
wait_for 'closed parts'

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
