pragma Singleton

import Quickshell

// What the Kotodama Daemon asks of the Command menu through another of the
// shell's `KotodamaSearch`es. The Daemon sends `kotodama toggle` and `open` to
// one Front end it takes for the menu, and before the menu has ever been shown
// that may be a search embedded elsewhere (the Keyboard tab's "Add a
// language…"). Such a search hands them on here, and the menu
// (modules/menu/Menu.qml) acts on them as on its own. The bar's button for the
// menu asks for it here too, and reads here whether it shows.
Singleton {
    // Whether the menu is on screen and not on its way out: the bar's button is lit while it is.
    property bool shown: false

    signal toggleRequested
    signal openRequested(string query)

    function toggle(): void {
        toggleRequested();
    }

    function open(query: string): void {
        openRequested(query);
    }
}
