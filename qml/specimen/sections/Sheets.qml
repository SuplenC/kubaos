import QtQuick
import KubaOS.Components as K

// The components page's "Sheets" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/sheets.rs` draws with `kubaos-ui`, box for box.
K.Section {
    title: "Sheets"
    description: "A card floating on the desktop under the bar item that opened it: the shell's glass, the surface radius at every corner, and the item's light echoed along its top edge."

    K.Desk {
        id: stage

        readonly property bool fillWidth: true

        implicitHeight: K.Tokens.size.gap + sheet.contentHeight + K.Tokens.space.s48
        barFoot: 0

        Rectangle {
            parent: stage.glass
            z: -1
            anchors.fill: parent
            radius: K.Tokens.radius.surface
            color: K.Look.alpha(K.Tokens.color.surface_container_highest, K.Tokens.opacity.well)
        }

        // What the card stands under, in the place of a bar item.
        Item {
            id: item

            x: (stage.width - width) / 2
            width: K.Tokens.size.control_md
        }

        K.Sheet {
            id: sheet

            desk: stage
            under: item
            // Shown open, without the motion that opens it, and its light on no bar.
            shown: true
            progress: 1
            takesFocus: false
            animateSize: false
            contentWidth: K.Tokens.size.panel
            contentHeight: sheetBody.implicitHeight + 2 * K.Tokens.space.s16

            K.Stack {
                id: sheetBody

                x: K.Tokens.space.s16
                y: K.Tokens.space.s16
                width: parent.width - 2 * K.Tokens.space.s16
                fill: true
                gap: K.Tokens.space.s4

                K.Text {
                    text: "Control center"
                    style: K.Tokens.type.subheading
                }

                K.Text {
                    text: "It floats under its item."
                    style: K.Tokens.type.small
                    color: K.Tokens.color.on_surface_variant
                }
            }
        }
    }
}
