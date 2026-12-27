import QtQuick
import KubaOS.Components as K

// An app's initial where a 16 symbol would stand, for an app with no icon: `kubaos-ui`'s menu item
// with `initial`. In `label`, in `color`, placed as an `IconTile`'s initial is.
Item {
    id: root

    property alias name: tile.name
    property color color: Tokens.color.on_surface

    readonly property var probe: ({
            role: "icon",
            name: "initial"
        })
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property QtObject style: Tokens.type.label

    implicitWidth: Tokens.icon.s16
    implicitHeight: Tokens.icon.s16

    // Never drawn: it picks the letter and the family that draws it.
    K.IconTile {
        id: tile

        visible: false
        icon: ""
        size: "Sm"
    }

    QtObject {
        id: font

        readonly property string family: tile.japanese(tile.letter) ? Tokens.font.jpNames : root.style.family
        readonly property int weight: root.style.weight
        readonly property int size: root.style.size
        readonly property int line: root.style.line
        readonly property bool tabular: false
    }

    Text {
        readonly property real advance: K.Advances.of(font, /[^\x00-\x7f]/.test(tile.letter), tile.letter)
        readonly property int wide: Math.ceil(advance * root.dpr - 1e-3)
        readonly property real middle: K.Ink.middle(font, tile.letter)
        readonly property int inkline: Math.floor(Math.round(root.height * root.dpr) / 2 + middle * root.style.size * root.dpr + 0.5)

        x: Math.round((Math.round(root.width * root.dpr) - wide) / 2) / root.dpr
        y: inkline / root.dpr - baselineOffset
        text: tile.letter
        color: root.color
        font.family: font.family
        font.weight: root.style.weight
        font.pixelSize: root.style.size
        font.hintingPreference: Font.PreferNoHinting
        renderType: Text.NativeRendering
    }
}
