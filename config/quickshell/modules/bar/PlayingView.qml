import QtQuick
import KubaOS.Components as K

// Now playing, with no service behind it (`NowPlaying` feeds it): the active player's icon, which
// opens the players menu under it, the song and its artist in a `size.now_playing` room, then
// previous, play or pause in `primary`, and next. Folded in a narrow bar (`compact`), the icon and the
// controls alone, the words fading as their room closes. Paused, the words hold at their start.
BarItem {
    id: root

    // The player's app, its icon (a picture; with none, its initial), and what plays.
    property string app: ""
    property url picture: ""
    property string title: ""
    property string artist: ""
    property bool playing: false
    property bool compact: false
    // Out of sight, the bar slid away: the song's words hold at their start, as they do when
    // folded away or paused, so nothing scrolls unseen.
    property bool unseen: false
    // Whether the players menu is open from the icon.
    property bool menuOpen: false
    // A sample's: one circle held hovered or pressed, `{ part, state }`: "icon", "previous", "play"
    // or "next".
    property var pinned: ({})
    // A sample's: the song's words held this many `space.s32` along their pass, or -1 to run.
    property int scrolled: -1
    // A sample's: caught as it starts to fold or unfold, the song's room as it was.
    property bool caught: false
    readonly property alias icon: icon

    // Its width at rest, wide or folded, which the bar's narrowing weighs: whatever plays, the song
    // has the same room.
    function extent(folded: bool): real {
        const circles = 4 * K.Tokens.size.chip + 5 * K.Tokens.space.s4;
        return K.Look.snapUp(folded ? circles : circles + K.Tokens.size.now_playing + 3 * K.Tokens.space.s4, root.dpr);
    }

    signal iconPressed
    signal playPressed
    signal previousPressed
    signal nextPressed

    pointed: !root.shows ? null : icon.hovered ? icon : previous.hovered ? previous : play.hovered ? play : next.hovered ? next : null
    interactive: false
    padding: K.Tokens.space.s4
    spacing: K.Tokens.space.s4

    PillCircle {
        id: icon

        preview: root.pinned.part === "icon" ? root.pinned.state : ""
        opens: true
        label: qsTr("Players: %1").arg(root.app)
        onPressed: root.iconPressed()

        Image {
            x: K.Look.centre(parent.width - width, root.dpr)
            y: K.Look.centre(parent.height - height, root.dpr)
            visible: root.picture.toString() !== ""
            width: K.Tokens.icon.s16
            height: K.Tokens.icon.s16
            sourceSize: Qt.size(Math.ceil(K.Tokens.icon.s16 * root.dpr), Math.ceil(K.Tokens.icon.s16 * root.dpr))
            source: root.picture
            fillMode: Image.PreserveAspectFit
            asynchronous: true
        }

        K.SmallInitial {
            x: K.Look.centre(parent.width - width, root.dpr)
            y: K.Look.centre(parent.height - height, root.dpr)
            visible: root.picture.toString() === ""
            name: root.app
            color: K.Tokens.color.on_surface_variant
        }
    }

    // The song's room stands `space.s4` further from the circles than they stand from each other.
    K.PillRoom {
        shown: !root.compact
        caught: root.caught

        Item {
            implicitWidth: words.width + 2 * K.Tokens.space.s4
            implicitHeight: words.height

            K.Marquee {
                id: words

                x: K.Tokens.space.s4
                held: !root.playing || !root.shows || root.unseen
                pinned: root.scrolled
                parts: [
                    {
                        words: root.title,
                        style: K.Tokens.type.body,
                        color: K.Tokens.color.on_surface
                    },
                    {
                        words: " · ",
                        style: K.Tokens.type.body,
                        color: K.Tokens.color.on_surface_variant
                    },
                    {
                        words: root.artist,
                        style: K.Tokens.type.body,
                        color: K.Tokens.color.on_surface_variant
                    }
                ]
            }
        }
    }

    PillCircle {
        id: previous

        preview: root.pinned.part === "previous" ? root.pinned.state : ""
        label: qsTr("Previous")
        onPressed: root.previousPressed()

        K.Icon {
            x: K.Look.centre(parent.width - width, root.dpr)
            y: K.Look.centre(parent.height - height, root.dpr)
            name: "skip_previous"
            size: K.Tokens.icon.s16
            color: K.Tokens.color.on_surface_variant
        }
    }

    PillCircle {
        id: play

        preview: root.pinned.part === "play" ? root.pinned.state : ""
        label: root.playing ? qsTr("Pause") : qsTr("Play")
        onPressed: root.playPressed()

        K.Icon {
            x: K.Look.centre(parent.width - width, root.dpr)
            y: K.Look.centre(parent.height - height, root.dpr)
            name: root.playing ? "pause" : "play_arrow"
            size: K.Tokens.icon.s16
            color: K.Tokens.color.primary
        }
    }

    PillCircle {
        id: next

        preview: root.pinned.part === "next" ? root.pinned.state : ""
        label: qsTr("Next")
        onPressed: root.nextPressed()

        K.Icon {
            x: K.Look.centre(parent.width - width, root.dpr)
            y: K.Look.centre(parent.height - height, root.dpr)
            name: "skip_next"
            size: K.Tokens.icon.s16
            color: K.Tokens.color.on_surface_variant
        }
    }
}
