pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io

// User-facing knobs. Edit these instead of hunting through modules. The ones
// read from `user` can be set in the user layer too:
// ~/.config/kubaos/desktop/quickshell/settings.json wins over the defaults here.
Singleton {
    id: root

    readonly property string home: Quickshell.env("HOME")

    // The wallpaper picker's tabs are `dot-theme folders`: the sets picked in
    // ~/.config/kubaos/desktop/wallpapers/sets (from this directory), and
    // ~/Pictures/wallpapers.
    readonly property string wallpaperSets: "/usr/share/kubaos/wallpapers"
    // Moving wallpapers (mp4, webm, mkv, mov next to a <name>.poster.jpg):
    // "always", "ac" or "never". On AC by default, because a looping 4K city
    // on battery is how a laptop dies by 3pm. Off, you get the poster frame.
    // This is the first-run default; the control center tile (or
    // `qs ipc call wallpaper animate <mode>`) changes it and remembers it in
    // ~/.local/state/quickshell/kubaos.json.
    readonly property string wallpaperAnimate: "ac"
    // Lock screen loop when the wallpaper itself is a still: a path, or
    // relative to wallpaperSets. "" = the still, blurred, no motion. An animated
    // wallpaper always plays itself on the lock screen.
    readonly property string lockLoop: ""
    // Seconds of no input before the screens go dark (hypridle's DPMS
    // listener, config/hypr/hypridle.conf). Videos stop decoding then.
    readonly property int screenOffAfter: 600

    // The Command menu's motion: "full", or "fades" for fades alone, with
    // nothing sliding or moving. The user layer's `menuMotion` wins.
    readonly property string menuMotion: ["full", "fades"].includes(user.menuMotion) ? user.menuMotion : "full"

    // The neon's flicker through a power change, as a sign's: true, or false for a
    // plain fade. Focus never strikes: a control's tube and the active window's
    // border fade in. The user layer's `neonFlicker` wins; the Command menu's
    // "Neon flicker" Item writes it.
    readonly property bool neonFlicker: typeof user.neonFlicker === "boolean" ? user.neonFlicker : true

    // The Command menu's hidden and renamed apps, and the terminal for apps
    // with Terminal=true, are Kotodama's settings: config/kotodama/kubaos.toml,
    // and yours in ~/.config/kubaos/menu/kotodama/user.toml.

    // Lock screen: a FIDO2 security key (qs-lock-u2f, pam_u2f) next to the password.
    // Only runs when /etc/u2f_mappings has a key for you (dot-u2f-enroll). Wants
    // user verification: an enrolled finger on the YubiKey C Bio, no PIN.
    readonly property bool u2f: true
    // Lock screen: an fprintd fingerprint reader (qs-lock-fingerprint). Off since the
    // security key replaced the USB reader; turn on if you use a reader again.
    readonly property bool fingerprint: false

    // In-shell polkit agent. Off by default: hyprpolkitagent stays the agent
    // until the Quickshell one is verified on the machine (see README, PAM and polkit).
    // Flip together with POLKIT_AGENT in config/hypr/autostart.lua ("quickshell").
    readonly property bool polkitAgent: false

    // The bar's bell shows while there is a notification: false, or true to show it always. The
    // user layer's `alwaysShowBell` wins; the Command menu's "Always show the bell" Item writes it.
    readonly property bool alwaysShowBell: typeof user.alwaysShowBell === "boolean" ? user.alwaysShowBell : false

    // How the bar lies along the screen's top: "bar", a band flush with its edges; "floating",
    // one strip `size.gap` from them; or "islands", a strip per group. The user layer's
    // `barLayout` wins; the Command menu's "Bar layout" Item writes it.
    readonly property string barLayout: ["bar", "floating", "islands"].includes(user.barLayout) ? user.barLayout : "bar"

    // How the bar marks each workspace: "dotdash", a dot the shown one stretches into a dash;
    // "numbers", digits; "kanji", kanji numerals; "dots"; or "dashes". The user layer's
    // `workspaceMarks` wins; the Command menu's "Workspace marks" Item writes it.
    readonly property string workspaceMarks: ["dotdash", "numbers", "kanji", "dots", "dashes"].includes(user.workspaceMarks) ? user.workspaceMarks : "dotdash"

    // With digits or kanji, whether only the shown workspace's shows until the pointer is on them.
    // The user layer's `workspaceOnlyCurrent` wins; the Command menu's "Only the current
    // workspace's number" Item writes it.
    readonly property bool workspaceOnlyCurrent: typeof user.workspaceOnlyCurrent === "boolean" ? user.workspaceOnlyCurrent : false

    // Popup lifetime when the sender does not set one, in milliseconds.
    readonly property int notificationTimeout: 6000

    // The user layer's settings.json: JSON, with whole-line // comments.
    property var user: ({})

    function readUser(text: string): void {
        try {
            const json = text.split("\n").filter(line => !line.trim().startsWith("//")).join("\n");
            root.user = json.trim() === "" ? {} : JSON.parse(json);
        } catch (e) {
            console.warn(`Settings: ignoring unreadable ${userFile.path}: ${e}`);
        }
    }

    FileView {
        id: userFile

        path: `${UserLayer.dir("quickshell")}/settings.json`
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
        onLoaded: root.readUser(text())
        onLoadFailed: root.user = {}
    }
}
