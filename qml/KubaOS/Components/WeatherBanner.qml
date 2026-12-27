import QtQuick
import KubaOS.Components as K

// A city's weather now, or a day's, on a live sky at the head of the weather view: the temperature
// large, and the condition over "Feels like X° · high / low". It takes no press.
WeatherCard {
    id: root

    property string temperature
    property string condition
    property string feels
    property string high
    property string low

    readonly property var pieces: now.pieces

    name: "WeatherBanner"
    landOn: now.pieces
    implicitHeight: Tokens.size.weather_banner

    WeatherNow {
        id: now

        temperature: root.temperature
        condition: root.condition
        line: `Feels like ${root.feels} · ${root.high} / ${root.low}`
        lineName: "feels"
    }
}
