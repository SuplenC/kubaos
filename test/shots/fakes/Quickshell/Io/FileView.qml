import QtQuick

// Stand-in for FileView: every file reads as missing, so nothing on the machine reaches a shot;
// read again, it says so.
QtObject {
    id: view

    property string path
    property bool watchChanges
    property bool printErrors
    property bool blockLoading
    property bool blockWrites
    property bool atomicWrites
    property bool preload
    signal loaded
    signal fileChanged
    signal loadFailed(var error)
    signal saved
    signal saveFailed(var error)

    function reload(): void {
        Qt.callLater(() => view.loadFailed(2));
    }

    function text(): string {
        return "";
    }

    function data(): var {
        return null;
    }

    function setText(text: string): void {
    }

    function waitForJob(): bool {
        return true;
    }
}
