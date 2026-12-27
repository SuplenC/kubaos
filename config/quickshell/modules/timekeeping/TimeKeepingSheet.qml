import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import "keeping.js" as Keeping

// The timers' and alarms' sheet, under their pill as Counters' is under theirs: what
// `TimeKeepingBody.qml` holds, filled from `services/Time.qml`, which reads what is typed
// (`pasta 10 min`, `7:30 weekdays`, `vacation 30 jan`, `stopwatch`) through `kubaos-clock` and
// does what each press asks; a row's menu (`ThingMenu.qml`) and the rename prompt over it.
//
// It opens under the pill, the keyboard in the box; or by itself when one rings, leaving the
// keyboard with the window in use until the sheet is pressed (`Panels.quiet`). Closing it, by
// Esc, the pill or a press outside, answers a ring as Stop does.
K.Sheet {
    id: root

    readonly property int padding: K.Tokens.space.s8
    readonly property bool watchRuns: Time.things.some(thing => thing.kind === "stopwatch" && thing.running)
    // Whether anything here counts by the second, which makes the clock tick each second.
    readonly property bool counts: root.shown && (Time.ringing !== null || Time.things.some(thing => (thing.kind === "timer" && thing.state === "running") || (thing.kind === "stopwatch" && thing.running)))
    readonly property string who: `sheet ${root}`
    // What the box read: `{ kind, words }`, or null; and the words to try.
    property var reading: null
    property string tryWords: ""
    // The thing the prompt renames.
    property var renaming: null

    function readTyped(): void {
        const typed = body.box.text;
        Time.read(typed, (reading, tryWords) => {
            if (body.box.text !== typed)
                return;
            root.reading = reading;
            root.tryWords = tryWords;
            if (reading)
                body.invalid = false;
        });
    }

    // Enter in the box: makes what it read, or says why it can't.
    function makeTyped(): void {
        if (body.box.text.trim() === "")
            return;
        if (!root.reading) {
            body.invalid = true;
            return;
        }
        Time.make(body.box.text, "", error => {
            if (error !== "") {
                body.invalid = true;
                return;
            }
            body.box.text = "";
        });
    }

    function ask(thing: var, anchor: Item): void {
        root.renaming = thing;
        prompt.text = Keeping.nameOf(thing);
        prompt.check = typed => Keeping.checkName(thing, typed);
        prompt.show(anchor, "start");
    }

    contentWidth: K.Tokens.size.panel
    contentHeight: body.implicitHeight + root.padding * 2
    takesFocus: !Panels.quiet
    onCountsChanged: Time.watch(root.who, root.counts)
    Component.onDestruction: Time.watch(root.who, false)
    onOpened: {
        body.keyed = false;
        root.readTyped();
        if (!Panels.quiet)
            body.box.forceActiveFocus();
    }
    onShownChanged: {
        if (!root.shown) {
            prompt.hide();
            menu.close();
            body.box.text = "";
            body.invalid = false;
            Time.stop();
        }
    }

    // A press anywhere on the sheet: one that opened by itself takes the keyboard now.
    MouseArea {
        z: 1
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
        onPressed: mouse => {
            Panels.quiet = false;
            mouse.accepted = false;
        }
    }

    FrameAnimation {
        running: root.shown && root.watchRuns
        onTriggered: body.frameNow = Date.now()
    }

    TimeKeepingBody {
        id: body

        x: root.padding
        y: root.padding
        width: root.contentWidth - root.padding * 2
        things: Time.things
        ringing: Time.ringing
        now: Time.now.getTime()
        frames: root.shown && root.watchRuns
        formats: Time.formats
        snooze: Time.keeping.snooze ?? 10
        note: body.invalid ? `Can't read that. ${root.tryWords}` : root.reading?.words ?? root.tryWords
        menuFor: menu.thing
        box.onTextChanged: root.readTyped()
        onTyped: root.makeTyped()
        onQuick: words => Time.make(words, "timer", null)
        onKept: (what, key, value) => Time.keep(what, key, value)
        onStopped: Time.stop()
        onMenuAsked: (thing, at) => menu.show(thing, at)
        onRenameAsked: (thing, anchor) => root.ask(thing, anchor)
    }

    ThingMenu {
        id: menu

        onRenameAsked: thing => {
            const row = body.rowFor(thing);
            if (row)
                root.ask(thing, row.nameAnchor);
        }
    }

    // A thing's new name, under its row's name.
    K.Prompt {
        id: prompt

        floating: true
        label: "Rename"
        onSaved: typed => {
            if (root.renaming)
                Time.keep("rename", root.renaming.key, typed.trim());
            root.renaming = null;
            body.list.forceActiveFocus();
        }
        onCancelled: {
            root.renaming = null;
            body.list.forceActiveFocus();
        }
    }
}
