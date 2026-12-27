# shellcheck shell=bash disable=SC2034
# Shared helpers for system/*.sh. Sourced, never executed.
#
# Every script accepts --dry-run (print the commands that would change the
# system, run only read-only checks) and --help. Scripts run as your normal
# user and call sudo for the steps that need root. They never reboot.

set -euo pipefail

SYSTEM_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FILES_DIR="$SYSTEM_DIR/files"
DOTFILES_DIR="$(cd "$SYSTEM_DIR/.." && pwd)"
# The KubaOS checkout whose nixpkgs built the curated set (home/curated.nix),
# which the lock screen's PAM modules and the recorder helper must match:
# the root-owned one on an installed machine, else this one (a dev machine
# without it, the test harness).
KUBAOS_DIR="${KUBAOS_DIR:-/usr/share/kubaos}"
[[ -f "$KUBAOS_DIR/flake.nix" ]] || KUBAOS_DIR="$DOTFILES_DIR"

DRY_RUN=0
APT_DIRTY=0
# The user the desktop belongs to. When run as root through sudo, it's the
# caller; otherwise it's us (SUDO_USER may be inherited, e.g. `sudo -iu kuba`).
if ((EUID == 0)) && [[ -n "${SUDO_USER:-}" ]]; then
  TARGET_USER="$SUDO_USER"
else
  TARGET_USER="$(id -un)"
fi

if [[ -t 1 ]]; then
  C_STEP=$'\e[1;34m' C_OK=$'\e[32m' C_WARN=$'\e[1;33m' C_ERR=$'\e[1;31m' C_DRY=$'\e[36m' C_OFF=$'\e[0m'
else
  C_STEP='' C_OK='' C_WARN='' C_ERR='' C_DRY='' C_OFF=''
fi

step() { printf '\n%s==> %s%s\n' "$C_STEP" "$*" "$C_OFF"; }
ok()   { printf '%s  ok%s  %s\n' "$C_OK" "$C_OFF" "$*"; }
info() { printf '      %s\n' "$*"; }
warn() { printf '%s  !!  %s%s\n' "$C_WARN" "$*" "$C_OFF" >&2; }
die()  { printf '%s  xx  %s%s\n' "$C_ERR" "$*" "$C_OFF" >&2; exit 1; }

# run CMD...: execute, or print in dry-run mode.
run() {
  if ((DRY_RUN)); then
    printf '%s  [dry-run]%s' "$C_DRY" "$C_OFF"
    printf ' %q' "$@"
    printf '\n'
  else
    printf '%s  +%s' "$C_DRY" "$C_OFF"
    printf ' %q' "$@"
    printf '\n'
    "$@"
  fi
}

# sudo_run CMD...: run as root (no sudo needed when already root).
sudo_run() {
  if ((EUID == 0)); then run "$@"; else run sudo "$@"; fi
}

# as_root CMD...: read-only command that needs root to look (always executes).
as_root() {
  if ((EUID == 0)); then "$@"; else sudo "$@"; fi
}

require_sudo() {
  ((DRY_RUN)) && return 0
  ((EUID == 0)) && return 0
  command -v sudo >/dev/null || die "sudo is not installed"
  # sudo-rs (Ubuntu 26.04's sudo) rejects `sudo -v` under NOPASSWD, so try a
  # non-interactive no-op first and only prompt when that fails.
  sudo -n true 2>/dev/null || sudo -v || die "Fuck. sudo said no, and this script needs it. Check your password and run it again"
}

# Booted with systemd as PID 1 (false in containers and chroots).
has_systemd() { [[ -d /run/systemd/system ]]; }

in_container() {
  [[ -f /.dockerenv || -f /run/.containerenv ]] && return 0
  command -v systemd-detect-virt >/dev/null && systemd-detect-virt --container -q && return 0
  return 1
}

arch() { dpkg --print-architecture; }
is_amd64() { [[ "$(arch)" == amd64 ]]; }

# Image mode (DOTFILES_IMAGE_BUILD=1, set only by install/image): the
# scripts run in a container whose / becomes the install's payload, not on
# the machine. Units are then enabled, disabled and masked offline (the
# symlinks land in the image), runtime-only steps are skipped, and so is
# anything that needs the target's own disk (the snapper config).
IMAGE_BUILD="${DOTFILES_IMAGE_BUILD:-0}"

# sctl ARGS...: systemctl that is skipped when systemd isn't running. In
# image mode enable/disable/mask still happen, without --now.
sctl() {
  if has_systemd; then
    sudo_run systemctl "$@"
  elif ((IMAGE_BUILD)); then
    case "${1:-}" in
      enable | disable | mask | unmask)
        local a args=()
        for a in "$@"; do [[ "$a" == --now ]] || args+=("$a"); done
        sudo_run systemctl "${args[@]}"
        ;;
      *) info "skip (image build, nothing running): systemctl $*" ;;
    esac
  else
    info "skip (systemd not running here): systemctl $*"
  fi
}

unit_exists() {
  command -v systemctl >/dev/null || return 1
  [[ -n "$(systemctl list-unit-files --no-legend "$1" 2>/dev/null)" ]]
}

pkg_installed() {
  [[ "$(dpkg-query -W -f='${db:Status-Status}' "$1" 2>/dev/null)" == installed ]]
}

pkg_has_candidate() {
  local c
  c="$(apt-cache policy "$1" 2>/dev/null | awk '/Candidate:/ {print $2}')"
  [[ -n "$c" && "$c" != "(none)" ]]
}

apt_update() {
  sudo_run apt-get update
  APT_DIRTY=0
}

apt_update_if_dirty() {
  if ((APT_DIRTY)); then apt_update; fi
}

# apt_install PKG...: install the missing ones with --no-install-recommends.
# Fails early with a clear list if a package has no install candidate.
apt_install() {
  local p missing=() unknown=()
  for p in "$@"; do
    pkg_installed "$p" && continue
    missing+=("$p")
    if ! pkg_has_candidate "$p"; then unknown+=("$p"); fi
  done
  if ((${#missing[@]} == 0)); then
    ok "already installed: $*"
    return 0
  fi
  if ((${#unknown[@]})); then
    if ((DRY_RUN)); then
      warn "no apt candidate yet (fine in dry-run if a repo is added first): ${unknown[*]}"
    else
      die "no apt candidate for: ${unknown[*]} (run apt-get update, check sources)"
    fi
  fi
  if [[ -n "${DEBIAN_FRONTEND:-}" ]]; then
    sudo_run env DEBIAN_FRONTEND="$DEBIAN_FRONTEND" apt-get install -y --no-install-recommends "${missing[@]}"
  else
    sudo_run apt-get install -y --no-install-recommends "${missing[@]}"
  fi
}

apt_purge() {
  local p present=()
  for p in "$@"; do
    if pkg_installed "$p" || [[ "$(dpkg-query -W -f='${db:Status-Status}' "$p" 2>/dev/null)" == config-files ]]; then
      present+=("$p")
    fi
  done
  if ((${#present[@]} == 0)); then
    ok "not installed: $*"
    return 0
  fi
  sudo_run apt-get purge -y --auto-remove "${present[@]}"
}

# same_content A DEST: DEST exists and has A's content. Reads DEST through sudo
# when it isn't readable (netplan files are 0600 root).
same_content() {
  [[ -e "$2" ]] || return 1
  if [[ -r "$2" ]]; then cmp -s "$1" "$2"; else as_root cmp -s "$1" "$2"; fi
}

# install_root_file SRC DEST MODE: copy a repo file into /etc if it differs.
install_root_file() {
  local src="$1" dest="$2" mode="${3:-0644}"
  [[ -f "$src" ]] || die "missing source file $src"
  if same_content "$src" "$dest"; then
    ok "$dest is up to date"
    return 0
  fi
  if [[ -f "$dest" ]]; then info "$dest differs, replacing"; else info "creating $dest"; fi
  sudo_run install -D -m "$mode" "$src" "$dest"
}

# write_root_file DEST MODE <<<CONTENT: like install_root_file, content from stdin.
write_root_file() {
  local dest="$1" mode="${2:-0644}" tmp
  tmp="$(mktemp)"
  cat >"$tmp"
  if same_content "$tmp" "$dest"; then
    ok "$dest is up to date"
    rm -f "$tmp"
    return 0
  fi
  if ((DRY_RUN)); then
    info "would write $dest (mode $mode):"
    sed 's/^/        | /' "$tmp"
  else
    if [[ -f "$dest" ]]; then info "$dest differs, replacing"; else info "creating $dest"; fi
    sudo_run install -D -m "$mode" "$tmp" "$dest"
  fi
  rm -f "$tmp"
}

# render_template SRC KEY=VALUE...: print SRC with @KEY@ replaced.
render_template() {
  local src="$1" content kv
  shift
  shopt -u patsub_replacement 2>/dev/null || true   # bash 5.2: "&" stays literal
  content="$(<"$src")"
  for kv in "$@"; do
    content="${content//@${kv%%=*}@/${kv#*=}}"
  done
  printf '%s\n' "$content"
}

# key_is FILE FINGERPRINT: FILE holds exactly one primary key, with this
# fingerprint (subkeys are fine; extra primary keys are not).
key_is() {
  local fprs
  fprs="$(gpg --show-keys --with-colons "$1" 2>/dev/null |
    awk -F: '$1 == "pub" {want = 1; next} want && $1 == "fpr" {print $10; want = 0}')" || return 1
  [[ "$fprs" == "$2" ]]
}

# How long before a stored vendor key expires fetch_key fetches it again, in days: a vendor
# extends a subkey's expiry, or adds a new one, ahead of it, and apt refuses their repository
# once it has passed.
KEY_REFRESH_DAYS=30

# key_lasts FILE: the key in FILE neither has expired nor expires within KEY_REFRESH_DAYS: its
# primary key doesn't, and a key of it that signs (a signing subkey, or the primary key when it
# signs) doesn't either. A vendor's key keeps its expired subkeys beside the one that replaced
# them, so one key that signs is enough; a revoked one counts for nothing.
key_lasts() {
  local until
  until=$(($(date +%s) + KEY_REFRESH_DAYS * 86400))
  gpg --show-keys --with-colons "$1" 2>/dev/null | awk -F: -v until="$until" '
    function lasts() { return $7 == "" || $7 + 0 >= until }
    $1 == "pub" { primary = lasts() && $2 != "r" }
    ($1 == "pub" || $1 == "sub") && $12 ~ /s/ && $2 != "r" && lasts() { signs = 1 }
    END { exit !(primary && signs) }'
}

# key_end FILE: when the key in FILE stops working, in seconds since the epoch, the earlier of
# its primary key's expiry and its longest-lasting signing key's; nothing when it never does.
key_end() {
  gpg --show-keys --with-colons "$1" 2>/dev/null | awk -F: '
    $1 == "pub" { primary = $7 }
    ($1 == "pub" || $1 == "sub") && $12 ~ /s/ && $2 != "r" {
      if ($7 == "") forever = 1; else if ($7 + 0 > signs) signs = $7 + 0
    }
    END {
      end = forever ? "" : signs
      if (primary != "" && (end == "" || primary + 0 < end)) end = primary
      if (end != "") print end
    }'
}

# key_expiry FILE: the date key_end gives, or "never".
key_expiry() {
  key_end "$1" | awk '{ print strftime("%Y-%m-%d", $1, 1); dated = 1 } END { if (!dated) print "never" }'
}

# key_stale FILE FINGERPRINT: fetch_key would fetch the key at FILE again: FILE isn't there,
# isn't the fingerprint's alone (key_is), or doesn't last (key_lasts).
key_stale() {
  ! { [[ -f "$1" ]] && key_is "$1" "$2" && key_lasts "$1"; }
}

# key_outlasts NEW OLD: the key in NEW works at least as long as the one in OLD.
key_outlasts() {
  local new old
  new="$(key_end "$1")" old="$(key_end "$2")"
  [[ -z $new ]] || { [[ -n $old ]] && ((new >= old)); }
}

# fetch_key URL DEST FINGERPRINT: download an OpenPGP key, check its
# fingerprint, store it dearmored at DEST (for apt Signed-By). A key stored
# there already is kept while it is the fingerprint's and lasts (key_lasts);
# one about to expire is fetched again, as the vendor's newer copy of it has
# the new expiry or subkey, and the pinned fingerprint is required all the same.
# A refetch that fails, isn't the fingerprint's, or expires sooner than the stored
# copy keeps the stored one with a warning: it may still work for weeks.
fetch_key() {
  local url="$1" dest="$2" fpr="$3" tmp stored=0
  if [[ -f "$dest" ]] && key_is "$dest" "$fpr"; then
    if key_lasts "$dest"; then
      ok "key $fpr present at $dest"
      return 0
    fi
    stored=1
    info "key $fpr at $dest expires $(key_expiry "$dest"): fetching it again"
  fi
  if ((DRY_RUN)); then
    run curl -fsSL "$url" -o "<tmp>"
    info "would verify fingerprint $fpr, then: gpg --dearmor > $dest"
    return 0
  fi
  tmp="$(mktemp -d)"
  if ! curl -fsSL "$url" -o "$tmp/key"; then
    rm -rf "$tmp"
    if ((stored)); then
      warn "couldn't fetch $url: keeping the key at $dest, which expires $(key_expiry "$dest")"
      return 0
    fi
    die "couldn't fetch the key $fpr from $url"
  fi
  if ! key_is "$tmp/key" "$fpr"; then
    rm -rf "$tmp"
    if ((stored)); then
      warn "the key from $url is not (only) $fpr, refusing to trust it: keeping the key at $dest, which expires $(key_expiry "$dest")"
      return 0
    fi
    die "key from $url is not (only) $fpr, refusing to trust it"
  fi
  if ((stored)) && ! key_outlasts "$tmp/key" "$dest"; then
    warn "the key $fpr from $url expires $(key_expiry "$tmp/key"), before the one at $dest: keeping that, which expires $(key_expiry "$dest")"
    rm -rf "$tmp"
    return 0
  fi
  key_lasts "$tmp/key" || warn "the key $fpr from $url expires $(key_expiry "$tmp/key"): apt refuses its repository once it has"
  gpg --dearmor <"$tmp/key" >"$tmp/key.gpg" 2>/dev/null || cp "$tmp/key" "$tmp/key.gpg"
  sudo_run install -D -m 0644 "$tmp/key.gpg" "$dest"
  rm -rf "$tmp"
}

# Where apt reads its sources. The tests, which never run as root, point it at a folder of
# their own; as root it is always the system's, whatever the environment says.
if ((EUID == 0)); then
  APT_SOURCES_D=/etc/apt/sources.list.d
  APT_TRUSTED_D=/etc/apt/trusted.gpg.d
else
  APT_SOURCES_D="${APT_SOURCES_D:-/etc/apt/sources.list.d}"
  APT_TRUSTED_D="${APT_TRUSTED_D:-/etc/apt/trusted.gpg.d}"
fi

# untrust_global_keyring FILE FINGERPRINT...: remove FILE, a keyring of APT_TRUSTED_D, where apt
# trusts its keys for every repository, when each of its primary keys is one of the FINGERPRINTs:
# a vendor's own setup put it there, and the repository's sources file names the vendor's key
# itself. A keyring holding any other key, or one gpg can't read, isn't the vendor's alone and
# stays, with a warning.
untrust_global_keyring() {
  local file="$1" fprs fpr
  shift
  [[ -f "$file" ]] || return 0
  fprs="$(gpg --show-keys --with-colons "$file" 2>/dev/null |
    awk -F: '$1 == "pub" {want = 1; next} want && $1 == "fpr" {print $10; want = 0}')" || fprs=
  if [[ -z "$fprs" ]]; then
    warn "$file isn't a keyring gpg can read: leaving it"
    return 0
  fi
  for fpr in $fprs; do
    if [[ " $* " != *" $fpr "* ]]; then
      warn "$file trusts $fpr, which isn't the vendor's, for every repository: leaving it"
      return 0
    fi
  done
  info "$file trusted the vendor's key for every repository; removing it"
  sudo_run rm -f "$file"
}

# add_apt_source NAME CONTENT: write $APT_SOURCES_D/NAME.sources, then turn off every other
# source of its URIs (disable_other_sources).
add_apt_source() {
  local name="$1" dest="$APT_SOURCES_D/$1.sources" uri
  if [[ -f "$dest" ]] && [[ "$(<"$dest")" == "$2" ]]; then
    ok "apt source $name configured"
  else
    printf '%s\n' "$2" | write_root_file "$dest" 0644
    APT_DIRTY=1
  fi
  for uri in $(awk '$1 == "URIs:" { for (i = 2; i <= NF; i++) print $i }' <<<"$2"); do
    disable_other_sources "$dest" "$uri"
  done
}

# disable_other_sources OURS URI: comment out the lines of the other .list files, and turn off
# with "Enabled: no" the stanzas of the other .sources files, that name URI. A vendor's own
# instructions or package may have set the repository up already, under another file and key
# path, and apt refuses one repository with two Signed-By values, failing every apt run. Ours
# names the key the manifest checks, so it is the one kept. A .sources stanza with more URIs
# than this one is turned off whole, as deb822 can't turn off one of them.
disable_other_sources() {
  local ours="$1" uri="${2%/}" f new
  for f in "$APT_SOURCES_D"/*.list "$APT_SOURCES_D"/*.sources; do
    [[ -f $f && $f != "$ours" ]] || continue
    if [[ $f == *.list ]]; then
      new="$(awk -v uri="$uri" -v ours="${ours##*/}" '
        /^[[:space:]]*deb(-src)?[[:space:]]/ {
          line = $0
          gsub(/\[[^]]*\]/, "", line)
          split(line, field)
          u = field[2]
          sub(/\/$/, "", u)
          if (u == uri) { print "# " ours " has this repository: " $0; hit = 1; next }
        }
        { print }
        END { exit !hit }' "$f")" || continue
    else
      new="$(awk -v uri="$uri" '
        function flush(   i, off_now) {
          off_now = found && !off
          for (i = 1; i <= n; i++) if (!(off_now && tolower(stanza[i]) ~ /^enabled:/)) print stanza[i]
          if (off_now) { print "Enabled: no"; hit = 1 }
          n = 0; found = 0; off = 0
        }
        /^[[:space:]]*$/ { flush(); print; next }
        {
          stanza[++n] = $0
          key = tolower($1)
          if (key == "enabled:" && tolower($2) == "no") off = 1
          if (key == "uris:") for (i = 2; i <= NF; i++) { u = $i; sub(/\/$/, "", u); if (u == uri) found = 1 }
        }
        END { flush(); exit !hit }' "$f")" || continue
    fi
    info "$f also has $uri; turning it off there, ${ours##*/} has it"
    printf '%s\n' "$new" | write_root_file "$f" 0644
    APT_DIRTY=1
  done
}

snapper_ready() {
  command -v snapper >/dev/null && [[ -f /etc/snapper/configs/root ]]
}

# snap_create DESCRIPTION: one root snapshot per description (skips repeats).
snap_create() {
  local desc="$1"
  if ! snapper_ready; then
    info "snapper not configured, skipping snapshot \"$desc\""
    return 0
  fi
  # grep without -q reads all input: with pipefail, -q exiting early can kill
  # snapper with SIGPIPE and turn a match into a failure.
  if as_root snapper -c root list --columns description 2>/dev/null | grep -F -- "$desc" >/dev/null; then
    ok "snapshot \"$desc\" already exists"
    return 0
  fi
  sudo_run snapper -c root create --cleanup-algorithm number --description "$desc"
}

user_home() { getent passwd "$1" | cut -d: -f6; }

# PAM modules for the Quickshell lock screen. Quickshell links Nix's libpam,
# which can't load Ubuntu's modules (its loader doesn't search Ubuntu's library
# dirs), so the lock's PAM files load nixpkgs' builds through these links. The
# links and the GC roots live in root-owned dirs, so nothing in $HOME decides
# what code PAM loads.
#   pam_fprintd.so  /etc/pam.d/qs-lock-fingerprint (system/50-hyprland.sh)
#   pam_u2f.so      /etc/pam.d/qs-lock-u2f         (system/70-bitwarden.sh)
PAM_FPRINTD_LINK=/usr/local/lib/security/pam_fprintd.so
PAM_FPRINTD_GCROOT=/nix/var/nix/gcroots/dotfiles-pam-fprintd
PAM_U2F_LINK=/usr/local/lib/security/pam_u2f.so
PAM_U2F_GCROOT=/nix/var/nix/gcroots/dotfiles-pam-u2f

# link_nix_pam_module ATTR MODULE LINK GCROOT: build nixpkgs#ATTR from
# KubaOS's pinned nixpkgs (KUBAOS_DIR: the same nixpkgs Quickshell and its
# libpam come from), pin it with GCROOT and point LINK at its
# lib/security/MODULE. Re-run after every KubaOS update.
link_nix_pam_module() {
  local attr="$1" module="$2" link="$3" gcroot="$4" out so
  if ((DRY_RUN)); then
    run nix build --no-link --print-out-paths --inputs-from "$KUBAOS_DIR" "nixpkgs#$attr"
    sudo_run ln -sfn "<$attr store path>" "$gcroot"
    sudo_run install -d -m 0755 "$(dirname "$link")"
    sudo_run ln -sfn "<$attr store path>/lib/security/$module" "$link"
    return 0
  fi
  out="$(nix build --no-link --print-out-paths --inputs-from "$KUBAOS_DIR" "nixpkgs#$attr")" ||
    die "nix build nixpkgs#$attr failed"
  so="$out/lib/security/$module"
  [[ -f "$so" ]] || die "no $module in $out"
  if [[ "$(readlink "$gcroot" 2>/dev/null)" == "$out" &&
    "$(readlink "$link" 2>/dev/null)" == "$so" ]]; then
    ok "$link -> $so"
    return 0
  fi
  # GC root first, so the store path can't be collected while the PAM link points at it.
  sudo_run ln -sfn "$out" "$gcroot"
  sudo_run install -d -m 0755 "$(dirname "$link")"
  sudo_run ln -sfn "$so" "$link"
}

link_pam_fprintd() { link_nix_pam_module fprintd pam_fprintd.so "$PAM_FPRINTD_LINK" "$PAM_FPRINTD_GCROOT"; }
link_pam_u2f() { link_nix_pam_module pam_u2f pam_u2f.so "$PAM_U2F_LINK" "$PAM_U2F_GCROOT"; }

# The wallpaper sets (flake input kubaos-wallpapers), read-only for every
# user. scripts/dot-theme shows the ones in ~/.config/kubaos/desktop/wallpapers/sets.
WALLPAPERS_LINK=/usr/share/kubaos/wallpapers
WALLPAPERS_GCROOT=/nix/var/nix/gcroots/dotfiles-wallpapers

# link_wallpapers: point WALLPAPERS_LINK at the flake's pinned wallpaper
# input, pinned with WALLPAPERS_GCROOT (the payload build ships every
# dotfiles-* root). From KUBAOS_DIR's lock, so a new set comes with a release.
# The link sits inside the /usr/share/kubaos clone (.gitignore: /wallpapers).
# Re-run after every flake update.
link_wallpapers() {
  local out
  if ((DRY_RUN)); then
    run nix eval --raw "$KUBAOS_DIR#lib.wallpapers"
    sudo_run ln -sfn "<wallpapers store path>" "$WALLPAPERS_GCROOT"
    sudo_run install -d -m 0755 "$(dirname "$WALLPAPERS_LINK")"
    sudo_run ln -sfn "<wallpapers store path>" "$WALLPAPERS_LINK"
    return 0
  fi
  out="$(nix eval --raw "$KUBAOS_DIR#lib.wallpapers")" || die "nix eval .#lib.wallpapers failed"
  [[ -d "$out" ]] || die "no wallpapers at $out"
  if [[ "$(readlink "$WALLPAPERS_GCROOT" 2>/dev/null)" == "$out" &&
    "$(readlink "$WALLPAPERS_LINK" 2>/dev/null)" == "$out" ]]; then
    ok "$WALLPAPERS_LINK -> $out"
    return 0
  fi
  sudo_run ln -sfn "$out" "$WALLPAPERS_GCROOT"
  sudo_run install -d -m 0755 "$(dirname "$WALLPAPERS_LINK")"
  sudo_run ln -sfn "$out" "$WALLPAPERS_LINK"
}

# Packages held with the Hyprland stack (50-hyprland.sh; kubaos update holds the same set): the
# compositor's own packages plus every hypr*/aquamarine library.
HYPR_HOLD_RE='^(hypr|libhypr|libaquamarine|xdg-desktop-portal-hyprland)'

# hypr_installed: installed packages matching HYPR_HOLD_RE.
hypr_installed() {
  dpkg-query -W -f='${db:Status-Status} ${Package}\n' 2>/dev/null |
    awk -v re="$HYPR_HOLD_RE" '$1 == "installed" && $2 ~ re {print $2}'
}

# install_keyboard_writer: what `kubaos keyboard` writes a new default layout
# for the console and the disk unlock with. The root helper that writes
# /etc/default/keyboard, the polkit action pkexec runs it
# under, and the rule that lets an admin at the machine through without a
# password. Ubuntu's localed refuses SetX11Keyboard through a D-Bus policy and
# no longer writes that file (files/keyboard/kubaos-keyboard-write says more).
# 50-hyprland.sh runs it, and a migration on machines installed before it.
install_keyboard_writer() {
  install_root_file "$FILES_DIR/keyboard/kubaos-keyboard-write" /usr/local/libexec/kubaos-keyboard-write 0755
  install_root_file "$FILES_DIR/polkit/org.kubaos.keyboard.policy" /usr/share/polkit-1/actions/org.kubaos.keyboard.policy 0644
  install_root_file "$FILES_DIR/polkit/50-kubaos-keyboard.rules" /etc/polkit-1/rules.d/50-kubaos-keyboard.rules 0644
}

# install_leave_rule: the polkit rule that lets an admin at the machine reboot
# or power off past the apps' blocking locks, which the power menu's Quit
# anyway asks for once the screen is dark and no agent could ask for a
# password. 50-hyprland.sh runs it, and a migration on machines installed
# before it.
install_leave_rule() {
  install_root_file "$FILES_DIR/polkit/50-kubaos-leave.rules" /etc/polkit-1/rules.d/50-kubaos-leave.rules 0644
}

# install_power_helper [--actions]: what the power stops (crates/kubaos-power)
# need as root. The helper that writes their knobs in /sys, the polkit action
# pkexec runs it under and the rule that lets an admin at the machine through
# without a password; systemd-sleep's hook, which has the helper put
# sleep-safe values in place before every suspend; and amdgpu's FreeSync video modes, so the laptop panel
# drops to 60 Hz without a modeset. modprobe.d reaches the driver through the
# initramfs, so while an installed kernel's initramfs lacks the file they
# are all rebuilt; one that failed to build is rebuilt on the next run. With --actions (the first
# install, and the migration), power-profiles-daemon's GPU action goes on, so
# its power-saver profile runs the GPU low for every tool that switches it,
# and its panel action off: that one rewrites the panel's power saving at
# every battery percent, and the stops own that knob. Without it the actions
# stay as the user left them. 30-hardware.sh runs it, and a migration on
# machines installed before it.
install_power_helper() {
  local actions=0 initrd modules
  [[ ${1:-} == --actions || ! -e /usr/local/libexec/kubaos-power-write ]] && actions=1
  install_root_file "$FILES_DIR/power/kubaos-power-write" /usr/local/libexec/kubaos-power-write 0755
  install_root_file "$FILES_DIR/power/kubaos-power-sleep" /usr/lib/systemd/system-sleep/kubaos-power 0755
  install_root_file "$FILES_DIR/polkit/org.kubaos.power.policy" /usr/share/polkit-1/actions/org.kubaos.power.policy 0644
  install_root_file "$FILES_DIR/polkit/50-kubaos-power.rules" /etc/polkit-1/rules.d/50-kubaos-power.rules 0644
  install_root_file "$FILES_DIR/modprobe.d/kubaos-amdgpu.conf" /etc/modprobe.d/kubaos-amdgpu.conf 0644
  if ! in_container && command -v update-initramfs >/dev/null && command -v lsinitramfs >/dev/null; then
    # Only installed kernels: an initramfs left behind by a removed one is
    # never rebuilt, and would ask for a rebuild at every run.
    for modules in /lib/modules/*; do
      initrd="/boot/initrd.img-${modules##*/}"
      [[ -d $modules && -e $initrd ]] || continue
      if ! as_root lsinitramfs "$initrd" 2>/dev/null | grep -q 'kubaos-amdgpu\.conf$'; then
        info "rebuilding the initramfs for amdgpu's FreeSync video modes (takes effect at the next boot)"
        sudo_run update-initramfs -u -k all
        break
      fi
    done
  fi
  if ((actions)) && command -v powerprofilesctl >/dev/null && has_systemd; then
    if powerprofilesctl list-actions 2>/dev/null | grep -q '^Name: amdgpu_dpm$'; then
      sudo_run powerprofilesctl configure-action amdgpu_dpm --enable
    fi
    if powerprofilesctl list-actions 2>/dev/null | grep -q '^Name: amdgpu_panel_power$'; then
      sudo_run powerprofilesctl configure-action amdgpu_panel_power --disable
    fi
  fi
}

# install_proxy_helper: what the Proxy (crates/kubaos-proxy) needs as root.
# The helper that puts the work network's system-wide parts in place (apt's,
# Docker's, Nix's and Chrome's proxy, the company CA, the kill switch), and
# the same script as kubaos-proxy-pin, which pins the proxy and the CA the
# first may put in place; the polkit actions pkexec runs them under, and the
# rule that lets an admin at the machine apply what is pinned without a
# password (pinning always asks for it). 20-base.sh runs it, and a migration
# on machines installed before it.
install_proxy_helper() {
  install_root_file "$FILES_DIR/proxy/kubaos-proxy-write" /usr/local/libexec/kubaos-proxy-write 0755
  install_root_file "$FILES_DIR/proxy/kubaos-proxy-write" /usr/local/libexec/kubaos-proxy-pin 0755
  install_root_file "$FILES_DIR/polkit/org.kubaos.proxy.policy" /usr/share/polkit-1/actions/org.kubaos.proxy.policy 0644
  install_root_file "$FILES_DIR/polkit/50-kubaos-proxy.rules" /etc/polkit-1/rules.d/50-kubaos-proxy.rules 0644
}

# install_apps_policy: the polkit action pkexec runs the Apps catalog's root
# helper under (`kubaos app add|remove`), which asks once a run.
install_apps_policy() {
  install_root_file "$FILES_DIR/polkit/org.kubaos.apps.policy" /usr/share/polkit-1/actions/org.kubaos.apps.policy 0644
}

# install_apps_helper: the Apps catalog's root helper, `kubaos-apps` from
# KUBAOS_DIR's build of the kubaos command (`.#kubaos`, home/curated.nix),
# pinned with APPS_GCROOT and linked where pkexec and sudo run it, so neither
# the user nor their profile can change what runs as root. It runs only the
# typed actions of the root-owned catalog
# (docs/adr/0009-apps-are-journaled-actions.md). 60-nix.sh and relink.sh
# (every update and rollback) run it, each after install_apps_policy, which
# needs no nix.
APPS_LINK=/usr/local/libexec/kubaos-apps
APPS_GCROOT=/nix/var/nix/gcroots/kubaos-apps
install_apps_helper() {
  local out bin
  if ((DRY_RUN)); then
    run nix build --no-link --print-out-paths "$KUBAOS_DIR#kubaos"
    sudo_run ln -sfn "<kubaos store path>" "$APPS_GCROOT"
    sudo_run ln -sfn "<kubaos store path>/bin/kubaos-apps" "$APPS_LINK"
    return 0
  fi
  out="$(nix build --no-link --print-out-paths "$KUBAOS_DIR#kubaos")" || die "nix build .#kubaos failed"
  bin="$out/bin/kubaos-apps"
  [[ -x "$bin" ]] || die "no kubaos-apps in $out"
  if [[ "$(readlink "$APPS_GCROOT" 2>/dev/null)" == "$out" && "$(readlink "$APPS_LINK" 2>/dev/null)" == "$bin" ]]; then
    ok "$APPS_LINK -> $bin"
    return 0
  fi
  # GC root first, so the store path can't be collected while the link points at it.
  sudo_run ln -sfn "$out" "$APPS_GCROOT"
  sudo_run install -d -m 0755 "$(dirname "$APPS_LINK")"
  sudo_run ln -sfn "$bin" "$APPS_LINK"
}

# install_apps_root: the Apps catalog's polkit action, always, and its root
# helper when nix is there to build it. A fresh install gets the action even
# when 60-nix.sh finds no nix: the next update's relink.sh links the helper.
install_apps_root() {
  install_apps_policy
  if ((DRY_RUN)) || command -v nix >/dev/null; then
    install_apps_helper
  else
    warn "nix not found; the Apps catalog's root helper waits for the next update"
  fi
}

# FLOOR_SWAP_PRIORITY: the installer's swap file's priority in /etc/fstab, the
# highest swapon takes, so it fills before every file kubaos-swap adds
# (kubaos_core::swap::FLOOR_PRIORITY, and the line
# kubaos_core::engine::files::fstab writes).
FLOOR_SWAP_PRIORITY=32767

# floor_swap_priority: gives /etc/fstab's /swap/swapfile line
# pri=$FLOOR_SWAP_PRIORITY, in place of any priority it has, after a copy of
# the file to /var/backups/kubaos as kubaos_backup (migrations/lib.sh) makes.
# A line that has it already, or no such line, leaves the file alone. The
# kernel reads the priority when it swaps the file on, so it takes effect at
# the next boot: swapping the floor off and on again here would read all it
# holds back into RAM.
floor_swap_priority() {
  local fstab=/etc/fstab tmp backup
  [[ -f "$fstab" ]] || return 0
  tmp="$(mktemp)"
  awk -v pri="pri=$FLOOR_SWAP_PRIORITY" '
    $1 == "/swap/swapfile" && $3 == "swap" && $4 !~ ("(^|,)" pri "(,|$)") {
      n = split($4, opts, ",")
      keep = ""
      for (i = 1; i <= n; i++) if (opts[i] !~ /^pri=/) keep = keep opts[i] ","
      print $1 "  " $2 "  " $3 "  " keep pri "  " ($5 == "" ? 0 : $5) " " ($6 == "" ? 0 : $6)
      next
    }
    { print }' "$fstab" >"$tmp"
  if cmp -s "$tmp" "$fstab"; then
    ok "$fstab gives /swap/swapfile pri=$FLOOR_SWAP_PRIORITY"
    rm -f "$tmp"
    return 0
  fi
  backup="/var/backups/kubaos/$(date +%Y%m%d-%H%M%S)$fstab"
  sudo_run install -D -m 0644 "$fstab" "$backup"
  write_root_file "$fstab" 0644 <"$tmp"
  rm -f "$tmp"
  info "/swap/swapfile gets priority $FLOOR_SWAP_PRIORITY at the next boot"
}

# install_swap: the swap that grows (system/files/systemd/kubaos-swap.service),
# `kubaos-swap` from KUBAOS_DIR's build of the kubaos command (`.#kubaos`),
# pinned with SWAP_GCROOT and linked where the unit runs it as root, the unit,
# enabled and running, and the floor's priority in /etc/fstab
# (floor_swap_priority). A service running an older build or unit file is
# restarted on the new one; its swap files stay on through the restart.
# 60-nix.sh and relink.sh (every update and rollback) run it.
SWAP_LINK=/usr/local/libexec/kubaos-swap
SWAP_GCROOT=/nix/var/nix/gcroots/kubaos-swap
install_swap() {
  local out bin changed=0
  floor_swap_priority
  same_content "$FILES_DIR/systemd/kubaos-swap.service" /etc/systemd/system/kubaos-swap.service || changed=1
  install_root_file "$FILES_DIR/systemd/kubaos-swap.service" /etc/systemd/system/kubaos-swap.service 0644
  if ((DRY_RUN)); then
    run nix build --no-link --print-out-paths "$KUBAOS_DIR#kubaos"
    sudo_run ln -sfn "<kubaos store path>" "$SWAP_GCROOT"
    sudo_run ln -sfn "<kubaos store path>/bin/kubaos-swap" "$SWAP_LINK"
  else
    out="$(nix build --no-link --print-out-paths "$KUBAOS_DIR#kubaos")" || die "nix build .#kubaos failed"
    bin="$out/bin/kubaos-swap"
    [[ -x "$bin" ]] || die "no kubaos-swap in $out"
    if [[ "$(readlink "$SWAP_GCROOT" 2>/dev/null)" == "$out" && "$(readlink "$SWAP_LINK" 2>/dev/null)" == "$bin" ]]; then
      ok "$SWAP_LINK -> $bin"
    else
      # GC root first, so the store path can't be collected while the link points at it.
      sudo_run ln -sfn "$out" "$SWAP_GCROOT"
      sudo_run install -d -m 0755 "$(dirname "$SWAP_LINK")"
      sudo_run ln -sfn "$bin" "$SWAP_LINK"
      changed=1
    fi
  fi
  if ((changed)) && has_systemd; then
    sudo_run systemctl daemon-reload
  fi
  boot_unit kubaos-swap.service enable
  ((!IMAGE_BUILD)) && has_systemd && ! in_container || return 0
  if ((changed)); then
    sudo_run systemctl restart kubaos-swap.service
  elif ! systemctl is-active --quiet kubaos-swap.service; then
    sudo_run systemctl start kubaos-swap.service
  fi
}

# install_scx: the CPU scheduler the power stops can run (crates/kubaos-power,
# `scheduler = "lavd"` in power.toml). scx_lavd from KUBAOS_DIR's curated set
# (`.#scx-lavd`, home/curated.nix), pinned with SCX_GCROOT and linked where
# kubaos-scx.service runs it as root, and the unit itself. It never enables or
# starts the unit: LAVD is off until the user turns it on, and then the power
# stops' root helper does. A LAVD running on an older build or unit file is
# restarted on the new one. 60-nix.sh and relink.sh (every update and rollback) run it.
SCX_LINK=/usr/local/libexec/kubaos-scx-lavd
SCX_GCROOT=/nix/var/nix/gcroots/dotfiles-scx-lavd
install_scx() {
  local out bin changed=0
  same_content "$FILES_DIR/systemd/kubaos-scx.service" /etc/systemd/system/kubaos-scx.service || changed=1
  install_root_file "$FILES_DIR/systemd/kubaos-scx.service" /etc/systemd/system/kubaos-scx.service 0644
  if ((changed)) && has_systemd; then
    sudo_run systemctl daemon-reload
  fi
  if ((DRY_RUN)); then
    run nix build --no-link --print-out-paths "$KUBAOS_DIR#scx-lavd"
    sudo_run ln -sfn "<scx-lavd store path>" "$SCX_GCROOT"
    sudo_run ln -sfn "<scx-lavd store path>/bin/scx_lavd" "$SCX_LINK"
    return 0
  fi
  out="$(nix build --no-link --print-out-paths "$KUBAOS_DIR#scx-lavd")" || die "nix build .#scx-lavd failed"
  bin="$out/bin/scx_lavd"
  [[ -x "$bin" ]] || die "no scx_lavd in $out"
  if [[ "$(readlink "$SCX_GCROOT" 2>/dev/null)" == "$out" && "$(readlink "$SCX_LINK" 2>/dev/null)" == "$bin" ]]; then
    ok "$SCX_LINK -> $bin"
  else
    # GC root first, so the store path can't be collected while the link points at it.
    sudo_run ln -sfn "$out" "$SCX_GCROOT"
    sudo_run install -d -m 0755 "$(dirname "$SCX_LINK")"
    sudo_run ln -sfn "$bin" "$SCX_LINK"
    changed=1
  fi
  if ((changed)) && has_systemd && systemctl is-active --quiet kubaos-scx.service; then
    # HAZARD: flush the start counter first, as the root helper does. A LAVD
    # that crashed and came back within StartLimitIntervalSec would otherwise
    # hit StartLimitBurst on this restart and be left failed.
    sudo_run systemctl reset-failed kubaos-scx.service
    sudo_run systemctl restart kubaos-scx.service
  fi
}

# install_mac_accents: the Mac-style accents on Left Alt. After Left Alt + e,
# `, u, i or n, keyd sends a dead key on a spare keycode and then the next
# letter (files/keyd/kubaos.conf), the `kubaos:mac-accents` XKB option gives
# those keycodes their symbols in every layout (files/xkb, which libxkbcommon
# reads from /etc/xkb), and a polkit rule lets
# the desktop user start and stop keyd, which `kubaos keyboard accents` does.
# 50-hyprland.sh runs it, and a migration on machines installed before it.
install_mac_accents() {
  local changed=0
  install_root_file "$FILES_DIR/xkb/rules/evdev" /etc/xkb/rules/evdev 0644
  install_root_file "$FILES_DIR/xkb/symbols/kubaos" /etc/xkb/symbols/kubaos 0644
  install_root_file "$FILES_DIR/polkit/50-kubaos-keyd.rules" /etc/polkit-1/rules.d/50-kubaos-keyd.rules 0644
  same_content "$FILES_DIR/keyd/kubaos.conf" /etc/keyd/kubaos.conf || changed=1
  # The config goes in first, so keyd starts with it when the package starts it.
  install_root_file "$FILES_DIR/keyd/kubaos.conf" /etc/keyd/kubaos.conf 0644
  group_install accents
  sctl enable keyd.service
  # try-restart: a keyd the user stopped (accents off) stays stopped.
  if ((changed)) && has_systemd; then
    sudo_run systemctl try-restart keyd.service
  fi
}

# What an older KubaOS's base install put on the system for Google Chrome and
# Bitwarden desktop, which base-apps-setup takes away from a machine without
# the app. On a machine with it, the Apps catalog's app has them as steps
# (apps/google-chrome/, apps/bitwarden/).

# chrome_installed: whether any Chrome build that reads Chrome's managed
# policies, and so the theme's, is installed.
chrome_installed() {
  local build
  for build in google-chrome-stable google-chrome-beta google-chrome-unstable; do
    pkg_installed "$build" && return 0
  done
  return 1
}

# remove_chrome_theme: the theme helper, its units and the policy it wrote,
# unless a Chrome build that reads them is still installed. Chrome's policy
# folder stays, as its package leaves it.
remove_chrome_theme() {
  local f found=0
  if chrome_installed; then
    ok "a Chrome build is installed: its theme follows the wallpaper still"
    return 0
  fi
  for f in /etc/systemd/system/dot-chrome-theme.path /etc/systemd/system/dot-chrome-theme.service; do
    [[ -e $f ]] && found=1
  done
  ((found)) && sctl disable --now dot-chrome-theme.path
  for f in /etc/systemd/system/dot-chrome-theme.path /etc/systemd/system/dot-chrome-theme.service \
    /usr/local/libexec/dot-chrome-theme /etc/opt/chrome/policies/managed/dot-theme.json; do
    [[ ! -e $f ]] || sudo_run rm -f "$f"
  done
  ((found)) && sctl daemon-reload
  return 0
}

# remove_bitwarden_autostart: Bitwarden desktop's system-wide autostart entry.
remove_bitwarden_autostart() {
  [[ ! -e /etc/xdg/autostart/bitwarden.desktop ]] || sudo_run rm -f /etc/xdg/autostart/bitwarden.desktop
}

# boot_unit UNIT enable|disable|mask: whether UNIT starts at boot, when it
# exists. Nothing starts or stops now, so it works offline too (image
# builds, the test container); the change shows at the next boot.
boot_unit() {
  local unit="$1" want="$2" state
  unit_exists "$unit" || return 0
  state="$(systemctl is-enabled "$unit" 2>/dev/null || true)"
  case "$want:$state" in
    enable:enabled | disable:disabled | disable:masked | mask:masked)
      ok "$unit is $state"
      return 0
      ;;
  esac
  sudo_run systemctl "$want" "$unit"
}

# docker_on_demand: Docker starts on its first use, through docker.socket,
# not at boot. docker.service wants network-online.target, so starting it at
# boot puts the wait for the network on the way to the desktop. containerd
# starts with it (docker.service wants it). Containers with a restart policy
# come back on the first `docker` command, not at boot.
docker_on_demand() {
  unit_exists docker.service || return 0
  install_root_file "$FILES_DIR/systemd/docker.service.d/kubaos-stop.conf" \
    /etc/systemd/system/docker.service.d/kubaos-stop.conf 0644
  boot_unit docker.socket enable
  boot_unit docker.service disable
  boot_unit containerd.service disable
  # A Docker running now keeps running; one that isn't answers on the socket
  # from now on, not from the next boot.
  if has_systemd && ! systemctl is-active -q docker.socket; then
    sudo_run systemctl start docker.socket
  fi
}

# install_fast_shutdown_boot: what keeps shutdown and boot short. The system
# and user managers kill a unit 10 s after SIGTERM, not 90 s; Docker starts on
# demand; NetworkManager-wait-online is off, since nothing on a laptop's way
# to the desktop needs the network up; Ubuntu's console palette (setvtrgb) is
# masked, as tty1 shows nothing but Plymouth and Hyprland. 20-base.sh runs
# it, and a migration on machines installed before it.
install_fast_shutdown_boot() {
  local reload=0
  same_content "$FILES_DIR/systemd/system.conf.d/kubaos-timeouts.conf" \
    /etc/systemd/system.conf.d/kubaos-timeouts.conf || reload=1
  install_root_file "$FILES_DIR/systemd/system.conf.d/kubaos-timeouts.conf" \
    /etc/systemd/system.conf.d/kubaos-timeouts.conf 0644
  install_root_file "$FILES_DIR/systemd/user.conf.d/kubaos-timeouts.conf" \
    /etc/systemd/user.conf.d/kubaos-timeouts.conf 0644
  docker_on_demand
  boot_unit NetworkManager-wait-online.service disable
  boot_unit setvtrgb.service mask
  # A daemon-reload rereads system.conf.d too, so the next shutdown is already
  # a short one. User managers read user.conf.d when they start, at login.
  if ((reload)) && has_systemd; then
    sudo_run systemctl daemon-reload
  fi
}

# install_inotify_limits: room for more inotify instances and watches per user
# (system/files/sysctl.d/60-kubaos-inotify.conf), applied at once on a booted
# machine. A container's /proc/sys is read-only, and an image or a build
# without systemd running gets it from systemd-sysctl at boot. 20-base.sh runs
# it, and a migration on machines installed before it.
install_inotify_limits() {
  install_root_file "$FILES_DIR/sysctl.d/60-kubaos-inotify.conf" /etc/sysctl.d/60-kubaos-inotify.conf 0644
  if ((!IMAGE_BUILD)) && has_systemd && ! in_container; then
    sudo_run sysctl -q -p /etc/sysctl.d/60-kubaos-inotify.conf
  fi
}

# install_zswap: compressed swap in RAM in front of the swap file
# (system/files/tmpfiles.d/kubaos-zswap.conf), which systemd-tmpfiles applies
# at every boot, and applied at once on a booted machine. The update goes on
# when the kernel refuses it: the machine swaps as it did, and says so.
# 20-base.sh runs it, and a migration on machines installed before it.
install_zswap() {
  install_root_file "$FILES_DIR/tmpfiles.d/kubaos-zswap.conf" /etc/tmpfiles.d/kubaos-zswap.conf 0644
  if ((!IMAGE_BUILD)) && has_systemd && ! in_container; then
    sudo_run systemd-tmpfiles --create /etc/tmpfiles.d/kubaos-zswap.conf ||
      warn "zswap stays off until the next boot: the kernel refused /etc/tmpfiles.d/kubaos-zswap.conf"
  fi
}

# install_desktop_memory: the desktop's memory reserve, MemoryLow on each
# level from user.slice down to Hyprland's session, the session's services
# and the Command menu (laid out in files/systemd/user.slice.d/kubaos-desktop.conf),
# so a build that fills RAM gives up its own pages before the desktop's. The
# system manager and each logged-in user's reread their units at once.
# systemd-oomd comes with the `memory` group, with its own defaults.
# 20-base.sh runs it, and a migration on machines installed before it.
install_desktop_memory() {
  local file dest user reload=0
  local files=(
    systemd/user.slice.d/kubaos-desktop.conf
    systemd/user-.slice.d/kubaos-desktop.conf
    systemd/session-.scope.d/kubaos-desktop.conf
    systemd/user@.service.d/kubaos-desktop.conf
    systemd/user/session.slice.d/kubaos-desktop.conf
    systemd/user/app.slice.d/kubaos-desktop.conf
    systemd/user/kotodamad.service.d/kubaos-desktop.conf
  )
  for file in "${files[@]}"; do
    case $file in
      systemd/user/*) dest="/etc/systemd/user/${file#systemd/user/}" ;;
      *) dest="/etc/systemd/system/${file#systemd/}" ;;
    esac
    same_content "$FILES_DIR/$file" "$dest" || reload=1
    install_root_file "$FILES_DIR/$file" "$dest" 0644
  done
  ((reload && !IMAGE_BUILD)) && has_systemd && ! in_container || return 0
  sudo_run systemctl daemon-reload
  for user in $(loginctl list-users --no-legend 2>/dev/null | awk '{print $2}'); do
    sudo_run systemctl --user --machine="$user@" daemon-reload ||
      warn "$user's session keeps its memory settings until the next login"
  done
}

# install_arp_per_interface: each interface answers ARP only for its own
# addresses (system/files/sysctl.d/60-kubaos-arp.conf), so a cable and Wi-Fi on
# one network don't take each other's address as a conflict. Applied at once on
# a booted machine, as install_inotify_limits is. 20-base.sh runs it, and a
# migration on machines installed before it.
install_arp_per_interface() {
  install_root_file "$FILES_DIR/sysctl.d/60-kubaos-arp.conf" /etc/sysctl.d/60-kubaos-arp.conf 0644
  if ((!IMAGE_BUILD)) && has_systemd && ! in_container; then
    sudo_run sysctl -q -p /etc/sysctl.d/60-kubaos-arp.conf
  fi
}

# install_connectivity_check: NetworkManager's internet check
# (system/files/NetworkManager/conf.d/50-kubaos-connectivity.conf), which moves
# traffic off a link that is up with no internet behind it. A running
# NetworkManager rereads its configuration files without touching a connection.
# 20-base.sh runs it, and a migration on machines installed before it.
install_connectivity_check() {
  local dest=/etc/NetworkManager/conf.d/50-kubaos-connectivity.conf changed=0
  same_content "$FILES_DIR/NetworkManager/conf.d/50-kubaos-connectivity.conf" "$dest" || changed=1
  install_root_file "$FILES_DIR/NetworkManager/conf.d/50-kubaos-connectivity.conf" "$dest" 0644
  if ((changed && !IMAGE_BUILD)) && has_systemd && ! in_container &&
    systemctl is-active -q NetworkManager.service; then
    sudo_run nmcli general reload conf
  fi
}

# install_network_logging: NetworkManager's detailed log
# (system/files/NetworkManager/conf.d/50-kubaos-logging.conf), so a switch
# between links can be explained from the journal afterwards. NetworkManager
# reads [logging] only when it starts, so a running one gets the same level and
# domains from the file at once, without restarting it and dropping a link.
# 20-base.sh runs it, and a migration on machines installed before it.
install_network_logging() {
  local src="$FILES_DIR/NetworkManager/conf.d/50-kubaos-logging.conf"
  local dest=/etc/NetworkManager/conf.d/50-kubaos-logging.conf level domains
  install_root_file "$src" "$dest" 0644
  ((!IMAGE_BUILD)) && has_systemd && ! in_container &&
    systemctl is-active -q NetworkManager.service || return 0
  level="$(sed -n 's/^level=//p' "$src")"
  domains="$(sed -n 's/^domains=//p' "$src")"
  sudo_run nmcli general logging level "$level" domains "$domains"
}

# file_locked FILE: whether a process holds a lock on FILE, from the kernel's lock table. It is
# read-only and sees flock and fcntl locks alike; unattended-upgrade takes an fcntl one, which
# `flock -n` on the file would not notice.
file_locked() {
  local inode
  [[ -e "$1" ]] || return 1
  inode="$(stat -c %i -- "$1")"
  grep -q ":$inode " /proc/locks
}

# retire_ubuntu_updaters: nothing but `kubaos update` runs apt. unattended-upgrades and the
# apt-daily timers refresh lists and install packages in the background, where they can hold the
# dpkg lock while an update runs, wake the machine and use the network and battery. Their timers
# and unattended-upgrades.service stop now; the units are disabled and masked, so a package
# upgrade can't enable them again; apt's periodic jobs are set to 0.
#
# Stopping unattended-upgrades.service sends SIGTERM to an upgrade that is running, which stops
# it gracefully, and the stop blocks until it has, up to 30 minutes. So the stop is skipped while
# /var/run/unattended-upgrades.lock is held; the disable and mask still apply, and it does not
# start again. apt-daily's services are never stopped: a run in progress finishes.
# 10-strip.sh runs it, and a migration on machines installed before it.
retire_ubuntu_updaters() {
  local unit
  install_root_file "$FILES_DIR/apt/apt.conf.d/99kubaos-no-periodic" \
    /etc/apt/apt.conf.d/99kubaos-no-periodic 0644
  for unit in apt-daily.timer apt-daily-upgrade.timer unattended-upgrades.service; do
    has_systemd && systemctl is-active -q "$unit" || continue
    if [[ "$unit" == unattended-upgrades.service ]] && file_locked /var/run/unattended-upgrades.lock; then
      info "an unattended upgrade is running: $unit is only disabled and masked, not stopped"
    else
      sudo_run systemctl stop "$unit"
    fi
  done
  for unit in apt-daily.timer apt-daily-upgrade.timer unattended-upgrades.service \
    apt-daily.service apt-daily-upgrade.service; do
    boot_unit "$unit" disable
    boot_unit "$unit" mask
  done
}

# retire_packaged_hypridle: hypridle runs only as `kubaos-idle session` starts it from
# `config/hypr/autostart.lua`, after writing its listeners. Ubuntu's hypridle package enables its
# own user unit, hypridle.service, in /etc/systemd/user/graphical-session.target.wants, so every
# Hyprland session (hyprland-session.target binds graphical-session.target) would start a second
# hypridle on the same config, and every lock, screens-off and suspend would fire twice.
#
# The unit is disabled and masked for every user (/etc/systemd/user/hypridle.service ->
# /dev/null): a mask holds across package upgrades, which only re-enable a unit that isn't masked,
# and needs nothing from a user's home. A packaged hypridle running in a session now stops, leaving
# the one kubaos-idle started. 50-hyprland.sh runs it, and a migration on machines installed
# before it.
retire_packaged_hypridle() {
  local state user
  state="$(systemctl --global is-enabled hypridle.service 2>/dev/null || true)"
  if [[ "$state" == masked ]]; then
    ok "hypridle.service is masked for every user"
  else
    [[ "$state" == enabled ]] && sudo_run systemctl --global disable hypridle.service
    sudo_run systemctl --global mask hypridle.service
  fi
  ((!IMAGE_BUILD)) && has_systemd || return 0
  for user in $(loginctl list-users --no-legend 2>/dev/null | awk '{print $2}'); do
    as_root systemctl --user --machine="$user@" is-active -q hypridle.service 2>/dev/null || continue
    sudo_run systemctl --user --machine="$user@" stop hypridle.service ||
      warn "couldn't stop $user's packaged hypridle; it doesn't start again from the next login"
  done
}

# install_shutdown_splash: Plymouth's hand-offs. On the way up the splash quits with its last
# frame kept, for the lock to take over (plymouth-quit.service.d), and a bash or sh login on
# tty1 gives the console back from it (profile.d/kubaos-console.sh). On poweroff and reboot
# Plymouth's units start once the sessions have ended, so Hyprland no longer holds the screen and
# the splash's dark backdrop reaches it (plymouth-shutdown.d); the splash draws nothing else, so
# nothing holds the poweroff for it, and the unit an older release enabled to hold it goes. Both
# explained in their files. 25-boot.sh runs it, and a migration on machines installed before it.
install_shutdown_splash() {
  local unit changed=0 dest
  for unit in poweroff reboot halt kexec; do
    dest="/etc/systemd/system/plymouth-$unit.service.d/kubaos-after-session.conf"
    same_content "$FILES_DIR/systemd/plymouth-shutdown.d/kubaos-after-session.conf" "$dest" || changed=1
    install_root_file "$FILES_DIR/systemd/plymouth-shutdown.d/kubaos-after-session.conf" "$dest" 0644
  done
  dest=/etc/systemd/system/plymouth-quit.service.d/kubaos-retain-splash.conf
  same_content "$FILES_DIR/systemd/plymouth-quit.service.d/kubaos-retain-splash.conf" "$dest" || changed=1
  install_root_file "$FILES_DIR/systemd/plymouth-quit.service.d/kubaos-retain-splash.conf" "$dest" 0644
  install_root_file "$FILES_DIR/profile.d/kubaos-console.sh" /etc/profile.d/kubaos-console.sh 0644
  if [[ -e /etc/systemd/system/kubaos-shutdown-splash.service ]]; then
    boot_unit kubaos-shutdown-splash.service disable
    sudo_run rm -f /etc/systemd/system/kubaos-shutdown-splash.service
    changed=1
  fi
  # The running manager reads unit files and their wants at a reload; without
  # one the next boot or shutdown still runs on the old ones.
  if ((changed)) && has_systemd; then
    sudo_run systemctl daemon-reload
  fi
}

# install_snapshot_titles: the snapshots in GRUB's menu titled by date and what each is
# ("19 Nov, 14:00 · Hourly"), their kernels by version, newest first. grub-btrfs is told to write
# each snapshot's date, type and description, which /usr/lib/kubaos/grub/kubaos-snapshot-titles
# turns into those titles each time kubaos-snapshot-titles.path sees grub-btrfs write its menu.
# Without grub-btrfs's config (not a btrfs root) there is no snapshots' menu, and nothing to do.
# 25-boot.sh runs it, and a migration on machines installed before it; the update-grub after it
# writes the menu again, titled.
install_snapshot_titles() {
  local cfg=/etc/default/grub-btrfs/config changed=0 unit
  local format='GRUB_BTRFS_TITLE_FORMAT=("date" "type" "description")'
  if [[ ! -f $cfg ]]; then
    info "no $cfg (grub-btrfs comes with 20-base.sh); snapshot titles left alone"
    return 0
  fi
  if grep -qxF "$format" "$cfg"; then
    ok "grub-btrfs writes each snapshot's date, type and description"
  else
    sudo_run sed -i -e '/^GRUB_BTRFS_TITLE_FORMAT=/d' -e "\$a $format" "$cfg"
  fi
  install_root_file "$FILES_DIR/grub/kubaos-snapshot-titles" /usr/lib/kubaos/grub/kubaos-snapshot-titles 0755
  for unit in kubaos-snapshot-titles.path kubaos-snapshot-titles.service; do
    same_content "$FILES_DIR/systemd/$unit" "/etc/systemd/system/$unit" || changed=1
    install_root_file "$FILES_DIR/systemd/$unit" "/etc/systemd/system/$unit" 0644
  done
  if ((changed)) && has_systemd; then
    sudo_run systemctl daemon-reload
  fi
  boot_unit kubaos-snapshot-titles.path enable
  if ((!IMAGE_BUILD)) && has_systemd; then
    sudo_run systemctl start kubaos-snapshot-titles.path
  fi
}

PLY_THEME_DIR=/usr/share/plymouth/themes/kubaos
GRUB_THEME_DIR=/boot/grub/themes/kubaos

# install_dir SRC DEST: install_root_file for every file directly in SRC.
install_dir() {
  local f
  for f in "$1"/*; do
    [[ -f "$f" ]] || continue
    install_root_file "$f" "$2/$(basename "$f")" "$(if [[ -x "$f" ]]; then echo 0755; else echo 0644; fi)"
  done
}

# grub_theme_fonts THEME: the fonts THEME (a theme.txt) names, "<family> Regular <size>", one
# `TTF|FAMILY|SIZE|PF2` line each, PF2 the .pf2 file's name without its extension. Dies on a
# family no font in system/files/fonts carries.
grub_theme_fonts() {
  local -a names
  local line family size ttf base
  mapfile -t names < <(grep -oE '"[A-Za-z ]+ Regular [0-9]+"' "$1" | tr -d '"' | sort -u)
  ((${#names[@]})) || die "$1 names no font"
  for line in "${names[@]}"; do
    size="${line##* }"
    family="${line% Regular *}"
    case "$family" in
      Geist) ttf=Geist-Regular.ttf ;;
      "Geist Medium") ttf=Geist-Medium.ttf ;;
      "Geist Mono") ttf=GeistMono-Regular.ttf ;;
      *) die "$1 names the font $line, and no font in $FILES_DIR/fonts is $family" ;;
    esac
    base="${ttf%.ttf}"
    printf '%s|%s|%s|%s\n' "$ttf" "$family" "$size" "${base,,}-$size"
  done
}

# install_boot_theme: the Plymouth theme and the GRUB theme, as install_plymouth_theme and
# install_grub_theme put them. 25-boot.sh runs it, then rebuilds the initramfs and grub.cfg.
install_boot_theme() {
  install_plymouth_theme
  install_grub_theme
}

# install_plymouth_theme: the Plymouth theme (the splash and the disk passphrase prompt) with the
# fonts its label plugin and the initramfs hook use, plymouthd.conf and the hook. The monospace
# font of an older release goes once Geist Mono is in its place: the plymouth hook copies the
# whole theme into every initramfs. The initramfs a machine boots keeps its own copy of the
# theme, so nothing here changes the next boot until the initramfs is rebuilt.
#
# HAZARD: remove JetBrains Mono only after Geist Mono and this hook are installed. The hook an
# older release installed links Plymouth-monospace.ttf to JetBrains Mono whatever the theme has,
# and plymouthd crashes at the passphrase prompt without that font.
install_plymouth_theme() {
  local f
  install_dir "$FILES_DIR/plymouth/kubaos" "$PLY_THEME_DIR"
  for f in Geist-Regular.ttf Geist-OFL.txt GeistMono-Regular.ttf; do
    install_root_file "$FILES_DIR/fonts/$f" "$PLY_THEME_DIR/$f" 0644
  done
  install_root_file "$FILES_DIR/plymouth/conf/plymouthd.conf" /etc/plymouth/plymouthd.conf 0644
  install_root_file "$FILES_DIR/initramfs-tools/hooks/kubaos-plymouth" /etc/initramfs-tools/hooks/kubaos-plymouth 0755
  if [[ -f $PLY_THEME_DIR/GeistMono-Regular.ttf ]] || ((DRY_RUN)); then
    for f in JetBrainsMono-Regular.ttf JetBrainsMono-OFL.txt; do
      if [[ -e $PLY_THEME_DIR/$f ]]; then
        sudo_run rm -f "$PLY_THEME_DIR/$f"
      fi
    done
  fi
}

# grub_screen: "WIDTH HEIGHT", the screen GRUB draws on in device pixels: the built-in panel
# when there is one, else the first connected screen, at its preferred mode, the one GRUB is
# asked for (grub_gfxmode). Nothing with no screen to read: an image build, or a machine with
# no DRM driver yet. KUBAOS_DRM_DIR stands in for /sys/class/drm in the tests.
grub_screen() {
  local drm="${KUBAOS_DRM_DIR:-/sys/class/drm}" status modes mode
  ((IMAGE_BUILD)) && return 0
  for status in "$drm"/card*-eDP-*/status "$drm"/card*-*/status; do
    [[ -r $status && "$(<"$status")" == connected ]] || continue
    modes="${status%/status}/modes"
    [[ -r $modes ]] || continue
    mode="$(head -n 1 "$modes" | sed -n 's/^\([0-9]*\)x\([0-9]*\).*/\1 \2/p')"
    if [[ -n $mode ]]; then
      echo "$mode"
      return 0
    fi
  done
}

# png_width PNG: a PNG's width, from its header.
png_width() {
  local -a b
  read -r -a b < <(od -An -tu1 -j16 -N4 "$1")
  echo $(((b[0] << 24) | (b[1] << 16) | (b[2] << 8) | b[3]))
}

# grub_theme_scale: 2 when the screen (grub_screen) is at least `boot.plymouth_2x_from` device
# pixels tall (the laptop's 2880x1800) and the @2x sign fits across it, where the splash takes
# its @2x pictures too; else 1, and 1 with no screen to read: GRUB draws the 1x theme at the
# middle of any screen. A portrait 1080x1920 is tall enough, but the @2x sign is wider than it.
grub_theme_scale() {
  local from screen width height
  from="$(sed -n 's/^tokens\.boot\.plymouth_2x_from = \([0-9]*\);$/\1/p' "$FILES_DIR/plymouth/kubaos/kubaos.script")"
  [[ -n $from ]] || die "kubaos.script holds no tokens.boot.plymouth_2x_from"
  screen="$(grub_screen)"
  if [[ -z $screen ]]; then
    echo 1
    return 0
  fi
  read -r width height <<<"$screen"
  if ((height >= from && width >= $(png_width "$FILES_DIR/grub/kubaos/sign-base@2x.png"))); then
    echo 2
  else
    echo 1
  fi
}

# grub_gfxmode: GRUB asked for the screen's own mode (grub_screen), else whatever the firmware
# offers, in /etc/default/grub.d/11-kubaos-gfxmode.cfg, read after kubaos.cfg's `auto`. The
# backdrop is drawn for that mode and GRUB stretches it to the mode it draws in, so a firmware
# that starts in another mode would stretch the sign. With no screen to read the file goes and
# `auto` stands, the backdrop flat. update-grub writes it into grub.cfg.
grub_gfxmode() {
  local conf=/etc/default/grub.d/11-kubaos-gfxmode.cfg screen width height
  screen="$(grub_screen)"
  if [[ -z $screen ]]; then
    if [[ -e $conf ]]; then sudo_run rm -f "$conf"; fi
    return 0
  fi
  read -r width height <<<"$screen"
  write_root_file "$conf" 0644 <<CFG
# KubaOS: the screen's own mode, which GRUB's backdrop is drawn for (grub_gfxmode, system/lib.sh).
GRUB_GFXMODE="${width}x${height},auto"
CFG
}

# install_grub_theme: the GRUB theme at the screen's scale (grub_theme_scale), with the .pf2 fonts
# its theme names and the backdrop drawn for the screen. The theme for a scale is theme.txt or
# theme@2x.txt in the repo, and goes in as theme.txt, the file GRUB_THEME names; a new screen of
# another size takes the other at the next install. GRUB reads this directory live, on /boot,
# with the grub.cfg update-grub last wrote, so the fonts are rendered before anything there is
# touched: a font that won't build leaves the installed theme whole. Fonts the theme no longer
# names go, because Ubuntu's 00_header writes a `loadfont` for every .pf2 in the directory into
# grub.cfg and GRUB loads them all on every boot. Until update-grub runs, the grub.cfg in place
# may name a font that went; GRUB reports the missing file, draws the menu in its own `unicode`
# font and boots.
#
# The backdrop, background.png, is the screen's size with the unlit sign at its centre
# (kubaos-grub-pictures): it is all GRUB keeps once an entry is chosen, and the whole frame of a
# boot with the menu hidden (theme.txt.in says why). With no screen to read, or no python3 to
# draw it, it is the repo's flat one, and the menu goes without the sign. The mono font gets
# blank box-drawing glyphs, so the editor draws no border.
install_grub_theme() {
  local specs ttf family size name tmp f screen colour theme=theme.txt suffix=''
  local pictures="$FILES_DIR/grub/kubaos-grub-pictures"
  local -a wanted=()
  if [[ "$(grub_theme_scale)" == 2 ]]; then theme=theme@2x.txt suffix=@2x; fi
  specs="$(grub_theme_fonts "$FILES_DIR/grub/kubaos/$theme")"
  tmp="$(mktemp -d)"
  # A RETURN trap outlives the function that set it, so it clears itself.
  # shellcheck disable=SC2064 # The trap removes this call's directory, expanded now.
  trap "rm -rf '$tmp'; trap - RETURN" RETURN
  # Every font is rendered whole, every run, and installed only when its bytes differ: grub-mkfont
  # is deterministic and takes milliseconds for Latin-1, so a changed flag, size or TTF reaches
  # /boot, and a render cut short never stands in for a font.
  while IFS='|' read -r ttf family size name; do
    wanted+=("$name.pf2")
    if ! command -v grub-mkfont >/dev/null; then
      ((DRY_RUN)) || die "grub-mkfont is missing (grub-common): it renders the GRUB theme's fonts"
      info "would render $GRUB_THEME_DIR/$name.pf2 from $ttf at $size px"
      continue
    fi
    # Fonts: ASCII and Latin-1 only, so GRUB loads them fast on every boot. theme.txt names them
    # "<family> <style> <size>"; -n sets the family, because Geist-Medium.ttf would otherwise
    # also call itself "Geist Regular". grub-mkfont warns about every OpenType feature it
    # doesn't use.
    grub-mkfont -n "$family" -s "$size" -r 0x20-0x7e,0xa0-0xff -o "$tmp/$name.pf2" "$FILES_DIR/fonts/$ttf" \
      2> >(grep -v 'unsupported font feature' >&2 || true)
    if [[ $family == "Geist Mono" ]] && ! "$pictures" blank-box "$tmp/$name.pf2"; then
      warn "$name.pf2 has no blank box-drawing glyphs: GRUB's editor draws its border as missing glyphs"
    fi
  done <<<"$specs"

  screen="$(grub_screen)"
  colour="$(sed -n 's/^desktop-color: "\(#[0-9a-fA-F]\{6\}\)"$/\1/p' "$FILES_DIR/grub/kubaos/$theme")"
  if [[ -n $screen ]]; then
    # shellcheck disable=SC2086 # The screen is "WIDTH HEIGHT", two arguments.
    "$pictures" background $screen "$FILES_DIR/grub/kubaos/sign-base$suffix.png" "$colour" "$tmp/background.png" ||
      warn "GRUB's backdrop stays flat: kubaos-grub-pictures couldn't draw the sign into it"
  fi
  [[ -f $tmp/background.png ]] || cp "$FILES_DIR/grub/kubaos/background.png" "$tmp/background.png"

  for f in "$FILES_DIR/grub/kubaos"/*.png; do
    [[ $(basename "$f") == background.png ]] && continue
    install_root_file "$f" "$GRUB_THEME_DIR/$(basename "$f")" 0644
  done
  install_root_file "$tmp/background.png" "$GRUB_THEME_DIR/background.png" 0644
  install_root_file "$FILES_DIR/grub/kubaos/$theme" "$GRUB_THEME_DIR/theme.txt" 0644
  for f in "$tmp"/*.pf2; do
    [[ -f $f ]] || continue
    install_root_file "$f" "$GRUB_THEME_DIR/$(basename "$f")" 0644
  done
  for f in "$GRUB_THEME_DIR"/*.pf2; do
    if [[ -e $f && " ${wanted[*]} " != *" $(basename "$f") "* ]]; then
      sudo_run rm -f "$f"
    fi
  done
  grub_gfxmode
}

# nix_parallel_builds: the Nix daemon runs as many builds at once as the
# machine has cores (`max-jobs = auto` in /etc/nix/nix.conf), where Nix's
# default is one. A release rebuilds KubaOS's crates, nine small builds that
# one at a time leave most cores idle. `cores` keeps its default, every core
# for each build: the builds that need them (Kōbō's dependencies, the crates
# that compile kubaos-core) are the longest, and the rest finish in seconds.
# On 24 cores, capping it at 8 made a release's crates 11% slower (60 s
# against 54 s) and a Cargo.lock change 10% slower (224 s against 203 s). A
# max-jobs line already in the file is the user's and stays. 60-nix.sh runs
# it, and a migration on machines installed before it.
nix_parallel_builds() {
  local conf=/etc/nix/nix.conf
  if [[ -f $conf ]] && grep -Eq '^[[:space:]]*max-jobs[[:space:]]*=' "$conf"; then
    ok "$conf sets max-jobs already"
    return 0
  fi
  if ((DRY_RUN)); then
    info "would append to $conf: max-jobs = auto"
  else
    sudo_run sh -c 'printf "\n# KubaOS: builds side by side (nix_parallel_builds, system/lib.sh)\nmax-jobs = auto\n" >> /etc/nix/nix.conf'
  fi
  # The daemon reads nix.conf when it starts. Its unit kills only the main
  # process, so builds already running finish.
  if unit_exists nix-daemon.service && has_systemd; then
    sctl restart nix-daemon.service
  fi
}

# nix_conf_has CONF SETTING VALUE: CONF sets SETTING, or its `extra-` form, to
# a list that holds VALUE.
nix_conf_has() {
  local conf="$1" setting="$2" value="$3"
  [[ -f $conf ]] || return 1
  # HAZARD: not `grep -q`. It exits at the first match, and the first grep's
  # SIGPIPE then fails the pipeline under pipefail, as if nothing matched.
  grep -E "^[[:space:]]*(extra-)?${setting}[[:space:]]*=" "$conf" | grep -wF -- "$value" >/dev/null
}

# KubaOS's binary cache on Cachix. CI pushes the curated set's own builds to
# it from every push to main (.github/workflows/cache.yml).
KUBAOS_CACHE_URL="https://kuba-os.cachix.org"
KUBAOS_CACHE_KEY="kuba-os.cachix.org-1:BAhDPs8FW+W0SaOzsx7yS9sZmcb6ZjdLc09hBeKXIE0="

# nix_binary_cache: the Nix daemon downloads KubaOS's packages from its
# binary cache instead of building them (`extra-substituters` and
# `extra-trusted-public-keys` in /etc/nix/nix.conf). A path the cache doesn't
# have, such as a release CI is still building, builds on the machine as
# before. The `extra-` settings add to Nix's own (cache.nixos.org) and to any
# the user set, so the file's other lines stay; each is written only when the
# file doesn't name the cache or key already. The daemon takes substituters
# from this file as they are, so no user needs to be in `trusted-users` (as
# `cachix use` would want): a trusted user is effectively root. 60-nix.sh runs
# it, and a migration on machines installed before it.
nix_binary_cache() {
  local conf=/etc/nix/nix.conf lines=""
  nix_conf_has "$conf" substituters "$KUBAOS_CACHE_URL" ||
    lines+="extra-substituters = $KUBAOS_CACHE_URL\n"
  nix_conf_has "$conf" trusted-public-keys "$KUBAOS_CACHE_KEY" ||
    lines+="extra-trusted-public-keys = $KUBAOS_CACHE_KEY\n"
  if [[ -z $lines ]]; then
    ok "$conf uses $KUBAOS_CACHE_URL already"
    return 0
  fi
  if ((DRY_RUN)); then
    lines="${lines%\\n}"
    info "would append to $conf: ${lines//\\n/; }"
  else
    # shellcheck disable=SC2016 # $1 and $2 are the inner shell's arguments.
    sudo_run sh -c 'printf "\n# KubaOS: its binary cache (nix_binary_cache, system/lib.sh)\n%b" "$1" >>"$2"' \
      sh "$lines" "$conf"
  fi
  # The daemon reads nix.conf when it starts. Its unit kills only the main
  # process, so builds already running finish.
  if unit_exists nix-daemon.service && has_systemd; then
    sctl restart nix-daemon.service
  fi
}

# shellcheck source=system/manifest.sh
source "$SYSTEM_DIR/manifest.sh"

common_usage() {
  cat <<EOF
Common flags:
  -n, --dry-run   print the commands that change the system, run only checks
  -h, --help      this help
EOF
}
