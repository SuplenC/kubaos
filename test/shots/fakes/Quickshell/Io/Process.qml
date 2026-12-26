import QtQuick

// Stand-in for Process: it never runs anything. A command the shell reads state from gets the
// answer a test gives (`Commands`), else a fixed one; any other finishes with nothing on stdout,
// exiting 0 unless `exits` gives its code, or never starts (`unstartable`). As Quickshell's Process
// does, it takes its command and the answer as `running` turns true, ends on a later turn of the
// event loop, sends `exited` before `running` turns false, and runs a request made meanwhile after
// it, with the command as it is then. Each command it is asked to run is written down in
// `Commands.asked`. A run a test holds (`Commands.held`) stays open until the test releases it.
// While a test holds every run (`Held`), each stays open, running as the real one does, until the
// test ends it with what it printed and its exit code.
//
// Where it parts from the real one: QML hears `running = true` only as a change, so a held run
// reads as not running, for a request made while it is held to be heard; one made while a run that
// is not held is under way, or from `exited`, is not heard. `exec` is always heard, from `exited`
// too, where it begins at once.
QtObject {
    id: process

    property var command: []
    property var environment: ({})
    property string workingDirectory: ""
    property bool running: false
    property var stdout: null
    property var stderr: null
    property bool stdinEnabled: false
    readonly property int processId: 0

    signal started
    signal exited(int exitCode, int exitStatus)

    readonly property var answers: ({
            "kubaos keyboard show": "us\nde\n",
            "kubaos keyboard list": "us\tEnglish (US)\nde\tGerman\nfr\tFrench\njp\tJapanese\npl\tPolish\n",
            "kubaos keyboard accents": "on\n"
        })
    // The power menu's refusals, as the real Session meets them: `dot-session` refusing a shut
    // down, and a reboot whose `dot-session` isn't found.
    readonly property var exits: ({
            "dot-session leave poweroff": 75
        })
    readonly property var unstartable: ["dot-session leave reboot"]

    // The run under way: its command line and the answer it took as it began.
    property string line: ""
    property string out: ""
    property bool active: false
    property bool holding: false
    // The exit code `Held` ends the run with, -1 for its own.
    property int heldCode: -1
    property bool queued: false
    // While a run begins, when `running` is its own doing, not a request.
    property bool starting: false
    readonly property Connections releases: Connections {
        target: Commands

        function onReleased(line: string): void {
            if (process.holding && process.line === line)
                process.finish();
        }
    }

    // A run ends on a later turn of the event loop; a timer of its own goes with the process, so
    // one destroyed first never ends.
    readonly property Timer ends: Timer {
        interval: 0
        onTriggered: process.finish()
    }

    function begin(): void {
        process.line = (process.command ?? []).join(" ");
        Commands.asked = [...Commands.asked, process.line];
        if (process.unstartable.includes(process.line)) {
            if (process.running)
                process.running = false;
            return;
        }
        process.active = true;
        process.starting = true;
        if (Held.holding) {
            if (!process.running)
                process.running = true;
            process.starting = false;
            Held.hold(process);
            return;
        }
        process.out = Commands.given[process.line] ?? process.answers[process.line] ?? "";
        process.holding = Commands.held.includes(process.line);
        // Only a change is written, so a binding on `running` stays.
        if (process.running === process.holding)
            process.running = !process.holding;
        process.starting = false;
        if (!process.holding)
            process.ends.restart();
    }

    // Ends a run `Held` holds as though it printed `out` and exited with `code`.
    function end(out: string, code: int): void {
        process.out = out;
        process.heldCode = code;
        process.finish();
    }

    function finish(): void {
        process.holding = false;
        if (process.stdout?.streamFinished) {
            process.stdout.text = process.out;
            process.stdout.streamFinished();
        } else if (process.stdout?.read) {
            for (const each of process.out.split("\n").filter(Boolean))
                process.stdout.read(each);
        }
        if (process.stderr) {
            process.stderr.text = "";
            process.stderr.streamFinished();
        }
        process.active = false;
        const code = process.heldCode >= 0 ? process.heldCode : process.exits[process.line] ?? 0;
        process.heldCode = -1;
        process.exited(code, 0);
        if (!process.active)
            process.running = false;
        if (process.queued && !process.active) {
            process.queued = false;
            process.begin();
        }
    }

    function exec(args: var): void {
        process.command = args?.command ?? args;
        if (process.active)
            process.queued = true;
        else
            process.begin();
    }

    function signal(sig: int): void {
        process.running = false;
    }

    function write(text: string): void {
    }

    onRunningChanged: {
        if (!process.running || process.starting)
            return;
        if (process.active) {
            process.queued = true;
            process.running = false;
        } else {
            process.begin();
        }
    }
    Component.onCompleted: {
        if (process.running)
            process.begin();
    }
}
