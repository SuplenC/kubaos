pragma Singleton
import QtQuick

// Stand-in for Inhibitors: nothing holds the machine, unless a shot gives it the apps that won't
// quit (`blocking`, the Power menu page's Zed and kitty).
QtObject {
    property var blocking: []

    function read(): void {
    }
}
