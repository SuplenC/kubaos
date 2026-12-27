import QtQuick
import KubaOS.Components as K

// Home's weather now on a live sky, what falls landing on its words: the temperature large, and the
// condition over "place · high / low". An old reading is dimmed and says its `age`. With no home
// city it asks for one on the plain surface, and after a day offline it says there is no
// connection.
WeatherCard {
    id: root

    property string place
    property string temperature
    property string condition
    property string high
    property string low
    // How old the reading is, offline: "2 h ago". Empty while it is fresh.
    property string age: ""

    readonly property var pieces: now.pieces

    name: "HomeWeatherCard"
    pressable: true
    dimmed: root.age !== ""
    landOn: now.pieces
    implicitHeight: Tokens.size.weather_card

    WeatherNow {
        id: now

        visible: !root.plain
        temperature: root.temperature
        condition: root.condition
        line: root.age !== "" ? `${root.place} · ${root.high} / ${root.low} · ${root.age}` : `${root.place} · ${root.high} / ${root.low}`
        lineName: "line"
    }

    K.Text {
        id: title

        visible: root.plain
        x: Tokens.space.s16
        y: small.visible ? small.y - height : parent.height - Tokens.space.s16 - baselineOffset
        text: root.lacks === "city" ? "Set your city" : "No connection"
        style: Tokens.type.subheading
        centredFor: text
    }

    K.Text {
        id: small

        visible: root.lacks === "connection"
        x: Tokens.space.s16
        y: parent.height - Tokens.space.s16 - baselineOffset
        text: root.place
        style: Tokens.type.small
        color: Tokens.color.on_surface_variant
        centredFor: text
    }
}
