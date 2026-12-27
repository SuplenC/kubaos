import QtQuick
import qs.services
import qs.modules.overview

// The keys of a screen's panels, round every panel the frame draws: Escape closes the one open.
// The Overview gives the keyboard back as it closes, and to a panel opened over it that takes the
// keyboard, so that panel's Escape is its own. While the power menu waits for the Overview to
// close, the keyboard goes to no panel: the last one used still holds its focus, hidden, and would
// take an Enter meant for the menu. Escape still closes it, which drops the menu asked for.
FocusScope {
    id: root

    focus: true
    Keys.onEscapePressed: Panels.close()

    // The keyboard back to the panels, or to nothing while the power menu waits.
    function take(): void {
        (Overview.powerMenuWaits ? waiting : root).forceActiveFocus();
    }

    // Takes every key but Escape, which goes on to close the panel.
    Item {
        id: waiting

        Keys.onPressed: event => event.accepted = event.key !== Qt.Key_Escape
    }

    Connections {
        target: Overview

        function onOpenChanged(): void {
            if (!Overview.open)
                root.take();
        }
    }

    Connections {
        target: Panels

        function onCurrentChanged(): void {
            if (Overview.open && Panels.current !== "" && !Panels.quiet)
                root.take();
        }

        function onQuietChanged(): void {
            if (Overview.open && Panels.current !== "" && !Panels.quiet)
                root.take();
        }
    }
}
