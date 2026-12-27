import QtQuick
import KubaOS.Components as K

// A month as six weeks, each led by its ISO week number: `kubaos-ui`'s `calendar::calendar`. The
// first weekday is the month's own (the engine's, from the settings). Today is filled, the picked
// day ringed, a holiday dotted with its name in a hint; days of the months around are dimmed. The
// title between the arrows opens the year's twelve months, which cross-fade with the month's
// days. A new month slides in from the side it lies on.
//
// Its owner works the month out and keeps it: `moved`, `picked` and `pickedMonth` say what the
// user asked for, and the owner sets `month`, and `direction` before it for a move. The calendar
// keeps where the keyboard is: the days are one stop for Tab, as the year's months are, after the
// arrows and the title between them. A press of the pointer takes the keyboard from nothing.
Item {
    id: root

    // The month: `{ year, month, title, weekdays, weeks: [{ number, days: [{ date, day, inMonth,
    // today, weekend, holiday }] }] }`, as `kubaos-clock` replies with it.
    property var month: null
    // The picked day, by its `date`.
    property string selected: ""
    property bool yearView: false
    // Whether each week is led by its number.
    property bool weekNumbers: true
    // Whether a line under the month tells the week, today's lying on a soft band: the number of
    // the week the pointer is over, or today's.
    property bool weekLine: false
    // +1 when the month moved forward, -1 back: where the new one comes from.
    property int direction: 0
    // The day drawn with the keyboard on it, by its `date`, whatever has the keyboard: a sample's.
    property string lit: ""

    // The day the keyboard is on, by its `date`: the picked one, else today, until the keys or
    // the pointer move it.
    property string current: root.selected !== "" ? root.selected : root.today
    // The month of the year the keyboard is on, 1 to 12.
    property int currentMonth: 1
    // The month the keyboard's day has moved to, counted from year 0's first: the one shown, until
    // the owner has read the one the keys crossed into.
    property int heading: root.shownIndex

    readonly property int cell: Tokens.size.control_md
    readonly property int weekColumn: root.weekNumbers ? Tokens.size.control_sm : 0
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var monthNames: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"]
    readonly property int shownIndex: root.month ? root.month.year * 12 + root.month.month - 1 : 0
    // The row of the week today is in, -1 where the month doesn't show it, and today's date.
    readonly property int todaysRow: (root.month?.weeks ?? []).findIndex(week => week.days.some(day => day.today))
    readonly property string today: root.month?.weeks[root.todaysRow]?.days.find(day => day.today)?.date ?? ""
    readonly property var probe: ({
            role: "component",
            name: "Calendar",
            variant: [root.yearView ? "year" : "", root.weekNumbers ? "" : "unnumbered", root.weekLine ? "week line" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: true,
                height: true,
                holds: true
            }
        })

    signal picked(string date)
    signal moved(int months)
    signal pickedMonth(int month)

    implicitWidth: root.weekColumn + root.cell * 7
    implicitHeight: column.implicitHeight

    function relayout(): void {
        column.relayout();
    }

    // `date` read: its year, its month from 0 and its day.
    function read(date: string): var {
        const [year, month, day] = date.split("-").map(Number);
        return {
            year: year,
            month: month - 1,
            day: day
        };
    }

    function say(ms: real): string {
        return new Date(ms).toISOString().slice(0, 10);
    }

    // The date `by` days from `date`.
    function daysFrom(date: string, by: int): string {
        const from = root.read(date);
        return root.say(Date.UTC(from.year, from.month, from.day + by));
    }

    // The date `by` months from `date`, held to that month's last day.
    function monthsFrom(date: string, by: int): string {
        const from = root.read(date);
        const last = new Date(Date.UTC(from.year, from.month + by + 1, 0)).getUTCDate();
        return root.say(Date.UTC(from.year, from.month + by, Math.min(from.day, last)));
    }

    // The first or the last day of the week `current` is in, or it where the month doesn't show it.
    function weekEnd(last: bool): string {
        const week = (root.month?.weeks ?? []).find(week => week.days.some(day => day.date === root.current));
        return week ? week.days[last ? 6 : 0].date : root.current;
    }

    // Puts the keyboard on `date`, asking for its month where another shows.
    function reach(date: string): void {
        root.current = date;
        const at = root.read(date);
        const index = at.year * 12 + at.month;
        const by = index - root.heading;
        root.heading = index;
        if (by !== 0)
            root.moved(by);
    }

    function pick(date: string): void {
        root.current = date;
        root.picked(date);
    }

    // Opens the year, the keyboard going to its months where the calendar has it.
    function openYear(): void {
        const keyed = title.activeFocus || days.activeFocus;
        root.currentMonth = root.current !== "" ? root.read(root.current).month + 1 : 1;
        root.yearView = true;
        if (keyed)
            year.forceActiveFocus(Qt.TabFocusReason);
    }

    // Goes back to the month, the keyboard going to its days where the calendar has it.
    function leaveYear(): void {
        const keyed = title.activeFocus || year.activeFocus;
        root.yearView = false;
        if (keyed)
            days.forceActiveFocus(Qt.TabFocusReason);
    }

    function pickMonth(month: int): void {
        const at = root.shownIndex - (root.month?.month ?? 1) + month;
        if (root.current !== "") {
            const from = root.read(root.current);
            root.current = root.monthsFrom(root.current, at - from.year * 12 - from.month);
        }
        root.leaveYear();
        root.pickedMonth(month);
    }

    // A month the user moved to slides in; one read again (a new setting, midnight) just shows.
    onMonthChanged: {
        if (root.direction !== 0) {
            slide.side = root.direction;
            slide.restart();
        }
        root.direction = 0;
        root.heading = root.shownIndex;
    }
    onSelectedChanged: {
        if (root.selected !== "")
            root.current = root.selected;
    }

    // The months and the year view trade places, and a new month comes in: over `short`, settling.
    component Glide: NumberAnimation {
        duration: Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.emphasized_decel
    }

    K.Stack {
        id: column

        probe: null
        width: root.implicitWidth
        fill: true
        gap: Tokens.space.s8

        // The arrows at either end and the title between them, a small control tall.
        K.Row {
            fill: true
            align: "centre"

            K.IconButton {
                icon: "chevron_left"
                label: root.yearView ? qsTr("Last year") : qsTr("Last month")
                kind: "Text"
                size: "Sm"
                onActivated: root.moved(root.yearView ? -12 : -1)
            }

            // The arrows are as wide as each other, so the middle between them is the calendar's.
            Item {
                id: middle

                readonly property bool fillWidth: true

                implicitHeight: title.implicitHeight

                K.CalendarTitle {
                    id: title

                    x: K.Look.centre(middle.width - width, root.dpr)
                    width: implicitWidth
                    height: implicitHeight
                    words: root.yearView ? String(root.month?.year ?? "") : (root.month?.title ?? "")
                    open: root.yearView
                    onActivated: root.yearView ? root.leaveYear() : root.openYear()
                }
            }

            K.IconButton {
                icon: "chevron_right"
                label: root.yearView ? qsTr("Next year") : qsTr("Next month")
                kind: "Text"
                size: "Sm"
                onActivated: root.moved(root.yearView ? 12 : 1)
            }
        }

        Item {
            id: body

            readonly property bool fillWidth: true
            // How far the year has come in the month's place, 0 to 1.
            property real turned: root.yearView ? 1 : 0
            readonly property bool turning: turned > 0 && turned < 1
            // How far a lit day's glow reaches past the days, which fades with them.
            readonly property real glow: K.Look.glowBands(root.dpr) / root.dpr

            implicitHeight: Tokens.space.s24 + root.cell * 6
            clip: slide.running

            function relayout(): void {
                if (days.visible)
                    weekStack.relayout();
                if (year.visible)
                    months.relayout();
            }

            Behavior on turned {
                Glide {}
            }

            // A sideways turn of the wheel moves the month, or the year; one up or down scrolls
            // what the calendar is in.
            MouseArea {
                // The wheel's turn not yet a whole notch: a touchpad sends it in pieces.
                property real wheelTurn: 0

                anchors.fill: parent
                acceptedButtons: Qt.NoButton
                onWheel: wheel => {
                    const upright = wheel.modifiers & Qt.ShiftModifier && wheel.angleDelta.x === 0;
                    const across = upright ? wheel.angleDelta.y : wheel.angleDelta.x;
                    const down = upright ? wheel.angleDelta.x : wheel.angleDelta.y;
                    if (Math.abs(across) <= Math.abs(down)) {
                        wheel.accepted = false;
                        return;
                    }
                    // A wheel's notch is 120, positive to the left (Qt's QWheelEvent::angleDelta).
                    wheelTurn -= across;
                    const notches = Math.trunc(wheelTurn / 120);
                    if (notches === 0)
                        return;
                    wheelTurn -= notches * 120;
                    root.moved(notches * (root.yearView ? 12 : 1));
                }
            }

            // The weekdays' names, then the weeks, a row each: one stop for Tab.
            Item {
                id: days

                // Whether Enter or Space holds the keyboard's day down.
                property bool held: false
                // The row of the week the pointer is over, or -1.
                readonly property int pointedRow: pointer.hovered ? days.rowAt(pointer.point.position.y) : -1

                function rowAt(y: real): int {
                    const row = Math.floor((y - Tokens.space.s24) / root.cell);
                    return row >= 0 && row < 6 ? row : -1;
                }

                width: body.width
                height: body.height
                enabled: !root.yearView
                visible: !root.yearView || opacity > 0
                opacity: 1 - body.turned
                layer.enabled: body.turning
                layer.sourceRect: Qt.rect(-body.glow, -body.glow, days.width + 2 * body.glow, days.height + 2 * body.glow)
                activeFocusOnTab: !root.yearView
                onActiveFocusChanged: days.held = false

                Keys.onPressed: event => {
                    const k = event.key;
                    if (k === Qt.Key_Left || k === Qt.Key_H)
                        root.reach(root.daysFrom(root.current, -1));
                    else if (k === Qt.Key_Right || k === Qt.Key_L)
                        root.reach(root.daysFrom(root.current, 1));
                    else if (k === Qt.Key_Up || k === Qt.Key_K)
                        root.reach(root.daysFrom(root.current, -7));
                    else if (k === Qt.Key_Down || k === Qt.Key_J)
                        root.reach(root.daysFrom(root.current, 7));
                    else if (k === Qt.Key_PageUp || k === Qt.Key_PageDown)
                        root.reach(root.monthsFrom(root.current, k === Qt.Key_PageUp ? -1 : 1));
                    else if (k === Qt.Key_Home || k === Qt.Key_End)
                        root.reach(root.weekEnd(k === Qt.Key_End));
                    else if (k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space) {
                        if (!event.isAutoRepeat) {
                            days.held = true;
                            root.pick(root.current);
                        }
                    } else
                        return;
                    event.accepted = true;
                }
                Keys.onReleased: event => {
                    if (!event.isAutoRepeat)
                        days.held = false;
                }

                // The pointer moving onto a day puts the keyboard there. It reads the pointer's own
                // movement: a month sliding in under a still one moves nothing.
                HoverHandler {
                    id: pointer

                    onPointChanged: {
                        const row = days.pointedRow;
                        const weekday = Math.floor((point.position.x - root.weekColumn) / root.cell);
                        const day = root.month?.weeks[row]?.days[weekday];
                        if (pointer.hovered && day)
                            root.current = day.date;
                    }
                }

                Rectangle {
                    visible: root.weekLine && root.todaysRow >= 0
                    x: shift.x
                    y: Tokens.space.s24 + root.todaysRow * root.cell
                    width: parent.width
                    height: root.cell
                    radius: Tokens.radius.full
                    color: K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.hover)
                    opacity: weeks.opacity
                }

                K.Stack {
                    id: weekStack

                    width: days.width

                    K.Row {
                        K.CalendarText {
                            visible: root.weekNumbers
                            implicitWidth: root.weekColumn
                            implicitHeight: Tokens.space.s24
                            text: "Wk"
                            style: Tokens.type.caption
                            color: Tokens.color.on_surface_variant
                        }

                        Repeater {
                            model: root.month?.weekdays ?? []

                            K.CalendarText {
                                required property string modelData
                                required property int index

                                implicitWidth: root.cell
                                implicitHeight: Tokens.space.s24
                                text: modelData.slice(0, 2)
                                style: Tokens.type.label
                                color: root.month?.weeks[0]?.days[index]?.weekend ? Tokens.color.tertiary : Tokens.color.on_surface_variant
                            }
                        }
                    }

                    K.Stack {
                        id: weeks

                        opacity: slide.along
                        layer.enabled: slide.running
                        layer.sourceRect: Qt.rect(-body.glow, -body.glow, weeks.width + 2 * body.glow, weeks.height + 2 * body.glow)
                        transform: Translate {
                            id: shift

                            x: K.Motion.reduced ? 0 : K.Look.snap(slide.side * Tokens.space.s64 * slide.left, root.dpr)
                        }

                        Repeater {
                            model: root.month?.weeks ?? []

                            K.Row {
                                id: week

                                required property var modelData

                                K.CalendarText {
                                    visible: root.weekNumbers
                                    implicitWidth: root.weekColumn
                                    implicitHeight: root.cell
                                    text: String(week.modelData.number)
                                    style: Tokens.type.caption
                                    color: Tokens.color.on_surface_variant
                                }

                                Repeater {
                                    model: week.modelData.days

                                    K.CalendarDay {
                                        required property var modelData

                                        day: modelData
                                        picked: root.selected === modelData.date
                                        focused: root.lit === modelData.date || (days.activeFocus && root.current === modelData.date)
                                        keyDown: focused && days.held
                                        onActivated: root.pick(modelData.date)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // The year: twelve months, the one shown filled: one stop for Tab.
            Item {
                id: year

                width: body.width
                height: body.height
                enabled: root.yearView
                visible: root.yearView || opacity > 0
                opacity: body.turned
                layer.enabled: body.turning
                layer.sourceRect: Qt.rect(-body.glow, -body.glow, year.width + 2 * body.glow, year.height + 2 * body.glow)
                activeFocusOnTab: root.yearView

                // Moves the keyboard `by` months, held to the year's ends.
                function step(by: int): void {
                    root.currentMonth = Math.max(1, Math.min(12, root.currentMonth + by));
                }

                Keys.onPressed: event => {
                    const k = event.key;
                    if (k === Qt.Key_Left)
                        year.step(-1);
                    else if (k === Qt.Key_Right)
                        year.step(1);
                    else if (k === Qt.Key_Up)
                        year.step(-3);
                    else if (k === Qt.Key_Down)
                        year.step(3);
                    else if (k === Qt.Key_PageUp || k === Qt.Key_PageDown)
                        root.moved(k === Qt.Key_PageUp ? -12 : 12);
                    else if (k === Qt.Key_Escape)
                        root.leaveYear();
                    else if (k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space) {
                        if (!event.isAutoRepeat)
                            root.pickMonth(root.currentMonth);
                    } else
                        return;
                    event.accepted = true;
                }

                K.Grid {
                    id: months

                    y: K.Look.snap((year.height - height) / 2, root.dpr)
                    width: year.width
                    fill: true
                    columns: 3
                    gap: Tokens.space.s8

                    Repeater {
                        model: 12

                        K.CalendarMonth {
                            required property int index

                            name: root.monthNames[index]
                            shown: (root.month?.month ?? 0) === index + 1
                            focused: year.activeFocus && root.currentMonth === index + 1
                            onActivated: root.pickMonth(index + 1)
                        }
                    }
                }

                HoverHandler {
                    id: overYear

                    onPointChanged: {
                        if (!overYear.hovered)
                            return;
                        const at = year.mapToItem(months, point.position.x, point.position.y);
                        const index = Array.from(months.children).filter(kid => kid.name !== undefined).findIndex(kid => kid.contains(kid.mapFromItem(months, at.x, at.y)));
                        if (index >= 0)
                            root.currentMonth = index + 1;
                    }
                }
            }
        }

        // The week the pointer is over, or today's, starting where the days' discs do.
        Item {
            visible: root.weekLine
            implicitWidth: Tokens.space.s4 + told.implicitWidth
            implicitHeight: told.implicitHeight

            K.Text {
                id: told

                readonly property var week: root.month?.weeks[days.pointedRow >= 0 ? days.pointedRow : root.todaysRow]

                x: Tokens.space.s4
                text: told.week ? qsTr("Week %1").arg(told.week.number) : ""
                style: Tokens.type.small
                color: Tokens.color.on_surface_variant
            }
        }
    }

    // The new month comes in from the side it lies on.
    Glide {
        id: slide

        property int side: 1
        property real along: 1
        // What is left of the way, 1 to 0.
        readonly property real left: 1 - slide.along

        target: slide
        property: "along"
        from: 0
        to: 1
    }
}
