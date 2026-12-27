pragma Singleton
import QtQuick

QtObject {
    id: root

    // Whether the menu is on screen and not on its way out: the bar's button is lit while it is.
    property bool shown: false

    signal toggleRequested
    signal openRequested(string query)

    function toggle(): void {
        root.toggleRequested();
    }

    function open(query: string): void {
        root.openRequested(query);
    }
}
