import QtQuick
import KubaOS.Components as K

// The bar's clock, flat on the glass as every item is: the weekday's seal, the date, the time, and
// home's weather. The Lock's bar draws it too, for its rest clock to fly into. Only the shell draws
// a bar, so `kubaos-ui` has none.
//
// It is two press targets with nothing between them: the time's half (the seal, the date, the time)
// opens its card on the calendar, the weather's half on the weather, and activated(view) says
// which. While the card is open (`open`) the time sits in a capsule of `primary`, coming in over
// `short`; at rest the capsule gives its room back, so the time stands as plain as the date. The
// capsule's place is what the bar puts on the screen's middle, `capsuleMiddle` from the pill's
// start, whether it shows or not.
//
// The time is in the font's own proportional figures, centred in a slot as wide as the widest time
// it can show, so the pill keeps its width as the minutes turn.
//
// With `recording` merged in, on a narrow bar, the capsule stays filled in the recording's colours
// and its dot leads.
Item {
    id: root

    // The weekday's kanji, the date whole and without its month, and the time.
    property string kanji
    property string date
    property string day
    property string time
    // What its hint says: the date written out.
    property string whole
    // Home's weather: its symbol and the temperature, or empty with no home city.
    property string weatherSymbol
    property string temperature
    // Whether `time` is a 12-hour clock's, and the words that may follow it ("AM", "PM").
    property bool twelve: false
    property list<string> periods: []
    // What it shows, as far as a narrow bar has shed it.
    property bool seal: true
    // "full", "day" or "none".
    property string dateShown: "full"
    property bool weather: true
    property bool recording: false
    // The view its card is open on, "clock" or "weather", or empty.
    property string open: ""
    property bool interactive: true
    // A state shown whatever the pointer does, on the time's half: the specimen's view of them.
    property string preview: ""
    // How much of the time shows, and of the seal, the date and the weather round it, 0 to 1: the
    // lock's clock flies into the pill's time and out of it, and the rest comes and goes round it.
    property real timeShown: 1
    property real aroundShown: 1
    // The colour roles it draws in, by their names, over the tokens' own: a picture of a desktop in
    // its own wallpaper's scheme (the wallpaper picker's). Empty, the tokens'. The fixed palette's
    // roles are the same in every scheme.
    property var scheme: ({})
    readonly property color cold: root.scheme.cold ?? K.Tokens.color.cold
    readonly property color onCold: root.scheme.on_cold ?? K.Tokens.color.on_cold
    readonly property color primary: root.scheme.primary ?? K.Tokens.color.primary
    readonly property color onPrimary: root.scheme.on_primary ?? K.Tokens.color.on_primary
    readonly property color onSurface: root.scheme.on_surface ?? K.Tokens.color.on_surface
    readonly property color onSurfaceVariant: root.scheme.on_surface_variant ?? K.Tokens.color.on_surface_variant

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool hasWeather: root.weather && root.weatherSymbol !== "" && root.temperature !== ""
    // The two halves, which the bar's edge light lies under, and the one whose view is open.
    readonly property alias timeHalf: when
    readonly property alias weatherHalf: outside
    readonly property Item openHalf: root.open === "weather" && root.hasWeather ? outside : when
    readonly property real capsuleMiddle: when.x + parts.x + capsule.x + capsule.width / 2
    // The time's line, its top under the pill's, for the lock's clock to land on and leave from.
    readonly property real timeTop: when.y + parts.y + capsule.y + timeWords.y
    // How far the capsule has filled, 0 to 1: its fill, its room and the time's ink.
    property real filled: root.open !== "" || root.recording ? 1 : 0
    readonly property color plain: root.recording ? K.Tokens.color.on_error_container : root.onSurfaceVariant
    // The widest time it can show. Plain figures aren't kerned, so a time is as wide as its parts.
    readonly property real slot: {
        const widest = words => Math.max(0, ...words.map(each => K.Advances.of(K.Tokens.type.body, false, each)));
        const pad = n => String(n).padStart(2, "0");
        const hours = Array.from({
            length: root.twelve ? 12 : 24
        }, (_, hour) => root.twelve ? `${hour + 1}` : pad(hour));
        const minutes = Array.from({
            length: 60
        }, (_, minute) => `:${pad(minute)}`);
        return K.Look.snapUp(widest(hours) + widest(minutes) + widest(root.periods.map(each => ` ${each}`)), root.dpr);
    }
    readonly property var probe: ({
            role: "component",
            name: "ClockPill",
            variant: [root.seal ? "seal" : "", root.dateShown !== "none" ? `date ${root.dateShown}` : "", root.hasWeather ? "weather" : "", root.recording ? "recording" : ""].filter(Boolean).join(" "),
            fixed: {
                width: false,
                height: true
            }
        })

    signal activated(string view)

    // How wide the pill is with only these parts, its card shut: what a bar asks before it takes one
    // away, whatever is on its way in or out. `{ before, after }` the capsule's middle.
    function extents(seal: bool, date: string, weather: bool, recording: bool): var {
        const gap = K.Tokens.space.s8;
        const words = text => K.Look.snapUp(K.Advances.of(K.Tokens.type.body, /[^\x00-\x7f]/.test(text), text), root.dpr);
        const room = recording ? gap : 0;
        const lead = (recording ? K.Tokens.size.radio_dot + gap : 0) + (seal ? K.Tokens.size.bar_capsule + gap : 0) + (date === "none" ? 0 : words(date === "day" ? root.day : root.date) + gap);
        const shown = weather && root.weatherSymbol !== "" && root.temperature !== "";
        const trail = shown ? gap + K.Tokens.icon.s16 + K.Tokens.space.s4 + words(root.temperature) : 0;
        return {
            before: lead + room + root.slot / 2,
            after: root.slot / 2 + room + trail
        };
    }

    implicitWidth: root.hasWeather ? outside.x + outside.width : when.width
    implicitHeight: K.Tokens.size.bar_row

    Behavior on filled {
        NumberAnimation {
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }

    // A half: a press target as tall as the row, which the edge light answers.
    component Half: K.Pressable {
        // It opens a card, so the edge light goes to full as it is pressed.
        readonly property bool opens: true

        height: root.height
        enabled: root.interactive
        activeFocusOnTab: false
    }

    Item {
        id: dipped

        // How far its content is dipped: what a geometry dump lays it out without.
        readonly property real drawnScale: dipped.scale
        // The seal, the date, the time and the weather are one row to a geometry dump: the halves are
        // press targets, not parts.
        readonly property var probe: ({
                role: "layout",
                axis: "x",
                gap: K.Tokens.space.s8,
                align: "centre"
            })

        width: root.width
        height: root.height
        scale: when.down || outside.down ? K.Tokens.scale.press_dip : 1

        Behavior on scale {
            NumberAnimation {
                duration: K.Tokens.duration.micro
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        Half {
            id: when

            width: parts.implicitWidth
            preview: root.preview
            onActivated: root.activated("clock")

            K.Row {
                id: parts

                y: K.Look.centre(when.height - parts.implicitHeight, root.dpr)
                gap: K.Tokens.space.s8
                align: "centre"
                probe: null

                K.PillRoom {
                    shown: root.recording

                    Rectangle {
                        implicitWidth: K.Tokens.size.radio_dot
                        implicitHeight: K.Tokens.size.radio_dot
                        radius: K.Tokens.radius.full
                        color: K.Tokens.color.error
                    }
                }

                K.PillRoom {
                    shown: root.seal
                    opacity: root.aroundShown

                    Rectangle {
                        id: disc

                        readonly property var probe: ({
                                role: "box"
                            })

                        implicitWidth: K.Tokens.size.bar_capsule
                        implicitHeight: K.Tokens.size.bar_capsule
                        radius: K.Tokens.radius.full
                        color: root.recording ? K.Tokens.color.on_error_container : root.cold

                        K.Text {
                            x: K.Look.centre(disc.width - width, root.dpr)
                            y: K.Look.centre(disc.height - height, root.dpr)
                            text: root.kanji
                            style: K.Tokens.type.accent
                            color: root.recording ? K.Tokens.color.error_container : root.onCold
                        }
                    }
                }

                K.PillRoom {
                    shown: root.dateShown !== "none"
                    opacity: root.aroundShown

                    K.PillWords {
                        text: root.dateShown === "full" ? root.date : root.day
                        style: K.Tokens.type.body
                        color: root.plain
                    }
                }

                Item {
                    id: capsule

                    // Filled it is a box its neighbours stand off; at rest only the time in it is.
                    readonly property var probe: root.filled === 1 ? ({
                            role: "box"
                        }) : null

                    implicitWidth: root.slot + 2 * K.Tokens.space.s8 * root.filled
                    implicitHeight: K.Tokens.size.bar_capsule

                    Rectangle {
                        x: K.Tokens.space.s8 * root.filled - K.Tokens.space.s8
                        width: root.slot + 2 * K.Tokens.space.s8
                        height: parent.height
                        radius: K.Tokens.radius.full
                        color: root.recording ? K.Tokens.color.error : K.Look.alpha(root.primary, root.filled)
                    }

                    K.Text {
                        id: timeWords

                        x: K.Tokens.space.s8 * root.filled
                        y: K.Look.centre(parent.height - height, root.dpr)
                        width: root.slot
                        horizontalAlignment: Text.AlignHCenter
                        opacity: root.timeShown
                        text: root.time
                        color: root.recording ? K.Tokens.color.on_error : K.Look.mix(root.onSurface, root.onPrimary, root.filled)
                    }
                }
            }
        }

        Half {
            id: outside

            x: when.width + K.Tokens.space.s8
            width: sky.implicitWidth
            visible: root.hasWeather
            opacity: root.aroundShown
            onActivated: root.activated("weather")

            K.Row {
                id: sky

                fixedHeight: K.Tokens.size.bar_row
                gap: K.Tokens.space.s4
                align: "centre"

                K.Icon {
                    name: root.weatherSymbol
                    size: K.Tokens.icon.s16
                    color: root.plain
                }

                K.Text {
                    text: root.temperature
                    color: root.plain
                }
            }
        }
    }

    Loader {
        anchors.fill: parent
        active: root.interactive && root.whole !== ""

        sourceComponent: K.Hint {
            text: root.recording ? `Recording. ${root.whole}` : root.whole
            shown: when.hovered || outside.hovered || root.preview !== ""
        }
    }
}
