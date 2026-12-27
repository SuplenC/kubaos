pragma Singleton
import QtQuick

// Stand-in for Players: Spotify playing the mockups' song, the active one, then Firefox and Discord
// paused, each named as its desktop entry names it, with the mockups' icon (`@ICONS@` filled in as
// a tree is staged).
QtObject {
    id: root

    component Player: QtObject {
        property string identity
        property string desktopEntry
        // Its desktop entry's name and icon.
        property string entryName
        property string icon: `@ICONS@/${desktopEntry}.svg`
        property string dbusName
        property bool isPlaying
        property string trackTitle
        property string trackArtist
        property bool canTogglePlaying: true
        property bool canGoNext: true
        property bool canGoPrevious: true
        property bool canRaise: true
    }

    readonly property Player spotify: Player {
        identity: "Spotify"
        desktopEntry: "spotify"
        entryName: "Spotify"
        dbusName: "org.mpris.MediaPlayer2.spotify"
        isPlaying: true
        trackTitle: "Into the Light"
        trackArtist: "BerryDeep"
    }
    readonly property Player firefox: Player {
        identity: "Mozilla Firefox"
        desktopEntry: "firefox"
        entryName: "Firefox"
        dbusName: "org.mpris.MediaPlayer2.firefox.instance_1_42"
        isPlaying: false
        trackTitle: "Lo-fi beats to relax to"
        trackArtist: "YouTube"
        canGoNext: false
        canGoPrevious: false
    }

    readonly property Player discord: Player {
        identity: "Discord"
        desktopEntry: "discord"
        entryName: "Discord"
        dbusName: "org.mpris.MediaPlayer2.discord"
        isPlaying: false
        trackTitle: "Voice channel"
        trackArtist: "Discord"
        canGoNext: false
        canGoPrevious: false
    }

    property var players: [root.spotify, root.firefox, root.discord]
    property var active: root.spotify

    function pick(player: var): void {
        root.active = player;
    }

    function togglePlaying(player: var): void {
        player.isPlaying = !player.isPlaying;
    }

    function next(player: var): void {
    }

    function previous(player: var): void {
    }

    function name(player: var): string {
        return player.entryName || player.identity;
    }

    function icon(player: var): string {
        return player.icon;
    }

    function show(player: var): void {
    }
}
