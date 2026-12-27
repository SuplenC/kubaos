import QtQuick
import KubaOS.Components as K

// Words on a WeatherSky: `Text` in `on_picture` over two shadows tight to its letters, one round
// them and one just under them, which hold it on any sky. A piece of a card's words, which
// `WeatherCarry` takes to the piece of the same `name` on another card.
//
// The shadows are drawn once and kept until the words change.
Item {
    id: root

    property string name
    property alias text: words.text
    property alias style: words.style
    property alias room: words.room
    property alias maximumLines: words.maximumLines
    // What its line is centred for: `Text.centredFor`.
    property string centredFor: root.text
    // Moved by this much while it is carried.
    property alias ride: ride

    // The shadows' lengths, in device pixels as the mockups draw them: the blur of the one round
    // the letters, and the other's drop and blur. The mockups ask for a drop of half a pixel, and
    // the browser, which sets letters on whole rows, draws it a whole one down.
    readonly property real edgeBlur: 1.5
    readonly property real dropDown: 1
    readonly property real dropBlur: 1
    // As far as a shadow reaches.
    readonly property int margin: Tokens.space.s4

    implicitWidth: words.implicitWidth
    implicitHeight: words.implicitHeight
    baselineOffset: words.baselineOffset
    transformOrigin: Item.TopLeft
    transform: Translate {
        id: ride
    }

    K.Text {
        id: words

        width: root.width
        height: root.height
        color: Tokens.color.on_picture
        centredFor: root.centredFor
    }

    ShaderEffectSource {
        id: picture

        sourceItem: words
        hideSource: true
        sourceRect: Qt.rect(-root.margin, -root.margin, root.width + 2 * root.margin, root.height + 2 * root.margin)
        visible: false
    }

    ShaderEffect {
        readonly property var source: picture
        readonly property vector4d room: Qt.vector4d(width, height, words.dpr, 0)
        // A CSS blur's deviation is half its length.
        readonly property vector4d edge: Qt.vector4d(0, root.edgeBlur / 2, Tokens.opacity.picture_text_edge, 0)
        readonly property vector4d drop: Qt.vector4d(root.dropDown, root.dropBlur / 2, Tokens.opacity.picture_text_drop, 0)
        readonly property color color: Tokens.color.shadow

        x: -root.margin
        y: -root.margin
        width: picture.sourceRect.width
        height: picture.sourceRect.height
        visible: root.text !== ""
        layer.enabled: true
        layer.smooth: true
        fragmentShader: "shaders/pictureshadow.frag.qsb"
    }
}
