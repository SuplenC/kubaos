import QtQuick
import KubaOS.Components as K

// The line over a drawer of rows: `kubaos-ui`'s `list::list_disclosure`. What the drawer holds,
// then a button saying Hide while it is `open` and Show while it isn't, its chevron turning with
// it. A press anywhere on it is the button's. The keys reach it as they reach a row, lighting its
// button (`selected`).
K.Pressable {
    id: root

    property string text
    property bool open: false
    // The line the keyboard is on.
    property bool selected: false

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "ListDisclosure",
            variant: root.open ? "open" : "",
            fixed: {
                width: false,
                height: true
            }
        })

    implicitHeight: Tokens.size.row
    activeFocusOnTab: false

    K.Text {
        x: Tokens.space.s12
        y: K.Look.centre(root.height - Tokens.type.body.line, root.dpr)
        room: toggle.x - Tokens.space.s8 - x
        text: root.text
        style: Tokens.type.body
        maximumLines: 1
        color: Tokens.color.on_surface_variant
    }

    K.Button {
        id: toggle

        x: root.width - width
        y: K.Look.centre(root.height - height, root.dpr)
        text: root.open ? qsTr("Hide") : qsTr("Show")
        alternatives: [qsTr("Show"), qsTr("Hide")]
        kind: "Text"
        size: "Sm"
        disclosure: true
        open: root.open
        focused: root.selected
        preview: root.down ? "pressed" : root.pointerOver ? "hovered" : ""
        activeFocusOnTab: false
        onActivated: root.activated()
    }
}
