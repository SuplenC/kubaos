pragma Singleton
import QtQuick

// Stand-in for ShellState: the defaults, kept in memory only.
QtObject {
    property string animate: ""
    property bool bluetoothUnnamed: false
    property list<string> overviewLearned: []
}
