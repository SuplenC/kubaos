import QtQuick

// Stand-in for Process: it never runs anything. A command the shell reads state from gets the
// answer a test gives (`Commands`), else a fixed one, as things stood when its run began; any other
// finishes with nothing on stdout, exiting 0 unless `exits` gives its code, or never starts
// (`unstartable`). Like Quickshell's, it says it exited before it says it stopped. Each command it is asked to run is written down in
// `Commands.asked`. A run a test holds (`Commands.held`) stays open until the test releases it,
// and a request made meanwhile is kept and run after it, with the command as it is then, as
// Quickshell's Process does.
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
    property bool holding: false
    property bool queued: false
    readonly property Connections releases: Connections {
        target: Commands

        function onReleased(line: string): void {
            if (process.holding && process.line === line)
                process.finish();
        }
    }

    // The run begins on the next turn of the event loop, as a real one does; a timer of its own
    // goes with the process, so one destroyed first never begins.
    readonly property Timer beginning: Timer {
        interval: 0
        onTriggered: process.begin()
    }

    function begin(): void {
        process.line = (process.command ?? []).join(" ");
        Commands.asked = [...Commands.asked, process.line];
        if (process.unstartable.includes(process.line)) {
            process.running = false;
            return;
        }
        process.out = Commands.given[process.line] ?? process.answers[process.line] ?? "";
        if (!Commands.held.includes(process.line)) {
            process.finish();
            return;
        }
        // Held, it shows as not running, so a request made meanwhile is seen and kept.
        process.holding = true;
        process.running = false;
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
        process.exited(process.exits[process.line] ?? 0, 0);
        process.running = false;
        if (process.queued) {
            process.queued = false;
            process.running = true;
        }
    }

    function exec(args: var): void {
        process.command = args?.command ?? args;
        process.running = true;
    }

    function signal(sig: int): void {
        process.running = false;
    }

    function write(text: string): void {
    }

    onRunningChanged: {
        if (running && process.holding) {
            process.queued = true;
            process.running = false;
        } else if (running) {
            process.beginning.restart();
        }
    }
    Component.onCompleted: {
        if (running)
            process.beginning.restart();
    }
}
