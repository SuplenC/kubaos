import QtQuick
import KubaOS.Components as K

// Another city on a still sky: its name over its time at the bottom left, its offset from home's
// clock at the bottom right on the time's baseline, and its temperature at the top right. A long
// name is cut with an ellipsis.
WeatherCard {
    id: root

    property string city
    // Its clock: "04:47".
    property string time
    property string temperature
    // How far its clock is from home's: "+8 h".
    property string offset

    readonly property int inset: Tokens.space.s12
    readonly property var pieces: [warmth, place, clock, ahead]

    name: "CityCard"
    still: true
    pressable: true
    corner: Tokens.radius.control
    implicitHeight: Tokens.size.city_card

    SkyText {
        id: warmth

        name: "temperature"
        // Its capitals' tops as far from the card's top as its ink is from the right.
        x: parent.width - root.inset - width
        y: K.Look.snap(root.inset - baselineOffset + K.Advances.capHeight(style), root.dpr)
        text: root.temperature
        style: Tokens.type.heading
        centredFor: "00°"
    }

    SkyText {
        id: place

        name: "name"
        x: root.inset
        y: clock.y - height
        width: parent.width - 2 * root.inset
        text: root.city
        style: Tokens.type.body
        room: width
        maximumLines: 1
    }

    SkyText {
        id: clock

        name: "time"
        x: root.inset + K.Look.snap(-K.Ink.left(style, text) * style.size, root.dpr)
        y: parent.height - root.inset - baselineOffset
        text: root.time
        style: Tokens.type.headline
    }

    SkyText {
        id: ahead

        name: "offset"
        x: parent.width - root.inset - width
        y: parent.height - root.inset - baselineOffset
        text: root.offset
        style: Tokens.type.small
    }
}
