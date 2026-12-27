pragma Singleton
import QtQuick

// Stand-in for SleepDrain: sleeps measured, the battery lasting 9 days asleep (a test may say
// none: -1 and empty).
QtObject {
    property real hoursAsleep: 216
    property string said: "about 9 days asleep"
}
