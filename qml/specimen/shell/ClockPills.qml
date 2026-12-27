pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// The "Shell only" page's clock pills: the ClockPill page's samples and the Bar contents page's
// (`design/mockups/src/pages/shell/bar-contents.ts`), with their words.
K.Section {
    id: root

    title: "ClockPill"
    description: "The bar's clock: resting, open on its calendar and on its weather, then as a narrow bar sheds it: no weather, the date without its month, no date, a recording merged in, no seal."

    component Clock: K.ClockPill {
        kanji: "火"
        date: "Tue 27 Oct"
        day: "Tue 27"
        time: "21:47"
        whole: "Tuesday, 27 October 2026"
        weatherSymbol: "partly_cloudy_night"
        temperature: "12°"
    }

    K.Flow {
        gap: K.Tokens.space.s16

        GlassStrip {
            Clock {}
        }

        GlassStrip {
            lit: pressed.timeHalf

            Clock {
                id: pressed

                preview: "pressed"
            }
        }

        GlassStrip {
            lit: calendar.openHalf
            opened: true

            Clock {
                id: calendar

                open: "clock"
            }
        }

        GlassStrip {
            lit: weather.openHalf
            opened: true

            Clock {
                id: weather

                open: "weather"
            }
        }

        Repeater {
            model: [[true, "full", false, false], [true, "day", false, false], [true, "none", false, false], [true, "none", false, true], [false, "none", false, true], [false, "none", false, false], [true, "full", true, true]]

            GlassStrip {
                id: shed

                required property var modelData

                Clock {
                    seal: shed.modelData[0]
                    dateShown: shed.modelData[1]
                    weather: shed.modelData[2]
                    recording: shed.modelData[3]
                }
            }
        }
    }

    // Apart from the rest, with room for its hint.
    Item {
        implicitWidth: hovered.implicitWidth
        implicitHeight: hovered.implicitHeight + K.Tokens.space.s48

        GlassStrip {
            id: hovered

            width: implicitWidth
            height: implicitHeight
            lit: pointed.timeHalf

            Clock {
                id: pointed

                preview: "hovered"
            }
        }
    }
}
