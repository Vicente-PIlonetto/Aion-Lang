#!/usr/bin/env bash
# Installs a packed AION into a temporary home folder, without Rust, and updates it. The releases
# are folders. `scripts/package.py` has to run before.
set -euo pipefail
cd "$(dirname "$0")/../.."

home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
root=$PWD
export HOME="$home" SHELL=/bin/zsh
unset AION_HOME ZDOTDIR XDG_CONFIG_HOME CARGO_HOME RUSTUP_HOME

fail() {
    echo "FAILED: $1" >&2
    exit 1
}
archive=$(cd build/release && echo aion-*.tar.gz)
version=$(cat build/release/version.txt)

# As with `curl ... | sh`, there is no source next to the script, and no cargo.
mkdir "$HOME/work" "$HOME/tools"
for tool in "${AION_CLANG:-clang}" curl; do ln -s "$(command -v "$tool")" "$HOME/tools/"; done
PATH="$HOME/tools:/usr/bin:/bin"
hash -r
cd "$HOME/work"
install() { sh -s -- "$@" <"$root/install.sh"; }

if AION_RELEASES="file://$HOME/none" install >"$HOME/out" 2>&1; then fail "it must need a release"; fi
grep -q -- "--source" "$HOME/out" || fail "it must say how to build from the source"
[ ! -e "$HOME/.aion/bin/aion" ] || fail "a failed download must install nothing"

export AION_RELEASES="file://$root/build/release"
install
aion="$HOME/.aion/bin/aion"
[ "$("$aion" --version)" = "aion $version" ] || fail "it must install the release"
grep -q "AION installer" "$HOME/.zshrc" || fail "it must change PATH"
cp "$root/examples/hello.aion" .
[ "$("$aion" run hello.aion)" = "Hello, AION!" ] || fail "the installed aion must work"
[[ "$("$aion" update)" = *"up to date"* ]] || fail "it must know that it is up to date"

# A newer release, whose program only tells its version.
newer="$HOME/newer"
mkdir -p "$newer/aion/bin"
pack() { tar -czf "$newer/$archive" -C "$newer" aion; }
printf '#!/bin/sh\necho "aion 999.0.0"\n' >"$newer/aion/bin/aion"
chmod +x "$newer/aion/bin/aion"
echo 999.0.0 >"$newer/version.txt"
export AION_RELEASES="file://$newer"
[[ "$("$aion" update --check)" = *"newer aion: 999.0.0"* ]] || fail "it must find the newer version"

works() { [ "$("$aion" --version)" = "aion $version" ] || fail "$1"; }
if "$aion" update 2>/dev/null; then fail "it must need the archive"; fi
works "a missing archive must change nothing"
echo broken >"$newer/$archive"
if "$aion" update 2>/dev/null; then fail "it must need a whole archive"; fi
works "a broken archive must change nothing"
echo 999.0.1 >"$newer/version.txt"
pack
if "$aion" update 2>/dev/null; then fail "it must need the version that it asked for"; fi
works "another version must change nothing"
[ "$(ls -A "$HOME/.aion")" = "$(printf 'bin\nrelease.txt')" ] || fail "nothing must be left behind"

echo 999.0.0 >"$newer/version.txt"
"$aion" update || fail "it must update"
[ "$("$aion" --version)" = "aion 999.0.0" ] || fail "the new version must be there"

# An older release is no update.
export AION_RELEASES="file://$root/build/release"
install >/dev/null
echo 0.0.1 >"$newer/version.txt"
[[ "$(AION_RELEASES="file://$newer" "$aion" update)" = *"up to date"* ]] || fail "it must not go back"

install --uninstall
[ ! -e "$HOME/.aion" ] || fail "uninstalling must remove the folder"
if [ -s "$HOME/.zshrc" ]; then fail "uninstalling must undo the change of PATH"; fi
echo "The release works."
