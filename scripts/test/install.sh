#!/usr/bin/env bash
# Installs Isimud into a temporary home folder, uses it from a new shell, and
# removes it again. Nothing outside that folder changes.
set -euo pipefail
cd "$(dirname "$0")/../.."

# Rust stays where it is, while the home folder moves.
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
home=$(mktemp -d)
# Cargo keeps what it downloads for `isimud update` under the name of its folder.
trap 'rm -rf "$home" "$CARGO_HOME"/git/{db,checkouts}/"isimud-test-$$-"*' EXIT
export HOME="$home"
unset ISIMUD_HOME ZDOTDIR XDG_CONFIG_HOME

fail() {
    echo "FAILED: $1" >&2
    exit 1
}
marks() { grep -c "Isimud installer" "$1" || true; }

# The last line has no line break, and the file is a link, as in dotfiles.
mkdir "$HOME/dotfiles"
printf 'export KEPT=1' >"$HOME/dotfiles/zshrc"
ln -s dotfiles/zshrc "$HOME/.zshrc"
cp "$HOME/.zshrc" "$HOME/before"

SHELL=/bin/zsh ./install.sh
SHELL=/bin/zsh ./install.sh >/dev/null
[ "$(marks "$HOME/.zshrc")" = 1 ] || fail "installing twice must add one line"
[ -L "$HOME/.zshrc" ] || fail "a linked startup file must stay a link"
cp examples/hello.imud "$HOME/hello.imud"
found=$(cd "$HOME" && PATH="/usr/local/bin:/usr/bin:/bin" sh -c '. ./.zshrc; echo "$KEPT"; command -v isimud; isimud run hello.imud')
[ "$found" = "1
$HOME/.isimud/bin/isimud
Hello, Isimud!" ] || fail "a new shell must find isimud, but gave: $found"

# Updates from a repository made of the current commit.
source="$HOME/isimud-test-$$"
mkdir "$source"
git archive HEAD | tar -x -C "$source"
git -C "$source" init -q -b main
git -C "$source" add .
git -C "$source" -c user.name=test -c user.email=test@example.com commit -qm test
commit=$(git -C "$source" rev-parse HEAD)
isimud="$HOME/.isimud/bin/isimud"
export ISIMUD_UPDATE_REPOSITORY="file://$source"
[[ "$("$isimud" update --check)" = *"newer isimud: ${commit:0:7}"* ]] || fail "it must find the new version"
"$isimud" update || fail "it must update"
[ -z "$(find "$HOME/.imud" -maxdepth 1 -name "build-*")" ] || fail "updating must leave no build behind"
[[ "$("$isimud" update)" = *"up to date"* ]] || fail "it must know that it is up to date"
[ "$("$isimud" run examples/hello.imud)" = "Hello, Isimud!" ] || fail "the new isimud must work"
if ISIMUD_UPDATE_REPOSITORY="file://$HOME/none" "$isimud" update 2>/dev/null; then fail "it must need the repository"; fi

SHELL=/bin/zsh ./install.sh --uninstall
[ ! -e "$HOME/.isimud/bin/isimud" ] || fail "uninstalling must remove isimud"
diff <(cat "$HOME/before"; echo) "$HOME/.zshrc" || fail "uninstalling must keep the rest of the file"

export ISIMUD_HOME="$HOME/my tools"
SHELL=/bin/bash ./install.sh --no-path
[ -x "$ISIMUD_HOME/bin/isimud" ] || fail "ISIMUD_HOME must choose the folder"
[ ! -e "$HOME/.bashrc" ] && [ ! -e "$HOME/.profile" ] || fail "--no-path must change no file"
SHELL=/usr/bin/fish ./install.sh >/dev/null
grep -q "my tools/bin" "$HOME/.config/fish/conf.d/isimud.fish" || fail "fish must be set up"
mkdir "$ISIMUD_HOME/mine"
SHELL=/usr/bin/fish ./install.sh --uninstall >/dev/null
[ ! -e "$HOME/.config/fish/conf.d/isimud.fish" ] || fail "uninstalling must undo the fish setup"
[ -d "$ISIMUD_HOME/mine" ] || fail "uninstalling must keep files it did not create"

if CARGO_HOME="$HOME/none" PATH="" /bin/sh ./install.sh >"$HOME/out" 2>&1; then fail "it must stop without cargo"; fi
grep -q "rustup.rs" "$HOME/out" || fail "it must say how to get Rust"
if ./install.sh --nope >/dev/null 2>&1; then fail "it must reject unknown options"; fi
echo "The installer works."
