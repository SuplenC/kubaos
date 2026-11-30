-- Autostart. Runs once per Hyprland start (not on config reload).

-- Polkit agent. Exactly one agent may register per session, and this toggle
-- must agree with Quickshell's `Settings.polkitAgent`
-- (config/quickshell/settings/Settings.qml):
--   "hyprpolkitagent" (default) start the apt agent. Use while
--                     Settings.polkitAgent is false (its default).
--   "quickshell"      never start hyprpolkitagent; the shell's agent is used.
--                     Switch both together: set Settings.polkitAgent to true
--                     AND this to "quickshell", then restart the session.
--   "auto"            start hyprpolkitagent only if Quickshell is not running
--                     5 s after login. Only makes sense with
--                     Settings.polkitAgent = true.
local POLKIT_AGENT = "hyprpolkitagent"

local function start(cmd)
  hl.exec_cmd(cmd)
end

hl.on("hyprland.start", function()
  -- Hand the session environment (WAYLAND_DISPLAY, HYPRLAND_INSTANCE_SIGNATURE,
  -- the vars from env.lua) to systemd --user and D-Bus activated services,
  -- so portals, keyring and apps started via D-Bus see the right display.
  -- Every exec runs in parallel, so the polkit agent (a systemd --user unit
  -- that needs WAYLAND_DISPLAY) is started in the same command, after this.
  local session_env = "systemctl --user import-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP XDG_SESSION_TYPE XDG_SESSION_DESKTOP "
    .. "HYPRLAND_INSTANCE_SIGNATURE PATH QT_QPA_PLATFORM QT_QPA_PLATFORMTHEME GDK_BACKEND "
    .. "ELECTRON_OZONE_PLATFORM_HINT DISPLAY_MODE XCURSOR_SIZE XCURSOR_THEME HYPRCURSOR_SIZE HYPRCURSOR_THEME; "
    .. "dbus-update-activation-environment --systemd --all; "
    -- Then graphical-session.target (through hyprland-session.target,
    -- home/desktop.nix): xdg-desktop-portal won't start without it.
    .. "systemctl --user start hyprland-session.target"
  -- The startup apps: every XDG autostart entry, in ~/.config/autostart and
  -- /etc/xdg/autostart, is a unit systemd-xdg-autostart-generator writes
  -- (`app-<id>@autostart.service`, PartOf graphical-session.target), wanted by
  -- xdg-desktop-autostart.target. That target refuses a start of its own, so
  -- kubaos-startup-apps.target (home/desktop.nix), which wants it, is what
  -- starts them, once the session's environment is in systemd. Hyprland reads
  -- no autostart entries itself. While KubaOS first-boot setup is pending (its user unit is
  -- installed and its marker isn't there yet), setup has the screen to itself
  -- and starts the target when it closes (crates/kubaos-kobo/src/setup).
  local startup_apps = '[ -e /usr/lib/systemd/user/kubaos-setup.service ] && '
    .. '[ ! -e "${XDG_STATE_HOME:-$HOME/.local/state}/kubaos/setup-done" ] || '
    .. "systemctl --user --no-block start kubaos-startup-apps.target"
  if POLKIT_AGENT == "hyprpolkitagent" then
    start(session_env .. "; systemctl --user start hyprpolkitagent; " .. startup_apps)
  else
    start(session_env .. "; " .. startup_apps)
  end

  -- keyd starts with the machine for the Mac-style accents on Left Alt;
  -- this stops it again when the user turned them off
  -- (~/.config/kubaos/desktop/keyboard/keyboard.toml).
  start("kubaos keyboard accents apply")

  -- Secrets (Chrome passwords, git credentials via libsecret).
  start("gnome-keyring-daemon --start --components=secrets")

  -- Regenerate colors from the current wallpaper (or copy the default
  -- palette on first boot); a few ms no-op when nothing changed since the
  -- last run. Runs in parallel with the shell: Quickshell watches
  -- colors.json and repaints when it lands.
  start("dot-theme apply")

  -- Desktop shell (bar, Command menu, notifications, OSD, lock, wallpaper),
  -- under `dot-session shell`, which starts it again when it dies. Without
  -- Nix's scripts, a plain `qs`.
  start("command -v dot-session >/dev/null && exec dot-session shell || exec qs")

  -- Idle: lock 5 min, screens off 10 min, suspend 30 min on battery, or the
  -- user's idle settings. `kubaos-idle session` writes hypridle's listeners
  -- from them, holds the lid when its setting isn't logind's, then becomes
  -- hypridle. Without kubaos-idle, plain hypridle, on the last listeners
  -- written. It is the session's only hypridle: `system/50-hyprland.sh`
  -- masks the packaged hypridle.service, which would start another.
  start("command -v kubaos-idle >/dev/null && exec kubaos-idle session || exec hypridle")

  -- Runs `dot-hypr-lid sync` at login and on every monitor hotplug, so the
  -- laptop panel stays right when a monitor comes or goes with the lid closed.
  start("dot-hypr-workspaces")

  if POLKIT_AGENT == "auto" then
    -- pgrep -x matches the process name; the Nix wrapper shows up as
    -- ".quickshell-wra" (names are cut at 15 chars).
    start("sleep 5; pgrep -x qs >/dev/null || pgrep -x quickshell >/dev/null"
      .. " || pgrep -x .quickshell-wra >/dev/null || systemctl --user start hyprpolkitagent")
  end
end)

-- Every way out KubaOS offers (`dot-session leave`, the fallback exit bind in
-- fallback.lua) has already stopped graphical-session.target, while Hyprland
-- still answered the portals and the polkit agent. This catches the rest (a
-- SIGTERM, a crash), so the next session starts the target afresh.
-- HAZARD: keep --no-block. Hyprland's main loop stops here until the command
-- returns, and a stop that waits for its Wayland clients would wait on it.
hl.on("hyprland.shutdown", function()
  os.execute("systemctl --user --no-block stop graphical-session.target")
end)
