import QtQuick
import KubaOS.Components as K

// Every key a surface takes, grouped by what they do: `kubaos-ui`'s `shortcuts::shortcuts`. A
// popover on the glass at the control radius, `size.panel` wide, 12 inside, its groups 16 apart.
// A group's name is `label` in `on_surface_variant`, 4 over its rows; a row is at least a compact
// row tall, what its keys do in `body` filling its start and wrapping there, and its keycaps 4
// apart in one column at its end, 16 clear of the words. `ShortcutsButton` floats it over its
// button; on its own it is laid out where it is put (the specimen).
Item {
    id: root

    // The groups: `{name, keys: [[combination, does], …]}` each, a combination written `Ctrl+K`.
    property var groups: []
    // What lies behind the glass in its own window, which it blurs itself; null where the
    // compositor blurs what is behind the window, a surface of its own.
    property Item behind: null

    readonly property var probe: ({
            role: "component",
            name: "Shortcuts",
            variant: "",
            fixed: {
                width: true,
                height: false
            }
        })

    implicitWidth: card.implicitWidth
    implicitHeight: card.implicitHeight

    K.Popover {
        id: card

        width: implicitWidth
        height: implicitHeight
        glass: true
        behind: root.behind
        fixedWidth: Tokens.size.panel
        room: Tokens.size.panel

        K.Stack {
            fill: true
            gap: Tokens.space.s16

            Repeater {
                model: root.groups

                K.Stack {
                    id: group

                    required property var modelData

                    fill: true
                    gap: Tokens.space.s4

                    K.Text {
                        text: group.modelData.name
                        style: Tokens.type.label
                        color: Tokens.color.on_surface_variant
                    }

                    Repeater {
                        model: group.modelData.keys

                        K.Row {
                            id: shortcut

                            required property var modelData

                            fill: true
                            gap: Tokens.space.s16
                            align: "centre"
                            leastHeight: Tokens.size.row_compact

                            K.Text {
                                readonly property bool fillWidth: true

                                text: shortcut.modelData[1]
                                style: Tokens.type.body
                            }

                            K.Row {
                                gap: Tokens.space.s4
                                align: "centre"

                                Repeater {
                                    model: K.Keys.split(shortcut.modelData[0])

                                    K.Keycap {
                                        required property string modelData

                                        key: modelData
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
