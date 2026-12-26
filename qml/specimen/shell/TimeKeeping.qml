pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "../../../config/quickshell/modules/timekeeping" as TK
import "../../../config/quickshell/modules/timekeeping/keeping.js" as Keeping
import "timekeeping.js" as Things

// The "Shell only" page's time-keeping pill and sheet: the Time-keeping page's samples
// (`design/mockups/src/pages/shell/time-keeping.ts`), the shell's own parts with the mockup's
// things at its moment, so the mockup is held to what the shell draws.
K.Section {
    id: root

    title: "Time-keeping"
    description: "The bar's timers and alarms: the pill with a pinned countdown, a timer, an alarm today, the stopwatch, several at once, a timer ended and an alarm ringing; its sheet with everything, one timer, nothing, many, twenty laps, words it can't read, and ringing; the list's rows and the type box's readings alone; and the lock screen with a timer ended and an alarm ringing under its clock."

    K.Flow {
        gap: K.Tokens.space.s16

        Pill {
            things: [Things.VACATION]
        }

        Pill {
            things: [Things.TIMER]
        }

        Pill {
            things: [Things.TODAY]
        }

        Pill {
            things: [Things.WATCH]
        }

        Pill {
            things: [Things.TIMER, Things.WATCH, Things.TODAY, Things.VACATION]
        }

        Pill {
            things: Things.THINGS
        }

        Pill {
            things: Things.MANY
        }

        Pill {
            things: [Things.LAPS]
        }

        Pill {
            things: Things.RINGING_THINGS
            now: Things.RANG_NOW
            ringing: ({
                    key: Things.RANG.key,
                    since: Things.RANG.rang
                })
        }

        Pill {
            things: [Things.WEEKDAYS, Things.TIMER]
            ringing: ({
                    key: Things.WEEKDAYS.key,
                    since: Things.NOW - 40000
                })
        }

        Pill {
            things: Things.THINGS
            ringing: ({
                    key: Things.WEEKDAYS.key,
                    since: Things.NOW - 40000
                })
        }

        Repeater {
            model: ["Vacation", Things.LONG_NAME]

            delegate: Pill {
                required property string modelData

                things: [Object.assign({}, Things.VACATION, {
                        name: modelData
                    })]
            }
        }
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Sheet {}

        Sheet {
            things: [Things.TIMER]
        }

        Sheet {
            things: []
        }

        Sheet {
            things: Things.MANY
        }

        Sheet {
            things: [Things.LAPS]
        }

        Sheet {
            typed: "lunch"
            invalid: true
        }

        Sheet {
            things: Things.RINGING_THINGS
            now: Things.RANG_NOW
            ringing: ({
                    key: Things.RANG.key,
                    since: Things.RANG.rang
                })
        }

        Sheet {
            ringing: ({
                    key: Things.WEEKDAYS.key,
                    since: Things.NOW - 40000
                })
        }
    }

    // The list's rows and the type box alone, as the sheet holds them.
    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: [[Things.HOUR, Things.PASTA], [Things.TODAY, Things.WEEKDAYS, Things.SATURDAYS], [Things.RELEASE, Things.VACATION, Things.LAUNCH], [Things.WATCH], [Things.STOPPED], [Object.assign({}, Things.TIMER, {
                        name: "Tea"
                    })], [Object.assign({}, Things.TIMER, {
                        name: Things.LONG_NAME
                    })]]

            delegate: Sheet {
                required property var modelData

                things: modelData
            }
        }

        Repeater {
            model: ["pasta 10 min", "7:30 weekdays", "friday 17:00", "vacation 30 jan", "stopwatch"]

            delegate: Sheet {
                required property string modelData

                typed: modelData
            }
        }
    }

    // The lock screen at rest with what rings under its clock: a timer ended, Stop alone; an alarm
    // ringing, Snooze and Stop.
    K.Stack {
        gap: K.Tokens.space.s24

        LockRinging {
            thing: Things.RANG
            since: Things.RANG.rang
            now: Things.RANG_NOW
        }

        // At its own 7:30, looked at 40 s on.
        LockRinging {
            thing: Things.WEEKDAYS
            since: Things.WAKE_RANG
            now: Things.WAKE_RANG + 40000
        }
    }

    // The pill on a strip of the bar's glass, from `things` at `now`.
    component Pill: GlassStrip {
        id: strip

        property var things: []
        property real now: Things.NOW
        property var ringing: null

        K.Pill {
            id: pill

            interactive: true
            opens: true
            tooltip: "Timers and alarms"

            Repeater {
                model: Keeping.pillParts(strip.things, strip.now, strip.ringing)

                delegate: TK.PillPart {
                    required property var modelData

                    part: modelData
                    now: strip.now
                    ringing: strip.ringing
                    formats: Things.FORMATS
                    pill: pill
                    live: false
                }
            }
        }
    }

    // The sheet open under the pill, holding `things` at `now`, `typed` in its box.
    component Sheet: Corner {
        id: sample

        property var things: Things.THINGS
        property real now: Things.NOW
        property var ringing: null
        property string typed: ""
        property bool invalid: false
        readonly property real padding: K.Tokens.space.s8

        implicitHeight: K.Tokens.size.bar + sample.contentHeight + K.Tokens.space.s64
        contentWidth: K.Tokens.size.panel
        contentHeight: body.implicitHeight + sample.padding * 2

        panel: Item {
            TK.TimeKeepingBody {
                id: body

                x: sample.padding
                y: sample.padding
                width: sample.contentWidth - sample.padding * 2
                things: sample.things
                ringing: sample.ringing
                now: sample.now
                formats: Things.FORMATS
                live: false
                note: Things.SAID[sample.typed] ?? Things.TRY
                invalid: sample.invalid
                Component.onCompleted: body.box.text = sample.typed
            }
        }
    }

    // The lock on the Lock page's screen and wallpaper at the page's moment, `thing` ringing since
    // `since` under its clock.
    component LockRinging: K.Lock {
        id: shown

        property var thing
        property real since
        property real now
        readonly property string path: "../../../design/mockups/src/assets/lock/shinjuku-purple-hour"

        // design-allow(size): a sample's room, the Lock page's screen.
        implicitWidth: 1536
        // design-allow(size): a sample's room, the Lock page's screen.
        implicitHeight: 960
        held: true
        picture: Qt.resolvedUrl(`${shown.path}.jpg`)
        cutout: Qt.resolvedUrl(`${shown.path}-cutout.webp`)
        plate: Qt.resolvedUrl(`${shown.path}-plate.webp`)
        time: "14:44"
        place: "東京・水曜日"
        date: "Wednesday, 9 December"
        kanji: "水"
        barDate: "Wed 9 Dec"
        barDay: "Wed 9"
        whole: "Wednesday, 9 December 2026"
        notice: TK.RingBlock {
            thing: shown.thing
            since: shown.since
            now: shown.now
            formats: Things.FORMATS
            locked: true
        }
    }
}
