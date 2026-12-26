import QtQuick
import qs.services
import qs.modules.overview

// The keys of a screen's panels, round every panel the frame draws: Escape closes the one open.
// The Overview gives the keyboard back as it closes, and to a panel opened over it that takes the
// keyboard, so that panel's Escape is its own.
FocusScope {
    id: root

    focus: true
    Keys.onEscapePressed: Panels.close()

    Connections {
        target: Overview

        function onOpenChanged(): void {
            if (!Overview.open)
                root.forceActiveFocus();
        }
    }

    Connections {
        target: Panels

        function onCurrentChanged(): void {
            if (Overview.open && Panels.current !== "" && !Panels.quiet)
                root.forceActiveFocus();
        }

        function onQuietChanged(): void {
            if (Overview.open && Panels.current !== "" && !Panels.quiet)
                root.forceActiveFocus();
        }
    }
}
