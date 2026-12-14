-- Window and layer rules. https://wiki.hypr.land/Configuring/Window-Rules/
-- Find a window's class/title with: hyprctl clients
--
-- Pattern: rules add tags ("+name"), and one rule per tag applies the
-- effects. Tag-effect rules come last so they see every tag.

local tokens = require("tokens")

local function tag(match, name)
  hl.window_rule({ match = match, tag = "+" .. name })
end

---------------------------------------------------------------------------
-- General
---------------------------------------------------------------------------

-- Apps asking to maximize themselves would break tiling (Hyprland example).
hl.window_rule({ name = "suppress-maximize", match = { class = ".*" }, suppress_event = "maximize" })

-- XWayland drag-and-drop ghosts must not steal focus (Hyprland example).
hl.window_rule({
  name = "fix-xwayland-drags",
  match = { class = "^$", title = "^$", xwayland = true, float = true, fullscreen = false, pin = false },
  no_focus = true,
})

---------------------------------------------------------------------------
-- Terminals (the tag is used by the universal copy/paste binds)
---------------------------------------------------------------------------

tag({ class = "^(com\\.mitchellh\\.ghostty|foot|footclient|org\\.codeberg\\.dnkl\\.foot)$" }, "terminal")
-- Both draw a ~85% opaque background (config/ghostty/config, config/foot/foot.ini);
-- decoration:blur (looks.lua) frosts what shows through. Windows with alpha
-- are blurred by default, so no rule is needed; keep them out of no_blur rules.
-- Ghostty scrolls very fast on touchpads under Hyprland (Omarchy uses 0.2).
hl.window_rule({ match = { class = "^com\\.mitchellh\\.ghostty$" }, scroll_touchpad = 0.3 })

-- Terminals for a quick run, then closed: the Command menu's actions and
-- scripts, `kubaos update` from the bar, btop from the system monitor.
tag({ class = "^dot\\.float$" }, "float-medium")

---------------------------------------------------------------------------
-- Dialogs that should float
---------------------------------------------------------------------------

-- Audio, Bluetooth, network applets.
tag({ class = "^(org\\.pulseaudio\\.pavucontrol|pavucontrol|com\\.saivert\\.pwvucontrol)$" }, "float-medium")
tag({ class = "^(blueman-manager|\\.blueman-manager-wrapped|nm-connection-editor|org\\.gnome\\.Calculator)$" }, "float-medium")

-- File pickers: the GTK portal is all dialogs; others by title.
tag({ class = "^xdg-desktop-portal-gtk$" }, "float-large")
-- Exact titles only: a loose "^Open.*" would also float browser windows
-- whose page title starts with "Open".
tag({ title = "^((Open|Save|Select|Choose) (a )?(File|Files|Folder|Directory|Image)|Save As|File Upload|All Files)$" }, "float-large")

-- Polkit agents and keyring prompts.
tag({ class = "^(hyprpolkitagent|org\\.hyprland\\.hyprpolkitagent|polkit-gnome-authentication-agent-1|org\\.kde\\.polkit-kde-authentication-agent-1|gcr-prompter)$" }, "float-small")

-- Bitwarden desktop: open it, copy a password, close it. A centred window,
-- not half the screen. Once the Apps catalog installs it (amd64 only), it is
-- a startup app (system/files/xdg/autostart/bitwarden.desktop).
hl.window_rule({ match = { class = "^([Bb]itwarden)$" }, float = true, center = true, size = { 1100, 750 } })

-- ripdrag, the drag source yazi opens (user-layer/tools/yazi/keymap.toml): a small
-- window to drag from, not half the screen.
tag({ class = "^(it\\.catboy\\.ripdrag|ripdrag)$" }, "float-small")

-- Sushi, the preview Files opens on Space: a large centred window over the
-- folder, closed again with Space. Files's own Properties and Preferences are
-- libadwaita dialogs inside its window and need no rule.
tag({ class = "^org\\.gnome\\.NautilusPreviewer$" }, "float-large")

-- Generic small dialogs.
tag({ class = "^(zenity|yad|org\\.gnome\\.FileRoller|file-roller)$" }, "float-medium")
tag({ title = "^(.* Properties|File Operation Progress)$" }, "float-small")

---------------------------------------------------------------------------
-- Chrome
---------------------------------------------------------------------------

tag({ class = "^(google-chrome|Google-chrome|chromium|Chromium)$" }, "chromium")
-- Chrome sometimes asks to open new windows floating; keep them tiled.
hl.window_rule({ match = { tag = "chromium" }, tile = true })
-- Picture-in-picture (Chrome and others).
tag({ title = "^(Picture.?in.?[Pp]icture)$" }, "pip")
-- "meet.google.com is sharing your screen" bar: hide it.
hl.window_rule({ match = { title = ".*is sharing (your screen|a window).*" }, workspace = "special:hidden silent" })

---------------------------------------------------------------------------
-- Tag effects (keep last)
---------------------------------------------------------------------------

-- Kōbō, such as first-boot setup (kobo --setup, app id kobo): a centred
-- panel, not half a tiled screen. The newest window has focus.
hl.window_rule({ match = { class = "^kobo$" }, float = true, center = true, size = { "monitor_w*0.8", "monitor_h*0.85" } })
hl.window_rule({ match = { tag = "float-small" }, float = true, center = true })
hl.window_rule({ match = { tag = "float-medium" }, float = true, center = true, size = { "monitor_w*0.45", "monitor_h*0.55" } })
hl.window_rule({ match = { tag = "float-large" }, float = true, center = true, size = { "monitor_w*0.6", "monitor_h*0.7" } })
hl.window_rule({
  match = { tag = "pip" },
  float = true,
  pin = true,
  keep_aspect_ratio = true,
  border_size = 0,
  size = { 640, 360 },
  move = { "monitor_w-window_w-24", "monitor_h-window_h-24" },
})

---------------------------------------------------------------------------
-- Layer rules
---------------------------------------------------------------------------

hl.layer_rule({ match = { namespace = "^launcher$" }, blur = true, animation = "popin 90%" }) -- fuzzel
-- The region screenshot's freeze (hyprpicker) and selection (slurp) come and go at once: the shot
-- is taken the moment slurp's layer closes, over the freeze (scripts/dot-hypr-screenshot), so a
-- fade would put the live screen or slurp's box in it, and the selection starts sooner.
hl.layer_rule({ match = { namespace = "^(hyprpicker|selection)$" }, no_anim = true })

-- Quickshell (config/quickshell). The shell animates its own surfaces, so
-- Hyprland must not animate them too. The bar and the cards are glass, in one
-- layer a screen: blur what shows through them, but not through their soft
-- shadows (`opacity.frame_blur` says why that cut-off).
hl.layer_rule({
  match = { namespace = "^qs-frame$" },
  blur = true,
  ignore_alpha = tokens.opacity.frame_blur,
  no_anim = true,
})
hl.layer_rule({ match = { namespace = "^qs-(wallpaper|exclusion|edge)$" }, no_anim = true })
-- Polkit's prompt dims the whole screen: blur what shows through its dialog's glass, but not the
-- rest of the dim nor the dialog's shadows on it (`opacity.dim_blur`). It fades itself in and out.
hl.layer_rule({
  match = { namespace = "^qs-polkit$" },
  blur = true,
  ignore_alpha = tokens.opacity.dim_blur,
  no_anim = true,
})
-- The Command menu (config/quickshell/modules/menu/Menu.qml), the shell's glass: blur what shows
-- through it, which covers 0.73 at its floor (`opacity.glass_floor`), but not through its shadow
-- round it, 0.54 at its darkest. It animates its own opening and closing.
hl.layer_rule({ match = { namespace = "^kotodama$" }, blur = true, ignore_alpha = 0.6, no_anim = true })
