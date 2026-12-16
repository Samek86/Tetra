#!/bin/sh
# Installs Tetra for the current user, without root:
#
#   curl -fsSL https://github.com/Samek86/Tetra/releases/latest/download/install.sh | sh
#
# - the program in ~/.local/tetra.app, started by ~/.local/bin/tetra
# - Tetra in the application menu: its entry and icons under ~/.local/share
#
# Run it again to update or repair; Tetra also updates itself from the same tarball (Settings ›
# Updates). `sh install.sh --uninstall` takes all of it away again (settings stay).
#
# Modelled on Zed's script/install.sh.
set -eu

repo=Samek86/Tetra
app_id=io.github.samek86.Tetra

main() {
    if [ "$(uname -s)" != Linux ]; then
        fail "this installer is for Linux; for Windows see https://github.com/$repo#download"
    fi
    [ -n "${HOME:-}" ] || fail "HOME is not set"
    local_dir="$HOME/.local"
    app="$local_dir/tetra.app"
    bin_dir="$local_dir/bin"
    data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
    case "$data_home" in /*) ;; *) data_home="$HOME/.local/share" ;; esac
    entry="$data_home/applications/$app_id.desktop"

    case "${1:-}" in
        --uninstall)
            uninstall
            return
            ;;
        "") ;;
        *) fail "unknown option $1 (the only one is --uninstall)" ;;
    esac

    case "$(uname -m)" in
        x86_64 | amd64) arch=x86_64 ;;
        aarch64 | arm64) arch=aarch64 ;;
        *) fail "Tetra isn't built for $(uname -m) yet (x86_64 and aarch64 are)" ;;
    esac

    mkdir -p "$local_dir"
    # Unpacked next to where it goes, so putting it in place is a rename, not a copy.
    work=$(mktemp -d "$local_dir/.tetra-install.XXXXXX")
    trap 'rm -rf "$work"' EXIT INT TERM

    if [ -n "${TETRA_BUNDLE_PATH:-}" ]; then
        tarball=$TETRA_BUNDLE_PATH
        [ -f "$tarball" ] || fail "$tarball not found"
    else
        tarball="$work/tetra.tar.gz"
        download_release
    fi

    mkdir "$work/unpacked"
    tar -xzf "$tarball" -C "$work/unpacked"
    [ -x "$work/unpacked/tetra.app/bin/tetra" ] || fail "$tarball has no tetra.app/bin/tetra"

    # The new copy goes in by two renames; the old one (Tetra may be running from it) goes after.
    if [ -e "$app" ]; then
        mv "$app" "$work/previous"
    fi
    if ! mv "$work/unpacked/tetra.app" "$app"; then
        [ -e "$work/previous" ] && mv "$work/previous" "$app"
        fail "could not put Tetra in $app"
    fi

    mkdir -p "$bin_dir"
    ln -sfn "$app/bin/tetra" "$bin_dir/tetra"
    install_menu_entry

    if version=$("$app/bin/tetra" --version 2>/dev/null); then
        echo "Installed ${version#tetra } in $app"
    else
        echo "Installed Tetra in $app, but it doesn't start here yet: it needs libraries every" >&2
        echo "desktop has (xcb, xkbcommon, xkbcommon-x11; see" >&2
        echo "https://github.com/$repo/blob/main/packaging/linux/README.md)." >&2
    fi
    case ":${PATH:-}:" in
        *":$bin_dir:"*) echo "Start it from the application menu, or run: tetra" ;;
        *)
            echo "Start it from the application menu, or run: $bin_dir/tetra"
            echo "($bin_dir isn't on your PATH; add it there to run plain \`tetra\`.)"
            ;;
    esac
}

fail() {
    echo "install.sh: $*" >&2
    exit 1
}

# Downloads the tarball for this machine and checks it against its published SHA-256.
download_release() {
    if [ -n "${TETRA_VERSION:-}" ]; then
        version=${TETRA_VERSION#v}
    else
        version=$(newest_linux_release) || fail "found no release with Linux files for $arch"
    fi
    url="https://github.com/$repo/releases/download/v$version/tetra-$version-linux-$arch.tar.gz"
    echo "Downloading $url"
    fetch "$url" "$tarball"
    fetch "$url.sha256" "$work/tetra.tar.gz.sha256"
    expected=$(cut -d ' ' -f 1 <"$work/tetra.tar.gz.sha256")
    [ "$expected" = "$(sha256_of "$tarball")" ] || fail "the download doesn't match its SHA-256 (try again)"
}

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d ' ' -f 1
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | cut -d ' ' -f 1
    else
        fail "no sha256sum or shasum to check the download with"
    fi
}

# The newest stable release with this machine's tarball, or the newest RC with it while no stable
# release has one: until Linux leaves preview, stable releases are for Windows alone
# (packaging/linux/README.md). The API lists the releases newest first, on one line.
newest_linux_release() {
    fetch "https://api.github.com/repos/$repo/releases?per_page=100" "$work/releases.json"
    found=$(tr ',' '\n' <"$work/releases.json" |
        sed -n "s|.*/releases/download/v\([^/\"]*\)/tetra-\1-linux-$arch\.tar\.gz\".*|\1|p")
    stable=$(printf '%s\n' "$found" | grep -v -e - | head -n 1)
    rc=$(printf '%s\n' "$found" | grep -e '-rc\.[0-9][0-9]*$' | head -n 1)
    if [ -n "$stable" ]; then
        echo "$stable"
    elif [ -n "$rc" ]; then
        echo "Linux is in preview: installing the release candidate $rc" >&2
        echo "$rc"
    else
        return 1
    fi
}

fetch() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --proto '=https' --tlsv1.2 -o "$2" "$1" || fail "downloading $1 failed"
    elif command -v wget >/dev/null 2>&1; then
        wget -q --https-only -O "$2" "$1" || fail "downloading $1 failed"
    else
        fail "curl or wget is needed to download Tetra"
    fi
}

# The menu entry Tetra ships (`tetra --desktop-entry`, Exec=tetra) with the full path to this copy,
# since ~/.local/bin is often not on the PATH a desktop session starts programs with; the icons
# where the icon theme looks for the user's own.
install_menu_entry() {
    for icon in "$app"/share/icons/hicolor/*/apps/"$app_id".*; do
        [ -f "$icon" ] || continue
        relative=${icon#"$app/share/"}
        mkdir -p "$(dirname "$data_home/$relative")"
        cp -f "$icon" "$data_home/$relative"
    done
    mkdir -p "$data_home/applications"
    program=$(exec_word "$app/bin/tetra")
    while IFS= read -r line || [ -n "$line" ]; do
        case "$line" in
            "Exec=tetra" | "Exec=tetra "*) printf 'Exec=%s%s\n' "$program" "${line#Exec=tetra}" ;;
            *) printf '%s\n' "$line" ;;
        esac
    done <"$app/share/applications/$app_id.desktop" >"$entry.tmp"
    mv "$entry.tmp" "$entry"
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$data_home/applications" >/dev/null 2>&1 || true
    fi
    refresh_icon_cache
}

# Brings the cache of the user's icons up to date where there is one: a desktop that is running
# reads the icons from it alone, so it doesn't see the ones just copied or removed (#1704). Where
# there is none it reads the folders, and making one here would go stale with the next program's
# icons. `-t`: the user's folder has no index.theme of its own.
refresh_icon_cache() {
    if [ -f "$data_home/icons/hicolor/icon-theme.cache" ] &&
        command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t "$data_home/icons/hicolor" >/dev/null 2>&1 || true
    fi
}

# A path as one word of an Exec line (Desktop Entry spec): quoted when it has a character the
# spec reserves, `%` doubled, and the backslashes of the quoting escaped once more for the file.
exec_word() {
    case "$1" in
        *[!A-Za-z0-9_./+@-]*)
            printf '"%s"' "$(printf '%s' "$1" | sed -e 's/[\\"`$]/\\&/g' -e 's/\\/\\\\/g' -e 's/%/%%/g')"
            ;;
        *) printf '%s' "$1" ;;
    esac
}

uninstall() {
    if [ -L "$bin_dir/tetra" ] && [ "$(readlink "$bin_dir/tetra")" = "$app/bin/tetra" ]; then
        rm -f "$bin_dir/tetra"
    fi
    rm -f "$entry"
    rm -f "$data_home"/icons/hicolor/*/apps/"$app_id".*
    rm -rf "$app"
    if command -v update-desktop-database >/dev/null 2>&1 && [ -d "$data_home/applications" ]; then
        update-desktop-database "$data_home/applications" >/dev/null 2>&1 || true
    fi
    refresh_icon_cache
    echo "Removed Tetra from $app (your settings in ~/.config/tetra stay)"
}

main "$@"
