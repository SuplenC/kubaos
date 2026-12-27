# shellcheck shell=sh
# KubaOS: installed to /etc/profile.d by install_shutdown_splash (system/lib.sh); bash and sh
# login shells read it.
#
# The boot splash quits with its last frame kept for Hyprland (plymouth-quit.service.d), which
# leaves tty1 in graphics mode, where the kernel draws no text. The autologin user's zsh gives
# the console back itself (hyprland-autostart.zsh); this does it for a login shell on tty1 that
# isn't that zsh, which would otherwise type into a screen that never shows it. KDSETMODE
# (0x4B3A) to KD_TEXT (0); the shell owns its tty, so it needs no root, and in text mode
# already it changes nothing.
if [ "$(tty 2>/dev/null)" = /dev/tty1 ] && [ -z "${WAYLAND_DISPLAY-}" ] && [ -z "${DISPLAY-}" ] \
  && command -v python3 >/dev/null 2>&1; then
  python3 -c 'import fcntl; fcntl.ioctl(0, 0x4B3A, 0)' 2>/dev/null && clear
fi
