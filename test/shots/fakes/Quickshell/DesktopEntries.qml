pragma Singleton
import QtQuick

// Stand-in for Quickshell's DesktopEntries: no app is installed, so none names an icon.
QtObject {
    readonly property var applications: ({
            values: []
        })

    function heuristicLookup(name: string): var {
        return null;
    }
}
