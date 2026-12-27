# Start Hyprland on tty1 after autologin.
#
# ~/.zprofile sources this from the Nix store (home/shell.nix), AFTER the Nix
# / home-manager environment is set up, so Hyprland and everything it launches
# inherit PATH, XDG_DATA_DIRS etc.
#
# start-hyprland ships in the hyprland package (PPA and Ubuntu archive). It is
# the launcher the Hyprland wiki documents; it watches the compositor and
# brings it back in safe mode after a crash. uwsm is not used: the PPA doesn't
# ship it and the wiki marks it "for advanced users".
#
# Its output (the ASCII logo, the startup log) would flash on tty1 between the
# boot splash and the first frame, so it goes to a file instead:
# $XDG_RUNTIME_DIR/start-hyprland.log. Hyprland keeps its own log in
# $XDG_RUNTIME_DIR/hypr/<instance>/hyprland.log.
#
# Escape hatches:
#   touch ~/.config/hypr/no-autostart   tty1 stays a plain shell, the console
#                                       given back from the splash's last frame
#   Ctrl+Alt+F2                         another tty, log in normally
#
# The boot splash quits with its last frame kept for Hyprland to take over
# (plymouth quit --retain-splash), which leaves tty1 in graphics mode, where
# the kernel draws no text: a shell here would type into a screen that never
# shows it. So whenever tty1 is left without Hyprland, its console comes back
# in text mode (KDSETMODE, 0x4B3A, to KD_TEXT, 0; the shell owns its tty, so
# it needs no root, and in text mode already it changes nothing): with
# no-autostart or no start-hyprland, for the shell that stays; and once
# start-hyprland returns, however Hyprland ended, before the shell logs out.
# start-hyprland isn't exec'd for that, and the log out after it keeps what an
# exec gave: getty starts a fresh autologin, which starts Hyprland again.
_kubaos_console_text() {
  (( $+commands[python3] )) && python3 -c 'import fcntl; fcntl.ioctl(0, 0x4B3A, 0)' 2>/dev/null
}
if [[ -z ${WAYLAND_DISPLAY-} && -z ${DISPLAY-} && ${XDG_VTNR-0} -eq 1 ]]; then
  if [[ ! -e ${XDG_CONFIG_HOME:-$HOME/.config}/hypr/no-autostart ]] \
     && (( $+commands[start-hyprland] )); then
    start-hyprland >"${XDG_RUNTIME_DIR:-/tmp}/start-hyprland.log" 2>&1
    _kubaos_console_text
    exit
  fi
  _kubaos_console_text && clear
fi
unfunction _kubaos_console_text
