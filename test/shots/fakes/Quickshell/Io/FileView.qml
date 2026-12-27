import QtQuick
import "files.js" as Files

// Stand-in for FileView: every file reads as missing, so nothing on the machine reaches a shot;
// read again, it says so. A test can give a path a text of its own (`files.js`), which it reads.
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
        Qt.callLater(() => view.path in Files.texts ? view.loaded() : view.loadFailed(2));
    }

    function text(): string {
        return Files.texts[view.path] ?? "";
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
