#!/bin/sh
# Installs the Isimud compiler for the current user, on Linux and macOS.
#
#   ./install.sh               install or update, and add it to PATH
#   ./install.sh --source      build it from the source on GitHub, which needs Rust
#   ./install.sh --no-path     leave PATH alone
#   ./install.sh --uninstall   remove it, and the PATH entry
#
# In a copy of the repository it builds that. Anywhere else, as after `curl ... | sh`, it gets the
# newest release. ISIMUD_HOME chooses the folder. It is ~/.isimud by default.
set -eu

REPOSITORY="https://github.com/Vicente-PIlonetto/Isimud"
# Another place with releases, for the tests.
RELEASES=${ISIMUD_RELEASES:-$REPOSITORY/releases/latest/download}
MARK="# added by the Isimud installer"
# Until version 0.9 the language was called AION.
OLD_MARK="# added by the AION installer"

say() { printf '%s\n' "$*"; }
fail() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

# Prints the file that the user's shell reads when it starts.
startup_file() {
    case "${SHELL:-}" in
    */zsh) say "${ZDOTDIR:-$HOME}/.zshrc" ;;
    */fish) say "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/isimud.fish" ;;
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
        case "$1" in */conf.d/isimud.fish | */conf.d/aion.fish) rm "$1" && return 0 ;; esac
    fi
    printf '%s' "$rest" >"$1"
}

# Removes AION, if an installer put it there, as Isimud takes its place.
remove_old() {
    old=${AION_HOME:-$HOME/.aion}
    [ "$old" != "$home" ] && [ -x "$old/bin/aion" ] || return 0
    [ -f "$old/release.txt" ] || [ -f "$old/.crates.toml" ] || return 0
    remove_program "$old"
    mark=$MARK
    MARK=$OLD_MARK
    remove_lines
    MARK=$mark
    say "Removed AION from $old, as this is its new version."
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

# Removes the program from the folder of an installation.
remove_program() {
    rm -f "$1/bin/isimud" "$1/bin/aion" "$1/release.txt" "$1/.crates.toml" "$1/.crates2.json"
    # These stay if they hold anything else.
    rmdir "$1/bin" "$1" 2>/dev/null || true
}

# Removes the installer's line from every file that can have it.
remove_lines() {
    for file in "${ZDOTDIR:-$HOME}/.zshrc" "$HOME/.bashrc" "$HOME/.bash_profile" \
        "$HOME/.bash_login" "$HOME/.profile" \
        "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/isimud.fish" \
        "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/aion.fish"; do
        remove_line "$file"
    done
}

uninstall() {
    remove_program "$home"
    remove_lines
    say "Removed Isimud from $home and from PATH."
}

# Builds the compiler with cargo, from this folder or from GitHub.
build() {
    # rustup adds this folder to PATH only in new terminals.
    PATH="$PATH:${CARGO_HOME:-$HOME/.cargo}/bin"
    command -v cargo >/dev/null ||
        fail "Rust is needed to build Isimud. Get it from https://rustup.rs, then run this again."
    command -v "${ISIMUD_CLANG:-clang}" >/dev/null ||
        fail "clang is needed to compile Isimud programs. To get it, $(clang_hint)"

    if [ "$has_source" = yes ]; then
        # Inside the folder, so that its choice of Rust version applies.
        (cd "$source_folder" && cargo install --locked --force --path crates/isimud-cli --root "$home")
    else
        # Cargo would build in the folder for temporary files, which is often small.
        build=${CARGO_TARGET_DIR:-$home/build-$$}
        built=yes
        CARGO_TARGET_DIR=$build cargo install --locked --force --git "$REPOSITORY" --root "$home" isimud-cli || built=no
        [ "$build" = "${CARGO_TARGET_DIR:-}" ] || rm -rf "$build"
        [ "$built" = yes ] || fail "cargo could not build Isimud."
    fi
    rm -f "$home/release.txt"
}

# Gets the newest release.
download() {
    case "$(uname -s) $(uname -m)" in
    "Linux x86_64") system=linux-x86_64 ;;
    "Darwin arm64") system=macos-aarch64 ;;
    *) fail "there is no release for $(uname -s) on $(uname -m). To build it from the source, use --source." ;;
    esac
    command -v curl >/dev/null || fail "curl is needed to download Isimud"
    mkdir -p "$bin"
    # Next to its place, so that it can be moved there in one step.
    new=$(mktemp -d "$home/new.XXXXXX")
    trap 'rm -rf "$new"; rmdir "$bin" "$home" 2>/dev/null || true' EXIT
    say "Downloading Isimud from $RELEASES"
    curl --proto '=https,file' --fail --silent --show-error --location \
        --output "$new/isimud.tar.gz" "$RELEASES/isimud-$system.tar.gz" ||
        fail "the release could not be downloaded. To build Isimud from the source, use --source."
    tar -xzf "$new/isimud.tar.gz" -C "$new" || fail "the release could not be unpacked"
    version=$("$new/isimud/bin/isimud" --version) || fail "the release does not run on this system"
    mv -f "$new/isimud/bin/isimud" "$bin/isimud"
    # `isimud update` looks for this.
    say "${version#isimud }" >"$home/release.txt"
    rm -f "$home/.crates.toml" "$home/.crates2.json"
}

install() {
    case "$0" in
    */*) source_folder=${0%/*} ;;
    *) source_folder=. ;;
    esac
    has_source=no
    if [ -f "$source_folder/crates/isimud-cli/Cargo.toml" ]; then has_source=yes; fi
    if [ "$has_source" = yes ] || [ "$from_source" = yes ]; then build; else download; fi
    # The two faces and the first commands, for someone who looks.
    if [ -t 1 ]; then "$bin/isimud"; else say ""; fi
    say "Installed $("$bin/isimud" --version) in $bin."

    remove_old
    if [ "$change_path" = yes ]; then
        add_to_path
        say "Open a new terminal, then try: isimud --version"
    else
        say "Run it as $bin/isimud, or add that folder to PATH."
    fi
    other=$(command -v isimud || true)
    if [ -n "$other" ] && [ "$other" != "$bin/isimud" ]; then
        say "note: there is another isimud at $other"
    fi
    command -v "${ISIMUD_CLANG:-clang}" >/dev/null ||
        say "Isimud also needs clang 18 or newer to compile programs. To get it, $(clang_hint)"
}

# In a function, so that a download that stops halfway runs nothing.
main() {
    action=install
    change_path=yes
    from_source=no
    for option in "$@"; do
        case "$option" in
        --no-path) change_path=no ;;
        --source) from_source=yes ;;
        --uninstall) action=uninstall ;;
        *) fail "unknown option $option. The options are --source, --no-path and --uninstall." ;;
        esac
    done
    home=${ISIMUD_HOME:-$HOME/.isimud}
    case "$home" in
    *[\':]* | *"
"*) fail "ISIMUD_HOME cannot contain quotes, colons or line breaks" ;;
    /*) ;;
    *) home=$PWD/$home ;;
    esac
    bin=$home/bin
    "$action"
}

main "$@"
