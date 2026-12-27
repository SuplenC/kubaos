pragma Singleton
import QtQuick

// The commands a test holds: with `holding` on, every Process started waits here, run by nothing
// and running as the real one does, until the test ends it with what it printed and its exit code
// (`finish`). Off, a Process runs as `Commands` says. A service that asks whether its Process is
// running is tested so, as one `Commands.held` holds reads as not running.
QtObject {
    id: root

    property bool holding: false
    // The Processes waiting, in the order they started.
    property var waiting: []

    function hold(process: var): void {
        root.waiting = root.waiting.concat([process]);
    }

    // Each waiting command, its words joined by spaces.
    function commands(): var {
        return root.waiting.map(process => (process.command ?? []).join(" "));
    }

    // Ends the waiting command at `index` as though it printed `out` and exited with `code`.
    function finish(index: int, out: string, code: int): void {
        const process = root.waiting[index];
        root.waiting = root.waiting.filter((each, i) => i !== index);
        process.end(out, code);
    }

    function clear(): void {
        root.holding = false;
        root.waiting = [];
    }
}
