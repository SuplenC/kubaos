# Quickshell desktop shell

KubaOS's desktop shell: my own, for Hyprland, written in QML on [Quickshell](https://quickshell.org) **v0.3.2**, the version pinned in `flake.lock`.

## Design

Tokyo at night. Nothing is drawn round the screen: the bar lies along its top on the shell's glass, and every panel is a card of that glass floating under the bar item that opened it, which lights up along its lower edge while the card is open. The power menu and the OSD stand above the middle of the bottom edge. The colors come from the wallpaper (matugen, `scheme-fidelity`), which keeps the photo's own neon hue in the accents: amber and cyan on the Shinjuku street, violet and gold at purple hour.

- **Look:** `docs/DESIGN.md`. The bar, the panels, the control center, the notifications, the popups, the Command menu, the lock screen, the OSD, the power menu and the polkit prompt are built from `KubaOS.Components` and its tokens alone (`import KubaOS.Components as K`); `just design-check` holds them to it.
- **Type:** the type styles of `docs/DESIGN.md`: Geist for the interface, Geist Mono for numbers that tick (Geist's figures are proportional, so a ticking Geist number would jitter), M PLUS 1 Accents for the few Japanese accents: the weekday kanji next to the bar clock, 曜日 in the control center, and 東京 on the lock screen; the whole M PLUS 1 for an app's kana or kanji initial. Icons are KubaOS Symbols, drawn outlines.
- **Motion:** the duration and curve tokens. A panel arrives over `long` (500 ms) on emphasized decelerate and leaves over `medium` (300 ms) on emphasized accelerate. A panel fades in as it settles 8 px down into place, its content riding with it. On a switch the workspace left turns off over `short` and the one arrived at lights `duration.swap_lag` later, a dash widening over `medium`; while the bar doesn't know which workspace its screen shows (a screen just plugged in), none is lit. The workspaces change shape in a glide, never a jump: with the pointer on them a group with room ends in a faint `+`, where next creates a new workspace (a click does the same), and a borrowed group says its name; a new workspace grows in, one that goes away shrinks out, and what follows glides with them. A workspace pressed and moved lifts onto a disc and is carried along the bar, the cells between sliding over, and lands with its windows where it is let go; Esc, or letting go off the bar, takes it home. A right click opens its menu, and a borrowed group's name is typed over in place; while any of these is going on the workspaces are a modal panel, `workspaces`, so the keyboard comes to them. The Command menu moves on the design tokens, one step quicker than a panel (docs/DESIGN.md, "Motion"): the window arrives over `short` and leaves over `micro`, a View slides in over `medium`, and the highlight glides between rows over `short`. What a keystroke changes shows at once, never animated, so typing never waits on a frame.
- **Placement:**

  | Panel | Position |
  |---|---|
  | Command menu (Kotodama) | Its own window on the focused screen, centred, with two fifths of the free height above it. Its width and rows follow the screen; on screens at least 1472 logical pixels wide it has a detail pane |
  | Control center | Under the status pill, from the bar to the screen's foot |
  | Notifications panel | Under the bell, the control center's twin: one takes the card over from the other |
  | System monitor | Under its pill, a twin of the two above; one of the three |
  | Counters | Under their pill |
  | Power menu | Above the middle of the bottom edge |
  | Wallpaper picker | The whole screen, the bar away |
  | OSD | Small card above the middle of the bottom edge |
  | Notification popups and the bell's peek | Under the bell, clamped from the screen's edges; the peek is a card of its own under the bell. While a card is open where the popups stand, they stand beside it toward the middle, and wait, their time held, while there is no room beside it. Opening the notifications panel takes them |
  | Clock popup | Under the bar's clock |

- **Density:** sized for Full HD at scale 1 (the laptop runs at 1.5, see `config/hypr/monitors.lua`): a 40 px bar (`size.bar`) with its items in a row 28 tall (`size.bar_row`), 14 px body text.
- **Panels over windows:** only the bar reserves space, its lower edge (`Exclusions.qml`). Panels, notifications and the OSD reserve nothing: they float over the tiled windows, so nothing resizes or reflows when one opens. No panel dims the desktop. Screenshots: `docs/screenshots/v3/`.
- **The bar's layouts:** `barLayout` in the user layer's `settings.json`: `bar`, a band flush with the screen's edges; `floating`, one strip 4 px from them; `islands`, a strip for each group (`docs/design/components/bar.md`, "Layouts"). `workspaceMarks` there picks how the workspaces are marked, and `workspaceOnlyCurrent` shows only the current one's number. On a narrow screen the bar gives its parts up in one order (`bar.md`, "How it narrows"). It slides up off the screen while the wallpaper picker is open and over a full-screen window, where the pointer on the top edge brings it back.
- **Glass:** the bar and the cards are `K.Glass`. Hyprland blurs what shows through the glass and nothing else: the `qs-frame` layer rule's `ignore_alpha` is `opacity.frame_blur` (0.70), above the glass's shadows and under its floor, and `qs-polkit`'s, which dims the screen under its dialog, is `opacity.dim_blur` (0.88), between the same two on the dim.

The design was studied from [Caelestia](https://github.com/caelestia-dots/shell)'s source and README: its structure, Material 3 roles and motion tokens. No code comes from it (Caelestia is GPL-3.0); everything here was written from scratch.

Screenshots: `just shots` (see `docs/TESTING.md`).

## Run and reload

```sh
qs                      # starts ~/.config/quickshell (config/quickshell, from the store)
qs log                  # follow the log of the running instance
qs ipc show             # list IPC targets
```

Quickshell hot-reloads on save. `~/.config/quickshell` is a read-only copy (`home-manager switch` updates it and restarts the shell, `scripts/dot-session`), so to hack on the shell run a clone of KubaOS instead (docs/USING.md, "Hacking on KubaOS"): `qs kill; qs -p ~/Projects/kubaos/config/quickshell`. Lock state, do-not-disturb and notifications survive a reload.

## IPC (bound in Hyprland)

| Call | Effect |
|---|---|
| `qs ipc call session lock` | Lock screen |
| `qs ipc call session locked` | `true` while locked |
| `qs ipc call overview toggle` / `open` / `close` | The Overview on every screen (SUPER+W) |
| `qs ipc call powermenu toggle` | Lock / suspend / log out / restart / shut down |
| `qs ipc call wallpaper toggle` | Wallpaper picker |
| `qs ipc call wallpaper view <picture\|desktop\|lock>` | Wallpaper picker on that view |
| `qs ipc call wallpaper animate <always\|ac\|never>` | Wallpaper motion, remembered across restarts |
| `qs ipc call wallpaper status` | What's shown, which screens play a video (JSON) |
| `qs ipc call notifications toggle` | The notifications panel (SUPER+N) |
| `qs ipc call notifications toggleDnd` / `dnd on\|off` | Do not disturb on/off |
| `qs ipc call notifications clear` | Dismiss all notifications |
| `qs ipc call controlcenter toggle` | Wi-Fi, Bluetooth, the output, power profile |
| `qs ipc call audio toggle` | The Audio panel under the mute pill (SUPER+CTRL+A) |
| `qs ipc call controlcenter bluetooth` | The control center on its Bluetooth tab, searching for devices |
| `qs ipc call controlcenter keyboard` | The control center on its Keyboard tab |
| `qs ipc call recorder toggle` / `stop` | Record the focused monitor / stop any recording or replay (`dot-hypr-record`) |
| `qs ipc call clock toggle` / `weather` | The clock card under the bar's clock / on home's weather |
| `qs ipc call clock search <text>` | The clock card with the day a date search lands on picked |
| `qs ipc call clock timer <duration>` / `alarm <time>` / `stopwatch` | Start a timer, set an alarm, start or stop the stopwatch |
| `qs ipc call clock status` | The engine, timer, stopwatch, alarms and whether the card is open (JSON) |
| `qs ipc call sysmon toggle` / `open` | The system monitor's panel, out of the right edge |
| `qs ipc call sysmon process <pid>` | The panel on a process's details, with End and Kill |
| `qs ipc call sysmon pill <on\|off\|toggle>` | The bar's monitor pill, remembered in `sysmon.toml` |
| `qs ipc call sysmon act <action>` | What an alert's button runs: `open`, `process:<pid>`, `files:<mount>`, `power-saver` |
| `qs ipc call sysmon status` | The engine, its sampling mode, the pill's settings, whether a sample came, whether the panel is open (JSON) |

All handlers live in `IpcHandlers.qml`. `docs/CONTRACTS.md` is the source of truth.

## File map

```
shell.qml               entry point: per screen a Wallpaper and a Frame; Lock, polkit, IPC once
IpcHandlers.qml         qs ipc targets
theme/Theme.qml         colors.json fed to the design tokens, and where the theme's state lives
settings/Settings.qml   user knobs: wallpaper folders, wallpaper motion, lock loop, the bar's layout, the workspaces' marks, security key, fingerprint, polkit
services/               singletons, no UI
  Audio                 PipeWire's defaults, levels and streams, the devices and the one default
                        device with each side's own (`dot-audio devices`, kept in ShellState),
                        the headset's mode and codec, the switches, the mic's live level (audio.js)
  Brightness            /sys/class/backlight (watched) + brightnessctl
  Battery               UPower battery
  Power                 the power stops, from kubaos-power's file (power-profiles-daemon's profile without it)
  Net, Bt               NetworkManager and BlueZ via Quickshell.Networking / .Bluetooth, pairing through kubaos-bluetooth
  Notifs                notification server, popups (popups.js), history, unread, DND (dnd.js)
  Wallpapers            current wallpaper, picker preview, folder listing (stills, videos, posters), `dot-theme set`
  Motion                when moving wallpapers may decode: always / on AC / never (persisted), lock, idle, fullscreen
  Hypr                  focused screen, each screen's block of workspaces, workspace switching, the bar's workspace actions
  Panels                which panel is open, on which screen, and whether it opened by itself
                        (`quiet`: it leaves the keyboard where it was)
  MenuRequests          `kotodama toggle` / `open` an embedded KotodamaSearch got, handed on to the Command menu
  Session               lock state (kept across a shell restart in $XDG_RUNTIME_DIR/kubaos-session-lock),
                        suspend/logout/reboot/poweroff, the uptime (/proc/uptime) the power menu shows,
                        and the lock taken from the power menu's look (`lockFrom`)
  Inhibitors            the apps holding a logind lock that blocks a shut down (`busctl` ListInhibitors,
                        read as the power menu opens; inhibitors.js)
  Recorder              screen recording state ($XDG_RUNTIME_DIR/dot-record.json, watched), dot-hypr-record calls
  Idle                  Keep awake and the scheduled action ($XDG_RUNTIME_DIR/kubaos-keep-awake.json,
                        kubaos-scheduled.json, watched), kubaos-idle calls
  Counters              the counters ($XDG_RUNTIME_DIR/kubaos-counters.json, watched), kubaos-counters
                        calls: every change, what a rule reads as, a counter's history
  Time                  the clock engine (`kubaos-clock serve`, line JSON), clock.toml and
                        time-keeping.json (watched), the timers, alarms, stopwatch and countdowns
                        it keeps, what rings and its sound, the clock's tick (each second only
                        while something that counts shows: `watch`)
  Stills                the desktop's windows as a set of stills, taken as the session locks, held
                        until its last owner lets it go: each screen's windows, their Wayland
                        handles and places (stills.js); and a set of the whole desk, every
                        workspace's windows, for the Overview
  Sysmon                the system monitor's stream (`kubaos-sysmon serve`, line JSON, paced by
                        the panel and the lock), the graphs' last minute, sysmon.toml (watched),
                        alerts as notifications, the readings' colour steps (sysmon.js)
components/             blocks composed from KubaOS.Components
  PowerSlider           the power stops on a K.Slider
  WallpaperView         a still, or a video looping over its poster (desktop, lock screen, picker)
  WindowStill           one window's still, a frozen capture of it cut to a corner
  WindowStills          a screen's set of window stills, one frozen capture of each on the glass
modules/
  frame/                Frame (one layer per screen: the bar, every panel, input mask),
                        Exclusions (the bar's exclusive zone, an empty window),
                        TopEdge (the pointer's way to the bar over a full-screen window)
  bar/                  Bar, fit.js (what it gives up as it narrows), Workspaces, ActiveWindow, Clock, Status,
                        Bell; Group and Rule (its groups and the hairline between two); BarItem, QuietItem
                        (one that folds into the ⋯, MoreItem): Tray, TimeKeepingPill, CountersPill,
                        IdleIndicator, KeyboardLayout, PreviewIndicator, ProxyIndicator, UpdateIndicator;
                        SysmonPill and its compact SysmonRings, RecordingIndicator; MutePill on MuteView,
                        NowPlaying on PlayingView (with its players menu), each circle a PillCircle
  menu/                 Menu: the Command menu on KotodamaSearch, the library's ListDetail filled:
                        its keys, its Results and Views, its motion. ResultRow, ActionPanel (a
                        K.Popover holding a K.Menu), FormView, DetailView, IntroCard, Label (the
                        rows' text that changes with every key), words.js (glyphs, kinds,
                        shortcuts), Probe (test-only timing and state lines)
  controlcenter/        ControlCenter, QuickToggles (K.Tile), CaptureRow, Sliders, Wi-Fi/Bluetooth lists in a K.ScrollingList, OutputList in a Well,
                        KeyboardList + KeyboardAddView (its search, a KotodamaSearch in the layouts app),
                        ScanPulse (when a radio's tab scans for what is in range)
  audio/                AudioPanel (the mute pill's Sheet, on the services): AudioView (what it holds,
                        from what it is given, on the library's `PanelPage`), AppRow (an app's device and
                        level), panel.js (the subtitle, the pickers, the balance)
  notifications/        NotificationPanel (on the library's `PanelPage`), Toasts (the popups, on the library's `PopupStack`, under the bell or beside an open card), NotificationPopup (one app's popups on the library's `NotificationPopup`, its actions run), Peek (the bell's peek), NotificationCard (a notification on the library's `NotificationCard`, its actions run and its time out hiding it; one app's several are the library's `NotificationGroup`), feed.js (the popups' groups, New and Earlier, the peek, a card's buttons, its words and its time), ToastProbe (tests)
  counters/             CountersSheet (the counters' pill's sheet, from the bar's corner): CounterRow,
                        CounterMenu (a row's menu, Auto reset in its place), HistoryPage,
                        counters.js (checks, the menu's entries, the history's rows)
  timekeeping/          TimeKeepingSheet (the time-keeping pill's sheet, from the bar's corner, on
                        the services): TimeKeepingBody (what it holds, from what it is given, which
                        the specimen draws), RingBlock (what rings, its actions; the lock may hold it
                        too), ThingRow, LapsBlock, ThingMenu (a row's menu), keeping.js (the pill's
                        parts, the groups, every line's words)
  osd/                  volume / brightness OSD
  lock/                 Lock (WlSessionLock, the stills taken as it locks), LockSurface (the
                        template with the windows' stills and what rings), Auth (PAM)
  overview/             Overview (the world, once for every screen: the desk read from Hyprland,
                        what is carried, the delete slot, the keys), OverviewSurface (a screen's
                        part, in its frame), OverviewSpace (a miniature), OverviewWindow (a
                        window's frozen picture), Glider (a part's glide to its new place),
                        overview.js (the layout and the carrying's rules)
  powermenu/            PowerMenu (the card: the line, its facts and the tiles, its keys and holds,
                        what runs each action), PowerTile (one action: symbol, name, tooltip, held
                        fill), PowerRoom (the desktop behind it: the Lock template over the window
                        stills, the lights, each look and the room going dark), PowerSplash (the
                        black and the boot splash's sign going out), PowerBlocker (the apps that
                        won't quit, Show and Quit anyway), room.js (the moves as data), facts.js
                        (what the card says, from what the system knows)
  clock/                ClockPopup (the bar clock's card, on the services), ClockCard (its clock and
                        weather views, from words.js), words.js (the words both views say)
  sysmon/               SysmonPanel (the monitor pill's side panel, on K.PanelPage), Readings,
                        Section (a reading's card), Line, Processes and ProcessDetails (the
                        busiest in a K.Table, a row's details, End and Kill), panel.js (its
                        subtitle and rows)
  wallpaper/            Wallpaper (background, crossfade, preview), WallpaperPicker (the
                        gallery), GalleryArt (a frame: the Lock template, scaled, and its
                        placard), GalleryLamp (a picture's neon lamp and its light), GalleryBar
                        (the bar along the foot), gallery.js (keys, steps, words, colours)
  polkit/               Polkit agent + dialog (off by default)
```

### How the frame works

`modules/frame/Frame.qml` is one transparent full-screen layer (`qs-frame`, layer Top) per screen. Its input mask only covers the bar's pieces of glass and the notification popups, so clicks elsewhere reach the windows. While a panel is open, the mask covers the whole screen, keyboard focus is exclusive, and a click outside closes the panel. Everything in it lies on one `K.Desk`: the cards' glass at the back, the bar over it, the edge lights on the bar, then what the cards hold. The bar's exclusive zone comes from an empty window (`Exclusions.qml`, `qs-exclusion`), so the frame window never has to move, and no window does when the bar slides away (`reveal` 1 -> 0). On a full-screen workspace the bar is away; it comes back for an open panel, or when the pointer touches the top edge (`TopEdge.qml`, `qs-edge`), the layer switching to Overlay until it has gone again.

### Performance

- Images decode at their displayed size in device pixels: `sourceSize` × `devicePixelRatio`, and half resolution for the blurred lock background.
- Nothing runs per-frame JavaScript.

In the headless test the GUI thread spent 0 ms (median) per frame on polish, animations and sync. All frame time was software rasterization, see `docs/TESTING.md`.

Imports use Quickshell's module paths: `import qs.services`, `import qs.components`, and so on.

## Keyboard

Every panel works without a mouse. Esc closes it.

- Command menu (SUPER + Space, `kotodama toggle`): type to search apps, projects, scripts and windows, Up/Down to move, Enter to run. A sum typed is answered in the list; Enter copies the answer. SUPER + F1 opens it on the Shortcuts View. Ctrl+K opens the selected row's Actions, Tab enters an app, Esc steps back (the Action panel, a View, the query, then closed), Backspace with nothing typed leaves an app. Wide screens show the selected row in a detail pane: its Actions with their keys, and its hints. `"menuMotion": "fades"` in `~/.config/kubaos/desktop/quickshell/settings.json` turns its motion down to fades. Its config is `config/kotodama/kubaos.toml`, with your changes in `~/.config/kubaos/menu/kotodama/user.toml`.
- Control center: Tab/Shift+Tab move between controls, Enter/Space toggle a tile, h/l or arrows move sliders and tabs, 1-4 jump to a tab, j/k move in lists.
- Notifications panel: ↑↓ (j/k) move, through an opened group's cards too, Enter or Space unfolds a cut-off card to its whole text (or opens a group), Shift+Enter runs its main action, → (l) opens a group and ← (h) closes it, Delete dismisses a card (a closed group's whole), D turns Do not disturb on or off, Esc folds an unfolded card, then closes an opened group, then the panel.
- Clock popup (click the bar's clock): type a date or date maths to search, Enter copies the answer, Ctrl+Enter copies it as ISO. With nothing typed, Left/Right or the wheel change month and T goes to today; clicking the month name opens the year view. Esc leaves the settings page or the year view, then closes.
- System monitor (click the bar's monitor pill, right-click it to hide it): click a process for its details, then End or Kill and confirm; the info button in the bottom right corner shows uptime, the kernel and the load. Esc closes.
- Power menu: ← → or Tab along the tiles, Enter or Space; L and S lock and suspend at once, O, R and D log out, restart and shut down held. With apps that won't quit, Tab and the arrows go round Show and Quit anyway (held), Esc back to the tiles. Once the room has gone dark, any key or a press brings the desktop back.
- Wallpaper picker: ← → (h/l) along the wall, ↑ ↓ (k/j) a floor up or down, 1 2 3 the Picture, Desktop and Lock views, F or Space steps the picture in front out to the full screen and back, W wakes the lock or lets it rest, D turns its depth on or off, Enter applies, Esc cancels (closing the shortcuts first), ? shows every key.
- Lock screen: type the password and press Enter. Esc clears the field.
- Polkit prompt: type the password and press Enter. Tab reaches Cancel and Authenticate; Esc cancels.

## Theme

The values come from the design tokens (`design/tokens.toml`, `docs/DESIGN.md`) through `KubaOS.Components`, the QML component library in `qml/KubaOS/Components`: its generated `Tokens` singleton holds every colour role, length, type style and duration. Every surface of the shell reads them directly (`import KubaOS.Components as K`); new code takes `Tokens` and the library's components too.

`Theme.qml` watches `~/.local/state/theme/colors.json` (written by `dot-theme`/matugen) and hands it to `Tokens.matugen`, so the roles follow the wallpaper live; colors crossfade where components animate them. If the file is missing, the roles fall back to the tokens' own palette (`[color.dark]` and `[color.light]`, matugen's output for the default wallpaper). Color roles are read as `K.Tokens.color.<role>` (`K.Tokens.color.primary`, `K.Tokens.color.on_surface`, ...).

`KubaOS.Components` reaches Quickshell as a QML module (`qml/package.nix`, added to Quickshell's `withModules` in `home/curated.nix`), so the shell uses the library of the release its home was built from. `QML_IMPORT_PATH` can't put a clone's `qml/` in front of it: Quickshell's Nix wrapper puts its own modules ahead of any import path you set. To try changes to the library in the shell, switch your home onto the clone (`docs/USING.md`, "Hacking on KubaOS"), which builds the library from it, then run the clone's shell with `qs -p` as above; repeat the switch after each change to the library. `nix run .#checks.x86_64-linux.qml-specimen -- shots DIR` draws the clone's components page without touching the shell, and `just design-parity` holds it to iced's. `Tokens.qml` and `Symbols.qml` come from `design/tokens.toml` in the same build; the repo doesn't keep them, and `just tokens` writes them into a checkout for an editor.

## Adding a module

1. Create `modules/<name>/<Name>.qml`. For a bar item, start from `BarItem`, or from `QuietItem` for one that folds into the ⋯. For a panel, start from `K.Sheet`, given the screen's `desk` and the bar item it opens under (`under`), or `edge: "bottom"` for the middle of the bottom edge. Set `contentWidth`/`contentHeight` from your content's implicit size. Use only `KubaOS.Components` and its `Tokens` for sizes, colours and motion (`docs/DESIGN.md`).
2. Put data and side effects in a singleton under `services/` (`pragma Singleton` + `Singleton {}`), so UI files only bind to it.
3. Add it to `modules/frame/Frame.qml`, with `desk: desk` and `shown: root.panel === "<name>"`, and to its `panels`. Or add it to one of `Bar.qml`'s groups, and to what `Fit.fit` is given there.
4. If Hyprland should open it, add an `IpcHandler` to `IpcHandlers.qml` that calls `Panels.toggle("<name>")`, and add the row to `docs/CONTRACTS.md`.

## PAM and polkit

The lock screen runs PAM conversations in parallel, and any one unlocks:

- `/etc/pam.d/qs-lock`: password
- `/etc/pam.d/qs-lock-u2f`: FIDO2 security key (`Settings.u2f`, on). Runs only when `/etc/u2f_mappings` has a key for you (`dot-u2f-enroll`), restarts every 4 s so a key plugged in later works, and shows "Or use your security key", then "Touch your security key" once pam_u2f has found it. A key that wants a PIN can't be answered here; the password still works.
- `/etc/pam.d/qs-lock-fingerprint`: fprintd reader (`Settings.fingerprint`, off since the security key replaced the USB reader), restarted after each failed scan, and skipped silently if there is no reader

The files come from `system/`. Quickshell is built by Nix and links Nix's libpam, which can't load Ubuntu's PAM modules, so the files use Nix's `pam_unix.so` (with Ubuntu's `unix_chkpwd` linked to `/run/wrappers/bin`) and nixpkgs' `pam_u2f.so` and `pam_fprintd.so` through root-owned links; `docs/INSTALL.md` and `docs/SECRETS.md` have the details. Password auth is verified in a container. Test it on the machine on day one: lock with `qs ipc call session lock` while a second TTY is logged in. If unlocking fails, hypridle's `|| hyprlock` fallback stays the lock screen. If the shell crashes while locked, Hyprland keeps the screen locked: switch to a TTY and start `hyprlock` against the session.

The polkit agent is in-shell but turned off (`Settings.polkitAgent: false`), and hyprpolkitagent stays the agent. To try the in-shell one, set the flag to true and set `POLKIT_AGENT = "quickshell"` at the top of `config/hypr/autostart.lua` (only one agent can register per session), then restart the session.

## Runtime dependencies

| Tool | Used for | From |
|---|---|---|
| `kotodama`, `kotodamad` | the Command menu's Daemon and CLI | Nix (`home/menu.nix`) |
| `brightnessctl` | setting brightness | apt |
| `dot-theme` | applying a wallpaper | this repo |
| `kubaos-clock`, `kubaos-sysmon`, `kubaos-weather` | the clock popup's dates, the system monitor's stream, the weather | this repo, Nix (`home/clock.nix`, `home/sysmon.nix`, `home/weather.nix`) |
| `kubaos-idle` | stopping Keep awake, cancelling a scheduled action (the bar's marker), the toast of a restart or shut down the power menu sent and the system refused | this repo, Nix (`home/idle.nix`) |
| `btop` | the system monitor's full picture | Nix (`home/cli.nix`) |
| `dot-hypr-record`, `dot-hypr-screenshot` | recording indicator, capture buttons | this repo |
| `dot-session leave` (then `systemctl`, `loginctl`) | power menu: log out, restart, shut down | this repo |
| `systemctl` | power menu: suspend | system |
| `busctl` | power menu: the apps holding a lock that blocks a shut down (logind's `ListInhibitors`) | system |
| NetworkManager, BlueZ, PipeWire, UPower, power-profiles-daemon | services over D-Bus | apt |
| Fonts: Geist, Geist Mono, M PLUS 1 Accents, M PLUS 1 (the icons are KubaOS Symbols, SVGs in `KubaOS.Components`) | UI, machine text and keycaps, Japanese accents | Nix (`home/desktop.nix`) |
