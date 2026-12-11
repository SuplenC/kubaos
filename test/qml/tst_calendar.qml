pragma ComponentBehavior: Bound

import QtQuick
import QtTest
import KubaOS.Components as K

// The Calendar's and the DayStrip's keys, and what they ask of their owner.
Item {
    id: host

    // design-allow(size): a test's fixture, not a design value.
    width: 800
    // design-allow(size): a test's fixture, not a design value.
    height: 800

    // October 2026 from Monday, its days with their dates.
    function october(): var {
        return {
            year: 2026,
            month: 10,
            title: "October 2026",
            weekdays: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
            weeks: Array.from({
                length: 6
            }, (_, week) => ({
                        number: 40 + week,
                        days: Array.from({
                            length: 7
                        }, (_, weekday) => {
                            const date = new Date(Date.UTC(2026, 8, 28 + week * 7 + weekday));
                            const said = date.toISOString().slice(0, 10);
                            return {
                                date: said,
                                day: date.getUTCDate(),
                                inMonth: date.getUTCMonth() === 9,
                                today: said === "2026-10-27",
                                weekend: weekday > 4,
                                holiday: ""
                            };
                        })
                    }))
        };
    }

    K.Calendar {
        id: calendar

        month: host.october()
    }

    K.DayStrip {
        id: strip

        // design-allow(size): a test's fixture, not a design value.
        y: 400
        // design-allow(size): a test's fixture, not a design value.
        width: 560
        height: implicitHeight
        days: ["Today", "Wed", "Thu"].map(name => ({
                    name: name,
                    symbol: "rainy",
                    high: "14°",
                    low: "7°"
                }))
        onPicked: index => currentIndex = index
    }

    SignalSpy {
        id: picked

        target: calendar
        signalName: "picked"
    }

    SignalSpy {
        id: moved

        target: calendar
        signalName: "moved"
    }

    SignalSpy {
        id: pickedMonth

        target: calendar
        signalName: "pickedMonth"
    }

    TestCase {
        name: "Calendar"
        when: windowShown

        // Tab goes over the arrows and the title to the days.
        function focusDays(): void {
            calendar.forceActiveFocus();
            for (let i = 0; i < 4; i++)
                keyClick(Qt.Key_Tab);
        }

        function init(): void {
            calendar.yearView = false;
            calendar.month = host.october();
            calendar.current = "2026-10-15";
            focusDays();
            picked.clear();
            moved.clear();
            pickedMonth.clear();
        }

        function test_tab_stops_at_the_arrows_the_title_and_the_days(): void {
            keyClick(Qt.Key_Right);
            compare(calendar.current, "2026-10-16");
            keyClick(Qt.Key_Backtab);
            keyClick(Qt.Key_Backtab);
            keyClick(Qt.Key_Return);
            compare(calendar.yearView, true);
            calendar.leaveYear();
        }

        function test_the_arrows_move_a_day_and_a_week(): void {
            keyClick(Qt.Key_Right);
            keyClick(Qt.Key_J);
            compare(calendar.current, "2026-10-23");
            keyClick(Qt.Key_Left);
            keyClick(Qt.Key_Up);
            compare(calendar.current, "2026-10-15");
            compare(moved.count, 0);
        }

        function test_home_and_end_reach_the_weeks_ends(): void {
            keyClick(Qt.Key_End);
            compare(calendar.current, "2026-10-18");
            keyClick(Qt.Key_Home);
            compare(calendar.current, "2026-10-12");
        }

        function test_crossing_a_month_asks_for_it_once(): void {
            calendar.current = "2026-10-31";
            keyClick(Qt.Key_Right);
            keyClick(Qt.Key_Right);
            compare(calendar.current, "2026-11-02");
            compare(moved.count, 1);
            compare(moved.signalArguments[0][0], 1);
        }

        function test_a_month_away_is_held_to_its_last_day(): void {
            calendar.current = "2026-10-31";
            keyClick(Qt.Key_PageDown);
            compare(calendar.current, "2026-11-30");
            compare(moved.count, 1);
        }

        function test_enter_picks_the_keyboards_day(): void {
            keyClick(Qt.Key_Return);
            compare(picked.count, 1);
            compare(picked.signalArguments[0][0], "2026-10-15");
        }

        function test_the_years_keys_move_by_the_month_and_pick_one(): void {
            calendar.openYear();
            compare(calendar.currentMonth, 10);
            keyClick(Qt.Key_Up);
            keyClick(Qt.Key_Right);
            compare(calendar.currentMonth, 8);
            keyClick(Qt.Key_Return);
            compare(pickedMonth.signalArguments[0][0], 8);
            compare(calendar.yearView, false);
            compare(calendar.current, "2026-08-15");
        }

        function test_escape_leaves_the_year(): void {
            calendar.openYear();
            keyClick(Qt.Key_Escape);
            compare(calendar.yearView, false);
            keyClick(Qt.Key_Right);
            compare(calendar.current, "2026-10-16");
        }

        function test_only_a_sideways_turn_of_the_wheel_moves_the_month(): void {
            mouseWheel(calendar, 100, 200, 0, -120);
            compare(moved.count, 0);
            mouseWheel(calendar, 100, 200, -120, 0);
            compare(moved.count, 1);
            compare(moved.signalArguments[0][0], 1);
        }

        function test_the_day_strip_picks_the_day_beside_and_stops_at_its_ends(): void {
            strip.currentIndex = 0;
            strip.forceActiveFocus();
            keyClick(Qt.Key_Left);
            compare(strip.currentIndex, 0);
            keyClick(Qt.Key_L);
            compare(strip.currentIndex, 1);
            keyClick(Qt.Key_End);
            keyClick(Qt.Key_Right);
            compare(strip.currentIndex, 2);
            keyClick(Qt.Key_Home);
            compare(strip.currentIndex, 0);
        }
    }
}
