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
if [[ -z ${WAYLAND_DISPLAY-} && -z ${DISPLAY-} && ${XDG_VTNR-0} -eq 1 \
      && ! -e ${XDG_CONFIG_HOME:-$HOME/.config}/hypr/no-autostart ]] \
   && (( $+commands[start-hyprland] )); then
  exec start-hyprland >"${XDG_RUNTIME_DIR:-/tmp}/start-hyprland.log" 2>&1
elif [[ -z ${WAYLAND_DISPLAY-} && -z ${DISPLAY-} && ${XDG_VTNR-0} -eq 1 ]] \
   && (( $+commands[python3] )); then
  # The boot splash quits with its last frame kept for Hyprland to take over
  # (plymouth quit --retain-splash), which leaves tty1 in graphics mode, and a
  # plain shell here would type into a screen that never shows it. KDSETMODE
  # (0x4B3A) to KD_TEXT (0) gives the console back; the shell owns its tty, so
  # it needs no root. Already in text mode, it changes nothing.
  python3 -c 'import fcntl; fcntl.ioctl(0, 0x4B3A, 0)' 2>/dev/null && clear
fi
