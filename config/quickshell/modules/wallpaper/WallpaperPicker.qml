import QtQuick
import QtQuick.Effects
import Quickshell
import KubaOS.Components as K
import qs.services
import qs.settings
import qs.theme
import "../clock/words.js" as Words
import "gallery.js" as Gallery

// The wallpaper picker, a gallery (`docs/design/components/wallpaper-picker.md`): every picture of
// a folder hangs on one wall, a floor per folder, a neon lamp over each; each is drawn as the
// picture, your desktop on it or your lock, in its own colours (GalleryArt); the one in front of
// you steps out to fill the screen, and the live desktop is that one stepped out, so opening steps
// back into the wall and applying or cancelling steps out again.
//
// One number, how lit the room is (`lit`), drives the lamp over the picture you stopped at, its
// light and the room's colours together: lights off while you walk, the lamp you stop at strikes.
// The room's colours are the shell's own while it is open (`Theme.room`), so every part on it is
// in the picture's colours as far as the room is lit.
//
// Keys go through `gallery.js`'s `action`; the bar is GalleryBar, the lamps GalleryLamp.
Item {
    id: root

    property Item desk
    property bool shown: false
    // The windows' stills, one set shared by every frame, each `{ still, x, y, width, height }`:
    // a frozen capture of a window and where it stands on the screen. None are captured yet.
    property var windows: []

    // On the wall, or shut: the live desktop.
    property bool open: false
    // Stepping out to the desktop to shut.
    property bool leaving: false
    property string view: "picture"
    property bool full: false
    property int folder: 0
    // The picture in front of you on each floor, by its index.
    property var ats: []
    property bool awake: false
    // A move is playing that takes no other.
    property bool busy: false
    // The controls lie behind the front picture, covered wherever its frame stands: while it grows
    // to the screen and shrinks from it.
    property bool covering: false
    // How far the gallery has stepped out to the picture in front of you: 0 the wall, 1 that
    // picture filling the screen.
    property real out: 1
    // How lit the room is, and the picture whose lamp lights it.
    property real lit: 0
    property string litPath: ""
    property real strikeAt: 0
    // The wallpaper applied when it opened, which Esc goes back to.
    property string appliedPath: ""
    // Opened by the bar's lead or a key, the bar's full-screen parts change over this time.
    property real stepTime: 0

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool reduced: K.Motion.reduced
    readonly property string mode: K.Tokens.mode === "light" ? "light" : "dark"
    readonly property real share: K.Tokens.scale.gallery_picture
    readonly property real picWidth: root.width * root.share
    readonly property real picHeight: root.height * root.share
    readonly property real picTop: root.height * K.Tokens.scale.gallery_top
    readonly property real pitch: root.picWidth + root.width * K.Tokens.scale.gallery_gap
    readonly property real zoom: 1 + (1 / root.share - 1) * root.out
    readonly property var keys: ({
            left: Qt.Key_Left,
            right: Qt.Key_Right,
            up: Qt.Key_Up,
            down: Qt.Key_Down,
            space: Qt.Key_Space,
            enter: Qt.Key_Enter,
            ret: Qt.Key_Return,
            escape: Qt.Key_Escape
        })

    // The floors, the first the lowest: each folder's name, where its pictures go and the pictures
    // it shows.
    readonly property var floors: Wallpapers.folders.map(f => ({
                name: f.name,
                dir: f.dir,
                pictures: Wallpapers.images[f.name] ?? []
            }))
    readonly property var front: root.floors[root.folder]?.pictures[root.ats[root.folder] ?? 0] ?? ""
    // The dark room's lightness for each of matugen's colours: the tokens' own palette's.
    readonly property var neutral: Gallery.neutralOf(K.Tokens.source, K.Tokens.palette[root.mode])
    // The room's colours: the lit picture's, as far as the room is lit, in steps fine enough that
    // no step shows and few enough that a strike repaints the shell a handful of times.
    readonly property var room: {
        const colours = root.colours(root.litPath, root.mode);
        return colours ? Gallery.roomOf(colours, root.neutral, Math.round(root.lit * 32) / 32) : null;
    }

    visible: root.open || root.leaving
    focus: root.visible

    onShownChanged: {
        if (root.shown)
            root.opening();
        else if (root.open && !root.leaving)
            root.cancel();
    }
    onRoomChanged: {
        if (root.visible)
            Theme.room = root.room;
    }

    // The colours of `path`'s scheme in `mode`, by matugen's names, or null before it is made.
    function colours(path: string, mode: string): var {
        const text = Wallpapers.schemes[path] ?? "";
        return text !== "" ? Gallery.schemeOf(text, mode) : null;
    }

    function artAt(level: int, index: int): var {
        return floorRepeater.itemAt(level)?.artAt(index) ?? null;
    }

    // The picture in front of you's frame, or null.
    function frontArt(): var {
        return root.artAt(root.folder, root.ats[root.folder] ?? 0);
    }

    function isFront(level: int, index: int): bool {
        return level === root.folder && index === (root.ats[level] ?? 0);
    }

    function setAt(level: int, index: int): void {
        const ats = root.ats.slice();
        ats[level] = index;
        root.ats = ats;
    }

    // Every made frame, with whether it is the one in front.
    function frames(): var {
        const made = [];
        for (let level = 0; level < root.floors.length; level += 1) {
            const floor = floorRepeater.itemAt(level);
            for (let index = 0; floor && index < root.floors[level].pictures.length; index += 1) {
                const art = floor.artAt(index);
                if (art?.lock)
                    made.push({
                        art,
                        main: root.isFront(level, index)
                    });
            }
        }
        return made;
    }

    // Opening: the live desktop steps back into its frame as the wall builds round it in a dark
    // room; the lamp strikes as it lands.
    function opening(): void {
        Wallpapers.refresh();
        root.leaving = false;
        root.appliedPath = Wallpapers.current;
        const applied = Wallpapers.folderOf(root.appliedPath);
        root.folder = Math.max(0, root.floors.findIndex(f => f.name === applied));
        root.ats = root.floors.map(f => Math.max(0, f.pictures.indexOf(root.appliedPath)));
        const asked = Wallpapers.openOn;
        Wallpapers.openOn = "";
        root.view = "desktop";
        root.full = false;
        root.awake = false;
        root.stepTime = 0;
        root.out = 1;
        root.lit = 0;
        root.litPath = "";
        root.covering = !root.reduced;
        root.busy = true;
        root.open = true;
        root.forceActiveFocus();
        root.wantSchemes();
        Theme.room = root.room;
        Qt.callLater(() => {
            root.playViews(["picture", "desktop", "lock"].includes(asked) ? asked : "picture");
            root.stepTo(0, K.Tokens.duration.slow, () => {
                root.covering = false;
                root.busy = false;
            });
            barFade.fadeTo(1, root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long, K.Tokens.easing.emphasized_decel);
            root.strikeAfter(root.reduced ? K.Tokens.duration.short : K.Tokens.duration.slow);
        });
    }

    // Asks for the schemes of the pictures near the front first, then the rest of the floor.
    function wantSchemes(): void {
        const pictures = root.floors[root.folder]?.pictures ?? [];
        const at = root.ats[root.folder] ?? 0;
        const near = [0, 1, -1, 2, -2].map(by => pictures[at + by]).filter(Boolean);
        Wallpapers.wantSchemes(near.concat(pictures, ...root.floors.map(f => f.pictures)));
    }

    // Every frame from the view it is in to `to`: the one in front with the Lock's own move.
    function playViews(to: string): void {
        const from = root.view;
        for (const each of root.frames()) {
            const name = Gallery.viewMove(each.art.lock.phase === "desktop" ? "desktop" : from, to, each.main, each.main && root.awake);
            if (name !== "")
                each.art.lock.play(name);
        }
        root.awake = false;
        root.view = to;
    }

    function setView(to: string): void {
        if (!root.open || root.busy || to === root.view || root.front === "")
            return;
        root.playViews(to);
        root.holdFor(root.frontArt()?.lock);
    }

    // Busy until the front frame's move has ended.
    function holdFor(lock: var): void {
        if (!lock || lock.playing === "")
            return;
        root.busy = true;
        moveEnd.target = lock;
    }

    function wake(on: bool): void {
        const lock = root.frontArt()?.lock;
        if (!root.open || root.busy || root.view !== "lock" || on === root.awake || !lock)
            return;
        root.awake = on;
        if (on)
            lock.wake("");
        else
            lock.rest();
        root.holdFor(lock);
    }

    // Stepping out to the full screen and back: the room grows round the picture in front of you.
    function step(full: bool): void {
        if (!root.open || root.busy || full === root.full || root.front === "")
            return;
        root.busy = true;
        root.full = full;
        const time = full ? K.Tokens.duration.slow : K.Tokens.duration.long;
        root.stepTime = root.reduced ? K.Tokens.duration.short : time;
        root.stepTo(full ? 1 : 0, time, () => root.busy = false);
    }

    // `out` to `to` over `duration`; with reduce motion the room fades out and back in round the
    // change.
    function stepTo(to: real, duration: int, done: var): void {
        stepping.stop();
        roomFade.stop();
        stepping.done = done;
        if (root.reduced) {
            roomFade.to = to;
            roomFade.start();
            return;
        }
        stepping.from = root.out;
        stepping.to = to;
        stepping.duration = duration;
        stepping.start();
    }

    function move(by: int): void {
        const pictures = root.floors[root.folder]?.pictures ?? [];
        if (!root.open || root.busy || pictures.length === 0)
            return;
        const to = Gallery.stepped(root.ats[root.folder] ?? 0, by, pictures.length);
        if (to < 0)
            return;
        if (root.awake) {
            root.awake = false;
            const lock = root.frontArt()?.lock;
            if (lock)
                lock.phase = "rest";
        }
        root.lightsOff();
        root.setAt(root.folder, to);
        root.wantSchemes();
        root.strikeAfter(root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long);
    }

    function pickFolder(level: int): void {
        if (!root.open || root.busy || level === root.folder || !Gallery.canGoTo(level, root.floors.map(f => ({
                    count: f.pictures.length
                })), root.view, root.full))
            return;
        root.lightsOff();
        root.folder = level;
        root.wantSchemes();
        root.strikeAfter(root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long);
    }

    // D: the city settles onto the sky or lifts off it, kept for the lock too.
    function toggleDepth(): void {
        const depth = Wallpapers.depthOf(root.front);
        if (!root.open || root.busy || !depth.made)
            return;
        Wallpapers.setDepth(root.front, depth.flat);
    }

    // The lamp goes off with a quick drop over `short`, and the room goes dark and neutral.
    function lightsOff(): void {
        strikeTimer.stop();
        striking.stop();
        calmOn.stop();
        dimming.easing.bezierCurve = root.reduced ? K.Tokens.easing.standard : K.Tokens.easing.emphasized_accel;
        dimming.from = root.lit;
        dimming.start();
    }

    // Strikes once the walk has landed; every step before then puts it off again, so only the lamp
    // you stop at strikes.
    function strikeAfter(delay: int): void {
        strikeTimer.interval = delay;
        strikeTimer.restart();
    }

    // The lamp over the picture in front of you strikes on: the sign's flicker over `strike`, its
    // steps as fades with Steady, a fade over `short` with reduce motion.
    function strike(): void {
        if (!root.open || root.front === "" || root.leaving)
            return;
        dimming.stop();
        root.litPath = root.front;
        if (root.reduced)
            calmOn.start();
        else
            striking.start();
    }

    // Enter: the lamp goes off as the picture in front of you grows into the desktop.
    function apply(): void {
        if (!root.open || root.busy || root.front === "")
            return;
        const path = root.front;
        root.leave(() => Wallpapers.set(path), path);
    }

    // Esc: the lamp goes off, the wall walks back to the picture you had in the dark, then steps
    // it out: the old wallpaper is back.
    function cancel(): void {
        if (!root.open || root.leaving)
            return;
        const level = root.floors.findIndex(f => f.pictures.includes(root.appliedPath));
        const back = level >= 0 && (level !== root.folder || root.ats[level] !== root.floors[level].pictures.indexOf(root.appliedPath));
        root.busy = true;
        root.lightsOff();
        if (back) {
            root.folder = level;
            root.setAt(level, root.floors[level].pictures.indexOf(root.appliedPath));
            walkBack.start();
        } else {
            root.leave(() => {}, "");
        }
    }

    // Steps the picture in front of you out to the desktop and shuts, `then` once it has.
    function leave(then: var, preview: string): void {
        root.busy = true;
        root.leaving = true;
        root.lightsOff();
        Wallpapers.preview = preview;
        root.covering = !root.reduced;
        root.stepTime = root.reduced ? K.Tokens.duration.short : K.Tokens.duration.slow;
        root.full = false;
        root.playViews("desktop");
        barFade.fadeTo(0, root.reduced ? K.Tokens.duration.short : K.Tokens.duration.medium, K.Tokens.easing.emphasized_accel);
        root.stepTo(1, K.Tokens.duration.slow, () => {
            then();
            root.shut();
        });
    }

    function shut(): void {
        root.open = false;
        root.leaving = false;
        root.busy = false;
        root.covering = false;
        Theme.room = null;
        Wallpapers.preview = "";
        if (root.shown)
            Panels.close();
    }

    // How lit the room is through a strike.
    onStrikeAtChanged: {
        if (striking.running)
            root.lit = Gallery.strikeAt(K.Tokens.neon.strike, K.Motion.stutter, root.strikeAt);
    }

    Keys.onPressed: event => {
        if (shortcuts.take(event)) {
            event.accepted = true;
            return;
        }
        if (!root.open || root.leaving)
            return;
        const action = Gallery.action(event.key, event.text, root.activeFocus, root.keys);
        switch (action) {
        case "before":
            root.move(-1);
            break;
        case "after":
            root.move(1);
            break;
        case "up":
            root.pickFolder(root.folder + 1);
            break;
        case "down":
            root.pickFolder(root.folder - 1);
            break;
        case "picture":
        case "desktop":
        case "lock":
            root.setView(action);
            break;
        case "step":
            root.step(!root.full);
            break;
        case "depth":
            root.toggleDepth();
            break;
        case "wake":
            root.wake(!root.awake);
            break;
        case "apply":
            root.apply();
            break;
        case "cancel":
            root.cancel();
            break;
        default:
            return;
        }
        event.accepted = true;
    }

    Connections {
        id: moveEnd

        target: null

        function onFinished(): void {
            moveEnd.target = null;
            root.busy = false;
        }
    }

    Timer {
        id: strikeTimer

        onTriggered: root.strike()
    }

    // The wall walks back to the picture applied when it opened, then steps out.
    Timer {
        id: walkBack

        interval: root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long
        onTriggered: root.leave(() => {}, "")
    }

    NumberAnimation {
        id: dimming

        target: root
        property: "lit"
        to: 0
        duration: K.Tokens.duration.short
        easing.type: Easing.BezierSpline
    }

    NumberAnimation {
        id: striking

        target: root
        property: "strikeAt"
        from: 0
        to: 1
        duration: K.Tokens.duration.strike
        onFinished: root.lit = 1
    }

    NumberAnimation {
        id: calmOn

        target: root
        property: "lit"
        from: 0
        to: 1
        duration: K.Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.standard
    }

    NumberAnimation {
        id: stepping

        property var done: null

        target: root
        property: "out"
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.emphasized_decel
        onFinished: stepping.done?.()
    }

    // Reduce motion's step: the room fades out, the step is taken, and it fades back in.
    SequentialAnimation {
        id: roomFade

        property real to: 0

        NumberAnimation {
            target: room
            property: "opacity"
            to: 0
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }

        ScriptAction {
            script: root.out = roomFade.to
        }

        NumberAnimation {
            target: room
            property: "opacity"
            to: 1
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }

        onFinished: stepping.done?.()
    }

    // The time and the words every frame's clock draws.
    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }

    readonly property var kanjis: ["日", "月", "火", "水", "木", "金", "土"]
    readonly property var home: Weather.bar && typeof Weather.home?.temperature === "number" ? Weather.home : null
    readonly property var clockWords: ({
            time: Qt.formatDateTime(clock.date, Time.clockFormat),
            twelve: Time.twelveHour,
            // The katakana middle dot: M PLUS 1 draws the Latin one off its centre.
            place: `東京・${root.kanjis[clock.date.getDay()]}曜日`,
            date: [Qt.formatDateTime(clock.date, Time.dateFormat), Time.twelveHour ? Qt.formatDateTime(clock.date, "AP") : ""].filter(Boolean).join(" · "),
            kanji: root.kanjis[clock.date.getDay()],
            barDate: Qt.formatDateTime(clock.date, Time.shortDateFormat),
            barDay: Qt.formatDateTime(clock.date, "ddd d"),
            whole: Qt.formatDateTime(clock.date, Time.fullDateFormat),
            weatherSymbol: root.home ? Words.symbol(root.home.weather, Words.hourOf(Words.there(clock.date.getTime(), root.home.offset, Time.state.here?.offset ?? 0))) : "",
            temperature: root.home ? Words.degrees(root.home.temperature, {
                units: Weather.units
            }) : "",
            periods: Time.twelveHour ? [Qt.locale().amText, Qt.locale().pmText] : []
        })

    // A click anywhere on it is its own: none reaches what is under it.
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
    }

    // The room: the wall down to the floor's line, the floor under it. Stepping out grows it round
    // the picture in front of you until that picture is the screen.
    Item {
        id: room

        anchors.fill: parent
        transform: [
            Scale {
                origin.x: root.width / 2
                origin.y: root.picTop + root.picHeight / 2
                xScale: root.zoom
                yScale: root.zoom
            },
            Translate {
                y: (root.height / 2 - root.picTop - root.picHeight / 2) * root.out
            }
        ]

        Rectangle {
            x: -root.width
            y: -root.height
            width: root.width * 3
            height: root.height * 3
            color: K.Tokens.color.surface_container_lowest
        }

        // A floor per folder, one above the other; the floor you are on fills the room.
        Item {
            id: floorsBox

            width: root.width
            height: root.height
            y: root.folder * root.height

            Behavior on y {
                enabled: !root.reduced && root.open

                NumberAnimation {
                    duration: K.Tokens.duration.long
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.emphasized_decel
                }
            }

            Repeater {
                id: floorRepeater

                model: root.floors.length

                Item {
                    id: floor

                    required property int index
                    readonly property int level: floor.index
                    readonly property var info: root.floors[floor.level]
                    readonly property var pictures: floor.info.pictures.length > 0 ? floor.info.pictures : [""]
                    readonly property int at: root.ats[floor.level] ?? 0
                    // Whether its frames are made: the floor you are on, and one gliding in or out.
                    readonly property bool near: Math.abs(floor.level * root.height - floorsBox.y) < root.height

                    function artAt(index: int): var {
                        return arts.itemAt(index);
                    }

                    y: -floor.level * root.height
                    width: root.width
                    height: root.height

                    // The wall slides one picture and its gap a step, gliding into place with a
                    // small overshoot.
                    Item {
                        id: track

                        x: -floor.at * root.pitch

                        Behavior on x {
                            enabled: !root.reduced && root.open

                            NumberAnimation {
                                duration: K.Tokens.duration.long
                                easing.type: Easing.BezierSpline
                                easing.bezierCurve: K.Tokens.easing.spring
                            }
                        }

                        // The lamps and their light, under every frame on the wall.
                        Repeater {
                            model: floor.pictures

                            GalleryLamp {
                                required property string modelData
                                required property int index

                                x: (root.width - root.picWidth) / 2 + index * root.pitch + root.picWidth / 2
                                y: root.picTop - K.Tokens.space.s32 + K.Tokens.space.s4 / 2
                                visible: floor.near && Math.abs(index - floor.at) <= 2
                                tone: root.colours(modelData, root.mode)?.primary ?? ""
                                front: root.isFront(floor.level, index)
                                lamp: modelData !== "" && modelData === root.litPath && floor.level === root.folder ? root.lit : 0
                                screenWidth: root.width
                                screenHeight: root.height
                                pictureWidth: root.picWidth
                            }
                        }

                        Repeater {
                            id: arts

                            model: floor.pictures

                            GalleryArt {
                                required property string modelData

                                x: (root.width - root.picWidth) / 2 + index * root.pitch
                                y: root.picTop
                                path: modelData
                                count: floor.info.pictures.length
                                folderName: Gallery.floorName(floor.info.name)
                                folderDir: floor.info.dir
                                front: root.isFront(floor.level, index)
                                aside: Math.max(-1, Math.min(1, index - floor.at))
                                live: floor.near && Math.abs(index - floor.at) <= 2
                                visible: floor.near && Math.abs(index - floor.at) <= 2
                                scheme: Gallery.rolesOf(root.colours(modelData, root.view === "desktop" ? root.mode : "dark"), K.Tokens.source)
                                depth: Wallpapers.depthOf(modelData)
                                applied: modelData === root.appliedPath
                                video: modelData !== "" && Wallpapers.isVideo(modelData)
                                still: modelData !== "" && Wallpapers.isVideo(modelData) ? Wallpapers.poster(modelData) : modelData
                                clock: root.clockWords
                                windows: root.windows
                                out: root.out
                                zoom: root.zoom
                                screenWidth: root.width
                                screenHeight: root.height
                                phase: root.leaving || !root.open || root.covering ? "desktop" : Gallery.phaseOf(root.view, root.isFront(floor.level, index), root.awake)
                                onClicked: {
                                    if (!root.open || root.busy)
                                        return;
                                    if (front)
                                        root.step(!root.full);
                                    else if (floor.level === root.folder)
                                        root.move(index - floor.at);
                                }
                                onDepthToggled: root.toggleDepth()
                            }
                        }
                    }
                }
            }
        }

        // The floors, a list at the wall's start, the middle of the screen; the top floor first.
        K.List {
            x: K.Tokens.space.s32
            y: (root.height - height) / 2
            width: K.Tokens.size.panel / 2

            Repeater {
                model: root.floors.length

                K.ListRow {
                    required property int index
                    readonly property int level: root.floors.length - 1 - index

                    title: Gallery.floorName(root.floors[level].name)
                    icon: Gallery.floorIcon(root.floors[level].name)
                    detail: String(root.floors[level].pictures.length)
                    selected: level === root.folder
                    onActivated: root.pickFolder(level)
                }
            }
        }
    }

    // What lies over the room: the bar and the shortcuts' button.
    Item {
        id: controls

        anchors.fill: parent
        opacity: barFade.shown
        layer.enabled: root.covering
        layer.effect: MultiEffect {
            maskEnabled: true
            maskInverted: true
            maskSource: uncovered
        }

        QtObject {
            id: barFade

            property real shown: 0

            function fadeTo(to: real, duration: int, curve: var): void {
                fading.stop();
                fading.to = to;
                fading.duration = duration;
                fading.easing.bezierCurve = root.reduced ? K.Tokens.easing.standard : curve;
                fading.start();
            }
        }

        NumberAnimation {
            id: fading

            target: barFade
            property: "shown"
            easing.type: Easing.BezierSpline
        }

        GalleryBar {
            id: bar

            readonly property real lifted: root.full && root.view === "lock" && root.awake ? K.Tokens.size.control_md + 3 * K.Tokens.space.s16 : 0

            x: K.Look.snap((root.width - width) / 2, root.dpr)
            y: root.height - K.Tokens.space.s24 - height - bar.lift
            width: implicitWidth
            height: implicitHeight
            behind: room
            full: root.full
            view: root.view
            awake: root.awake
            canApply: root.front !== ""
            name: Gallery.nameOf(root.front)
            canBefore: (root.ats[root.folder] ?? 0) > 0
            canAfter: (root.ats[root.folder] ?? 0) < (root.floors[root.folder]?.pictures.length ?? 0) - 1
            stepTime: root.stepTime
            onBefore: root.move(-1)
            onAfter: root.move(1)
            onPicked: view => root.setView(view)
            onStepped: full => root.step(full)
            onCancelled: root.cancel()
            onApplied: root.apply()
            onWoken: awake => root.wake(awake)

            property real lift: bar.lifted

            Behavior on lift {
                NumberAnimation {
                    duration: K.Tokens.duration.long
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.emphasized_decel
                }
            }
        }

        // The shortcuts' button at the foot's start; on the full screen it would lie on the
        // picture, so it goes, and `?` still opens them.
        K.ShortcutsButton {
            id: shortcuts

            x: K.Tokens.space.s24
            y: root.height - K.Tokens.space.s24 - height
            opacity: root.full ? 0 : 1
            enabled: !root.full
            behind: room
            groups: [
                {
                    name: "Browse",
                    keys: [["← →", "The picture before or after"], ["↑ ↓", "The floor above or below"]]
                },
                {
                    name: "Views",
                    keys: [["1", "Picture"], ["2", "Desktop"], ["3", "Lock"], ["F", "Full screen and back"], ["W", "Wake the lock, or let it rest"]]
                },
                {
                    name: "Depth",
                    keys: [["D", "Depth on or off"]]
                },
                {
                    name: "Apply and leave",
                    keys: [["↵", "Apply"], ["Esc", "Cancel: the old wallpaper back"], ["?", "These shortcuts"]]
                }
            ]

            Behavior on opacity {
                NumberAnimation {
                    duration: root.stepTime
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: K.Tokens.easing.emphasized_decel
                }
            }
        }
    }

    // While the front picture covers them the controls show only where its frame doesn't stand:
    // the frame where the room's growth puts it, its middle moving to the screen's as it grows.
    Item {
        id: uncovered

        readonly property real frameMid: root.picTop + root.picHeight / 2
        readonly property real frameY: uncovered.frameMid + (root.height / 2 - uncovered.frameMid) * root.out

        anchors.fill: parent
        visible: false
        layer.enabled: root.covering

        Rectangle {
            x: (root.width - root.picWidth * root.zoom) / 2
            y: uncovered.frameY - root.picHeight * root.zoom / 2
            width: root.picWidth * root.zoom
            height: root.picHeight * root.zoom
        }
    }
}
