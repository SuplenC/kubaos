import QtQuick
import KubaOS.Components as K

// A sample in the room the Field page's fields fill, `size.menu` wide unless it says otherwise.
Item {
    id: root

    default property alias sample: stack.data
    property int roomWidth: K.Tokens.size.menu

    function relayout(): void {
        stack.relayout();
    }

    implicitWidth: root.roomWidth
    implicitHeight: stack.implicitHeight

    K.Stack {
        id: stack

        width: root.roomWidth
        height: implicitHeight
        room: root.roomWidth
        fill: true
        gap: K.Tokens.space.s8
    }
}
