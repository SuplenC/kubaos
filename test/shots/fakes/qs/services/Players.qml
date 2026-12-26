pragma Singleton
import QtQuick

// Stand-in for Players: Spotify playing the mockups' song, the active one, and Firefox paused.
QtObject {
    id: root

    component Player: QtObject {
        property string identity
        property string desktopEntry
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
        dbusName: "org.mpris.MediaPlayer2.spotify"
        isPlaying: true
        trackTitle: "Into the Light"
        trackArtist: "BerryDeep"
    }
    readonly property Player firefox: Player {
        identity: "Mozilla Firefox"
        desktopEntry: "firefox"
        dbusName: "org.mpris.MediaPlayer2.firefox.instance_1_42"
        isPlaying: false
        trackTitle: "Lo-fi beats to relax to"
        trackArtist: "YouTube"
        canGoNext: false
        canGoPrevious: false
    }

    property var players: [root.spotify, root.firefox]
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
        return player.identity;
    }

    // The mockups' icons, `@ICONS@` filled in as a tree is staged.
    function icon(player: var): string {
        return `@ICONS@/${player.desktopEntry}.svg`;
    }

    function show(player: var): void {
    }
}
