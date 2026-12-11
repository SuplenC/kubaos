pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// The components page's "Calendars" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/calendars.rs` draws with `kubaos-ui`, box for box.
// The Calendar page's samples (`design/mockups/src/pages/molecules/calendar.ts`), with its words.
K.Section {
    id: root

    // Today, the picked day and the holiday the keyboard is on, as the shots' clock has them.
    readonly property string today: "2026-10-27"
    readonly property string picked: "2026-10-30"
    readonly property string holiday: "2026-11-11"
    // Poland's public holidays around the months shown.
    readonly property var holidays: ({
            "2026-11-01": "All Saints' Day",
            "2026-11-11": "National Independence Day",
            "2026-12-24": "Christmas Eve",
            "2026-12-25": "Christmas Day",
            "2026-12-26": "Second Day of Christmas",
            "2027-01-01": "New Year's Day",
            "2027-01-06": "Epiphany"
        })
    readonly property var monthNames: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
    readonly property var october: root.laidOut(2026, 10, 1, root.holidays)

    // The ISO week number of the week with the day `ms`, a Thursday, in it.
    function weekOf(ms: real): int {
        const year = new Date(ms).getUTCFullYear();
        return 1 + Math.floor((ms - Date.UTC(year, 0, 1)) / (7 * 86400000));
    }

    // `month` of `year`, its weeks from the `first` weekday, 0 Sunday, with its `holidays`.
    function laidOut(year: int, month: int, first: int, holidays: var): var {
        const names = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
        const before = (new Date(Date.UTC(year, month - 1, 1)).getUTCDay() - first + 7) % 7;
        const at = index => Date.UTC(year, month - 1, 1 - before + index);
        const day = index => {
            const date = new Date(at(index));
            const said = date.toISOString().slice(0, 10);
            return {
                date: said,
                day: date.getUTCDate(),
                inMonth: date.getUTCMonth() === month - 1,
                today: said === root.today,
                weekend: date.getUTCDay() % 6 === 0,
                holiday: holidays[said] ?? ""
            };
        };
        return {
            year: year,
            month: month,
            title: `${root.monthNames[month - 1]} ${year}`,
            weekdays: Array.from({
                length: 7
            }, (_, column) => names[(first + column) % 7]),
            weeks: Array.from({
                length: 6
            }, (_, week) => ({
                        number: root.weekOf(at(week * 7 + (4 - first + 7) % 7)),
                        days: Array.from({
                            length: 7
                        }, (_, column) => day(week * 7 + column))
                    }))
        };
    }

    // The day `date` of `month`.
    function dayOf(month: var, date: string): var {
        for (const week of month.weeks) {
            const found = week.days.find(day => day.date === date);
            if (found)
                return found;
        }
        return null;
    }

    title: "Calendars"
    description: "A month as six weeks led by their week numbers, today filled, the picked day ringed and holidays dotted; the title opens the year. Then its week told by a line, and each of its controls in its states."

    component Shelf: K.Stack {
        id: shelf

        property string name
        default property alias samples: samples.data

        gap: K.Tokens.space.s8

        K.Text {
            text: shelf.name
            style: K.Tokens.type.label
            color: K.Tokens.color.on_surface_variant
        }

        K.Flow {
            id: samples

            gap: K.Tokens.space.s48
        }
    }

    // A control of a calendar's in the state `of` its row.
    component Sample: K.CalendarDay {
        required property Controls of

        preview: of.preview
        focused: of.lit
        signs: of.signs
    }

    component SampleMonth: K.CalendarMonth {
        required property Controls of

        fillWidth: false
        implicitWidth: K.Tokens.size.button_least_lg
        preview: of.preview
        focused: of.lit
        signs: of.signs
    }

    component SampleTitle: K.CalendarTitle {
        required property Controls of

        preview: of.preview
        focused: of.lit
        signs: of.signs
    }

    // Every control of a calendar's in one state.
    component Controls: K.Stack {
        id: controls

        property string name
        property string preview: ""
        property bool lit: false
        property real signs: K.Look.signs

        gap: K.Tokens.space.s8

        K.Text {
            text: controls.name
            style: K.Tokens.type.label
            color: K.Tokens.color.on_surface_variant
        }

        K.Row {
            gap: K.Tokens.space.s16
            align: "centre"

            Sample {
                of: controls
                day: root.dayOf(root.october, "2026-10-14")
            }

            Sample {
                of: controls
                day: root.dayOf(root.october, "2026-10-17")
            }

            Sample {
                of: controls
                day: root.dayOf(root.october, root.today)
            }

            Sample {
                of: controls
                day: root.dayOf(root.october, root.picked)
                picked: true
            }

            Sample {
                of: controls
                day: root.dayOf(root.october, "2026-11-02")
            }

            SampleMonth {
                of: controls
                name: "Mar"
            }

            SampleMonth {
                of: controls
                name: "Oct"
                shown: true
            }

            SampleTitle {
                of: controls
                words: "October 2026"
            }

            SampleTitle {
                of: controls
                words: "2026"
                open: true
            }

            Sample {
                of: controls
                day: root.dayOf(root.laidOut(2026, 11, 1, root.holidays), root.holiday)
            }
        }
    }

    K.Stack {
        gap: K.Tokens.space.s40

        Shelf {
            name: "A month, and its year"

            K.Calendar {
                month: root.october
                selected: root.picked
            }

            K.Calendar {
                month: root.october
                selected: root.picked
                yearView: true
            }

            K.Calendar {
                month: root.laidOut(2026, 10, 0, root.holidays)
                selected: root.picked
            }
        }

        Shelf {
            name: "The keyboard on a holiday"

            K.Calendar {
                month: root.laidOut(2026, 11, 1, root.holidays)
                lit: root.holiday
            }
        }

        Shelf {
            name: "Other months"

            K.Calendar {
                month: root.laidOut(2027, 2, 1, root.holidays)
            }

            K.Calendar {
                month: root.laidOut(2026, 8, 1, root.holidays)
            }

            K.Calendar {
                month: root.laidOut(2026, 9, 1, root.holidays)
            }

            K.Calendar {
                month: root.laidOut(2026, 10, 1, {})
                selected: root.picked
            }
        }

        Shelf {
            name: "Its week told by a line"

            K.Calendar {
                month: root.october
                selected: root.picked
                weekNumbers: false
                weekLine: true
            }
        }

        Controls {
            name: "Resting"
        }

        Controls {
            name: "Hovered"
            preview: "hovered"
        }

        Controls {
            name: "Pressed"
            preview: "pressed"
        }

        Controls {
            name: "Lit"
            lit: true
        }

        Controls {
            name: "Signs off"
            lit: true
            signs: 0
        }
    }
}
