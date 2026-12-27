pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "words.js" as Words

// What the clock's card holds, in two views, from the words `words.js` makes: the clock view (the
// time and the date beside home's weather card, the other cities' cards, the month and beside it
// the picked day) and the weather view a card turns it into (Back and the city's name, its banner,
// its warning, twelve hours, six tiles, the week, and where the forecast and the warnings come
// from). The column's
// width, the container padding at its sides and `space.s16` above and below, as tall as the view
// it holds.
//
// It reads no service, so the QML specimen draws it from the shots' stand-ins as the shell draws
// it from the system's; `ClockPopup` puts it on its card.
//
// The views turn as a panel's content changes view: to the weather, the clock view slides
// `space.s24` to the left and fades, and the weather view slides in from the right and fades in
// once it has gone; back, the same mirrored. The card's own live sky carries across (`WeatherCarry`),
// growing into the banner's place over `long` on `emphasized_decel`, or the banner's shrinking
// back into the card it came from, while the height eases from the one view's to the other's on
// the same curve. Reduced motion swaps the views.
K.Container {
    id: root

    // The view shown, "clock" or "weather", and whose weather that is: -1 home's, or a city's by
    // its place in `clock.cities`. Its owner sets the weather's words, then turns it.
    property string view: "clock"
    property int whose: -1
    // `words.js`' `clockView()` and `weatherView()`.
    property var clock: ({})
    property var weather: null
    // Whether a change of view turns with its motion: while the card is open.
    property bool turns: false
    // The skies held this many seconds in, the specimen's; -1 live.
    property real moment: -1
    // The warnings' credit's card shown whatever the pointer and the keyboard do: the specimen's
    // sample of it.
    property bool tipShown: false

    // A weather card pressed: home's (-1) or a city's.
    signal opened(int whose)
    signal back
    // The month: a day picked, a move by months, a month of the year picked.
    signal pickedDate(string date)
    signal moved(int months)
    signal pickedMonth(int month)
    // A day of the week picked in the weather view.
    signal pickedDay(int index)
    // The weather's source line was pressed: open `site`, its site.
    signal openedSource(string site)

    readonly property alias calendar: month
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Whether a turn is under way, and which way: the weather view arriving or leaving.
    property bool turning: false
    property bool toWeather: false
    // The two views' height while they turn, eased from the one's to the other's.
    property real between: 0
    readonly property bool weatherShown: root.view === "weather" || root.turning

    implicitWidth: K.Tokens.size.column + 2 * K.Tokens.containerPaddingAround(K.Tokens.size.column)
    room: root.implicitWidth

    onViewChanged: root.turn(root.view === "weather")

    // Turns to the weather or back, with its motion while the card turns; else at once.
    function turn(weather: bool): void {
        // A turn still carrying a sky puts it where it was going first.
        if (carry.carrying)
            carry.settle();
        swap.stop();
        if (!root.turns || K.Motion.reduced) {
            root.turning = false;
            root.landed();
            return;
        }
        root.toWeather = weather;
        root.between = (weather ? clockView : weatherLoader.item ?? clockView).implicitHeight;
        root.turning = true;
        clockView.shift = 0;
        clockView.presence = weather ? 1 : 0;
        if (weather && weatherLoader.item)
            weatherLoader.item.presence = 0;
        // The view arriving is drawn unseen first, so both are laid out when the sky's boxes are
        // read.
        root.Window.window?.frameSwapped.connect(root.start);
    }

    function start(): void {
        root.Window.window?.frameSwapped.disconnect(root.start);
        const shown = weatherLoader.item;
        if (!root.turning || !shown)
            return;
        const card = root.whose < 0 ? home : cities.cardAt(root.whose);
        if (card && !card.plain && card.visible) {
            if (root.toWeather)
                carry.carry(card, shown.banner);
            else
                carry.carry(shown.banner, card);
        }
        if (root.toWeather) {
            for (const each of [home, ...Array.from({
                    length: cities.count
                }, (_, i) => cities.cardAt(i))])
                if (each && each !== card)
                    each.paused = true;
        }
        growing.from = root.between;
        growing.to = (root.toWeather ? shown : clockView).implicitHeight;
        swap.leaving = root.toWeather ? clockView : shown;
        swap.arriving = root.toWeather ? shown : clockView;
        swap.toward = root.toWeather ? 1 : -1;
        swap.start();
    }

    // The turn done: the view shown alone, every sky going again.
    function landed(): void {
        root.turning = false;
        clockView.shift = 0;
        clockView.presence = root.view === "clock" ? 1 : 0;
        // The cities' cards are made after the view is first set, so some may not be there yet.
        const cards = Array.from({
            length: cities.count
        }, (_, i) => cities.cardAt(i)).filter(card => card);
        home.paused = false;
        for (const card of cards)
            card.paused = false;
        const shown = weatherLoader.item;
        if (shown) {
            shown.shift = 0;
            shown.presence = 1;
        }
        if (root.view === "clock") {
            home.emptied = false;
            for (const card of cards)
                card.emptied = false;
        }
    }

    Item {
        id: body

        readonly property bool fillWidth: true

        implicitHeight: (root.turning ? root.between : root.view === "weather" && weatherLoader.item ? weatherLoader.item.implicitHeight : clockView.implicitHeight) + 2 * K.Tokens.space.s16
        clip: root.turning

        // The clock view.
        View {
            id: clockView

            visible: root.view === "clock" || root.turning

            K.Row {
                gap: K.Tokens.space.s20
                fill: true
                probe: null

                K.Stack {
                    gap: K.Tokens.space.s4

                    K.Text {
                        text: root.clock.time ?? ""
                        style: K.Tokens.type.hero_number
                    }

                    K.Text {
                        text: root.clock.date ?? ""
                        style: K.Tokens.type.body_large
                        color: K.Tokens.color.on_surface_variant
                    }
                }

                K.HomeWeatherCard {
                    id: home

                    readonly property var told: root.clock.home ?? ({
                            lacks: "city"
                        })
                    readonly property bool fillWidth: true

                    lacks: home.told.lacks
                    place: home.told.place ?? ""
                    temperature: home.told.temperature ?? ""
                    condition: home.told.condition ?? ""
                    high: home.told.high ?? ""
                    low: home.told.low ?? ""
                    age: home.told.age ?? ""
                    hour: home.told.hour ?? 0
                    weather: home.told.weather ?? "clear"
                    readings: home.told.readings ?? ({})
                    seed: home.told.seed ?? 0
                    moment: root.moment
                    pressable: home.told.lacks !== "city"
                    onActivated: root.opened(-1)
                }
            }

            K.CityRow {
                id: cities

                cities: root.clock.cities ?? []
                onOpened: index => root.opened(index)
            }

            K.Row {
                gap: K.Tokens.space.s20
                fill: true
                probe: null

                K.Calendar {
                    id: month

                    month: root.clock.month ?? null
                    selected: root.clock.picked?.date ?? ""
                    weekNumbers: false
                    weekLine: true
                    onPicked: date => root.pickedDate(date)
                    onMoved: months => root.moved(months)
                    onPickedMonth: picked => root.pickedMonth(picked)
                }

                K.Stack {
                    readonly property var told: root.clock.picked ?? null

                    visible: told !== null
                    fill: true
                    gap: K.Tokens.space.s12

                    K.Text {
                        text: parent.told?.title ?? ""
                        style: K.Tokens.type.body_strong
                    }

                    K.DescriptionList {
                        readonly property bool fillWidth: true

                        facts: parent.told?.facts ?? []
                    }

                    K.Row {
                        visible: !!parent.told?.forecast
                        gap: K.Tokens.space.s8
                        align: "centre"

                        K.Icon {
                            name: parent.parent.told?.forecast?.symbol ?? ""
                            size: K.Tokens.type.body.icon
                            color: K.Tokens.color.on_surface_variant
                        }

                        K.Text {
                            text: parent.parent.told?.forecast?.line ?? ""
                            color: K.Tokens.color.on_surface_variant
                        }
                    }
                }
            }
        }

        // The weather view, made while it shows or turns.
        Loader {
            id: weatherLoader

            width: body.width
            active: root.weatherShown && root.weather !== null

            sourceComponent: View {
                id: weatherView

                readonly property var told: root.weather
                readonly property alias banner: banner

                K.Row {
                    gap: K.Tokens.space.s12
                    align: "centre"
                    fill: true

                    K.Button {
                        text: "Clock"
                        kind: "Text"
                        icon: "chevron_left"
                        size: "Sm"
                        onActivated: root.back()
                    }

                    K.Text {
                        text: weatherView.told.name
                        style: K.Tokens.type.heading
                    }
                }

                K.WeatherBanner {
                    id: banner

                    readonly property bool fillWidth: true
                    readonly property var told: weatherView.told.banner

                    hour: banner.told.hour
                    weather: banner.told.weather
                    readings: banner.told.readings
                    seed: banner.told.seed
                    moment: root.moment
                    temperature: banner.told.temperature
                    condition: banner.told.condition
                    feels: banner.told.feels
                    high: banner.told.high
                    low: banner.told.low
                }

                K.Banner {
                    id: warning

                    readonly property bool fillWidth: true
                    readonly property var told: weatherView.told.warning

                    visible: warning.told !== null
                    tone: "Warning"
                    icon: "warning"
                    title: warning.told?.title ?? ""
                    // A feed's words are plain: a bracket in them is no key.
                    body: warning.told && warning.wordsWidth > 0 ? Words.warningBody(warning.told, warning.wordsWidth, said => K.Advances.of(K.Tokens.type.body, /[^\x00-\x7f]/.test(said), said)) : ""
                    plain: true
                }

                K.Text {
                    visible: weatherView.told.warning === null && weatherView.told.warningLine !== ""
                    text: weatherView.told.warningLine
                    style: K.Tokens.type.small
                    color: K.Tokens.color.on_surface_variant
                    maximumLines: 1
                }

                K.Grid {
                    columns: weatherView.told.hours.length
                    probe: null

                    Repeater {
                        model: weatherView.told.hours

                        K.Stack {
                            required property var modelData

                            gap: K.Tokens.space.s4
                            centred: true

                            K.Text {
                                text: parent.modelData.label
                                style: K.Tokens.type.small
                                color: K.Tokens.color.on_surface_variant
                            }

                            K.Icon {
                                name: parent.modelData.symbol
                                size: K.Tokens.type.body.icon
                            }

                            K.Text {
                                text: parent.modelData.temperature
                                style: K.Tokens.type.body_strong
                            }

                            K.Text {
                                text: parent.modelData.rain
                                style: K.Tokens.type.small
                                color: K.Tokens.color.cold
                            }
                        }
                    }
                }

                K.Grid {
                    columns: 3
                    gap: K.Tokens.space.s8

                    Repeater {
                        model: weatherView.told.tiles

                        K.Card {
                            id: tile

                            required property var modelData

                            // A card's content stack, as every card's is, holding its header.
                            K.Stack {
                                fill: true
                                gap: K.Tokens.space.s16

                                K.CardHeader {
                                    icon: tile.modelData.symbol
                                    title: tile.modelData.value
                                    subtitle: tile.modelData.name
                                }
                            }
                        }
                    }
                }

                K.DayStrip {
                    readonly property bool fillWidth: true

                    days: weatherView.told.days
                    currentIndex: weatherView.told.day
                    onPicked: index => root.pickedDay(index)
                }

                // The sources' credits and links, as their licences and terms ask beside the data,
                // say no more than the line beside them until the pointer or the keyboard is on one.
                // The forecast's gives way to "Updated" when they don't all fit side by side; the
                // warnings' keeps its width, `space.s16` after it, with MeteoAlarm's disclaimer on
                // its card.
                K.Row {
                    fill: true
                    align: "centre"
                    yields: forecastCredit

                    Credit {
                        id: forecastCredit

                        words: weatherView.told.source
                        name: weatherView.told.sourceName
                        site: weatherView.told.site
                    }

                    K.Gap {
                        visible: weatherView.told.warningsCredit !== null
                        space: K.Tokens.space.s16
                    }

                    Credit {
                        id: warningsCredit

                        readonly property var told: weatherView.told.warningsCredit ?? ({})

                        visible: weatherView.told.warningsCredit !== null
                        words: warningsCredit.told.words ?? ""
                        name: warningsCredit.told.name ?? ""
                        site: warningsCredit.told.site ?? ""

                        K.Tooltip {
                            title: warningsCredit.told.tip ?? ""
                            body: warningsCredit.told.tipBody ?? ""
                            held: "end"
                            shown: warningsCredit.lit || root.tipShown
                            // Its glass blurs the clock card under it. Its own card floats on the
                            // window's content item, outside the clock card, so it never blurs
                            // itself; with no window it would lie inside, so it blurs nothing.
                            behind: root.Window.window ? root : null
                        }
                    }

                    K.Fill {}

                    K.Text {
                        text: weatherView.told.updated
                        style: K.Tokens.type.small
                        color: K.Tokens.color.on_surface_variant
                    }
                }
            }
        }

        K.WeatherCarry {
            id: carry

            anchors.fill: parent
            z: 1
        }
    }

    // The two views turning, each way a move of its own that runs forwards: the leaving view
    // slides away from the arriving one's side and fades over `micro`; the arriving one slides in
    // over `short`, `duration.swap_lag` later, and fades in over `duration.swap_fade` once the
    // leaving one is gone. The height eases over `long` meanwhile.
    ParallelAnimation {
        id: swap

        property View leaving
        property View arriving
        property int toward: 1

        onStarted: {
            swap.arriving.shift = swap.toward * K.Tokens.space.s24;
            swap.arriving.presence = 0;
        }
        onFinished: root.landed()

        NumberAnimation {
            id: growing

            target: root
            property: "between"
            duration: K.Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.emphasized_decel
        }

        NumberAnimation {
            target: swap.leaving
            property: "shift"
            to: -swap.toward * K.Tokens.space.s24
            duration: K.Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.emphasized_accel
        }

        NumberAnimation {
            target: swap.leaving
            property: "presence"
            to: 0
            duration: K.Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard_accel
        }

        SequentialAnimation {
            PauseAnimation {
                duration: K.Tokens.duration.swap_lag
            }

            NumberAnimation {
                target: swap.arriving
                property: "shift"
                to: 0
                duration: K.Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.emphasized_decel
            }
        }

        SequentialAnimation {
            PauseAnimation {
                duration: K.Tokens.duration.micro
            }

            NumberAnimation {
                target: swap.arriving
                property: "presence"
                to: 1
                duration: K.Tokens.duration.swap_fade
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }
    }

    // A view: its rows `space.s16` apart, `space.s16` under the card's top, slid and faded as it
    // turns.
    component View: K.Stack {
        // How far it is slid sideways, and how much of it shows.
        property real shift: 0
        property real presence: 1

        x: K.Look.snap(shift, root.dpr)
        y: K.Tokens.space.s16
        width: body.width
        room: body.width
        fill: true
        gap: K.Tokens.space.s16
        probe: null
        opacity: presence
    }

    // A source's credit: as wide as its words, its control reaching past them by a control's
    // padding and giving it back, so the line stands where it was and the ring stands off. A press,
    // Enter or Space opens `site`. What it holds (a tooltip) stands on its words.
    component Credit: Item {
        id: credit

        property string words
        property string name
        property string site
        property real room: Infinity
        // The pointer or the keyboard is on it.
        readonly property bool lit: control.hovered || control.focused

        implicitWidth: creditWords.implicitWidth
        implicitHeight: creditWords.implicitHeight

        K.Pressable {
            id: control

            anchors.fill: parent
            anchors.topMargin: -K.Tokens.space.s4
            anchors.bottomMargin: -K.Tokens.space.s4
            anchors.leftMargin: -K.Tokens.space.s8
            anchors.rightMargin: -K.Tokens.space.s8
            Accessible.role: Accessible.Link
            Accessible.name: credit.name
            onActivated: root.openedSource(credit.site)

            K.Text {
                id: creditWords

                x: K.Tokens.space.s8
                y: K.Tokens.space.s4
                room: credit.room
                maximumLines: 1
                text: credit.words
                style: K.Tokens.type.small
                color: control.hovered ? K.Tokens.color.on_surface : K.Tokens.color.on_surface_variant

                Behavior on color {
                    ColorAnimation {
                        duration: K.Tokens.duration.short
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: K.Tokens.easing.standard
                    }
                }
            }

            K.FocusRing {
                shown: control.focused
                controlRadius: K.Tokens.radius.control
                hot: true
                pressed: control.keyDown
            }
        }
    }
}
