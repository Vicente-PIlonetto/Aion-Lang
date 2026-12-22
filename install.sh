#!/bin/sh
# Installs the AION compiler for the current user, on Linux and macOS.
#
#   ./install.sh               install or update, and add it to PATH
#   ./install.sh --no-path     leave PATH alone
#   ./install.sh --uninstall   remove it, and the PATH entry
#
# AION_HOME chooses the folder. It is ~/.aion by default.
set -eu

REPOSITORY="https://github.com/Vicente-PIlonetto/Aion-Lang"
MARK="# added by the AION installer"

say() { printf '%s\n' "$*"; }
fail() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

# Prints the file that the user's shell reads when it starts.
startup_file() {
    case "${SHELL:-}" in
    */zsh) say "${ZDOTDIR:-$HOME}/.zshrc" ;;
    */fish) say "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/aion.fish" ;;
    */bash)
        if [ "$(uname -s)" != Darwin ]; then
            say "$HOME/.bashrc"
            return
        fi
        # Terminals on macOS start login shells, which read only the first.
        for file in "$HOME/.bash_profile" "$HOME/.bash_login"; do
            if [ -e "$file" ]; then
                say "$file"
                return
            fi
        done
        say "$HOME/.profile"
        ;;
    *) say "$HOME/.profile" ;;
    esac
}

path_line() {
    case "$1" in
    *.fish) say "set -gx PATH '$bin' \$PATH $MARK" ;;
    *) say "export PATH='$bin':\"\$PATH\" $MARK" ;;
    esac
}

# Removes the installer's line from a file and keeps everything else. It writes
# into the file instead of replacing it, which could be a link.
remove_line() {
    [ -f "$1" ] && grep -qF "$MARK" "$1" || return 0
    rest=$(grep -vF "$MARK" "$1" && printf x) || rest=x
    rest=${rest%x}
    if [ -z "$rest" ]; then
        case "$1" in */conf.d/aion.fish) rm "$1" && return 0 ;; esac
    fi
    printf '%s' "$rest" >"$1"
}

add_to_path() {
    file=$(startup_file)
    line=$(path_line "$file")
    if [ -f "$file" ] && grep -qxF "$line" "$file"; then
        say "$file already adds it to PATH."
        return
    fi
    # shellcheck disable=SC2094 # The last byte is read before anything is written.
    if ! mkdir -p "$(dirname "$file")" || ! remove_line "$file" ||
        ! {
            # Do not join the line to one without a line break.
            if [ -s "$file" ] && [ -n "$(tail -c 1 "$file")" ]; then echo; fi
            say "$line"
        } >>"$file"; then
        say "Could not change $file. Add this line to it yourself:"
        say "  $line"
        return
    fi
    say "Added it to PATH in $file."
}

clang_hint() {
    if [ "$(uname -s)" = Darwin ]; then
        say "run: xcode-select --install"
    elif command -v apt-get >/dev/null; then
        say "run: sudo apt-get install clang"
    elif command -v dnf >/dev/null; then
        say "run: sudo dnf install clang"
    elif command -v pacman >/dev/null; then
        say "run: sudo pacman -S clang"
    else
        say "see https://clang.llvm.org"
    fi
}

uninstall() {
    rm -f "$bin/aion" "$home/.crates.toml" "$home/.crates2.json"
    # These stay if they hold anything else.
    rmdir "$bin" "$home" 2>/dev/null || true
    for file in "${ZDOTDIR:-$HOME}/.zshrc" "$HOME/.bashrc" "$HOME/.bash_profile" \
        "$HOME/.bash_login" "$HOME/.profile" \
        "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/aion.fish"; do
        remove_line "$file"
    done
    say "Removed AION from $home and from PATH."
}

install() {
    # rustup adds this folder to PATH only in new terminals.
    PATH="$PATH:${CARGO_HOME:-$HOME/.cargo}/bin"
    command -v cargo >/dev/null ||
        fail "Rust is needed to build AION. Get it from https://rustup.rs, then run this again."
    command -v "${AION_CLANG:-clang}" >/dev/null ||
        fail "clang is needed to compile AION programs. To get it, $(clang_hint)"

    source_folder=$(dirname "$0")
    if [ -f "$source_folder/crates/aion-cli/Cargo.toml" ]; then
        # Inside the folder, so that its choice of Rust version applies.
        (cd "$source_folder" && cargo install --locked --force --path crates/aion-cli --root "$home")
    else
        cargo install --locked --force --git "$REPOSITORY" --root "$home" aion-cli
    fi
    say ""
    say "Installed $("$bin/aion" --version) in $bin."

    if [ "$change_path" = yes ]; then
        add_to_path
        say "Open a new terminal, then try: aion --version"
    else
        say "Run it as $bin/aion, or add that folder to PATH."
    fi
    other=$(command -v aion || true)
    if [ -n "$other" ] && [ "$other" != "$bin/aion" ]; then
        say "note: there is another aion at $other"
    fi
}

# In a function, so that a download that stops halfway runs nothing.
main() {
    action=install
    change_path=yes
    for option in "$@"; do
        case "$option" in
        --no-path) change_path=no ;;
        --uninstall) action=uninstall ;;
        *) fail "unknown option $option. The options are --no-path and --uninstall." ;;
        esac
    done
    home=${AION_HOME:-$HOME/.aion}
    case "$home" in
    *[\':]* | *"
"*) fail "AION_HOME cannot contain quotes, colons or line breaks" ;;
    /*) ;;
    *) home=$PWD/$home ;;
    esac
    bin=$home/bin
    "$action"
}

main "$@"
