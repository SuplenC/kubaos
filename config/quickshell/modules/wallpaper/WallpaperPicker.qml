import QtQuick
import QtQuick.Effects
import Quickshell
import KubaOS.Components as K
import qs.components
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
// in the picture's colours as far as the room is lit: dark and neutral until a lamp strikes, and
// after Apply the applied picture's own, held until `dot-theme` has made it the desktop's.
//
// The picture in front of you on each floor is a path, not a place, so a listing that lands while
// the gallery is open changes nothing you see. Shut, nothing of it is made but its bar.
//
// Keys go through `gallery.js`'s `action`, before any control's own; the bar is GalleryBar, the
// lamps GalleryLamp.
Item {
    id: root

    property Item desk
    property ShellScreen screen: null
    property bool shown: false
    // The name the gallery holds the desktop's windows and asks for schemes under while open, taken
    // at opening and kept, so a screen renamed while it is open lets go of the one it took.
    property string holding: ""
    // The desktop's windows as they stood as the gallery opened (`Stills`), each drawn by every
    // frame from the one capture of it `captured` holds.
    readonly property var windows: root.holding !== "" ? Stills.on(root.screen) : []

    // On the wall, or shut: the live desktop.
    property bool open: false
    // Stepping out to the desktop to shut.
    property bool leaving: false
    // Esc was pressed: on its way back to the wallpaper it opened on, taking nothing else.
    property bool cancelling: false
    property string view: "picture"
    property bool full: false
    // The floor you are on, by its folder's name, and the picture in front of you on each floor,
    // by its path (and where it stood, by index, for a listing that drops it).
    property string floorName: ""
    property var fronts: ({})
    property var seen: ({})
    property bool awake: false
    // A move is playing that takes no other.
    property bool busy: false
    // The controls lie behind the front picture, covered wherever its frame stands: while it grows
    // to the screen and shrinks from it.
    property bool covering: false
    // How far the gallery has stepped out to the picture in front of you: 0 the wall, 1 that
    // picture filling the screen.
    property real out: 1
    // How much of the room shows: it fades round a step with reduce motion, and in and out over a
    // desktop whose wallpaper hangs on no floor.
    property real roomShown: 1
    // How lit the room is, and the picture whose lamp lights it.
    property real lit: 0
    property string litPath: ""
    property real strikeAt: 0
    // The wallpaper applied when it opened, which Esc goes back to, and whether it hangs on one of
    // the floors: when it doesn't, no frame is the desktop, and the room fades in and out over it.
    property string appliedPath: ""
    property bool hung: true
    // Opened by the bar's lead or a key, the bar's full-screen parts change over this time.
    property real stepTime: 0
    // Applied by Enter, until `dot-theme` has made it the desktop's: the desktop shows it and the
    // shell keeps its colours till then.
    property string applying: ""
    // Applied by Enter and sent as the gallery has stepped out; one opened again or gone before
    // then sends it first, so an Enter is never lost.
    property string unsent: ""
    // What this one put in `Wallpapers.preview`, which only it takes back out.
    property string previewed: ""
    // A view asked for from outside (`qs ipc call wallpaper view`) while a move plays.
    property string askedView: ""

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
    readonly property int folder: Math.max(0, root.floors.findIndex(f => f.name === root.floorName))
    // The picture in front of you on each floor, by its index.
    readonly property var ats: root.floors.map(f => Math.max(0, f.pictures.indexOf(root.fronts[f.name] ?? "")))
    readonly property string front: {
        const floor = root.floors[root.folder];
        const path = floor ? root.fronts[floor.name] ?? "" : "";
        return floor && floor.pictures.includes(path) ? path : "";
    }
    // The dark room's lightness for each of matugen's colours: the tokens' own palette's.
    readonly property var neutral: Gallery.neutralOf(K.Tokens.source, K.Tokens.palette[root.mode])
    // The room's colours: the lit picture's, as far as the room is lit, in steps fine enough that
    // no step shows and few enough that a strike repaints the shell a handful of times; dark and
    // neutral while the lit picture has no scheme yet. After Apply, the applied picture's in full.
    readonly property var litColours: root.colours(root.litPath, root.mode)
    readonly property real litStep: root.applying !== "" ? 1 : Math.round(root.lit * 32) / 32
    readonly property var darkRoom: Gallery.neutralRoom(root.neutral)
    readonly property var room: root.litColours ? Gallery.roomOf(root.litColours, root.neutral, root.litStep) : root.darkRoom
    readonly property bool canBefore: (root.ats[root.folder] ?? 0) > 0
    readonly property bool canAfter: (root.ats[root.folder] ?? 0) < (root.floors[root.folder]?.pictures.length ?? 0) - 1

    visible: root.open || root.leaving
    focus: root.visible

    onShownChanged: {
        if (root.shown)
            root.opening();
        else if (root.open && !root.leaving)
            root.cancel();
    }
    // Only the gallery on show sets the room: one still stepping out after the panel moved to
    // another screen would take it from the gallery opening there.
    onRoomChanged: {
        if (root.visible && root.shown || root.applying !== "")
            Theme.setRoom(root, root.room);
    }
    // A scheme that lands after its lamp has struck brings the light up from none, rather than
    // jumping from the dark room to its colours.
    onLitColoursChanged: {
        if (!root.litColours || !root.open || root.leaving || root.lit === 0)
            return;
        striking.stop();
        root.lit = 0;
        calmOn.start();
    }
    onFloorsChanged: {
        if (!root.open)
            return;
        const was = root.front;
        root.remap();
        root.wantSchemes();
        if (root.front !== was && !root.leaving && !root.cancelling) {
            root.lightsOff();
            root.strikeAfter(root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long);
        }
        Qt.callLater(root.checkHold);
    }
    onBusyChanged: {
        if (!root.busy)
            Qt.callLater(root.takeAskedView);
    }
    onCanBeforeChanged: Qt.callLater(root.keepKeys)
    onCanAfterChanged: Qt.callLater(root.keepKeys)
    onFullChanged: Qt.callLater(root.keepKeys)
    onFrontChanged: Qt.callLater(root.keepKeys)
    onFolderChanged: Qt.callLater(root.keepKeys)
    onViewChanged: Qt.callLater(root.keepKeys)
    // Made again, a screen unplugged: what it held of the shell's colours and the desktop goes.
    Component.onDestruction: {
        root.sendUnsent();
        root.release();
        if (root.holding !== "")
            Wallpapers.stopSchemes(root.holding);
        root.letGoOfWindows();
    }

    // The colours of `path`'s scheme in `mode`, by matugen's names, or null before it is made.
    function colours(path: string, mode: string): var {
        return Wallpapers.schemes[path]?.[mode] ?? null;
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

    // `path` the picture in front of you on floor `level`.
    function setFront(level: int, path: string): void {
        const floor = root.floors[level];
        if (!floor)
            return;
        root.fronts = Object.assign({}, root.fronts, {
            [floor.name]: path
        });
        root.seen = Object.assign({}, root.seen, {
            [floor.name]: Math.max(0, floor.pictures.indexOf(path))
        });
    }

    // The fronts again for the listing as it is now: each the picture it was where that is still
    // listed (`gallery.js`'s `remapped`); a floor gone, the applied picture's, or the first.
    function remap(): void {
        root.fronts = Gallery.remapped(root.floors, root.fronts, root.seen, root.appliedPath);
        const seen = {};
        for (const floor of root.floors)
            seen[floor.name] = Math.max(0, floor.pictures.indexOf(root.fronts[floor.name]));
        root.seen = seen;
        if (!root.floors.some(f => f.name === root.floorName)) {
            const applied = root.floors.find(f => f.pictures.includes(root.appliedPath));
            root.floorName = applied?.name ?? root.floors[0]?.name ?? "";
        }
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

    // The keyboard comes back to the gallery whenever what holds it can no longer use it: a control
    // outside it (a disabled one hands it to the panel's scope), hidden (a hidden item keeps the
    // keyboard), disabled, or on a frame no longer in front, whose placard is still fading out.
    // Only while the gallery is on show and staying: one stepping out leaves the keys to the panel
    // that replaced it.
    function keepKeys(): void {
        if (!root.open || !root.shown || root.leaving || root.cancelling)
            return;
        let at = root.Window.activeFocusItem;
        let lost = false;
        while (at && at !== root) {
            if (!at.visible || !at.enabled || at.front === false && at.share !== undefined)
                lost = true;
            at = at.parent;
        }
        if (!at || lost)
            root.forceActiveFocus();
    }

    // Opening: the live desktop steps back into its frame as the wall builds round it in a dark
    // room; the lamp strikes as it lands. A desktop whose wallpaper hangs on no floor has no frame
    // to step back into: the room fades in over it.
    function opening(): void {
        // The desktop's windows as they stand, before the room covers them: its frames draw them.
        root.letGoOfWindows();
        root.holding = `wallpaper-${root.screen?.name ?? ""}`;
        Stills.take(root.holding);
        walkBack.stop();
        depthFade.stop();
        // A step out still playing no longer shuts it: this opening takes over from it.
        stepping.done = null;
        // A picture still being applied as you come back in is the one on the wall's Current.
        root.sendUnsent();
        root.release();
        Wallpapers.refresh();
        shortcuts.open = false;
        root.leaving = false;
        root.cancelling = false;
        root.askedView = "";
        root.appliedPath = Wallpapers.landing || Wallpapers.current;
        root.fronts = ({});
        root.seen = ({});
        root.floorName = "";
        root.remap();
        root.hung = root.floors.some(f => f.pictures.includes(root.appliedPath));
        const asked = Wallpapers.openOn;
        Wallpapers.openOn = "";
        root.view = "desktop";
        root.full = false;
        root.awake = false;
        root.stepTime = 0;
        root.out = root.hung ? 1 : 0;
        root.roomShown = root.hung ? 1 : 0;
        root.lit = 0;
        root.litPath = root.appliedPath;
        root.covering = root.hung && !root.reduced;
        root.busy = true;
        root.open = true;
        root.forceActiveFocus();
        root.wantSchemes();
        Theme.setRoom(root, root.room);
        Qt.callLater(() => {
            if (!root.open || root.leaving)
                return;
            // A view asked for as the panel opened, after this opening began, is the one it opens
            // on.
            const view = root.askedView || asked;
            root.askedView = "";
            root.playViews(["picture", "desktop", "lock"].includes(view) ? view : "picture");
            const landed = () => {
                root.covering = false;
                root.busy = false;
            };
            if (root.hung)
                root.stepTo(0, K.Tokens.duration.slow, landed);
            else
                root.fadeRoom(1, landed);
            barFade.fadeTo(1, root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long, K.Tokens.easing.emphasized_decel, null);
            root.strikeAfter(root.reduced ? K.Tokens.duration.short : K.Tokens.duration.slow);
        });
    }

    // The wall's Current follows the wallpaper while the gallery is open: a picture applied before
    // it opened lands, or fails, after.
    function followApplied(): void {
        const applied = Wallpapers.landing || Wallpapers.current;
        if (!root.open || root.leaving || root.cancelling || root.appliedPath === applied)
            return;
        root.appliedPath = applied;
        root.hung = root.floors.some(f => f.pictures.includes(root.appliedPath));
    }

    // Asks for the schemes of the floor you are on: the front first, then its neighbours, then the
    // rest of the floor.
    function wantSchemes(): void {
        if (root.holding === "")
            return;
        Wallpapers.wantSchemes(root.holding, Gallery.schemeOrder(root.floors[root.folder]?.pictures ?? [], root.ats[root.folder] ?? 0));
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
        if (!root.open || root.busy || root.cancelling || to === root.view || root.front === "")
            return;
        root.playViews(to);
        root.holdFor(root.frontArt()?.lock);
    }

    // A view asked for from outside, once no move plays.
    function takeAskedView(): void {
        if (root.askedView === "" || !root.open || root.busy || root.leaving || root.cancelling)
            return;
        const asked = root.askedView;
        root.askedView = "";
        root.setView(asked);
    }

    // Busy until the front frame's move has ended, or its frame has gone.
    function holdFor(lock: var): void {
        if (!lock || lock.playing === "")
            return;
        root.busy = true;
        moveEnd.target = lock;
        moveEnd.holding = true;
    }

    function moveEnded(): void {
        moveEnd.target = null;
        moveEnd.holding = false;
        root.busy = false;
    }

    // A frame whose move held the gallery has gone (a listing dropped it): nothing will end it.
    function checkHold(): void {
        if (moveEnd.holding && !root.frames().some(each => each.art.lock === moveEnd.target))
            root.moveEnded();
    }

    function wake(on: bool): void {
        const lock = root.frontArt()?.lock;
        if (!root.open || root.busy || root.cancelling || root.view !== "lock" || on === root.awake || !lock)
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
        root.forceActiveFocus();
        if (!root.open || root.busy || root.cancelling || full === root.full || root.front === "")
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
        fadingRoom.stop();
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

    // The room faded in or out over the desktop, `done` once it has.
    function fadeRoom(to: real, done: var): void {
        stepping.stop();
        roomFade.stop();
        fadingRoom.stop();
        stepping.done = done;
        fadingRoom.to = to;
        fadingRoom.duration = root.reduced ? K.Tokens.duration.short : to > 0 ? K.Tokens.duration.slow : K.Tokens.duration.long;
        fadingRoom.start();
    }

    function move(by: int): void {
        const pictures = root.floors[root.folder]?.pictures ?? [];
        if (!root.open || root.busy || root.cancelling || pictures.length === 0)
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
        root.setFront(root.folder, pictures[to]);
        root.wantSchemes();
        root.strikeAfter(root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long);
    }

    function pickFolder(level: int): void {
        if (!root.open || root.busy || root.cancelling || level === root.folder || !Gallery.canGoTo(level, root.floors.map(f => ({
                    count: f.pictures.length
                })), root.view, root.full))
            return;
        root.lightsOff();
        root.floorName = root.floors[level].name;
        root.wantSchemes();
        root.strikeAfter(root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long);
    }

    // D: the city settles onto the sky or lifts off it, kept for the lock too. On the Lock view the
    // clock fades out, the city settles and the clock fades back, so it never jumps across the
    // roofs in full view.
    function toggleDepth(): void {
        const depth = Wallpapers.depthOf(root.front);
        if (!root.open || root.busy || root.cancelling || !(depth.made || depth.flat) || depth.pending)
            return;
        const lock = root.frontArt()?.lock;
        if (root.view !== "lock" || !lock) {
            Wallpapers.setDepth(root.front, depth.flat);
            return;
        }
        root.busy = true;
        depthFade.lock = lock;
        depthFade.path = root.front;
        depthFade.on = depth.flat;
        depthFade.start();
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
        if (!root.open || root.front === "" || root.leaving || root.cancelling)
            return;
        dimming.stop();
        root.litPath = root.front;
        if (root.reduced)
            calmOn.start();
        else
            striking.start();
    }

    // Enter: the lamp goes off as the picture in front of you grows into the desktop, which shows
    // it from then on, in its colours, until it is applied.
    function apply(): void {
        if (!root.open || root.busy || root.cancelling || root.front === "")
            return;
        const path = root.front;
        const landing = Wallpapers.landing;
        // The picture still landing is held, not sent again; the one it replaces is sent again
        // behind it and held, or the one landing would win.
        root.applying = path === Wallpapers.current && landing === "" ? "" : path;
        root.unsent = path !== landing ? path : "";
        root.litPath = path;
        root.leave(() => root.sendUnsent(), path);
    }

    function sendUnsent(): void {
        if (root.unsent === "")
            return;
        const path = root.unsent;
        root.unsent = "";
        Wallpapers.set(path);
    }

    // Esc: the lamp goes off, the wall walks back to the picture you had in the dark, then steps
    // it out: the old wallpaper is back. From the full screen it steps back to the wall first.
    function cancel(): void {
        if (!root.open || root.leaving || root.cancelling)
            return;
        root.cancelling = true;
        shortcuts.open = false;
        // What was playing ends on its own, but hands nothing back: the cancel holds the gallery.
        moveEnd.target = null;
        moveEnd.holding = false;
        root.busy = true;
        root.lightsOff();
        const level = root.floors.findIndex(f => f.pictures.includes(root.appliedPath));
        if (level < 0 || root.front === root.appliedPath) {
            root.leaveApplied();
            return;
        }
        const walk = () => {
            root.floorName = root.floors[level].name;
            root.setFront(level, root.appliedPath);
            walkBack.start();
        };
        if (!root.full) {
            walk();
            return;
        }
        root.full = false;
        root.stepTime = root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long;
        root.stepTo(0, K.Tokens.duration.long, walk);
    }

    // Steps out onto the applied picture: one still landing is held as the desktop's picture until
    // it lands or fails, so the desktop never shows the one it replaces in between.
    function leaveApplied(): void {
        const landing = Wallpapers.landing;
        const held = landing !== "" && landing === root.appliedPath ? landing : "";
        root.applying = held;
        root.leave(() => {}, held);
    }

    // Steps the picture in front of you out to the desktop and shuts, `then` once it has; with no
    // frame to step out of, the room fades. From the full screen the controls fade over `short`
    // first: the picture already fills the screen and can't cover them.
    function leave(then: var, preview: string): void {
        walkBack.stop();
        shortcuts.open = false;
        root.busy = true;
        root.leaving = true;
        root.lightsOff();
        root.previewed = preview;
        Wallpapers.preview = preview;
        const steps = preview !== "" || root.hung;
        const go = () => {
            root.covering = steps && !root.reduced;
            root.stepTime = root.reduced ? K.Tokens.duration.short : K.Tokens.duration.slow;
            root.full = false;
            root.playViews("desktop");
            barFade.fadeTo(0, root.reduced ? K.Tokens.duration.short : K.Tokens.duration.medium, K.Tokens.easing.emphasized_accel, null);
            const shut = () => {
                then();
                root.shut();
            };
            if (steps)
                root.stepTo(1, K.Tokens.duration.slow, shut);
            else
                root.fadeRoom(0, shut);
        };
        if (root.full && !root.reduced)
            barFade.fadeTo(0, K.Tokens.duration.short, K.Tokens.easing.standard, go);
        else
            go();
    }

    function shut(): void {
        root.open = false;
        root.leaving = false;
        root.cancelling = false;
        root.busy = false;
        root.covering = false;
        moveEnd.target = null;
        moveEnd.holding = false;
        Wallpapers.stopSchemes(root.holding);
        root.letGoOfWindows();
        if (root.shown)
            Wallpapers.openOn = "";
        if (root.applying === "")
            root.release();
        if (root.shown)
            Panels.close();
    }

    function letGoOfWindows(): void {
        if (root.holding === "")
            return;
        Stills.forget(root.holding);
        root.holding = "";
    }

    // The shell's colours and the desktop's picture back to the applied wallpaper's: what this
    // one set of them, and only that.
    function release(): void {
        holdLimit.stop();
        root.applying = "";
        Theme.setRoom(root, null);
        if (root.previewed !== "" && Wallpapers.preview === root.previewed)
            Wallpapers.preview = "";
        root.previewed = "";
    }

    // How lit the room is through a strike.
    onStrikeAtChanged: {
        if (striking.running)
            root.lit = Gallery.strikeAt(K.Tokens.neon.strike, K.Motion.stutter, root.strikeAt);
    }

    Keys.onPressed: event => root.press(event)

    // What a key does on the gallery: `event` a key event, or one like it (`key`, `text`,
    // `isAutoRepeat`), accepted when it is the gallery's.
    function press(event: var): void {
        const action = Gallery.action(event.key, event.text, root.activeFocus, root.keys);
        // A held key repeats only the walk; held, `?` or a toggle would flip back and forth.
        if (event.isAutoRepeat && !Gallery.repeats(action)) {
            event.accepted = action !== "" || event.text === "?";
            return;
        }
        if ((event.text === "?" || event.key === Qt.Key_Escape) && shortcuts.take(event)) {
            event.accepted = true;
            return;
        }
        if (!root.open || root.leaving || root.cancelling) {
            event.accepted = action !== "";
            return;
        }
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

    // A control turned off hands the keyboard to the panel's scope, outside the gallery.
    Connections {
        target: root.Window.window

        function onActiveFocusItemChanged(): void {
            Qt.callLater(root.keepKeys);
        }
    }

    Connections {
        id: moveEnd

        // Whether a move holds the gallery busy till it ends.
        property bool holding: false

        target: null

        function onFinished(): void {
            root.moveEnded();
        }
    }

    // The one capture of each of the desktop's windows, made as the gallery opens: every frame
    // draws it, so a window is copied once however many frames show it. Nothing of it shows here.
    WindowStills {
        id: captured

        bare: true
        opacity: 0
        windows: root.windows
    }

    Connections {
        target: Wallpapers

        function onCurrentChanged(): void {
            if (root.applying !== "" && Wallpapers.current === root.applying)
                root.release();
            root.followApplied();
        }

        function onLandingChanged(): void {
            root.followApplied();
        }

        // `dot-theme set` has finished: failed, the old wallpaper and its colours come back at
        // once; done, they wait for the state file to say so, a little at most.
        function onApplied(path: string, ok: bool): void {
            if (path !== root.applying)
                return;
            if (!ok || Wallpapers.current === path)
                root.release();
            else
                holdLimit.restart();
        }

        // Taken only by the gallery on show and not on its way out: one on its way out leaves it,
        // and clears it as it shuts, so no later opening finds it.
        function onOpenOnChanged(): void {
            if (!root.shown || !root.open || root.leaving || root.cancelling || Wallpapers.openOn === "")
                return;
            root.askedView = Wallpapers.openOn;
            Wallpapers.openOn = "";
            root.takeAskedView();
        }
    }

    Timer {
        id: holdLimit

        interval: K.Tokens.duration.slow
        onTriggered: root.release()
    }

    Timer {
        id: strikeTimer

        onTriggered: root.strike()
    }

    // The wall walks back to the picture applied when it opened, then steps out.
    Timer {
        id: walkBack

        interval: root.reduced ? K.Tokens.duration.short : K.Tokens.duration.long
        onTriggered: root.leaveApplied()
    }

    // D on a lock: the clock out over `short`, the city settling over `long`, the clock back.
    SequentialAnimation {
        id: depthFade

        property var lock: null
        property string path: ""
        property bool on: false

        NumberAnimation {
            target: depthFade.lock
            property: "clockShown"
            to: 0
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }

        ScriptAction {
            script: Wallpapers.setDepth(depthFade.path, depthFade.on)
        }

        PauseAnimation {
            duration: K.Tokens.duration.long
        }

        NumberAnimation {
            target: depthFade.lock
            property: "clockShown"
            to: 1
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }

        onFinished: {
            if (root.open && !root.leaving && !root.cancelling)
                root.busy = false;
        }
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
            target: root
            property: "roomShown"
            to: 0
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }

        ScriptAction {
            script: root.out = roomFade.to
        }

        NumberAnimation {
            target: root
            property: "roomShown"
            to: 1
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }

        onFinished: stepping.done?.()
    }

    // The room in or out over a desktop it has no frame of.
    NumberAnimation {
        id: fadingRoom

        target: root
        property: "roomShown"
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.standard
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
        opacity: root.roomShown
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

                // Shut, nothing of the wall is made.
                model: root.visible ? root.floors.length : 0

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
                                tone: visible ? root.colours(modelData, root.mode)?.primary ?? "" : ""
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
                                live: root.open && floor.near && Math.abs(index - floor.at) <= 2
                                visible: floor.near && Math.abs(index - floor.at) <= 2
                                scheme: live ? Gallery.rolesOf(root.colours(modelData, root.view === "desktop" ? root.mode : "dark"), K.Tokens.source) : ({})
                                depth: Wallpapers.depthOf(modelData)
                                applied: modelData === root.appliedPath
                                video: modelData !== "" && Wallpapers.isVideo(modelData)
                                still: modelData !== "" && Wallpapers.isVideo(modelData) ? Wallpapers.poster(modelData) : modelData
                                clock: root.clockWords
                                windows: root.windows
                                captures: captured
                                out: root.out
                                zoom: root.zoom
                                screenWidth: root.width
                                screenHeight: root.height
                                phase: Gallery.phaseOf(root.view, root.isFront(floor.level, index), root.awake)
                                onClicked: {
                                    if (!root.open || root.busy || root.cancelling)
                                        return;
                                    if (front)
                                        root.step(!root.full);
                                    else if (floor.level === root.folder)
                                        root.move(index - floor.at);
                                }
                                onDepthToggled: root.toggleDepth()
                                onLockGone: Qt.callLater(root.checkHold)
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
                model: root.visible ? root.floors.length : 0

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

            // To `to` over `duration` on `curve`, `done` once there.
            function fadeTo(to: real, duration: int, curve: var, done: var): void {
                fading.stop();
                fading.done = done;
                fading.to = to;
                fading.duration = duration;
                fading.easing.bezierCurve = root.reduced ? K.Tokens.easing.standard : curve;
                fading.start();
            }
        }

        NumberAnimation {
            id: fading

            property var done: null

            target: barFade
            property: "shown"
            easing.type: Easing.BezierSpline
            onFinished: {
                const done = fading.done;
                fading.done = null;
                done?.();
            }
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
            canBefore: root.canBefore
            canAfter: root.canAfter
            keysFirst: root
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
                enabled: !root.reduced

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
