import QtQuick
import KubaOS.Components as K

// A key drawn as a key: `kubaos-ui`'s `keycap::keycap`. 20 tall, as a line of body text, so it
// sits inline with body and caption text; the `keycap` type on the highest container, a hairline
// edge with a heavier bottom, the small radius, 4 either side of the key and never narrower than
// tall, so a one-letter key is square. A key whose sign the font has no glyph for (`⌃`, `⌥`, `⌘`)
// is its symbol at the `keycap` type's icon size, centred on a square key, so no key falls back to a
// font KubaOS doesn't ship.
//
// HAZARD: no layout primitives in here; the key is placed with token arithmetic. The Command
// menu's footer, Action panel and detail pane make their keycaps again as the selection moves, on
// the keystroke's frame.
Item {
    id: root

    // The key, as it is written on the keyboard: `Esc`, `K`, `↵`.
    property string key
    // On a menu's lit item, its key and its edge in the accent.
    property bool lit: false

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The symbol drawn for the key, or "" for a key written in letters.
    readonly property string symbol: ({
            "⌃": "keyboard_control_key",
            "⌥": "keyboard_option_key",
            "⌘": "keyboard_command_key"
        })[root.key] ?? ""
    readonly property color edge: root.lit ? Tokens.color.primary : Tokens.color.outline_variant
    readonly property var probe: ({
            role: "component",
            name: "Keycap",
            variant: "",
            fixed: {
                width: false,
                height: true
            }
        })

    implicitWidth: root.symbol === "" ? Math.max(Tokens.size.keycap, padded.width) : Tokens.size.keycap
    implicitHeight: Tokens.size.keycap

    // Faded on a disabled row or item, it fades as one picture: its edge never shows through its face.
    // HAZARD: the layer is in here, never on the key itself. Qt puts a layer's picture beside its
    // item, and the row the key is in would lay that out as one more key.
    Item {
        anchors.fill: parent
        layer.enabled: root.opacity > 0 && root.opacity < 1

        // The edge fills the whole key; the face stands on it one hairline short of the bottom, so
        // the edge shows a hairline at the top and sides and two at the bottom.
        Rectangle {
            anchors.fill: parent
            radius: Tokens.radius.small
            color: root.edge
        }

        Rectangle {
            width: parent.width
            height: parent.height - K.Look.hairline(root.dpr)
            radius: Tokens.radius.small
            color: Tokens.color.surface_container_highest
            border.width: K.Look.hairline(root.dpr)
            border.color: root.edge
        }

        // The key and the 4 either side of it, centred: the box iced's padded row is, which the
        // geometry check holds this to.
        K.Icon {
            visible: root.symbol !== ""
            x: K.Look.snap((root.width - Tokens.type.keycap.icon) / 2, root.dpr)
            y: K.Look.snap((root.height - Tokens.type.keycap.icon) / 2, root.dpr)
            name: root.symbol
            size: Tokens.type.keycap.icon
            color: root.lit ? Tokens.color.primary : Tokens.color.on_surface_variant
        }

        Item {
            id: padded

            visible: root.symbol === ""

            readonly property var probe: ({
                    role: "layout",
                    axis: "x",
                    gap: 0,
                    align: "start"
                })

            x: K.Look.snap((root.width - padded.width) / 2, root.dpr)
            width: label.implicitWidth + Tokens.space.s4 * 2
            height: label.implicitHeight

            K.Text {
                id: label

                x: Tokens.space.s4
                text: root.key
                style: Tokens.type.keycap
                color: root.lit ? Tokens.color.primary : Tokens.color.on_surface_variant
            }
        }
    }
}
