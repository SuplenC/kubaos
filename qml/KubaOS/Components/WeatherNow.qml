import QtQuick
import KubaOS.Components as K

// The words of a card that says the weather now, home's and the banner's: the temperature large,
// and beside it the condition over one small line. The figures and the line stand on one baseline,
// as far above the card's bottom as the figures' ink stands in from its left.
Item {
    id: root

    property string temperature
    property string condition
    property string line
    // What the small line is, for `WeatherCarry`: a line of its own name on each card.
    required property string lineName

    readonly property int inset: Tokens.space.s16
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var pieces: [figure, said, small]

    anchors.fill: parent

    SkyText {
        id: figure

        name: "temperature"
        x: K.Look.snap(root.inset - K.Ink.left(style, text) * style.size, root.dpr)
        y: root.height - root.inset - baselineOffset
        text: root.temperature
        style: Tokens.type.hero_number
        centredFor: "00°"
    }

    SkyText {
        id: said

        name: "condition"
        x: small.x
        y: small.y - height
        text: root.condition
        style: Tokens.type.subheading
    }

    SkyText {
        id: small

        name: root.lineName
        x: figure.x + figure.width + Tokens.space.s16
        y: root.height - root.inset - baselineOffset
        text: root.line
        style: Tokens.type.small
    }
}
