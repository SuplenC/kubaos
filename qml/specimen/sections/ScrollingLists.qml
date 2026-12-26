pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Scrolling lists" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/scrolling_lists.rs` draws with `kubaos-ui`, box for
// box: the samples of the mockups' ScrollingList, LiveList and EmptyList pages.
K.Section {
    id: root

    readonly property string longName: "Orange_Swiatlowod_4F2A_5GHz_Extender_Upstairs"
    readonly property string longBluetooth: "No Bluetooth devices nearby. Put yours in pairing mode to see it here."
    readonly property string longWifi: "No Wi-Fi networks in range. Move closer to one, or plug in a cable."
    // The twelve networks of a list that scrolls.
    readonly property var twelve: ["Hoshi 5G", "Kissa", "Station Free Wi-Fi", "Pierogarnia", "DIRECT-7Q-Printer", "Neko Guest", "Library", "Tram 12", "Kawa i Herbata", "Orange_Swiatlowod_4F2A", "Mieszkanie 3", "eduroam"].map((name, index) => root.network(name, index === 0 ? 4 : index < 3 ? 3 : index < 6 ? 2 : 1, index === 0 ? "Connected · WPA2" : index % 3 === 2 ? "Open" : "Secured · WPA2"))
    // The networks a live list's scan found.
    readonly property var found: [root.network("Hoshi 5G", 4, "Connected · WPA2"), root.network("Kissa", 3, "Secured · WPA2"), root.network("Pierogarnia", 3, "Secured · WPA2"), root.network("Station Free Wi-Fi", 2, "Open"), root.network("Neko Guest", 2, "Secured · WPA2"), root.network("Library", 1, "Open"), root.network("Tram 12", 1, "Secured · WPA2")]

    function network(title: string, bars: int, subtitle: string): var {
        return {
            key: title,
            kind: "row",
            title,
            subtitle,
            subtitleIcon: subtitle === "Open" ? "" : "lock",
            icon: bars === 4 ? "wifi" : `network_wifi_${bars}_bar`,
            checked: subtitle.startsWith("Connected")
        };
    }

    function renamed(row: var, title: string): var {
        return Object.assign({}, row, {
            title
        });
    }

    // `words` as a live list's section label.
    function label(words: string): var {
        return Object.assign({}, root.network(words, 1, ""), {
            kind: "label"
        });
    }

    // How tall a scrolling well that shows `rows` two-line rows is.
    function tall(rows: int): real {
        return rows * K.Tokens.size.row_two_line + (rows - 1) * K.Tokens.space.s4 + 2 * K.Tokens.space.s12;
    }

    title: "Scrolling lists"
    description: "A list taller than its room, its rows cut by the well's corners and its thumb clear of them: at its top, part of the way with the keyboard in it, at its end, with the signs off, with its thumb under the pointer, and with fewer rows than it shows; a live list, which a scan updates as it shows; and a well with nothing in it."

    K.Stack {
        fill: true
        gap: K.Tokens.space.s24

        Well {
            implicitWidth: K.Tokens.size.column
            rows: root.twelve
        }

        K.Grid {
            columns: 3
            gap: K.Tokens.space.s24

            Well {
                rows: root.twelve
            }

            Well {
                rows: root.twelve
                down: 156
                current: 4
            }

            Well {
                rows: root.twelve
                down: 212
            }

            Well {
                rows: root.twelve
                down: 420
                current: 11
            }

            Well {
                rows: root.twelve
                down: 156
                current: 4
                signs: 0
            }

            Well {
                rows: root.twelve
                down: 212
                thumbLit: true
            }

            Well {
                rows: root.twelve.slice(0, 2)
            }

            Well {
                rows: root.twelve.slice(0, 6)
            }

            Well {
                showing: 3
                rows: root.twelve
            }

            Repeater {
                model: ["Kissa", root.longName, Samples.translated(root.longName)]

                Well {
                    required property string modelData

                    showing: 3
                    rows: [root.renamed(root.twelve[1], modelData), ...root.twelve.slice(2)]
                }
            }

            Well {
                live: true
                rows: root.found
            }

            Well {
                live: true
                rows: root.found
                current: 1
            }

            Well {
                live: true
                rows: [root.label("Known"), ...root.found.slice(0, 2), root.label("New"), ...root.found.slice(2, 5)]
            }

            Well {
                live: true
                showing: 3
                rows: root.found
            }

            Well {
                live: true
                showing: 3
                rows: root.found.slice(0, 3)
            }

            Well {
                live: true
                showing: 3
                rows: root.found.slice(0, 1)
            }

            Repeater {
                model: [root.longName, Samples.translated(root.longName)]

                Well {
                    required property string modelData

                    live: true
                    showing: 3
                    rows: [root.found[0], root.renamed(root.found[1], modelData), root.found[2]]
                }
            }
        }

        // The buttons the LiveList page plays a scan with.
        K.Stack {
            gap: K.Tokens.space.s8

            Repeater {
                model: ["A network arrives", "One leaves", "Signals change", "Start again"]

                K.Button {
                    required property string modelData
                    required property int index

                    text: modelData
                    kind: index === 0 ? "Tonal" : "Text"
                    size: "Sm"
                }
            }
        }

        K.Grid {
            columns: 3
            gap: K.Tokens.space.s24

            Repeater {
                model: ["No devices found", root.longBluetooth, Samples.translated(root.longBluetooth), "No networks found", root.longWifi, Samples.translated(root.longWifi)]

                Item {
                    id: none

                    required property string modelData

                    implicitWidth: K.Tokens.size.panel - K.Tokens.space.s16 * 2
                    implicitHeight: empty.implicitHeight

                    K.EmptyList {
                        id: empty

                        width: none.width
                        text: none.modelData
                    }
                }
            }
        }
    }

    // A well as wide as a panel's body, `showing` of its rows in view, scrolled `down`, `current`
    // lit as the list with the keyboard; `live` as a scan's.
    component Well: Item {
        id: sample

        property var rows: []
        // design-allow(size): how many rows show, not a design value.
        property int showing: 5
        property real down: 0
        property int current: -1
        property bool live: false
        property real signs: K.Look.signs
        property bool thumbLit: false

        implicitWidth: K.Tokens.size.panel - K.Tokens.space.s16 * 2
        implicitHeight: root.tall(sample.showing)

        K.ScrollingList {
            id: well

            anchors.fill: parent
            focused: sample.current >= 0
            signs: sample.signs
            thumbLit: sample.thumbLit

            Loader {
                id: held

                // The view is the well's own, so its thumb finds it.
                active: true
                sourceComponent: sample.live ? scanned : listed
                onLoaded: item.parent = held.parent
            }

            Component {
                id: listed

                K.ListRows {
                    anchors.fill: parent
                    topMargin: well.inset
                    bottomMargin: well.inset
                    // Every row is drawn, for the frame the two libraries are held to: at once, as a
                    // view's rows in its cache are made a slice a frame.
                    displayMarginBeginning: root.tall(sample.rows.length)
                    displayMarginEnd: root.tall(sample.rows.length)
                    model: sample.rows
                    currentIndex: sample.current
                    highlightFollowsCurrentItem: false
                    Component.onCompleted: Qt.callLater(() => contentY = sample.down - well.inset)

                    delegate: SampleRow {
                        required property var modelData

                        sample: modelData
                        width: ListView.view?.width ?? 0
                        selected: ListView.isCurrentItem
                    }
                }
            }

            Component {
                id: scanned

                K.LiveList {
                    anchors.fill: parent
                    // Every row is drawn, for the frame the two libraries are held to: at once, as a
                    // view's rows in its cache are made a slice a frame.
                    displayMarginBeginning: root.tall(sample.rows.length)
                    displayMarginEnd: root.tall(sample.rows.length)
                    rows: sample.rows
                    currentIndex: sample.current
                    Component.onCompleted: currentIndex = sample.current

                    delegate: K.LiveRow {
                        id: room

                        required property var model
                        readonly property bool labels: room.model.kind === "label"

                        rowHeight: room.labels ? words.y + words.implicitHeight : K.Tokens.size.row_two_line

                        K.ListLabel {
                            id: words

                            visible: room.labels
                            y: room.index > 0 ? K.Tokens.space.s12 : 0
                            width: room.width
                            text: room.model.title
                        }

                        SampleRow {
                            visible: !room.labels
                            width: room.width
                            selected: room.current && sample.current >= 0
                            sample: ({
                                    title: room.model.title,
                                    subtitle: room.model.subtitle,
                                    subtitleIcon: room.model.subtitleIcon,
                                    icon: room.model.icon,
                                    checked: room.model.checked
                                })
                        }
                    }
                }
            }
        }
    }
}
