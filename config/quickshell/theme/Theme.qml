pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import KubaOS.Components as K

// The shell's theme: feeds the design tokens, `KubaOS.Components`' `Tokens` (generated from
// design/tokens.toml), the colours matugen derived from the wallpaper
// (~/.local/state/theme/colors.json, written by `dot-theme`, reloaded when it changes), and says
// where that state lives. Everything the shell draws reads `KubaOS.Components` directly.
//
// While `night` is on (the lock sets it while the session is locked) the tokens take the
// wallpaper's night scheme instead, colors-night.json, whatever the mode; without that file they
// keep colors.json's.
//
// While the wallpaper picker is open its room takes the colours of the picture in front of you,
// as far as its lamp has lit the room (`room`, by matugen's names), over the day's; never over the
// night's, so the lock is always drawn in the wallpaper's night scheme.
Singleton {
    id: root

    readonly property string stateDir: (Quickshell.env("XDG_STATE_HOME") || `${Quickshell.env("HOME")}/.local/state`) + "/theme"

    // matugen's colours as colors.json holds them, or nothing before it has been read.
    property var palette: ({})
    // The same in the night scheme, as colors-night.json holds them, or null.
    property var nightPalette: null
    property bool night: false
    // The wallpaper picker's room colours while it is open, or null, and the picker that set them:
    // with one per screen, only the one that set them clears them.
    property var room: null
    property var roomOwner: null

    // `owner`'s room colours, null to clear them; clearing, only its own.
    function setRoom(owner: var, colours: var): void {
        if (colours === null && root.roomOwner !== owner)
            return;
        root.roomOwner = colours === null ? null : owner;
        root.room = colours;
    }

    function read(text: string, file: string): var {
        try {
            return JSON.parse(text);
        } catch (e) {
            console.warn(`Theme: ignoring unreadable ${file}: ${e}`);
            return null;
        }
    }

    function apply(): void {
        const day = Object.keys(root.palette).length > 0 ? root.palette : null;
        K.Tokens.matugen = root.night ? (root.nightPalette ?? day) : (root.room ?? day);
    }

    onPaletteChanged: root.apply()
    onNightPaletteChanged: root.apply()
    onNightChanged: root.apply()
    onRoomChanged: root.apply()

    FileView {
        path: `${root.stateDir}/colors.json`
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
        onLoaded: {
            const read = root.read(text(), "colors.json");
            if (read !== null)
                root.palette = read;
        }
        onLoadFailed: root.palette = ({})
    }

    FileView {
        path: `${root.stateDir}/colors-night.json`
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
        onLoaded: {
            const read = root.read(text(), "colors-night.json");
            if (read !== null)
                root.nightPalette = read;
        }
        onLoadFailed: root.nightPalette = null
    }
}
