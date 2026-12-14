import QtQuick
import KubaOS.Components as K

// A page's header: the Japanese accent over the title, the subtitle 8 under it where the surface
// has them, and buttons at its end. `kubaos-ui`'s `layout::header`.
//
// With buttons beside it the title and the subtitle are a block of their own, which the buttons are
// centred on; the accent stays over both.
K.Stack {
    id: root

    property string accent
    property string title
    // The line under the title, or null for none. A surface's headers have one always or never:
    // given, even empty, the line keeps its height, so nothing moves when its words change.
    property var subtitle: null
    // Buttons at the header's end, 8 apart. The header then takes all the width there is.
    property alias actions: buttons.data
    // One small button at the end of the title's own line instead: a Settings page's hold to reset
    // it all. The header then takes all the width there is.
    property alias trailing: titled.data

    readonly property bool beside: buttons.children.length > 0
    readonly property bool trails: titled.children.length > 1
    readonly property bool explained: root.subtitle !== null

    probe: ({
            role: "component",
            name: "Header",
            variant: "",
            fixed: {
                width: false,
                height: false
            }
        })

    component Title: K.Text {
        property bool fillWidth: false

        style: Tokens.type.title
        color: Tokens.color.on_surface
    }

    component Subtitle: K.Text {
        style: Tokens.type.body
        color: Tokens.color.on_surface_variant
    }

    K.Stack {
        K.Text {
            text: root.accent
            style: Tokens.type.accent
            color: Tokens.color.primary
        }

        Title {
            visible: !root.beside && !root.trails
            text: root.title
        }

        K.Row {
            id: titled

            visible: !root.beside && root.trails
            fill: true
            gap: Tokens.space.s16
            align: "centre"

            Title {
                fillWidth: true
                text: root.title
            }
        }

        K.Gap {
            visible: !root.beside && root.explained
            space: Tokens.space.s8
        }

        Subtitle {
            visible: !root.beside && root.explained
            text: root.subtitle ?? ""
        }

        K.Row {
            visible: root.beside
            fill: true
            gap: Tokens.space.s16
            align: "centre"

            K.Stack {
                fill: true

                Title {
                    text: root.title
                }

                K.Gap {
                    visible: root.explained
                    space: Tokens.space.s8
                }

                Subtitle {
                    visible: root.explained
                    text: root.subtitle ?? ""
                }
            }

            K.Row {
                id: buttons

                gap: Tokens.space.s8
                align: "centre"
            }
        }
    }
}
