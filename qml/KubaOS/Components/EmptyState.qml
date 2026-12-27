import QtQuick
import KubaOS.Components as K

// A place with nothing in it, centred in a column `size.column` wide at most: a 32 icon, 12 below
// it a `subheading` title, 4 below that a `body` line saying what to do, and 16 below that an
// optional action. Its words wrap, centred. Never a bare "No items". `kubaos-ui`'s
// `empty::empty_state`.
Item {
    id: root

    property string icon
    property string title
    property string body
    // The action under the words, or none.
    property Component action: null
    // The widest it may grow, offered by its parent.
    property real room: Infinity

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "EmptyState",
            variant: root.action ? "action" : "",
            fixed: {
                width: false,
                height: false
            }
        })

    function relayout(): void {
        column.relayout();
    }

    implicitHeight: column.implicitHeight

    // Each column is as wide as what it holds, until its words break and take all its room.
    component Parts: K.Stack {
        centred: true
        fill: false
    }

    Parts {
        id: column

        readonly property real most: Math.min(root.width, Tokens.size.column)

        x: K.Look.centre(root.width - width, root.dpr)
        width: column.fillWidth ? column.most : column.implicitWidth
        room: column.most
        gap: Tokens.space.s16

        Parts {
            gap: Tokens.space.s12

            K.Icon {
                name: root.icon
                size: Tokens.icon.s32
                color: Tokens.color.on_surface_variant
            }

            Parts {
                gap: Tokens.space.s4

                K.CentredText {
                    text: root.title
                    style: Tokens.type.subheading
                    color: Tokens.color.on_surface
                }

                K.CentredText {
                    text: root.body
                    style: Tokens.type.body
                    color: Tokens.color.on_surface_variant
                }
            }
        }

        Loader {
            visible: root.action !== null
            active: root.action !== null
            sourceComponent: root.action
        }
    }
}
