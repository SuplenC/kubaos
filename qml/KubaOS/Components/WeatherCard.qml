import QtQuick
import KubaOS.Components as K

// What the cards on a WeatherSky share (`HomeWeatherCard`, `WeatherBanner`, `CityCard`): the sky
// cut at the card's corners, its words over it, the press and the keyboard's light, and the plain
// surface a card without a reading is. Its height is its own; its width its owner's.
//
// A press lays a faint light over the sky, `on_picture` at `opacity.hover` under the pointer and at
// `opacity.press` held; on the plain surface it is the state layer. The focus line runs inside the
// card's edge, its glow cut by it.
K.Pressable {
    id: root

    default property alias content: words.data
    // Its component's name, which the geometry check reads.
    required property string name
    // What it has no reading for, on the plain surface: "city", with none set, or "connection".
    property string lacks: ""
    // Whether a press does something: its owner opens that place's weather.
    property bool pressable: false
    // Its words dimmed, an old reading's.
    property bool dimmed: false
    property int corner: Tokens.radius.content
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    // Its sky: `WeatherSky`'s own.
    property alias hour: sky.hour
    property alias weather: sky.weather
    property alias readings: sky.readings
    property alias still: sky.still
    property alias seed: sky.seed
    property alias reduced: sky.reduced
    property alias paused: sky.paused
    property alias moment: sky.moment
    property alias landOn: sky.landOn
    // Its sky and words taken to another card's place (`WeatherCarry`), its room kept, empty, until
    // its owner clears this or they are carried back.
    property bool emptied: false

    readonly property bool plain: root.lacks !== ""
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property alias sky: sky
    readonly property alias words: words
    // Where `words` lie at rest: `WeatherCarry` puts them back here.
    readonly property Item wordsHome: layer

    enabled: root.pressable && !root.emptied

    Rounded {
        id: cut

        anchors.fill: parent
        corner: root.corner
        visible: !root.emptied

        Rectangle {
            id: ground

            anchors.fill: parent
            visible: root.plain
            color: Tokens.color.surface_container
        }

        K.WeatherSky {
            id: sky

            anchors.fill: parent
            visible: !root.plain
        }

        K.FocusRing {
            shown: root.focused && root.pressable
            controlRadius: root.corner
            pressed: root.keyDown
            signs: root.signs
        }
    }

    Item {
        id: layer

        parent: root.plain ? ground : sky.over
        anchors.fill: parent

        K.ControlFace {
            control: root
            radius: 0
            visible: root.enabled
            fill: root.plain ? null : root.veil
        }

        Item {
            id: words

            readonly property var probe: ({
                    role: "component",
                    name: root.name,
                    variant: root.lacks !== "" ? `no ${root.lacks}` : root.dimmed ? "dimmed" : "",
                    fixed: {
                        width: false,
                        height: true
                    }
                })

            anchors.fill: parent
            opacity: root.dimmed ? Tokens.opacity.placeholder : 1
        }
    }

    readonly property var veil: {
        const clear = K.Look.alpha(Tokens.color.on_picture, 0);
        return {
            rest: clear,
            lit: clear,
            litOff: clear,
            pressed: K.Look.alpha(Tokens.color.on_picture, Tokens.opacity.press)
        };
    }
}
