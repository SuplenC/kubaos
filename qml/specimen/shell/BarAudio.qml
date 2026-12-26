pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "../sections" as S
import "../sections/samples.js" as Samples
import "../../../config/quickshell/modules/bar" as Module

// The "Shell only" page's bar audio: the samples of its mockup page
// (`design/mockups/src/pages/shell/bar-audio.ts`), with its words and its stand-in players: the
// shell's own `MuteView` and `PlayingView` on the bar's glass, and the players menu now playing's
// icon opens.
K.Section {
    id: root

    readonly property var song: ({
            title: "Into the Light",
            artist: "BerryDeep"
        })
    readonly property var longSong: ({
            title: "Everything You Wanted, Nothing You Needed (Live at the Roundhouse)",
            artist: "The Lanterns"
        })
    readonly property var players: [
        {
            app: "Spotify",
            picture: "spotify"
        },
        {
            app: "Firefox",
            picture: "firefox"
        },
        {
            app: "Discord",
            picture: "discord"
        }
    ]
    readonly property var five: [...root.players,
        {
            app: "Strawberry Music Player (Flatpak)",
            picture: "strawberry"
        },
        {
            app: "mpv",
            picture: ""
        }
    ]
    // The mute pill's samples, a circle pinned on some, its hint under it.
    readonly property var mutes: [{}, {
            muted: true
        }, {
            inputMuted: true
        }, {
            muted: true,
            inputMuted: true
        }, {
            recording: true
        }, {
            recording: true,
            inputMuted: true
        }, {
            level: 0.2
        }, {
            missing: true,
            pinned: {
                side: "output",
                state: "hover"
            }
        }, {
            inputMissing: true,
            pinned: {
                side: "input",
                state: "hover"
            }
        }, {
            pinned: {
                side: "output",
                state: "hover"
            }
        }, {
            inputMuted: true,
            pinned: {
                side: "input",
                state: "hover"
            }
        }, {
            recording: true,
            pinned: {
                side: "output",
                state: "hover"
            }
        }, {
            recording: true,
            pinned: {
                side: "output",
                state: "pressed"
            }
        }, {
            pinned: {
                side: "both",
                state: "hover"
            }
        }]
    // Now playing's samples.
    readonly property var playings: [{}, {
            playing: false,
            song: root.longSong
        }, {
            song: root.longSong
        }, {
            song: root.longSong,
            scrolled: 3
        }, {
            song: root.longSong,
            scrolled: 0
        }, {
            song: root.longSong,
            scrolled: 3,
            playing: false
        }, {
            folded: true
        }, {
            song: {
                title: "Halo",
                artist: root.song.artist
            }
        }, {
            song: {
                title: root.longSong.title,
                artist: root.song.artist
            }
        }, {
            song: {
                title: Samples.translated(root.longSong.title),
                artist: root.song.artist
            }
        }, {
            caught: true
        }, {
            folded: true,
            caught: true
        }, {
            pinned: {
                part: "icon",
                state: "hover"
            }
        }, {
            pinned: {
                part: "icon",
                state: "pressed"
            }
        }, {
            folded: true,
            pinned: {
                part: "icon",
                state: "hover"
            }
        }, {
            folded: true,
            pinned: {
                part: "icon",
                state: "pressed"
            }
        }]
    // Now playing with its players menu open: the players, the first active.
    readonly property var opens: [{
            players: root.players
        }, {
            players: root.players.slice(0, 1)
        }, {
            players: root.five
        }, {
            players: root.players,
            folded: true
        }, {
            players: [{
                    app: "mpv",
                    picture: "spotify"
                }, root.players[1]]
        }, {
            players: [{
                    app: "Strawberry Music Player (Flatpak)",
                    picture: "spotify"
                }, root.players[1]]
        }, {
            players: [{
                    app: Samples.translated("Strawberry Music Player (Flatpak)"),
                    picture: "spotify"
                }, root.players[1]]
        }, {
            players: [{
                    app: "mpv",
                    picture: ""
                }, root.players[0]]
        }]

    function picture(name: string): url {
        return name === "" ? "" : Qt.resolvedUrl(`../../../design/mockups/src/assets/apps/${name}.svg`);
    }

    function entries(players: var): var {
        return [...players.map((player, index) => player.picture === "" ? {
                    text: player.app,
                    initial: true,
                    checkable: true,
                    checked: index === 0
                } : {
                    text: player.app,
                    picture: root.picture(player.picture),
                    checkable: true,
                    checked: index === 0
                }),
            {
                separator: true
            },
            {
                text: `Show ${players[0].app}`,
                icon: "app_window"
            }
        ];
    }

    title: "Bar audio"
    description: "The mute pill: both sides live, each muted, an app recording, the output low, a side with no device, a circle's hint and its states. Now playing: playing, paused, a long song scrolling and held mid-scroll, folded, its icon's states, and the players menu with one, three and five players, a long name and an app with no icon."

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: root.mutes

            Item {
                id: mute

                required property var modelData
                readonly property bool hinted: mute.modelData.pinned?.state === "hover"

                // Room for the hint under a circle held hovered.
                implicitWidth: mute.hinted ? Math.max(muteStrip.implicitWidth, K.Tokens.size.menu) : muteStrip.implicitWidth
                implicitHeight: mute.hinted ? muteStrip.implicitHeight + K.Tokens.space.s48 : muteStrip.implicitHeight

                GlassStrip {
                    id: muteStrip

                    width: implicitWidth
                    height: implicitHeight
                    lit: pill.pointed

                    Module.MuteView {
                        id: pill

                        level: mute.modelData.level ?? 0.62
                        muted: mute.modelData.muted ?? false
                        missing: mute.modelData.missing ?? false
                        inputLevel: 0.8
                        inputMuted: mute.modelData.inputMuted ?? false
                        inputMissing: mute.modelData.inputMissing ?? false
                        recording: mute.modelData.recording ?? false
                        pinned: mute.modelData.pinned ?? ({})
                    }
                }
            }
        }

        Repeater {
            model: root.playings

            GlassStrip {
                id: playing

                required property var modelData
                readonly property var song: playing.modelData.song ?? root.song

                lit: view.pointed

                Module.PlayingView {
                    id: view

                    app: root.players[0].app
                    picture: root.picture(root.players[0].picture)
                    title: playing.song.title
                    artist: playing.song.artist
                    playing: playing.modelData.playing ?? true
                    compact: playing.modelData.folded ?? false
                    // A song past its room held at its start, as the Marquee section holds one:
                    // a running one never lets the page settle.
                    scrolled: playing.modelData.scrolled ?? 0
                    caught: playing.modelData.caught ?? false
                    pinned: playing.modelData.pinned ?? ({})
                }
            }
        }

        Repeater {
            model: root.opens

            K.Stack {
                id: open

                required property var modelData
                readonly property var player: open.modelData.players[0]

                gap: K.Tokens.space.s12

                GlassStrip {
                    lit: openView.pointed

                    Module.PlayingView {
                        id: openView

                        app: open.player.app
                        picture: root.picture(open.player.picture)
                        title: root.song.title
                        artist: root.song.artist
                        playing: true
                        compact: open.modelData.folded ?? false
                        menuOpen: true
                        scrolled: 0
                        pinned: ({
                                part: "icon",
                                state: "hover"
                            })
                    }
                }

                S.MenuCard {
                    current: 0
                    entries: root.entries(open.modelData.players)
                }
            }
        }
    }
}
