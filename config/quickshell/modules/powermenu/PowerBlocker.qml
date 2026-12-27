import QtQuick
import KubaOS.Components as K
import "facts.js" as Facts

// The power menu's blocker: a held action reached its end while apps won't quit, so the card asks
// first, over its line, as wide as its tiles. A Warning banner names the apps, each on a row with
// its initial, its name and why it holds on (its own words, from its lock), and Show where it has
// a window on the desktop; a Danger banner under it says what quitting anyway loses, its Quit
// anyway held for `duration.hold`, its timed bar along its foot. It rises `space.s24` into place
// as it fades in (`rise`, the room's number).
//
// Keys: Tab, Shift+Tab and the arrows go round its buttons; Enter or Space presses one, held for
// Quit anyway; Esc goes back to the tiles.
FocusScope {
    id: root

    // The apps that won't quit, `[{ who, why, address }]`, each with a symbol (`icon`) where one is
    // known.
    property var blocking: []
    // How far it still has to rise, 1 (`space.s24` low) to 0 (in place).
    property real rise: 0
    // What quitting them anyway loses, under the Danger banner's title.
    property string loses: Facts.quitBody(root.blocking.length)

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The button the keyboard lands on as it comes: its first Show, or Quit anyway.
    readonly property Item first: root.buttons()[0] ?? quit

    // A Show was pressed: the window at `address` comes forward.
    signal shown(string address)
    // Quit anyway held to the end.
    signal quit
    // Esc: back to the tiles.
    signal back

    // Its buttons in the keyboard's order: each Show, then Quit anyway.
    function buttons(): var {
        const shows = [];
        for (let i = 0; i < rows.count; i++) {
            const show = rows.itemAt(i)?.show;
            if (show && show.visible)
                shows.push(show);
        }
        return shows.concat([quit]);
    }

    implicitHeight: column.implicitHeight
    readonly property bool fillWidth: true

    Keys.onPressed: event => {
        const all = root.buttons();
        const here = all.findIndex(each => each.activeFocus);
        const next = event.key === Qt.Key_Down || event.key === Qt.Key_Right || event.key === Qt.Key_Tab;
        const last = event.key === Qt.Key_Up || event.key === Qt.Key_Left || event.key === Qt.Key_Backtab;
        if (event.key === Qt.Key_Escape) {
            event.accepted = true;
            root.back();
        } else if (next || last) {
            event.accepted = true;
            all[(here + (next ? 1 : -1) + all.length) % all.length].forceActiveFocus();
        }
    }

    K.Stack {
        id: column

        width: root.width
        fill: true
        gap: K.Tokens.space.s8

        transform: Translate {
            y: K.Look.snap(root.rise * K.Tokens.space.s24, root.dpr)
        }

        K.Banner {
            tone: "Warning"
            icon: "warning"
            title: Facts.blockerTitle(root.blocking.length)

            foot: K.Stack {
                fill: true
                gap: K.Tokens.space.s4

                Repeater {
                    id: rows

                    model: root.blocking

                    delegate: K.Row {
                        id: line

                        required property var modelData
                        readonly property alias show: showButton

                        fill: true
                        gap: K.Tokens.space.s12
                        align: "centre"

                        // The app's icon where its desktop entry names one, its initial where
                        // it names none.
                        K.IconTile {
                            icon: line.modelData.icon ?? ""
                            source: line.modelData.source ?? ""
                            name: line.modelData.who
                            size: "Md"
                        }

                        K.Stack {
                            fill: true

                            K.Text {
                                text: line.modelData.who
                                style: K.Tokens.type.body_strong
                                color: K.Tokens.color.on_surface
                                maximumLines: 1
                            }

                            K.Text {
                                text: line.modelData.why
                                style: K.Tokens.type.small
                                color: K.Tokens.color.on_surface_variant
                                maximumLines: 1
                            }
                        }

                        K.Button {
                            id: showButton

                            visible: line.modelData.address !== ""
                            text: "Show"
                            kind: "Text"
                            size: "Sm"
                            onActivated: root.shown(line.modelData.address)
                        }
                    }
                }
            }
        }

        K.Banner {
            tone: "Danger"
            icon: "warning"
            title: Facts.quitTitle(root.blocking.length)
            body: root.loses
            barSize: "Sm"
            protagonists: [
                K.Button {
                    id: quit

                    text: "Quit anyway"
                    held: true
                    onActivated: root.quit()
                }
            ]

            foot: K.ProgressBar {
                value: quit.hold
                timed: true
                danger: true
            }
        }
    }
}
