import QtQuick
import KubaOS.Components as K

// A section's label among a list's rows: `kubaos-ui`'s `list::list_label`. The label `space.s12`
// in, as a row's words are near; after rows (`afterRows`) it stands `space.s12` clear of them
// besides the `space.s4` they carry. The keys pass over it.
Item {
    id: root

    property string text
    property bool afterRows: false

    readonly property bool fillWidth: true
    readonly property var probe: ({
            role: "component",
            name: "ListLabel",
            variant: root.afterRows ? "after-rows" : "",
            fixed: {
                width: false,
                height: true
            }
        })

    implicitHeight: words.y + Tokens.type.label.line

    K.Text {
        id: words

        x: Tokens.space.s12
        y: root.afterRows ? Tokens.space.s12 : 0
        room: root.width - Tokens.space.s12 * 2
        text: root.text
        style: Tokens.type.label
        maximumLines: 1
        color: Tokens.color.on_surface_variant
    }
}
