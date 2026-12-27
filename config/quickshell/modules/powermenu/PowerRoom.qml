import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import qs.components
import qs.modules.lock
import "room.js" as Room
import "facts.js" as Facts
import "../clock/words.js" as Words

// The power menu's desktop, "Leaving the room": the desktop as it was when the menu opened, drawn
// over the real one under the bar and the card, and moved by the menu (`room.js`). It is the
// Lock's desktop (`K.Lock` standing in its desktop phase): the wallpaper and its depth, the clock
// that lifts out of the bar for Lock's look, and the windows, the stills taken as the menu opens
// (`services/Stills.qml`). Over it the lights go down; the bar (the frame's own) and the card stay
// above them, each fading by its own number, and the sign over everything is `PowerSplash`.
//
// It draws only from the menu opening until it has closed or the room has gone dark and come back;
// shut, it holds nothing and draws nothing.
Item {
    id: root

    required property ShellScreen screen
    // Whether it is drawn: from `open` until the closing has played out.
    property bool active: false
    // The apps that won't quit, `[{ who, why, pid }]`: their windows stay as Log out, Restart and
    // Shut down play, their tubes lit.
    property var blocking: []
    // Holds the move where it stands: a shot seeks it instead.
    property bool held: false
    // Who holds the stills set for this screen's room (`Stills`): each screen's room its own, so
    // one closing never lets go of another's. Named as it opens, and kept: an unplugged screen
    // loses its name before the room lets go.
    property string holder: ""

    readonly property var kanjis: ["日", "月", "火", "水", "木", "金", "土"]
    readonly property var windows: root.active ? Stills.on(root.screen) : []
    readonly property var stays: root.windows.map(each => Facts.blocks(root.blocking, each.pid ?? 0))
    // The numbers now: a move's frame, or still.
    readonly property var n: player.numbers
    // The move playing, or empty.
    readonly property string playing: player.move

    // A move has played to its end.
    signal finished(string name)

    // Reads a value of a track: a token's by its name, or a number.
    function value(v: var): real {
        if (typeof v !== "string")
            return v;
        return v === "behind" ? K.Tokens.scale.behind : K.Tokens.opacity[v];
    }

    function ms(name: string): real {
        return name === "instant" ? 0 : K.Tokens.duration[name];
    }

    // Plays `tracks` (`room.js`) as the move `name`, from where the room stands now.
    function play(name: string, tracks: var): void {
        player.start(name, tracks);
    }

    // The move playing, `elapsed` milliseconds in: what a shot holds still.
    function seek(elapsed: real): void {
        player.to(elapsed);
    }

    // Opens on the desktop as it is: the stills taken, the picture pushing in and the windows
    // stepping back.
    function open(): void {
        cycle.stop();
        if (!root.active)
            root.holder = `power:${root.screen?.name ?? ""}`;
        Stills.take(root.holder);
        root.active = true;
        player.stand(Room.rest(Stills.on(root.screen).length));
        root.play("opening", Room.opening(K.Motion.reduced));
    }

    // The desktop as the action at `index` would leave it, coming from the look at `was`.
    function look(index: int, was: int): void {
        cycle.stop();
        root.play("look", Room.looking(index, was, root.windows.length, root.stays, K.Motion.reduced));
        if (index === 3 && !K.Motion.reduced) {
            root.play("look", Room.cycling());
            cycle.start();
        }
    }

    // Holding the action at `index`: the lights go down with the tile's fill; let go early, they
    // come back to its look.
    function hold(index: int): void {
        cycle.stop();
        root.play("holding", Room.holding(index));
    }

    function letGo(index: int): void {
        root.play("look", Room.lettingGo(index));
        // Restart's lights cycle again at once, from where the hold left them, as its look does.
        if (index === 3 && !K.Motion.reduced) {
            root.play("look", Room.cycling());
            cycle.start();
        }
    }

    // The apps that won't quit coming into the card.
    function block(): void {
        root.play("blocking", Room.blocking(K.Motion.reduced));
    }

    // Closes onto the desktop, from the look at `was`; the stills go once it has played out.
    function close(was: int): void {
        cycle.stop();
        if (!root.active)
            return;
        root.play("closing", Room.looking(-1, was, root.windows.length, root.stays, K.Motion.reduced).concat(Room.closing(K.Motion.reduced)));
    }

    // Restart or Shut down held to the end: dark, the sign lit over it, going out.
    function goDown(): void {
        cycle.stop();
        root.play("goingDown", Room.goingDown(root.windows.length, K.Motion.reduced, K.Motion.strikes));
    }

    function logOut(): void {
        cycle.stop();
        root.play("loggingOut", Room.loggingOut(root.windows.length, K.Motion.reduced));
    }

    function suspend(): void {
        cycle.stop();
        root.play("suspending", Room.suspending(K.Motion.reduced));
    }

    // The look at Lock as its numbers stand, for the lock to start from.
    function lockLook(): var {
        return Room.lockLook(root.value);
    }

    // Back to the desktop from the dark (an action that never came): the black lifts over the desktop
    // at rest, its windows stepping in from behind.
    function reveal(): void {
        const numbers = Room.rest(root.windows.length);
        numbers.splash = 1;
        numbers.black = 1;
        numbers.sign = 0;
        numbers.windows = 0;
        // The card faded with the room and stays so as it closes: only the desktop comes back.
        numbers.sheet = 0;
        numbers.size = K.Motion.reduced ? 1 : K.Tokens.scale.behind;
        player.stand(numbers);
        root.play("revealing", [
            {
                p: "size",
                from: "behind",
                to: 1,
                d: K.Motion.reduced ? "instant" : "long",
                c: "emphasized_decel",
                cue: ["short"]
            },
            {
                p: "windows",
                from: 0,
                to: 1,
                d: K.Motion.reduced ? "short" : "long",
                c: "emphasized_decel",
                cue: ["short"]
            },
            {
                p: "splash",
                from: 1,
                to: 0,
                d: K.Motion.reduced ? "short" : "slow",
                c: "standard",
                cue: []
            }
        ]);
    }

    // Closed, or the session locked under it: it stands down at once, unseen, its numbers back at
    // rest, so nothing of it (the dark, the sign) outlives it over the frame.
    function standDown(): void {
        cycle.stop();
        player.stand(Room.rest(0));
        if (root.active)
            Stills.forget(root.holder);
        root.active = false;
    }

    visible: root.active

    Component.onDestruction: {
        if (root.active)
            Stills.forget(root.holder);
    }

    onFinished: name => {
        if (name === "closing" || name === "revealing")
            root.standDown();
    }

    // Plays a move's tracks, frame by frame, from where the numbers stand when it starts.
    QtObject {
        id: player

        property string move: ""
        property var tracks: []
        property real length: 0
        property real elapsed: 0
        property var from: Room.rest(0)
        property var numbers: Room.rest(0)

        function stand(numbers: var): void {
            player.move = "";
            player.from = numbers;
            player.numbers = numbers;
        }

        function stop(): void {
            player.move = "";
        }

        // A move cut short hands on the numbers the new one leaves alone (`room.js`'s `handOver`).
        function start(name: string, tracks: var): void {
            const timed = Room.timed(tracks, root.ms);
            const handed = Room.handOver(timed, player.numbers, player.move !== "" ? player.tracks : [], player.elapsed);
            player.from = Object.assign({}, player.numbers);
            player.tracks = handed;
            player.length = Room.length(handed);
            player.move = name;
            player.to(0);
        }

        function to(elapsed: real): void {
            if (player.move === "")
                return;
            player.elapsed = elapsed;
            const ease = (c, share) => K.LockMoves.eased(K.Tokens.easing[c], share);
            player.numbers = Object.assign({}, player.from, Room.at(player.tracks, elapsed, root.value, ease, K.Tokens.neon.strike));
            if (elapsed < player.length)
                return;
            const name = player.move;
            player.move = "";
            root.finished(name);
        }
    }

    // Moves the player on by each frame's time; a frame long past the move's end ends it there.
    FrameAnimation {
        running: player.move !== "" && !root.held
        onTriggered: player.to(player.elapsed + frameTime * 1000)
    }

    // Restart's lights cycle again every two `scene`s and a `long` while it is looked at.
    Timer {
        id: cycle

        interval: Room.cycleEvery(root.ms)
        repeat: true
        onTriggered: {
            if (!root.held)
                root.play("look", Room.cycling());
        }
    }

    LockDepth {
        id: depth

        locked: root.active
    }

    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }

    K.Lock {
        id: desk

        readonly property var home: Weather.bar && typeof Weather.home?.temperature === "number" ? Weather.home : null

        anchors.fill: parent
        held: true
        phase: "desktop"
        // Its own bar stays out of sight: the frame's bar is the room's, moved by the same numbers.
        given: Object.assign({}, root.n, {
            bar: 0
        })
        picture: depth.picture
        cutout: depth.cutout
        plate: depth.plate
        pushedIn: depth.pushedIn
        givenTint: depth.tint
        time: Qt.formatDateTime(clock.date, Time.clockFormat)
        twelve: Time.twelveHour
        // The katakana middle dot: M PLUS 1 draws the Latin one off its centre.
        place: `東京・${root.kanjis[clock.date.getDay()]}曜日`
        date: [Qt.formatDateTime(clock.date, Time.dateFormat), Time.twelveHour ? Qt.formatDateTime(clock.date, "AP") : ""].filter(Boolean).join(" · ")
        kanji: root.kanjis[clock.date.getDay()]
        barDate: Qt.formatDateTime(clock.date, Time.shortDateFormat)
        barDay: Qt.formatDateTime(clock.date, "ddd d")
        whole: Qt.formatDateTime(clock.date, Time.fullDateFormat)
        weatherSymbol: desk.home ? Words.symbol(desk.home.weather, Words.hourOf(Words.there(clock.date.getTime(), desk.home.offset, Time.state.here?.offset ?? 0))) : ""
        temperature: desk.home ? Words.degrees(desk.home.temperature, {
                units: Weather.units
            }) : ""
        periods: Time.twelveHour ? [Qt.locale().amText, Qt.locale().pmText] : []

        // The desktop's windows as the menu opened, each moved by its own numbers.
        WindowStills {
            anchors.fill: parent
            windows: root.windows
            behind: desk.backdrop
            looks: {
                const looks = {};
                root.windows.forEach((each, i) => {
                    looks[each.address] = {
                        opacity: root.n[`w${i}`] ?? 1,
                        drop: root.n[`drop${i}`] ?? 0,
                        refuse: root.n[`refuse${i}`] ?? 0,
                        why: Facts.whyOf(root.blocking, each.pid ?? 0)
                    };
                });
                return looks;
            }
        }
    }

    // The lights: black over the desktop as one, the picture, its city, the windows and the clock.
    Rectangle {
        anchors.fill: parent
        color: K.Tokens.color.scrim
        opacity: root.n.dark
        visible: opacity > 0
    }
}
