import QtQuick
import KubaOS.Components as K

// What `ListDetail`'s pane shows of one row: its mark, title, subtitle and kind, its Actions with
// each one's keys, and the keys the row takes.
//
// `entry` is `{ key, title, subtitle, unavailable, kind, picture, icon, actions, hints }`: `picture`
// the URL of an app's own icon; `icon` the symbol shown without one, or empty for the title's
// initial; `unavailable` why the row can't run, in its subtitle's place; `actions` each
// `{ title, keys, group }`, `keys` a keycap each and `group` the name over the first of a group;
// `hints` the keys as `KeyHints.text`.
//
// HAZARD: no layout primitives in here; it is set on Qt's positioners. It changes with every move of
// the selection: arrowing down the list at key repeat redraws it thirty times a second.
Item {
    id: root

    property var entry: null
    readonly property bool runs: (root.entry?.unavailable ?? "") === ""
    readonly property string symbol: root.entry?.icon ?? ""
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

    readonly property var probe: ({
            role: "layout",
            axis: "y",
            gap: 0,
            align: "start"
        })

    component Space: Item {
        property int space

        readonly property var probe: ({
                role: "spacer",
                fill: false
            })

        width: space
        height: space
    }

    Column {
        id: top

        readonly property var probe: root.probe

        width: root.width

        // A page's one big mark, in the row's order: the row's picture once it has loaded, else its
        // symbol. An app shows its initial on the lg tile instead, its row's tile at the pane's
        // size, while its picture loads too.
        Item {
            width: K.Tokens.icon.s48
            height: K.Tokens.icon.s48

            Image {
                id: image

                anchors.fill: parent
                visible: status === Image.Ready
                asynchronous: true
                fillMode: Image.PreserveAspectFit
                sourceSize: Qt.size(Math.ceil(width * root.dpr), Math.ceil(height * root.dpr))
                source: root.entry?.picture ?? ""
            }

            K.Icon {
                objectName: "symbol"
                visible: !image.visible && root.symbol !== ""
                name: root.symbol
                size: K.Tokens.icon.s48
                color: K.Tokens.color.primary
            }

            // Made only while it shows: the pane changes with every move of the selection. Read off
            // the entry itself: `symbol` follows it a step later, and the tile would be made for that.
            Loader {
                active: !image.visible && root.entry?.icon === ""

                sourceComponent: K.IconTile {
                    objectName: "initialTile"
                    size: "Lg"
                    icon: ""
                    name: root.entry?.title ?? ""
                }
            }
        }

        Space {
            space: K.Tokens.space.s16
        }

        K.Text {
            width: top.width
            room: top.width
            maximumLines: 3
            text: root.entry?.title ?? ""
            style: K.Tokens.type.heading
        }

        Space {
            space: K.Tokens.space.s4
        }

        // Why the row can't run stands in its subtitle's place, as in the row.
        K.Text {
            width: top.width
            room: top.width
            maximumLines: 4
            visible: text !== ""
            text: root.runs ? root.entry?.subtitle ?? "" : root.entry.unavailable
            style: K.Tokens.type.body
            color: K.Tokens.color.on_surface_variant
        }

        Space {
            space: K.Tokens.space.s8
        }

        K.Text {
            room: top.width
            maximumLines: 1
            text: root.entry?.kind ?? ""
            style: K.Tokens.type.label
            color: K.Tokens.color.on_surface_variant
        }
    }

    Space {
        y: top.height
        space: K.Tokens.space.s24
    }

    // The Action panel as its key lists it: the row's own Actions, then the ones others offer under
    // the name of each. Those that don't fit whole 16 over the keys are left out, and every one
    // after them, a group's name with its first Action.
    Item {
        id: actionsRoom

        readonly property real room: keys.y - K.Tokens.space.s16 - y
        // Where each Action's line ends, under "Actions": its line, and over the first of a group
        // its name 8 more under the one above, each 8 under the last.
        readonly property var feet: {
            const list = root.entry?.actions ?? [];
            let foot = K.Tokens.type.label.line;
            return list.map((action, index) => {
                const heads = action.group !== "" && (index === 0 || list[index - 1].group !== action.group);
                foot += K.Tokens.space.s8 + (heads ? K.Tokens.space.s8 + K.Tokens.type.label.line + K.Tokens.space.s8 : 0) + K.Tokens.type.body.line;
                return foot;
            });
        }

        y: top.height + K.Tokens.space.s24
        width: root.width
        height: actions.height
        visible: (root.entry?.actions ?? []).length > 0

        Column {
            id: actions

            readonly property var probe: ({
                    role: "layout",
                    axis: "y",
                    gap: K.Tokens.space.s8,
                    align: "start"
                })

            width: parent.width
            spacing: K.Tokens.space.s8

            K.Text {
                text: "Actions"
                style: K.Tokens.type.label
                color: K.Tokens.color.on_surface_variant
            }

            Repeater {
                model: root.entry?.actions ?? []

                Column {
                    id: action

                    required property int index
                    required property var modelData
                    readonly property bool heads: modelData.group !== "" && (index === 0 || root.entry.actions[index - 1].group !== modelData.group)

                    width: actions.width
                    spacing: K.Tokens.space.s8
                    objectName: "paneAction"
                    visible: (actionsRoom.feet[action.index] ?? 0) <= actionsRoom.room

                    // A group's name over its Actions, 8 more under the row above.
                    Item {
                        readonly property var probe: root.probe

                        width: action.width
                        height: K.Tokens.space.s8 + K.Tokens.type.label.line
                        visible: action.heads

                        Space {
                            space: K.Tokens.space.s8
                        }

                        K.Text {
                            y: K.Tokens.space.s8
                            room: action.width
                            maximumLines: 1
                            text: action.modelData.group
                            style: K.Tokens.type.label
                            color: K.Tokens.color.on_surface_variant
                        }
                    }

                    Item {
                        readonly property var probe: ({
                                role: "layout",
                                axis: "x",
                                gap: K.Tokens.space.s8,
                                align: "centre"
                            })

                        width: action.width
                        height: K.Tokens.type.body.line

                        K.Text {
                            width: caps.visible ? caps.x - K.Tokens.space.s8 : parent.width
                            maximumLines: 1
                            text: action.modelData.title
                            color: action.index === 0 ? K.Tokens.color.on_surface : K.Tokens.color.on_surface_variant
                        }

                        // The Action's keys as keycaps, as tall as its title's line, at its end.
                        Row {
                            id: caps

                            readonly property var probe: ({
                                    role: "layout",
                                    axis: "x",
                                    gap: K.Tokens.space.s4,
                                    align: "centre"
                                })
                            readonly property var keys: action.modelData.keys ?? []

                            x: parent.width - width
                            visible: caps.keys.length > 0
                            spacing: K.Tokens.space.s4

                            Repeater {
                                model: caps.keys.length

                                K.Keycap {
                                    required property int index

                                    key: caps.keys[index] ?? ""
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // What is left over the keys.
    Item {
        readonly property var probe: ({
                role: "box"
            })
        readonly property real from: top.height + K.Tokens.space.s24 + actions.height

        y: from
        height: Math.max(0, root.height - K.Tokens.size.keycap - K.Tokens.space.s16 - from)
    }

    Space {
        y: root.height - K.Tokens.size.keycap - K.Tokens.space.s16
        space: K.Tokens.space.s16
    }

    K.KeyHints {
        id: keys

        y: root.height - K.Tokens.size.keycap
        room: root.width
        text: root.entry?.hints ?? ""
    }
}
