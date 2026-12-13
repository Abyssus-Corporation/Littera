#!/bin/sh
# Littera installer for macOS.
# https://github.com/Abyssus-Corporation/Littera
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/Abyssus-Corporation/Littera/main/scripts/install.sh | sh
#   curl -fsSL .../install.sh | sh -s -- --uninstall
#
# Downloads the latest release from GitHub into a temporary directory, checks it
# against the release's SHA256SUMS, and puts Littera.app in /Applications (or
# ~/Applications if that is not writable). No sudo. Accounts and cached mail are
# never touched.
#
# For testing: LITTERA_BASE replaces the release URL, LITTERA_APP_DIR the folder.

# Behave as POSIX sh when piped to zsh.
if [ -n "${ZSH_VERSION:-}" ]; then emulate sh; fi

set -eu
umask 022

REPO=https://github.com/Abyssus-Corporation/Littera
SCRIPT=https://raw.githubusercontent.com/Abyssus-Corporation/Littera/main/scripts/install.sh
ZIP=Littera-macos.zip

setup_output() {
  esc=$(printf '\033')
  ACCENT='' DIM='' BOLD='' RESET='' CLEAR=''
  if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-dumb}" != dumb ]; then
    case ${COLORTERM:-} in
      truecolor | 24bit) ACCENT="${esc}[38;2;201;173;127m" ;;
      *) ACCENT="${esc}[38;5;180m" ;;
    esac
    DIM="${esc}[2m" BOLD="${esc}[1m" RESET="${esc}[0m"
  fi
  [ -t 1 ] && CLEAR=$(printf '\r\033[2K')
  # Octal escapes keep this file ASCII.
  OK=$(printf '\342\234\223') FAIL=$(printf '\342\234\225') DOT=$(printf '\342\200\242')
  TL=$(printf '\342\225\255') TR=$(printf '\342\225\256') BL=$(printf '\342\225\260')
  BR=$(printf '\342\225\257') H=$(printf '\342\224\200') V=$(printf '\342\224\202')
  DN=$(printf '\342\225\262') UP=$(printf '\342\225\261')
}

say() { printf '%s\n' "$*"; }

# An envelope, beside the name.
header() {
  say ''
  say "  $ACCENT$TL$H$H$H$H$H$H$H$TR$RESET"
  say "  $ACCENT$V $DN   $UP $V$RESET   ${BOLD}Littera${RESET}${1:+ $1}"
  say "  $ACCENT$V   $V   $V$RESET   ${DIM}a native mail client, no webview$RESET"
  say "  $ACCENT$BL$H$H$H$H$H$H$H$BR$RESET"
  say ''
}

# Status lines: a step in progress is overwritten by its result.
working() { [ -n "$CLEAR" ] && printf '%s  %s%s%s  %s' "$CLEAR" "$DIM" "$DOT" "$RESET" "$1"; step=$1; }
done_step() {
  printf '%s  %s%s%s  %s%-14s%s %s%s%s\n' "$CLEAR" "$ACCENT" "$OK" "$RESET" "$BOLD" "$1" "$RESET" "$DIM" "$2" "$RESET"
  step=''
}

# die SUMMARY [DETAIL...]
die() {
  {
    printf '%s  %s%s  %s%s%s\n' "$CLEAR" "$ACCENT" "$FAIL" "$BOLD" "${step:+$step: }$1" "$RESET"
    shift
    say ''
    for line in "$@"; do say "     $line"; done
    say ''
  } >&2
  exit 1
}

tilde() {
  case $1 in
    "$HOME"/*) printf '~%s' "${1#"$HOME"}" ;;
    *) printf '%s' "$1" ;;
  esac
}

download() { # FILE
  curl -fsSL --retry 2 --connect-timeout 20 --speed-limit 1 --speed-time 30 \
    "$base/$1" -o "$tmp/$1" 2>"$tmp/error" ||
    die "could not download $1" "$(head -n 1 "$tmp/error")" \
      "Check your connection and run the same line again. Releases:" "$REPO/releases" \
      "Nothing was installed."
}

running() { pgrep -f "$app/Contents/MacOS/" >/dev/null 2>&1; }

require_closed() {
  running || return 0
  die "Littera is running" \
    "Quit it first (account menu, Settings, Quit Littera), then run the same line again." \
    "Nothing was changed."
}

cleanup() {
  [ -n "$staged" ] && rm -rf "$staged"
  [ -n "$tmp" ] && rm -rf "$tmp"
  return 0
}

uninstall() {
  require_closed
  agent=$HOME/Library/LaunchAgents/com.abyssus.littera.plist
  if [ -d "$app" ] || [ -f "$agent" ]; then
    rm -rf "$app"
    rm -f "$agent"
    done_step Uninstalled "$(tilde "$app")"
    say ''
    say "     ${DIM}Your settings, cached mail and keychain passwords were kept.$RESET"
  else
    say "  Nothing to remove: no Littera in $(tilde "$dir")."
  fi
  say ''
}

main() {
  setup_output
  step='' tmp='' staged='' mode=install
  for arg in "$@"; do
    case $arg in
      --uninstall) mode=uninstall ;;
      *) header ''; die "unknown option: $arg" "The only option is --uninstall." ;;
    esac
  done

  [ "$(uname -s)" = Darwin ] ||
    { header ''; die "this installer is for macOS" "On Windows, in PowerShell:" "irm ${SCRIPT%.sh}.ps1 | iex"; }
  [ "$(id -u)" != 0 ] || { header ''; die "run it without sudo" "Littera installs for your user."; }

  dir=${LITTERA_APP_DIR:-}
  if [ -z "$dir" ]; then
    dir=/Applications
    if [ -d "$HOME/Applications/Littera.app" ] || [ ! -w "$dir" ]; then dir=$HOME/Applications; fi
  fi
  app=$dir/Littera.app

  if [ "$mode" = uninstall ]; then header ''; uninstall; return 0; fi

  trap cleanup EXIT
  trap 'exit 130' INT HUP TERM
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/littera.XXXXXX")

  if [ -n "${LITTERA_BASE:-}" ]; then
    base=$LITTERA_BASE version=''
  else
    # The "latest" page redirects to the newest tag.
    latest=$(curl -fsSL -o /dev/null -w '%{url_effective}' "$REPO/releases/latest" 2>/dev/null || true)
    case $latest in
      */tag/v*) version=${latest##*/tag/v} ;;
      *) header ''; die "no release found" "Check your connection, or see $REPO/releases" "Nothing was installed." ;;
    esac
    base=$REPO/releases/download/v$version
  fi
  header "$version"
  require_closed

  working Downloading
  download "$ZIP"
  download SHA256SUMS
  done_step Downloaded "$(du -h "$tmp/$ZIP" | cut -f1 | tr -d ' ')"

  working Verifying
  expected=$(awk -v f="$ZIP" '$2 == f { print $1 }' "$tmp/SHA256SUMS")
  actual=$(shasum -a 256 "$tmp/$ZIP" | cut -d' ' -f1)
  [ -n "$expected" ] && [ "$expected" = "$actual" ] ||
    die "checksum mismatch" "The download does not match the release." "Nothing was installed."
  done_step Verified "sha-256 $(printf '%.16s' "$actual")"

  working Installing
  mkdir -p "$dir"
  # Unpacked beside its final place, so swapping it in is a rename.
  staged=$(mktemp -d "$dir/.littera.XXXXXX") || die "cannot write to $(tilde "$dir")" "Nothing was installed."
  ditto -x -k "$tmp/$ZIP" "$staged" 2>"$tmp/error" ||
    die "could not unpack" "$(head -n 1 "$tmp/error")" "Nothing was installed."
  [ -x "$staged/Littera.app/Contents/MacOS/Littera" ] || die "the archive has no Littera.app" "Nothing was installed."
  # Littera is not notarised yet: without this, a copy that carries the "downloaded
  # from the internet" mark is blocked on first open. The checksum was verified above.
  xattr -dr com.apple.quarantine "$staged/Littera.app" 2>/dev/null || true
  label=Installed
  if [ -d "$app" ]; then
    label=Updated
    mv "$app" "$staged/previous"
  fi
  if ! mv "$staged/Littera.app" "$app"; then
    [ -d "$staged/previous" ] && mv "$staged/previous" "$app"
    die "could not move the app into place"
  fi
  touch "$app"
  done_step "$label" "$(tilde "$app")"

  say ''
  say "  ${DIM}Open$RESET        open -a Littera"
  say "  ${DIM}Uninstall$RESET   curl -fsSL $SCRIPT | sh -s -- --uninstall"
  say ''
}

main "$@"
