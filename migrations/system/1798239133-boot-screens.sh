#!/usr/bin/env bash
# boot-screens: the boot as the Boot mockup draws it, on a machine installed before it. GRUB's
# menu under the unlit sign at the screen's scale, the sign alone kept once an entry is chosen
# and on a boot with the menu hidden, the editor's border gone, its entries and snapshots titled in plain
# words, a quieter kernel line; the splash's sign in the middle of every screen with the
# passphrase field under it at once, its last frame kept for the lock, and nothing but its dark
# backdrop on the way down. The pictures an older theme drew from go. Each theme is installed and
# then what boots from it rebuilt: the Plymouth theme and the initramfs, which carries its own
# copy of the splash for the disk prompt, then the GRUB theme and grub.cfg, which loads the
# theme's fonts by file and carries the new titles and kernel line.
# kubaos update runs it once, as root, after apt and before the home-manager switch,
# under bash -euo pipefail from the new release's checkout (KUBAOS_DIR). Exiting
# non-zero stops the update; it runs again on the next one, so make it safe to rerun.
# shellcheck source=migrations/lib.sh
source "$KUBAOS_DIR/migrations/lib.sh"
# shellcheck source=system/lib.sh
source "$KUBAOS_DIR/system/lib.sh"

# A machine without the theme never ran system/25-boot.sh, and keeps its boot as it is.
[[ -d $PLY_THEME_DIR ]] || exit 0
# GRUB's theme lives on /boot. Without /boot/grub, /boot isn't mounted, and the theme would land on
# the root filesystem, where GRUB can't read it.
[[ -d /boot/grub ]] || die "no /boot/grub: mount /boot and run kubaos update again"

# The pictures the older themes drew from, which nothing reads any more: the splash's field
# was drawn in parts, GRUB's sign was a picture of its own and its text screens had a box.
for f in placeholder bullet bullet-busy caret icon-lock icon-busy field; do
  for suffix in "" @2x; do
    if [[ -e $PLY_THEME_DIR/$f$suffix.png ]]; then
      sudo_run rm -f "$PLY_THEME_DIR/$f$suffix.png"
    fi
  done
done
for f in "$GRUB_THEME_DIR"/logo.png "$GRUB_THEME_DIR"/terminal_box*.png; do
  if [[ -e $f ]]; then
    sudo_run rm -f "$f"
  fi
done

# Also disables and removes kubaos-shutdown-splash.service, which held the poweroff for the
# sign's switch-off: the splash draws none now.
install_shutdown_splash
install_snapshot_titles
# The wrapper is in place only where 25-boot.sh diverted Ubuntu's script; elsewhere 10_linux is
# still Ubuntu's own, and stays.
if [[ $(dpkg-divert --truename /etc/grub.d/10_linux 2>/dev/null) == /usr/lib/kubaos/grub/10_linux.ubuntu ]]; then
  install_root_file "$FILES_DIR/grub/10_linux" /etc/grub.d/10_linux 0755
fi
install_root_file "$FILES_DIR/grub/kubaos.cfg" /etc/default/grub.d/10-kubaos.cfg 0644

# The rebuilds run whatever the installs found: a rebuild that failed on an earlier run stopped
# the update with the files installed, and this run has to finish it. A rebuild that fails
# leaves the machine booting the old file: update-initramfs builds beside the image and moves it
# into place, and grub-mkconfig writes grub.cfg.new and checks it before copying it over grub.cfg.
install_plymouth_theme
if in_container; then
  install_grub_theme
  info "in a container: the initramfs and grub.cfg stay as they are"
  exit 0
fi
if command -v update-initramfs >/dev/null; then
  sudo_run update-initramfs -u -k all
else
  warn "no update-initramfs here; the initramfs keeps the splash it has"
fi
install_grub_theme
if command -v update-grub >/dev/null; then
  sudo_run update-grub
else
  warn "no update-grub here; grub.cfg stays as it is"
fi
