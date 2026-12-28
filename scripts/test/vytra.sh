#!/usr/bin/env bash
# Opens a window of `std.vytra` on a screen that nobody sees, and presses keys in it.
#
#     scripts/test/vytra.sh [program]
#
# If ISIMUD_TEST_PICTURE names a file, it gets a picture of the screen, with ImageMagick.
# Needs xvfb-run, openbox, xdotool and WebKitGTK 6.0. `program` is what `--build` wrote:
#
#     scripts/test/vytra.sh --build program
set -euo pipefail

here=$(cd "$(dirname "$0")/../.." && pwd)
isimud=${Isimud:-$here/target/debug/isimud}

build() {
    "$isimud" build "$here/scripts/test/window.imud" -o "$1" > /dev/null
}

fail() {
    if [ -n "${ISIMUD_TEST_PICTURE:-}" ]; then import -window root "$ISIMUD_TEST_PICTURE" || true; fi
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
        window=$(xdotool search --onlyvisible --name '^Isimud test$' 2> /dev/null | tail -1 || true)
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

# Waits until another window than that of the program has the keys.
wait_for_dialog() {
    for _ in $(seq 100); do
        active=$(xdotool getactivewindow 2> /dev/null || true)
        if [ -n "$active" ] && [ "$active" != "$window" ]; then
            sleep 1
            return
        fi
        sleep 0.1
    done
    fail "there is no dialog"
}

if [ "${1:-}" = --build ]; then
    build "$2"
    exit
fi
if [ -z "${ISIMUD_TEST_SCREEN:-}" ]; then
    program=${1:-}
    if [ -z "$program" ]; then
        program=$(mktemp -d)/form
        build "$program"
    fi
    # A screen without a window manager gives no window the keys.
    exec env ISIMUD_TEST_SCREEN=1 GDK_BACKEND=x11 xvfb-run -a -s "-screen 0 1000x760x24" "$0" "$program"
fi

output=$(mktemp)
openbox > /dev/null 2>&1 &
# A decimal comma must not reach the numbers of the program.
LC_ALL=${ISIMUD_TEST_LOCALE:-C.UTF-8} "$1" > "$output" 2> "$output.errors" &
running=$!

# A window with every component, by the keyboard: past the parts of the sidebar, to the tabs.
open_window
xdotool key Tab key Tab key Tab key Right
wait_for 'tab 1'
xdotool key Tab key space
wait_for 'loud true'
# Past the choice. The view changes with the work of a thread.
xdotool key Tab key Tab key space
wait_for 'started'
wait_for 'worked'
# What is behind a question gets no keys, and the focus comes back to where it was.
xdotool key Tab key space
wait_for 'asking'
xdotool key space
wait_for 'yes'
xdotool key Escape
wait_for 'gave up'
xdotool key Tab key Tab key space
wait_for 'item'
# The toast goes away by itself.
wait_for 'heard'
echo text > "$output.txt"
xdotool key shift+Tab key space
wait_for_dialog
# A slash opens the line for the path, which needs a moment before it takes the rest.
xdotool type /
sleep 2
xdotool type --delay 50 "${output#/}.txt"
sleep 1
# What the dialog completed by itself can stay after it.
xdotool key shift+End key Delete
sleep 1
xdotool key Return
wait_for "picked $output.txt"
if [ -n "${ISIMUD_TEST_PICTURE:-}" ]; then import -window root "$ISIMUD_TEST_PICTURE"; fi
xdotool key alt+F4
wait_for 'closed parts'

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
