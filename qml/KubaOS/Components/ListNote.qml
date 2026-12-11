import QtQuick
import KubaOS.Components as K

// A note among a list's rows, where rows would be: `kubaos-ui`'s `list::list_note`. One line, a
// one-line row tall; `failed`, in `error`, for what went wrong. The keys pass over it.
Item {
    id: root

    property string text
    property bool failed: false

    readonly property bool fillWidth: true
    readonly property var probe: ({
            role: "component",
            name: "ListNote",
            variant: root.failed ? "failed" : "",
            fixed: {
                width: false,
                height: true
            }
        })

    implicitHeight: Tokens.size.row

    K.Text {
        x: Tokens.space.s12
        y: (Tokens.size.row - Tokens.type.body.line) / 2
        room: root.width - Tokens.space.s12
        text: root.text
        style: Tokens.type.body
        maximumLines: 1
        color: root.failed ? Tokens.color.error : Tokens.color.on_surface_variant
    }
}
