#!/usr/bin/env bash
# Installs AION into a temporary home folder, uses it from a new shell, and
# removes it again. Nothing outside that folder changes.
set -euo pipefail
cd "$(dirname "$0")/../.."

# Rust stays where it is, while the home folder moves.
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
home=$(mktemp -d)
# Cargo keeps what it downloads for `aion update` under the name of its folder.
trap 'rm -rf "$home" "$CARGO_HOME"/git/{db,checkouts}/"aion-test-$$-"*' EXIT
export HOME="$home"
unset AION_HOME ZDOTDIR XDG_CONFIG_HOME

fail() {
    echo "FAILED: $1" >&2
    exit 1
}
marks() { grep -c "AION installer" "$1" || true; }

# The last line has no line break, and the file is a link, as in dotfiles.
mkdir "$HOME/dotfiles"
printf 'export KEPT=1' >"$HOME/dotfiles/zshrc"
ln -s dotfiles/zshrc "$HOME/.zshrc"
cp "$HOME/.zshrc" "$HOME/before"

SHELL=/bin/zsh ./install.sh
SHELL=/bin/zsh ./install.sh >/dev/null
[ "$(marks "$HOME/.zshrc")" = 1 ] || fail "installing twice must add one line"
[ -L "$HOME/.zshrc" ] || fail "a linked startup file must stay a link"
cp examples/hello.aion "$HOME/hello.aion"
found=$(cd "$HOME" && PATH="/usr/local/bin:/usr/bin:/bin" sh -c '. ./.zshrc; echo "$KEPT"; command -v aion; aion run hello.aion')
[ "$found" = "1
$HOME/.aion/bin/aion
Hello, AION!" ] || fail "a new shell must find aion, but gave: $found"

# Updates from a repository made of the current commit.
source="$HOME/aion-test-$$"
mkdir "$source"
git archive HEAD | tar -x -C "$source"
git -C "$source" init -q -b main
git -C "$source" add .
git -C "$source" -c user.name=test -c user.email=test@example.com commit -qm test
commit=$(git -C "$source" rev-parse HEAD)
aion="$HOME/.aion/bin/aion"
export AION_UPDATE_REPOSITORY="file://$source"
[[ "$("$aion" update --check)" = *"newer aion: ${commit:0:7}"* ]] || fail "it must find the new version"
"$aion" update || fail "it must update"
[ -z "$(find "$HOME/.aion" -maxdepth 1 -name "build-*")" ] || fail "updating must leave no build behind"
[[ "$("$aion" update)" = *"up to date"* ]] || fail "it must know that it is up to date"
[ "$("$aion" run examples/hello.aion)" = "Hello, AION!" ] || fail "the new aion must work"
if AION_UPDATE_REPOSITORY="file://$HOME/none" "$aion" update 2>/dev/null; then fail "it must need the repository"; fi

SHELL=/bin/zsh ./install.sh --uninstall
[ ! -e "$HOME/.aion/bin/aion" ] || fail "uninstalling must remove aion"
diff <(cat "$HOME/before"; echo) "$HOME/.zshrc" || fail "uninstalling must keep the rest of the file"

export AION_HOME="$HOME/my tools"
SHELL=/bin/bash ./install.sh --no-path
[ -x "$AION_HOME/bin/aion" ] || fail "AION_HOME must choose the folder"
[ ! -e "$HOME/.bashrc" ] && [ ! -e "$HOME/.profile" ] || fail "--no-path must change no file"
SHELL=/usr/bin/fish ./install.sh >/dev/null
grep -q "my tools/bin" "$HOME/.config/fish/conf.d/aion.fish" || fail "fish must be set up"
mkdir "$AION_HOME/mine"
SHELL=/usr/bin/fish ./install.sh --uninstall >/dev/null
[ ! -e "$HOME/.config/fish/conf.d/aion.fish" ] || fail "uninstalling must undo the fish setup"
[ -d "$AION_HOME/mine" ] || fail "uninstalling must keep files it did not create"

if CARGO_HOME="$HOME/none" PATH="" /bin/sh ./install.sh >"$HOME/out" 2>&1; then fail "it must stop without cargo"; fi
grep -q "rustup.rs" "$HOME/out" || fail "it must say how to get Rust"
if ./install.sh --nope >/dev/null 2>&1; then fail "it must reject unknown options"; fi
echo "The installer works."
