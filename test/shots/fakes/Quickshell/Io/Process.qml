import QtQuick

// Stand-in for Process: it never runs anything. A command the shell reads state from gets the
// answer a test gives (`Commands`), else a fixed one; any other finishes at once with nothing on
// stdout, exiting 0 unless `exits` gives its code, or never starts (`unstartable`). Like
// Quickshell's, it says it exited before it says it stopped. Each command it is asked to run is
// written down in `Commands.asked`.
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

    function answer(): void {
        const line = (process.command ?? []).join(" ");
        Commands.asked = [...Commands.asked, line];
        if (process.unstartable.includes(line)) {
            process.running = false;
            return;
        }
        const out = Commands.given[line] ?? process.answers[line] ?? "";
        if (process.stdout?.streamFinished) {
            process.stdout.text = out;
            process.stdout.streamFinished();
        } else if (process.stdout?.read) {
            for (const line of out.split("\n").filter(Boolean))
                process.stdout.read(line);
        }
        if (process.stderr) {
            process.stderr.text = "";
            process.stderr.streamFinished();
        }
        process.exited(process.exits[line] ?? 0, 0);
        process.running = false;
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
        if (running)
            Qt.callLater(process.answer);
    }
    Component.onCompleted: {
        if (running)
            Qt.callLater(process.answer);
    }
}
