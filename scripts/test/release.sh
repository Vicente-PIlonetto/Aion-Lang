#!/usr/bin/env bash
# Installs a packed Isimud into a temporary home folder, without Rust, and updates it. The releases
# are folders. `scripts/package.py` has to run before.
set -euo pipefail
cd "$(dirname "$0")/../.."

home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
root=$PWD
export HOME="$home" SHELL=/bin/zsh
unset ISIMUD_HOME ZDOTDIR XDG_CONFIG_HOME CARGO_HOME RUSTUP_HOME

fail() {
    echo "FAILED: $1" >&2
    exit 1
}
archive=$(cd build/release && echo isimud-*.tar.gz)
old_archive=aion-${archive#isimud-}
version=$(cat build/release/version.txt)

# As with `curl ... | sh`, there is no source next to the script, and no cargo.
mkdir "$HOME/work" "$HOME/tools"
for tool in "${ISIMUD_CLANG:-clang}" curl; do ln -s "$(command -v "$tool")" "$HOME/tools/"; done
PATH="$HOME/tools:/usr/bin:/bin"
hash -r
cd "$HOME/work"
install() { sh -s -- "$@" <"$root/install.sh"; }

if ISIMUD_RELEASES="file://$HOME/none" install >"$HOME/out" 2>&1; then fail "it must need a release"; fi
grep -q -- "--source" "$HOME/out" || fail "it must say how to build from the source"
[ ! -e "$HOME/.isimud/bin/isimud" ] || fail "a failed download must install nothing"

export ISIMUD_RELEASES="file://$root/build/release"
install
isimud="$HOME/.isimud/bin/isimud"
[ "$("$isimud" --version)" = "isimud $version" ] || fail "it must install the release"
grep -q "Isimud installer" "$HOME/.zshrc" || fail "it must change PATH"
cp "$root/examples/hello.izu" .
[ "$("$isimud" run hello.izu)" = "Hello, Isimud!" ] || fail "the installed isimud must work"
[[ "$("$isimud" update)" = *"up to date"* ]] || fail "it must know that it is up to date"

# A newer release, whose program only tells its version.
newer="$HOME/newer"
mkdir -p "$newer/isimud/bin"
pack() { tar -czf "$newer/$archive" -C "$newer" isimud; }
printf '#!/bin/sh\necho "isimud 999.0.0"\n' >"$newer/isimud/bin/isimud"
chmod +x "$newer/isimud/bin/isimud"
echo 999.0.0 >"$newer/version.txt"
export ISIMUD_RELEASES="file://$newer"
[[ "$("$isimud" update --check)" = *"newer isimud: 999.0.0"* ]] || fail "it must find the newer version"

works() { [ "$("$isimud" --version)" = "isimud $version" ] || fail "$1"; }
if "$isimud" update 2>/dev/null; then fail "it must need the archive"; fi
works "a missing archive must change nothing"
echo broken >"$newer/$archive"
if "$isimud" update 2>/dev/null; then fail "it must need a whole archive"; fi
works "a broken archive must change nothing"
echo 999.0.1 >"$newer/version.txt"
pack
if "$isimud" update 2>/dev/null; then fail "it must need the version that it asked for"; fi
works "another version must change nothing"
[ "$(ls -A "$HOME/.isimud")" = "$(printf 'bin\nrelease.txt')" ] || fail "nothing must be left behind"

echo 999.0.0 >"$newer/version.txt"
"$isimud" update || fail "it must update"
[ "$("$isimud" --version)" = "isimud 999.0.0" ] || fail "the new version must be there"

# An older release is no update.
export ISIMUD_RELEASES="file://$root/build/release"
install >/dev/null
echo 0.0.1 >"$newer/version.txt"
[[ "$(ISIMUD_RELEASES="file://$newer" "$isimud" update)" = *"up to date"* ]] || fail "it must not go back"

install --uninstall
[ ! -e "$HOME/.isimud" ] || fail "uninstalling must remove the folder"
if [ -s "$HOME/.zshrc" ]; then fail "uninstalling must undo the change of PATH"; fi

# Version 0.9 was called AION. Its `update` gets this archive, and accepts only this answer.
old="$HOME/.aion"
mkdir "$old"
tar -xzf "$root/build/release/$old_archive" -C "$old" --strip-components=1
echo "$version" >"$old/release.txt"
[ "$("$old/bin/aion" --version)" = "aion $version" ] || fail "an update from AION must get what it expects"
"$old/bin/aion" --help >/dev/null 2>"$HOME/out"
grep -q "now called Isimud" "$HOME/out" || fail "it must say the new name"
[ "$("$old/bin/isimud" --version)" = "isimud $version" ] || fail "the new command must be next to the old one"
[[ "$("$old/bin/isimud" update)" = *"up to date"* ]] || fail "the new command must go on with the updates"

# The installer takes the place of what the one of AION left, and keeps the rest.
rm "$old/LICENSE-APACHE" "$old/LICENSE-MIT"
# shellcheck disable=SC2016 # The shell that reads the file expands it.
printf 'export KEPT=1\nexport PATH="$HOME/.aion/bin:$PATH" # added by the AION installer\n' >"$HOME/.zshrc"
install >/dev/null
[ ! -e "$old" ] || fail "the installer must remove AION"
if grep -q "AION" "$HOME/.zshrc"; then fail "the installer must take AION out of PATH"; fi
grep -q "KEPT" "$HOME/.zshrc" || fail "the installer must keep the rest of the file"
[ "$("$isimud" --version)" = "isimud $version" ] || fail "Isimud must be there"
echo "The release works."
