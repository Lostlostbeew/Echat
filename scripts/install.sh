#!/usr/bin/env bash
set -Eeuo pipefail

readonly REPOSITORY="Lostlostbeew/Echat"
readonly RELEASES_URL="https://github.com/${REPOSITORY}/releases/latest/download"

if [[ -t 1 && -z "${NO_COLOR:-}" ]]; then
    readonly RESET=$'\033[0m'
    readonly BOLD=$'\033[1m'
    readonly DIM=$'\033[2m'
    readonly ACCENT=$'\033[38;5;110m'
    readonly GOOD=$'\033[38;5;108m'
    readonly WARN=$'\033[38;5;179m'
    readonly ERROR=$'\033[38;5;167m'
else
    readonly RESET=""
    readonly BOLD=""
    readonly DIM=""
    readonly ACCENT=""
    readonly GOOD=""
    readonly WARN=""
    readonly ERROR=""
fi

fail() {
    printf '%sError:%s %s\n' "$ERROR" "$RESET" "$1" >&2
    exit 1
}

prompt() {
    printf '%s' "$1" >&2
    if [[ -r /dev/tty ]]; then
        IFS= read -r REPLY < /dev/tty || return 1
    else
        IFS= read -r REPLY || return 1
    fi
}

usage() {
    cat <<'EOF'
Usage: install.sh [--user|--system]

Run without an option to choose an install scope in the interactive menu.
EOF
}

if (($# > 1)); then
    usage >&2
    exit 2
fi

scope="${1:-}"
case "$scope" in
    --user) scope="user" ;;
    --system) scope="system" ;;
    --help|-h)
        usage
        exit 0
        ;;
    "") ;;
    *)
        usage >&2
        exit 2
        ;;
esac

[[ "$(uname -s)" == "Linux" ]] || fail "This installer supports Linux only."

case "$(uname -m)" in
    x86_64|amd64) architecture="x86_64" ;;
    aarch64|arm64) architecture="aarch64" ;;
    *) fail "Unsupported CPU architecture: $(uname -m)" ;;
esac

archive_name="echat-linux-${architecture}.tar.gz"

if [[ -t 1 ]]; then
    printf '\033[2J\033[H'
fi

printf '%s%s╭──────────────────────────────────────────╮%s\n' "$ACCENT" "$BOLD" "$RESET"
printf '%s%s│               E C H A T                  │%s\n' "$ACCENT" "$BOLD" "$RESET"
printf '%s%s│             Linux Installer              │%s\n' "$ACCENT" "$BOLD" "$RESET"
printf '%s%s╰──────────────────────────────────────────╯%s\n' "$ACCENT" "$BOLD" "$RESET"
printf '\n%sDetected architecture:%s %s\n' "$DIM" "$RESET" "$architecture"

if [[ -z "$scope" ]]; then
    printf '\n%sChoose where to install Echat:%s\n' "$BOLD" "$RESET"
    printf '  %s1%s  Current user  %s(~/.local; recommended)%s\n' "$GOOD" "$RESET" "$DIM" "$RESET"
    printf '  %s2%s  System-wide   %s(/opt; asks for sudo)%s\n' "$GOOD" "$RESET" "$DIM" "$RESET"
    printf '  %s0%s  Cancel\n\n' "$WARN" "$RESET"

    while true; do
        prompt "Selection [1]: " || fail "Could not read a selection."
        case "${REPLY:-1}" in
            1|"") scope="user"; break ;;
            2) scope="system"; break ;;
            0) printf 'Install cancelled.\n'; exit 0 ;;
            *) printf '%sPlease select 1, 2, or 0.%s\n' "$WARN" "$RESET" >&2 ;;
        esac
    done
fi

if [[ "$scope" == "user" ]]; then
    [[ -n "${HOME:-}" ]] || fail "HOME is not set."
    install_root="${HOME}/.local/opt/echat"
    bin_dir="${HOME}/.local/bin"
    desktop_dir="${HOME}/.local/share/applications"
else
    command -v sudo >/dev/null 2>&1 || fail "System install requires sudo."
    printf '\nSystem-wide installation needs administrator permission.\n'
    sudo -v
    install_root="/opt/echat"
    bin_dir="/usr/local/bin"
    desktop_dir="/usr/local/share/applications"
fi

if command -v curl >/dev/null 2>&1; then
    downloader="curl"
elif command -v wget >/dev/null 2>&1; then
    downloader="wget"
else
    fail "Install curl or wget, then run this installer again."
fi

tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/echat-install.XXXXXX")"
trap 'rm -rf -- "$tmp_dir"' EXIT

download() {
    local url="$1"
    local destination="$2"

    if [[ "$downloader" == "curl" ]]; then
        curl --fail --location --silent --show-error --output "$destination" "$url"
    else
        wget --quiet --output-document="$destination" "$url"
    fi
}

printf '\n%s[1/4]%s Downloading Echat for Linux %s...\n' "$ACCENT" "$RESET" "$architecture"
download "${RELEASES_URL}/${archive_name}" "${tmp_dir}/${archive_name}"
download "${RELEASES_URL}/SHA256SUMS" "${tmp_dir}/SHA256SUMS"

printf '%s[2/4]%s Verifying the release checksum...\n' "$ACCENT" "$RESET"
expected_checksum="$(awk -v file="$archive_name" '$2 == file { print $1; exit }' "${tmp_dir}/SHA256SUMS")"
[[ -n "$expected_checksum" ]] || fail "No checksum entry found for ${archive_name}."

if command -v sha256sum >/dev/null 2>&1; then
    actual_checksum="$(sha256sum "${tmp_dir}/${archive_name}" | awk '{ print $1 }')"
elif command -v shasum >/dev/null 2>&1; then
    actual_checksum="$(shasum -a 256 "${tmp_dir}/${archive_name}" | awk '{ print $1 }')"
else
    fail "Install sha256sum or shasum to verify the downloaded bundle."
fi

[[ "$actual_checksum" == "$expected_checksum" ]] || fail "Checksum verification failed; the downloaded bundle was not installed."

printf '%s[3/4]%s Installing the application and desktop launcher...\n' "$ACCENT" "$RESET"
tar -xzf "${tmp_dir}/${archive_name}" -C "$tmp_dir"
binary="${tmp_dir}/echat-desktop"
[[ -f "$binary" ]] || fail "The downloaded archive does not contain echat-desktop."

desktop_exec="${bin_dir}/echat"
desktop_exec="${desktop_exec//\\/\\\\}"
desktop_exec="${desktop_exec//\"/\\\"}"
cat > "${tmp_dir}/echat.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Echat
Comment=Dark, neutral chat client
Exec="${desktop_exec}"
Terminal=false
Categories=Network;InstantMessaging;
StartupNotify=true
EOF

run_install() {
    if [[ "$scope" == "system" ]]; then
        sudo "$@"
    else
        "$@"
    fi
}

run_install mkdir -p "$bin_dir" "$desktop_dir"
run_install install -Dm755 "$binary" "${install_root}/echat-desktop"
run_install ln -sfn "${install_root}/echat-desktop" "${bin_dir}/echat"
run_install install -Dm644 "${tmp_dir}/echat.desktop" "${desktop_dir}/echat.desktop"

printf '%s[4/4]%s Installation complete.\n\n' "$GOOD" "$RESET"
printf '  Run from a terminal: %s%s%s\n' "$BOLD" "${bin_dir}/echat" "$RESET"
printf '  Or launch %sEchat%s from your application menu.\n' "$BOLD" "$RESET"

if [[ "$scope" == "user" && ":${PATH}:" != *":${bin_dir}:"* ]]; then
    printf '\n%sNote:%s add %s to PATH to run `echat` by name.\n' "$WARN" "$RESET" "$bin_dir"
fi
