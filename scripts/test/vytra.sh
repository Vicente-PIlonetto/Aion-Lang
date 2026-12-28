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
    local folder
    folder=$(mktemp -d)
    cat > "$folder/main.aion" <<'AION'
import std.vytra

class Form(vytra.View):
    count: int = 0
    name: string = ""
    is_warned: bool = false

    fn add(self):
        self.count += 1
        println("count", self.count)
        if self.count == 5: raise "too many"

    fn rename(self, name: string):
        self.name = name.upper()
        # Something new above the field, which must keep the focus.
        self.is_warned = len(name) > 2

    fn view(self):
        parts = [vytra.title("Form")]
        if self.is_warned: parts.append(vytra.field("Other", "x", fn(x): println("other", x)))
        parts.append(vytra.field("Name", self.name, fn(x): self.rename(x)).on_enter(fn(): println("name", self.name)))
        parts.append(vytra.button("Off", click: fn(): println("off"), enabled: false))
        parts.append(vytra.button("Add {self.count}", click: fn(): self.add()))
        return vytra.column(parts)

println("half", 0.5)
vytra.run("AION test", Form(), theme: "dark")
println("closed", float("1.5"))
vytra.run("AION test", Form(), width: 300)
AION
    "$aion" build "$folder/main.aion" -o "$1" > /dev/null
    rm -r "$folder"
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
