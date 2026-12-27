import QtQuick
import Quickshell
import Quickshell.Wayland
import KubaOS.Components as K
import qs.settings
import qs.services
import qs.components
import qs.modules.timekeeping
import "../clock/words.js" as Words

// What each screen shows while locked: the Lock template (`docs/design/components/lock.md`) on the
// session lock's surface, fed the time, the wallpaper and its depth, and PAM's answers.
//
// The surface's own colour is `surface_container_lowest` and the template draws over it, so from
// the first frame the screen is covered: a picture that never arrives, or a part that fails to
// draw, leaves it plain, never the desktop, and the field and Auth stand on their own.
WlSessionLockSurface {
    id: root

    required property Auth auth
    required property LockDepth wallpaper
    // The session is opening: every screen plays its way to the desktop.
    property bool opening: false
    property bool byFinger: false
    // The lock arrived while this shell ran, so locking plays from the desktop; otherwise (a shell
    // started on a locked session) it stands at rest at once.
    property bool arrived: false

    // A miss the field shows until the next key or touch: "error" or "unknown", and what it says.
    property string miss: ""
    property string missWords: ""

    readonly property var kanjis: ["日", "月", "火", "水", "木", "金", "土"]
    readonly property var home: Weather.bar && typeof Weather.home?.temperature === "number" ? Weather.home : null

    // The template, which the shots hold at a state or a moment of a move.
    readonly property alias template: lock
    // What rings, as the time-keeping sheet finds it, or null.
    readonly property var rung: Time.ringing ? Time.things.find(thing => thing.key === Time.ringing.key) ?? null : null
    readonly property string who: `lock ${root}`
    // What rings, answered from the lock without unlocking: an alarm snoozes or stops, a timer
    // stops. The template holds it under its clock while something rings.
    readonly property RingBlock ringBlock: RingBlock {
        thing: root.rung ?? ({
                kind: "timer",
                name: ""
            })
        since: Time.ringing?.since ?? 0
        now: Time.now.getTime()
        formats: Time.formats
        snooze: Time.keeping.snooze ?? 10
        locked: true
        onStopped: Time.stop()
        onSnoozed: Time.keep("snooze", Time.ringing.key, "")
    }

    // The surface's opening move has ended: the session may unlock.
    signal opened

    color: K.Tokens.color.surface_container_lowest

    // The time since it rang counts by the second while the lock shows it.
    onRungChanged: Time.watch(root.who, root.rung !== null)
    Component.onCompleted: Time.watch(root.who, root.rung !== null)
    Component.onDestruction: Time.watch(root.who, false)

    onOpeningChanged: {
        if (root.opening)
            lock.unlock(root.byFinger);
    }

    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }

    K.Lock {
        id: lock

        anchors.fill: parent
        live: true
        picture: root.wallpaper.picture
        cutout: root.wallpaper.cutout
        plate: root.wallpaper.plate
        pushedIn: root.wallpaper.pushedIn
        givenTint: root.wallpaper.tint
        reader: Settings.fingerprint || root.auth.keyAvailable
        moment: root.auth.busy ? "loading" : root.miss !== "" ? root.miss : "rest"
        error: root.missWords
        time: Qt.formatDateTime(clock.date, Time.clockFormat)
        twelve: Time.twelveHour
        // The katakana middle dot: M PLUS 1 draws the Latin one off its centre.
        place: `東京・${root.kanjis[clock.date.getDay()]}曜日`
        date: [Qt.formatDateTime(clock.date, Time.dateFormat), Time.twelveHour ? Qt.formatDateTime(clock.date, "AP") : ""].filter(Boolean).join(" · ")
        kanji: root.kanjis[clock.date.getDay()]
        barDate: Qt.formatDateTime(clock.date, Time.shortDateFormat)
        barDay: Qt.formatDateTime(clock.date, "ddd d")
        whole: Qt.formatDateTime(clock.date, Time.fullDateFormat)
        weatherSymbol: root.home ? Words.symbol(root.home.weather, Words.hourOf(Words.there(clock.date.getTime(), root.home.offset, Time.state.here?.offset ?? 0))) : ""
        temperature: root.home ? Words.degrees(root.home.temperature, {
                units: Weather.units
            }) : ""
        periods: Time.twelveHour ? [Qt.locale().amText, Qt.locale().pmText] : []
        notice: root.rung !== null ? root.ringBlock : null
        onSubmitted: password => root.auth.submit(password)
        onTouched: {
            root.miss = "";
            root.missWords = "";
        }
        onFinished: name => {
            if (lock.opening && lock.phase === "desktop")
                root.opened();
        }
        Component.onCompleted: {
            const from = Session.lockedFrom;
            if (root.arrived && from && from.screen === root.screen?.name)
                lock.lockFrom(from.look);
            else
                lock.lockIn(!root.arrived);
            lock.forceActiveFocus();
        }

        // The desktop's windows as the session locked, on its glass over the picture.
        WindowStills {
            anchors.fill: parent
            windows: Stills.on(root.screen)
            behind: lock.backdrop
        }
    }

    Connections {
        target: root.auth

        // Only the awake screen took the password, so only its field says it was wrong.
        function onFailed(): void {
            if (lock.phase !== "awake")
                return;
            root.miss = "error";
            root.missWords = root.auth.message;
            lock.wrong();
        }

        // The reader's or the key's miss wakes the screen the keyboard is on, the others staying
        // at rest; awake, the mark alone shakes.
        function onMissed(words: string): void {
            if (lock.phase !== "awake" && !lock.Window.active)
                return;
            root.miss = "unknown";
            root.missWords = words;
            lock.unknownFinger();
        }
    }
}
