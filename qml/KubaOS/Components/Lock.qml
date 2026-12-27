import QtQuick
import QtQuick.Effects
import KubaOS.Components as K
import "lockmoves.js" as Moves
import "tint.js" as Tint

// The lock screen (`docs/design/components/lock.md`), a template of the shell's alone: its drawing,
// its states and its moves, as large as the screen it is drawn on. Who checks a password or a
// finger is its owner's business, as is putting it on a session lock: it holds no PAM and no
// Quickshell, so a picture of it (the power menu's) draws it as it is.
//
// At rest it is the wallpaper and its clock: the digits in Geist Light, the screen's share of its
// size, under a kicker line of where and which day and the date, in a light tint of the picture
// behind them, the city of a picture with depth standing in front. Awake the picture blurs and dims,
// the clock goes `scale.clock_awake` of its flight toward the bar's time, and the password's field
// rises alone at the bottom. The desktop is the still locking and unlocking play on: the windows
// its owner puts in `still`, and the bar with the clock's time in its ClockPill. What its owner
// gives as `notice` (what rings) stands on the glass under the clock, at rest and awake.
//
// Its numbers stand where `phase` puts them, or where a move playing has them (`play`, `lockmoves.js`).
// It draws in the tokens' scheme, which the shell makes the wallpaper's night one while it is
// locked, or in the roles its owner gives it (`scheme`), as the wallpaper picker draws each picture
// in its own. A picture of it (not `live`) takes no keyboard and no pointer.
Item {
    id: root

    // The wallpaper, and its depth: the city's cut-out and the plate behind it.
    property url picture: ""
    property url cutout: ""
    property url plate: ""
    property bool depth: true
    // How far the picture grows pushed in at rest (`DepthPicture`'s `pushedIn`).
    property real pushedIn: K.Tokens.scale.push
    // The digits' tint as the picture's depth files give it, read off the picture when empty.
    property string givenTint: ""
    // "rest", "awake", "desktop" or "picture" (the picture alone, no clock and no bar, as the
    // wallpaper picker's wall hangs it): where it stands while no move plays. A move ends in its
    // own.
    property string phase: "rest"
    // How far the picture alone stands pushed in, 0 to 1: the wall pushes in the one in front of
    // you and eases the others back.
    property real picturePush: 1
    // How far the city stands ahead of its sky, as the wall glides past it (`DepthPicture`'s).
    property real cityLead: 0
    // The colour roles it draws in, by their names, over the tokens' own: the wallpaper picker
    // draws each picture in its own scheme. Empty, the tokens'.
    property var scheme: ({})
    // What the field shows: "rest", "loading" (a password or a finger being checked), "error" (a
    // wrong password) or "unknown" (a finger the reader doesn't know), with `error` saying what went
    // wrong.
    property string moment: "rest"
    property string error: ""
    // Whether the machine has a fingerprint reader: its mark ends the field.
    property bool reader: true
    // The time, and whether it is a 12-hour clock's: its meridiem is the kicker's, after the date.
    property string time
    property bool twelve: false
    // The kicker: where and which day, then the date.
    property string place
    property string date
    // The bar clock's words, all but the time, which is the lock's: `ClockPill`'s.
    property string kanji
    property string barDate
    property string barDay
    property string whole
    property string weatherSymbol
    property string temperature
    property list<string> periods: []
    // Driven by a person: keys and presses wake it, the field takes the keyboard, and it goes back
    // to rest when left alone. Otherwise a picture of it, its field drawn lit.
    property bool live: false
    // Drawn scaled, as a picture of it: its cut clock's texture is sampled smoothly.
    property bool scaled: false
    // Held, a move stands where `seek` puts it rather than playing on its own.
    property bool held: false
    // How much of the clock shows over what its phase or move gives it, 0 to 1: an owner fading it
    // out while the picture under it changes, as the wallpaper picker's depth does.
    property real clockShown: 1
    // The desktop's windows, as its still shows them: under the bar, `deskTop` down.
    default property alias still: stillRoom.data
    // What stands under the clock on the glass, `size.panel` wide, a block of its owner's with its
    // own buttons (what rings), or null for none. Its buttons are the field's neighbours for Tab,
    // and a press on it is its own, waking nothing.
    property Item notice: null

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool portrait: root.height > root.width
    // The roles it draws in: `scheme`'s where it names one, the tokens' otherwise.
    readonly property color surfaceLowest: root.scheme.surface_container_lowest ?? K.Tokens.color.surface_container_lowest
    readonly property color surfaceTone: root.scheme.surface ?? K.Tokens.color.surface
    readonly property color surfaceInk: root.scheme.on_surface ?? K.Tokens.color.on_surface
    readonly property color variantInk: root.scheme.on_surface_variant ?? K.Tokens.color.on_surface_variant
    readonly property color primaryTone: root.scheme.primary ?? K.Tokens.color.primary
    readonly property bool busy: root.moment === "loading"
    readonly property bool missed: root.moment === "error" || root.moment === "unknown"
    readonly property alias field: field
    // The picture the lock draws, its push, blur and dim: what glass over it blurs.
    readonly property alias backdrop: wallpaper
    // Where the desktop's windows start, under the bar's band and its gap.
    readonly property real deskTop: K.Tokens.size.bar + K.Tokens.size.gap
    // The move playing, or empty.
    readonly property string playing: player.move
    // The picture's tint under the rest digits, or empty until the picture has been read.
    property string tint: ""

    // A password typed and Enter pressed, awake.
    signal submitted(string password)
    // A key, a press or a touch while awake: whoever shows a miss clears it.
    signal touched
    // A move has ended: `name` is the move.
    signal finished(string name)

    // Plays the move `name` (`lockmoves.js`) from where the lock stands now.
    function play(name: string): void {
        player.start(name);
    }

    // The move playing, `elapsed` milliseconds in: what a test or a frame of a move holds still.
    function seek(elapsed: real): void {
        player.to(elapsed);
    }

    // Super+L's: from the desktop's still to rest, or straight there when `still` asks it (a lid
    // closing, an idle suspend).
    function lockIn(still: bool): void {
        if (still) {
            player.stop();
            root.phase = "rest";
            return;
        }
        root.phase = "desktop";
        root.play("locking");
    }

    // Locked from the power menu's look at Lock: from where `look` (its numbers) stands, the
    // blur and the dim clear and the clock goes the rest of the way home, its kicker coming in.
    function lockFrom(look: var): void {
        root.given = look;
        root.play("settling");
    }

    // Wakes it, `typed` landing in the field as its first character. A key while it locks or goes
    // back to rest wakes it from where it is.
    function wake(typed: string): void {
        if (root.opening || !root.sleeping)
            return;
        field.text = typed;
        field.cursorPosition = typed.length;
        root.toField();
        root.play("waking");
    }

    // Back to rest: the field empties and sinks, and the next key wakes it again.
    function rest(): void {
        if (root.phase !== "awake" || root.opening || root.playing === "resting")
            return;
        idle.stop();
        root.play("resting");
        if (root.live)
            root.forceActiveFocus();
    }

    // The keyboard into the field, which keeps it awake for `duration.lock_idle`.
    function toField(): void {
        if (!root.live)
            return;
        field.forceActiveFocus();
        idle.restart();
    }

    // A wrong password: the field shakes, empties and turns Invalid.
    function wrong(): void {
        field.text = "";
        if (!root.opening && root.phase === "awake" && root.playing !== "resting")
            root.play("wrong");
    }

    // A finger the reader doesn't know: at rest or on its way there it wakes with the miss shown,
    // awake the mark alone shakes.
    function unknownFinger(): void {
        if (root.opening)
            return;
        const asleep = root.sleeping;
        if (asleep)
            root.toField();
        root.play(asleep ? "missing" : "missingAwake");
    }

    // The right password or a known finger: it opens to the desktop, its clock flying into the bar.
    function unlock(byFinger: bool): void {
        if (root.opening)
            return;
        idle.stop();
        root.opening = true;
        const awake = root.phase === "awake" || root.rousing;
        root.play(!awake ? "touching" : byFinger ? "knownAwake" : "unlocking");
    }

    // Whether it is opening to the desktop: nothing else plays after.
    property bool opening: false
    // Whether a key or a press wakes it: at rest, locking, or going back to rest.
    readonly property bool sleeping: (root.phase === "rest" && !root.rousing) || root.playing === "locking" || root.playing === "resting"
    // Whether it is on its way from rest to awake.
    readonly property bool rousing: root.playing === "waking" || root.playing === "missing"

    // The numbers as they stand still in `phase`.
    function standing(phase: string): var {
        const awake = phase === "awake";
        const desktop = phase === "desktop";
        const picture = phase === "picture";
        return {
            wake: awake ? 1 : 0,
            dim: awake ? 1 : 0,
            lift: awake ? 1 : 0,
            dock: desktop ? 1 : 0,
            push: desktop ? 0 : picture ? root.picturePush : 1,
            barred: desktop ? 1 : 0,
            reveal: awake ? 1 : 0,
            entry: 1,
            windows: desktop ? 1 : 0,
            // design-allow(size): the desktop's still drawn at its own size, a scale, not a length.
            size: desktop ? 1 : K.Tokens.scale.behind,
            clock: desktop || picture ? 0 : 1,
            kicker: desktop ? 0 : 1,
            bar: 1,
            barTime: desktop ? 1 : 0,
            around: desktop ? 1 : 0,
            shut: 0,
            print: 1,
            printOpen: 0,
            missed: root.moment === "unknown" ? 1 : 0,
            placeholder: 1,
            jolt: 0,
            printJolt: 0
        };
    }

    // Numbers its owner stands it at, over those of `phase`, until a move of its own plays: the
    // power menu's desktop moves the picture, the clock and the still by its own moves, and the
    // lock taken from the menu's look starts from where the look left them.
    property var given: ({})

    // The numbers now: a move's frame, or still.
    readonly property var n: player.move !== "" ? player.numbers : Object.assign(root.standing(root.phase), root.given)

    // The rest clock, the screen's share: on a wide screen `scale.lock_clock` of its height, at most
    // `scale.lock_clock_width` of its width; on a portrait one as large as fits its widest time in
    // the width less `space.s32` either side, so no time leaves it and the size never changes as the
    // minutes turn. The sizes are on whole logical pixels, the places on whole device pixels.
    readonly property real margin: K.Tokens.space.s32
    readonly property real reference: K.Tokens.type.clock_rest.size
    // design-allow(size): a screen with no size yet (a surface before its first configure) draws its clock a pixel tall rather than dividing by nothing.
    readonly property real restSize: Math.max(1, root.portrait ? Math.floor((root.width - 2 * root.margin) * root.reference / root.widestRest) : Math.round(Math.min(K.Tokens.scale.lock_clock * root.height, K.Tokens.scale.lock_clock_width * root.width)))
    // Geist Light's cap height, a share of its size: the digits' box is their caps. Read at
    // `type.clock_rest` in the 64ths of a pixel a text engine lays boxes out in.
    readonly property real cap: Math.round(K.Advances.capHeight(K.Tokens.type.clock_rest) * 64) / 64 / root.reference
    // The widest time the clock can show at `type.clock_rest`, figure by figure: the widest hour,
    // the colon and the widest minute, Geist's figures being proportional.
    readonly property real widestRest: {
        const figure = c => K.Advances.of(K.Tokens.type.clock_rest, false, c);
        const widthOf = words => Array.from(words).reduce((sum, c) => sum + figure(c), 0);
        const pad = v => String(v).padStart(2, "0");
        const hours = Array.from({
            length: root.twelve ? 12 : 24
        }, (_, h) => root.twelve ? String(h + 1) : pad(h));
        const minutes = Array.from({
            length: 60
        }, (_, m) => pad(m));
        return Math.max(...hours.map(widthOf)) + figure(":") + Math.max(...minutes.map(widthOf));
    }
    // The digits' width at the rest size, and the bar's time's in `type.body`, which the clock lands
    // as wide as.
    readonly property real digitsRest: K.Advances.of(K.Tokens.type.clock_rest, false, root.time) * root.restSize / root.reference
    readonly property real barNatural: K.Advances.of(K.Tokens.type.body, false, root.time)
    // The kicker beside the rest clock: `scale.lock_date` of it (the portrait share on a portrait
    // screen), shrunk to fit the width less `space.s32` either side should a long date need it,
    // never under `size.lock_date_least`; its baseline `scale.lock_date_gap` of it over the digits'
    // cap tops.
    readonly property string dateWords: ` · ${root.date}`
    readonly property real placeAt20: K.Advances.of(K.Tokens.type.clock_place, true, root.place)
    readonly property real dateAt20: K.Advances.of(K.Tokens.type.clock_date, true, root.dateWords)
    readonly property real kickerSize: {
        const least = K.Tokens.size.lock_date_least;
        const wanted = Math.max(least, (root.portrait ? K.Tokens.scale.lock_date_portrait : K.Tokens.scale.lock_date) * root.restSize);
        const wide = (root.placeAt20 + root.dateAt20) * wanted / K.Tokens.type.clock_date.size;
        const room = root.width - 2 * root.margin;
        return Math.round(Math.max(least, wide > room ? wanted * room / wide : wanted));
    }
    readonly property real kickerGap: Math.round((root.portrait ? K.Tokens.scale.lock_date_gap_portrait : K.Tokens.scale.lock_date_gap) * root.restSize)
    // How far the kicker's baseline is down its line, a share of its size: the date's, Geist's.
    readonly property real kickerBase: {
        const style = K.Tokens.type.clock_date;
        const ascent = K.Advances.ascent(style);
        return ((style.line - ascent - K.Advances.descent(style)) / 2 + ascent) / style.size;
    }
    // The digits' cap top at rest: their baseline `scale.lock_clock_base` of the screen's height down
    // (`scale.lock_clock_base_portrait` on a portrait one), the same on every wallpaper.
    readonly property real restTop: Math.round(((root.portrait ? K.Tokens.scale.lock_clock_base_portrait : K.Tokens.scale.lock_clock_base) * root.height - root.cap * root.restSize) * root.dpr) / root.dpr

    // The bar's band, out above the screen by its height and its shadow's reach until it slides in.
    readonly property real barShift: Math.round(-(K.Tokens.size.bar + K.Tokens.shadow.glass.y + K.Tokens.shadow.glass.blur) * (1 - root.n.barred) * root.dpr) / root.dpr
    readonly property real rowTop: Math.floor((K.Tokens.size.bar - K.Tokens.size.bar_row) / 2 * root.dpr) / root.dpr
    // Where the bar's time is: its middle across, and its baseline under the band's top.
    readonly property real barCx: pill.x + pill.capsuleMiddle
    readonly property real barBase: {
        const style = K.Tokens.type.body;
        const ascent = K.Advances.ascent(style);
        const height = ascent + K.Advances.descent(style);
        return pill.timeTop + Math.round(((style.line - height) / 2 + ascent) * root.dpr) / root.dpr;
    }

    // How far along its one flight the clock stands, rest (0) to the bar's time (1): waking takes it
    // `scale.clock_awake` of the way, unlocking the rest from there.
    readonly property real woken: root.n.lift * K.Tokens.scale.clock_awake
    readonly property real flown: root.woken + (1 - root.woken) * root.n.dock
    readonly property real k: 1 + (K.Tokens.type.body.size / root.restSize - 1) * root.flown
    readonly property real sizeNow: root.restSize * root.k
    // Geist Light's figures are a little narrower than Regular's: as it flies its letters spread by
    // what the bar's time is wider, an even share after each, so it lands as wide as the bar's time.
    readonly property real spread: (root.barNatural - root.digitsRest * K.Tokens.type.body.size / root.restSize) * root.flown
    // design-allow(size): a rounding slack, far under a device pixel, for a whole pixel that comes out a hair short.
    readonly property real digitsWidth: Math.ceil((root.digitsRest * root.k + root.spread) * root.dpr - 0.001) / root.dpr
    readonly property real digitsHeight: root.cap * root.sizeNow
    readonly property real barTop: root.barShift + root.rowTop + root.barBase - root.cap * K.Tokens.type.body.size
    readonly property real cx: root.width / 2 + (root.barCx - root.width / 2) * root.flown
    readonly property real clockLeft: Math.floor((root.cx - root.digitsWidth / 2) * root.dpr + 1e-6) / root.dpr
    readonly property real clockTop: Math.round((root.restTop + (root.barTop - root.restTop) * root.flown) * root.dpr) / root.dpr
    // The kicker scales with the clock as it is drawn now, never under `size.lock_date_least`.
    readonly property real kickerK: Math.max(root.k, K.Tokens.size.lock_date_least / root.kickerSize)
    readonly property real kickerNow: root.kickerSize * root.kickerK
    // Its baseline's depth in its line, on whole device pixels as the mockup's text puts it.
    readonly property real kickerFoot: Math.round(root.kickerBase * root.kickerNow * root.dpr) / root.dpr
    // Its line, on whole device pixels; its baseline stands where the rule puts it, whatever the line.
    readonly property real kickerLine: Math.round(K.Tokens.type.clock_date.line * root.kickerNow / K.Tokens.type.clock_date.size * root.dpr) / root.dpr
    // design-allow(size): a rounding slack, far under a device pixel, for a whole pixel that comes out a hair short.
    readonly property real placeWidth: Math.ceil(root.placeAt20 * root.kickerNow / K.Tokens.type.clock_place.size * root.dpr - 0.001) / root.dpr
    // design-allow(size): a rounding slack, far under a device pixel, for a whole pixel that comes out a hair short.
    readonly property real dateWidth: Math.ceil(root.dateAt20 * root.kickerNow / K.Tokens.type.clock_date.size * root.dpr - 0.001) / root.dpr
    readonly property real kickerLeft: Math.floor((root.cx - (root.placeWidth + root.dateWidth) / 2) * root.dpr + 1e-6) / root.dpr
    readonly property real kickerTop: root.clockTop + Math.round(-(root.kickerGap * root.k + root.kickerBase * root.kickerNow) * root.dpr) / root.dpr

    // The digits' baseline where waking puts the clock, whatever of the flight to the bar is
    // flown: what stands under the clock holds that place as the clock flies off into the bar or
    // in from it, and fades with the kicker.
    readonly property real wokenK: 1 + (K.Tokens.type.body.size / root.restSize - 1) * root.woken
    readonly property real barTopOut: Math.round(-(K.Tokens.size.bar + K.Tokens.shadow.glass.y + K.Tokens.shadow.glass.blur) * root.dpr) / root.dpr + root.rowTop + root.barBase - root.cap * K.Tokens.type.body.size
    readonly property real wokenFoot: Math.round((root.restTop + (root.barTopOut - root.restTop) * root.woken) * root.dpr) / root.dpr + root.cap * root.restSize * root.wokenK

    // The digits' colour: the picture's tint at rest (`on_surface` until it has arrived), toward
    // `on_surface` along the flight; the kicker's, the tint toward its own roles.
    readonly property color tinted: root.givenTint !== "" ? root.givenTint : root.tint !== "" ? root.tint : root.surfaceInk
    readonly property color digitsColour: K.Look.mix(root.tinted, root.surfaceInk, root.flown)
    readonly property color placeColour: K.Look.mix(root.tinted, root.primaryTone, root.flown)
    // The date's colour, whole, and how far it shows: drawn whole and faded as one, as its halo's
    // layers would fade its colour's own see-through twice.
    readonly property color dateColour: K.Look.mix(root.tinted, root.variantInk, root.flown)
    readonly property real dateFade: K.Tokens.opacity.clock_date + (1 - K.Tokens.opacity.clock_date) * root.flown

    readonly property var probe: ({
            role: "component",
            name: "Lock",
            variant: [root.phase, wallpaper.layered && root.depth ? "cutout" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    clip: true
    focus: root.live

    onActiveFocusChanged: {
        if (root.activeFocus && root.live && root.phase === "awake" && root.playing !== "resting")
            field.forceActiveFocus();
    }

    // A key the notice's buttons leave comes here: awake, Esc goes back to rest and typing goes
    // into the field.
    Keys.onPressed: event => {
        if (!root.live || root.opening)
            return;
        if (event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))
            return;
        const typed = event.text.length === 1 && event.text >= " " ? event.text : "";
        if (root.sleeping && event.key !== Qt.Key_Tab && event.key !== Qt.Key_Backtab && event.key !== Qt.Key_Escape) {
            event.accepted = true;
            root.wake(typed);
        } else if (!root.sleeping && root.phase === "awake" && event.key === Qt.Key_Escape) {
            event.accepted = true;
            root.rest();
        } else if (!root.sleeping && root.phase === "awake" && typed !== "") {
            event.accepted = true;
            field.text += typed;
            field.cursorPosition = field.text.length;
            root.toField();
            root.keepAwake();
        }
    }

    // Each key, press or touch keeps it awake for another `duration.lock_idle`.
    Timer {
        id: idle

        interval: K.Tokens.duration.lock_idle
        onTriggered: root.rest()
    }

    TapHandler {
        enabled: root.live
        onTapped: eventPoint => {
            if (noticeCard.holds(eventPoint.position))
                return;
            if (root.sleeping)
                root.wake("");
            else
                root.keepAwake();
        }
    }

    function keepAwake(): void {
        root.touched();
        if (root.live && root.phase === "awake" && !root.opening)
            idle.restart();
    }

    onFinished: name => {
        if (Moves.endsIn(name) === "rest")
            field.text = "";
    }

    // Plays a move's tracks, frame by frame, from where the numbers stand when it starts.
    QtObject {
        id: player

        property string move: ""
        property var tracks: []
        property real length: 0
        property real elapsed: 0
        property var from: ({})
        property var numbers: ({})

        function ms(name: string): real {
            return Moves.msOf(K.Tokens.duration, name);
        }

        // A move cut short hands on the numbers the new one leaves alone: they go on to where
        // they were going, on the same time, so a key while it locks wakes it from where it
        // stands and the desktop's still still goes.
        function start(name: string): void {
            const now = root.n;
            const tracks = Moves.timed(Moves.tracksOf(name, K.Motion.reduced), player.ms);
            const started = {};
            for (const each of tracks) {
                if (started[each.p])
                    continue;
                started[each.p] = true;
                each.from = now[each.p];
            }
            if (player.move !== "") {
                for (const each of player.tracks) {
                    if (!started[each.p] && each.end > player.elapsed)
                        tracks.push(Object.assign({}, each, {
                            start: each.start - player.elapsed,
                            end: each.end - player.elapsed
                        }));
                }
            }
            player.from = Object.assign({}, now);
            root.given = {};
            // The numbers stand where they are before the move is named, so nothing reads it empty.
            player.numbers = player.from;
            player.tracks = tracks;
            player.length = Moves.length(tracks);
            player.move = name;
            player.to(0);
        }

        function stop(): void {
            player.move = "";
        }

        function to(elapsed: real): void {
            if (player.move === "")
                return;
            player.elapsed = elapsed;
            const value = v => v === "behind" ? K.Tokens.scale.behind : v;
            const curve = name => K.Tokens.easing[name];
            player.numbers = Object.assign({}, player.from, Moves.at(player.tracks, elapsed, value, curve));
            if (elapsed < player.length)
                return;
            const name = player.move;
            const ends = Moves.endsIn(name);
            if (ends !== "")
                root.phase = ends;
            player.move = "";
            root.finished(name);
        }
    }

    // Moves the player on by each frame's time; a frame long past the move's end (the machine slept
    // through it) ends it there.
    FrameAnimation {
        running: player.move !== "" && !root.held
        onTriggered: player.to(player.elapsed + frameTime * 1000)
    }

    // Until the picture has arrived the screen is `surface_container_lowest`, and so it stays where
    // the picture can't be read.
    Rectangle {
        anchors.fill: parent
        color: root.surfaceLowest
    }

    K.DepthPicture {
        id: wallpaper

        anchors.fill: parent
        probed: false
        picture: root.picture
        cutout: root.cutout
        plate: root.plate
        depth: root.depth
        push: root.n.push
        pushedIn: root.pushedIn
        cityLead: root.cityLead
        blur: K.Tokens.size.lock_blur * root.n.wake
        dim: root.n.dim

        // What a geometry dump reads of the clock, where it stands between the plate and the city.
        // It is drawn over everything below (`clock`), the city taken out of it.
        Item {
            readonly property var probe: ({
                    role: "layout",
                    axis: "x",
                    gap: 0,
                    align: "centre",
                    over: true
                })

            x: root.kickerLeft
            y: root.kickerTop
            width: root.placeWidth + root.dateWidth
            height: root.kickerLine
            visible: root.n.kicker > 0 && root.n.clock > 0

            Item {
                readonly property var probe: ({
                        role: "text",
                        content: root.place,
                        natural: {
                            width: root.placeAt20 * root.kickerNow / K.Tokens.type.clock_place.size,
                            height: root.kickerLine
                        }
                    })

                width: root.placeWidth
                height: root.kickerLine
            }

            Item {
                readonly property var probe: ({
                        role: "text",
                        content: root.dateWords,
                        natural: {
                            width: root.dateAt20 * root.kickerNow / K.Tokens.type.clock_date.size,
                            height: root.kickerLine
                        }
                    })

                x: root.placeWidth
                width: root.dateWidth
                height: root.kickerLine
            }
        }

        Item {
            readonly property var probe: ({
                    role: "text",
                    over: true,
                    // Boxed at the reference size, it runs past a screen smaller than the 1080
                    // tall one: it is held to itself.
                    overhangs: true,
                    content: root.time,
                    // What the words need at the size drawn; the spread between letters is the box's.
                    natural: {
                        width: root.digitsRest * root.k,
                        height: root.reference
                    }
                })

            // Laid out at the reference size and drawn at the clock's own: its box is the words'
            // at `type.clock_rest`, from the digits' left and their cap top.
            x: root.clockLeft
            y: root.clockTop
            width: K.Look.snapUp(K.Advances.of(K.Tokens.type.clock_rest, false, root.time), root.dpr)
            height: root.reference
            visible: root.n.clock > 0
        }
    }

    // The desktop's windows, stepping back to `scale.behind` round the screen's middle as they fade.
    Item {
        id: stillRoom

        anchors.fill: parent
        opacity: root.n.windows
        scale: root.n.size
    }

    // The bar's band, sliding straight up out of the screen and back, carrying the bar's clock.
    // Out of the screen it is see-through rather than hidden: its row is laid out only while it
    // is visible, and the clock flies to where its time stands from the first frame.
    Item {
        id: band

        readonly property bool shown: root.n.barred > 0

        y: root.barShift
        width: root.width
        height: K.Tokens.size.bar
        opacity: band.shown ? root.n.bar : 0

        K.Glass {
            anchors.fill: parent
            visible: band.shown
            flush: true
            behind: band.shown ? wallpaper : null
            scheme: root.scheme
        }

        K.ClockPill {
            id: pill

            x: Math.floor((root.width / 2 - pill.capsuleMiddle) * root.dpr) / root.dpr
            y: root.rowTop
            interactive: false
            scheme: root.scheme
            kanji: root.kanji
            date: root.barDate
            day: root.barDay
            time: root.time
            whole: root.whole
            weatherSymbol: root.weatherSymbol
            temperature: root.temperature
            twelve: root.twelve
            periods: root.periods
            timeShown: root.n.barTime
            aroundShown: root.n.around
        }
    }

    // The clock, drawn over everything below and still behind the city: the city's alpha, where it
    // stands as it pushes, is taken out of it, so the roofs cut it exactly as they would standing in
    // front of it, and it never crosses them however it flies.
    Item {
        id: clock

        // The box the digits and the kicker take, with room round it for the kicker's halo.
        readonly property real pad: K.Tokens.size.halo * 2
        readonly property real boxLeft: Math.min(root.clockLeft, root.kickerLeft) - clock.pad
        readonly property real boxTop: root.kickerTop - clock.pad
        readonly property bool cut: wallpaper.cityShown && wallpaper.ready

        x: clock.boxLeft
        y: clock.boxTop
        width: Math.max(root.clockLeft + root.digitsWidth, root.kickerLeft + root.placeWidth + root.dateWidth) + clock.pad - clock.boxLeft
        height: root.clockTop + root.digitsHeight + clock.pad - clock.boxTop
        opacity: root.n.clock * root.clockShown
        visible: opacity > 0
        layer.enabled: clock.cut
        // Drawn scaled, its texture is sampled, never picked pixel by pixel; the lock itself, and a
        // picture of it at its own size, draw it pixel for pixel.
        layer.smooth: root.scaled
        layer.effect: ShaderEffect {
            readonly property var city: cityUnder

            fragmentShader: "shaders/uncut.frag.qsb"
        }

        // The kicker: where and which day in `clock_place`, then the date in `clock_date`, each on
        // its baseline, round each letter a halo of `surface` that follows the glyphs, a tight one
        // holding the strokes' edges and a soft one round the word.
        Item {
            id: kicker

            x: root.kickerLeft - clock.boxLeft
            y: root.kickerTop - clock.boxTop
            width: root.placeWidth + root.dateWidth
            height: root.kickerLine
            opacity: root.n.kicker
            visible: opacity > 0

            Haloed {
                tone: root.surfaceTone

                Words {
                    foot: root.kickerFoot
                    size: root.kickerNow
                    style: K.Tokens.type.clock_place
                    text: root.place
                    color: root.placeColour
                }
            }

            Haloed {
                fade: root.dateFade
                tone: root.surfaceTone

                Words {
                    x: root.placeWidth
                    foot: root.kickerFoot
                    size: root.kickerNow
                    style: K.Tokens.type.clock_date
                    text: root.dateWords
                    color: root.dateColour
                }
            }
        }

        Words {
            x: root.clockLeft - clock.boxLeft
            foot: root.clockTop - clock.boxTop + root.digitsHeight
            size: root.sizeNow
            style: K.Tokens.type.clock_rest
            text: root.time
            color: root.digitsColour
            // design-allow(font): a guard against dividing by no letters, not a spacing.
            font.letterSpacing: root.spread / Math.max(1, root.time.length)
        }
    }

    // The city over the clock's box, which the clock is drawn through.
    ShaderEffectSource {
        id: cityUnder

        visible: false
        live: clock.cut
        sourceItem: clock.cut ? wallpaper.front : null
        sourceRect: Qt.rect(clock.x, clock.y, clock.width, clock.height)
    }

    // The notice under the clock, on the glass: `size.panel` wide, `space.s8` inside, its top
    // `space.s32` under the digits' baseline as waking places them.
    K.Glass {
        id: noticeCard

        readonly property bool shown: root.notice !== null

        // Whether `point`, in the lock's own pixels, is on the card while it shows.
        function holds(point: point): bool {
            return noticeCard.shown && noticeCard.opacity > 0 && noticeCard.contains(noticeCard.mapFromItem(root, point.x, point.y));
        }

        x: Math.floor((root.width - K.Tokens.size.panel) / 2 * root.dpr) / root.dpr
        y: K.Look.snap(root.wokenFoot + K.Tokens.space.s32, root.dpr)
        width: K.Tokens.size.panel
        height: (root.notice?.implicitHeight ?? 0) + 2 * K.Tokens.space.s8
        opacity: root.n.kicker
        visible: noticeCard.shown && noticeCard.opacity > 0
        behind: noticeCard.visible ? wallpaper : null

        Item {
            id: noticeBody

            x: K.Tokens.space.s8
            y: K.Tokens.space.s8
            width: noticeCard.width - 2 * K.Tokens.space.s8
            height: noticeCard.height - 2 * K.Tokens.space.s8
        }
    }

    onNoticeChanged: {
        if (root.notice === null)
            return;
        root.notice.parent = noticeBody;
        root.notice.width = Qt.binding(() => noticeBody.width);
    }

    // The password's field at the bottom of the screen, alone: no card under it. Its room is a
    // card's content's, `size.panel` wide, `space.s16` inside at its top and foot, standing
    // `size.gap` above the screen's bottom, so the field stands where a card would hold it. It rises
    // `space.s8` into place as it fades in.
    Item {
        id: entry

        readonly property real tall: 2 * K.Tokens.space.s16 + K.Tokens.size.control_md

        x: Math.floor((root.width - K.Tokens.size.panel) / 2 * root.dpr) / root.dpr
        // design-allow(size): `1 -` the share of the rise still to go, not a length.
        y: root.height - K.Tokens.size.gap - entry.tall + K.Look.snap((1 - root.n.reveal) * K.Tokens.space.s8, root.dpr)
        width: K.Tokens.size.panel
        height: entry.tall
        // A picture of the lock has a field to show, not one to type in.
        enabled: root.live
        opacity: root.n.reveal * root.n.entry
        // Shown from the moment waking starts, so the keyboard lands in the field at once.
        visible: root.phase === "awake" || root.playing !== ""

        K.Container {
            y: K.Tokens.space.s16
            width: entry.width

            K.Field {
                id: field

                readonly property real drawnLeft: K.Tokens.space.s12
                readonly property real drawnTop: K.Look.centre(field.height - field.style.icon, field.dpr)

                icon: root.busy ? "hourglass_top" : "lock"
                placeholder: root.busy ? "Checking…" : root.missed ? root.error : "Password"
                secret: true
                scheme: root.scheme
                trailing: root.reader ? "fingerprint" : ""
                trailingColor: K.Look.mix(root.primaryTone, K.Tokens.color.error, root.n.missed)
                status: root.moment === "error" ? "Invalid" : "Normal"
                focused: root.live ? field.activeFocus : true
                iconShown: 1 - root.n.shut
                trailingShown: root.n.print
                trailingShift: root.n.printJolt * K.Tokens.space.s4
                placeholderShown: root.n.placeholder
                onAccepted: {
                    if (root.live && !root.opening && !root.busy && field.text !== "")
                        root.submitted(field.text);
                }
                onKeyPressed: event => {
                    root.keepAwake();
                    if (event.key === Qt.Key_Escape) {
                        event.accepted = true;
                        root.rest();
                    } else if (event.key === Qt.Key_Tab || event.key === Qt.Key_Backtab) {
                        event.accepted = !noticeCard.shown;
                    }
                }

                transform: Translate {
                    x: K.Look.snap(root.n.jolt * K.Tokens.space.s4, field.dpr)
                }

                // With no card under it, the glass's soft shadow lifts the field off any picture.
                K.BoxShadow {
                    z: -1
                    corner: K.Tokens.radius.control
                    nearY: K.Tokens.shadow.glass_contact.y
                    nearBlur: K.Tokens.shadow.glass_contact.blur
                    nearOpacity: K.Tokens.shadow.glass_contact.opacity
                    farY: K.Tokens.shadow.glass.y
                    farBlur: K.Tokens.shadow.glass.blur
                    farOpacity: K.Tokens.shadow.glass.opacity
                }

                // The `lock_open` in `primary` the right password turns the field's `lock` into,
                // and the one a known finger turns the reader's mark into.
                K.Icon {
                    x: field.drawnLeft
                    y: field.drawnTop
                    visible: !root.busy && opacity > 0
                    opacity: root.n.shut
                    name: "lock_open"
                    size: field.style.icon
                    color: root.primaryTone
                }

                K.Icon {
                    x: field.width - field.drawnLeft - field.style.icon
                    y: field.drawnTop
                    visible: root.reader && !root.busy && opacity > 0
                    opacity: root.n.printOpen
                    name: "lock_open"
                    size: field.style.icon
                    color: root.primaryTone
                }
            }
        }
    }

    // The picture's tint under the rest digits, read once the picture is in: its pixels under the
    // digits' box as they stand at rest, pushed in, every other one of the picture's own.
    Loader {
        // Only for a clock that shows: the picture alone and the desktop draw no digits.
        active: root.n.clock > 0 && root.picture.toString() !== "" && wallpaper.ready && root.givenTint === "" && root.tint === "" && root.time !== ""

        sourceComponent: Canvas {
            id: reader

            // design-allow(size): the one pixel a canvas needs to read a picture, never drawn.
            width: 1
            // design-allow(size): the one pixel a canvas needs to read a picture, never drawn.
            height: 1
            visible: false
            renderTarget: Canvas.Image
            // Reads the picture once the canvas can: a canvas made once the window is up is
            // available from the start and never says so, and a picture the screen already shows
            // is loaded at once, with no word of it either; one still loading says when it is.
            function read(): void {
                if (!reader.available)
                    return;
                reader.loadImage(root.picture);
                reader.tintFrom();
            }

            function tintFrom(): void {
                // As words: given a url, the canvas makes no image of it.
                const image = reader.getContext("2d").createImageData(root.picture.toString());
                if (!image || image.width === 0)
                    return;
                const scale = Math.max(root.width / image.width, root.height / image.height);
                const push = K.Motion.reduced ? 1 : root.pushedIn;
                const flat = {
                    left: (root.width - image.width * scale) / 2,
                    top: (root.height - image.height * scale) / 2
                };
                const cover = {
                    scale: scale * push,
                    left: root.width / 2 + (flat.left - root.width / 2) * push,
                    top: root.height + (flat.top - root.height) * push
                };
                const box = K.Look.snapUp(root.digitsRest, root.dpr);
                const made = Tint.tint(root.picture.toString(), image, {
                    x: root.width / 2 - box / 2,
                    y: root.restTop,
                    width: box,
                    height: root.cap * root.restSize
                }, cover);
                reader.unloadImage(root.picture);
                root.tint = made;
            }

            Component.onCompleted: reader.read()
            onAvailableChanged: reader.read()
            onImageLoaded: reader.tintFrom()
        }
    }

    onPictureChanged: root.tint = ""

    // Words of the clock drawn at any size, a fraction of a pixel too, its baseline on `foot`: Qt
    // sets a font in whole pixels, and the rest of the size is a scale.
    component Words: Text {
        id: words

        property real size: K.Tokens.type.body.size
        property real foot: 0
        property QtObject style: K.Tokens.type.body
        // Words beyond ASCII are shaped and kerned, as their width is measured and the mockup
        // draws them; plain ones neither.
        readonly property bool shaped: /[^\x00-\x7f]/.test(words.text)

        y: words.foot - words.baselineOffset * words.scale
        scale: words.size / words.font.pixelSize
        transformOrigin: Item.TopLeft
        font.family: words.style.family
        font.weight: words.style.weight
        // design-allow(font): Qt sets a font in whole pixels, never under one; the rest of the size is a scale.
        font.pixelSize: Math.max(1, Math.round(words.size))
        font.kerning: words.shaped
        font.preferShaping: words.shaped
        font.hintingPreference: Font.PreferNoHinting
        renderType: Text.NativeRendering
    }

    // Words with their halo: a tight one holding the strokes' edges and a soft one round the word,
    // as CSS's two text shadows. Drawn whole and shown `fade` of the way as one: a see-through
    // colour inside a layer comes out of MultiEffect fainter than it went in. Its halos are as
    // much stronger, so they show at their own opacities.
    component Haloed: Item {
        id: haloed

        property real fade: 1
        // The halo's colour: `surface` in the scheme the lock draws in.
        property color tone: K.Tokens.color.surface
        default property alias words: edged.data

        anchors.fill: parent
        opacity: haloed.fade
        layer.enabled: true
        // At multiplier 1, MultiEffect spreads a shadow as far as CSS's text shadow of the same
        // radius, a deviation of half of it.
        layer.effect: Halo {
            shadowColor: haloed.tone
            reach: K.Tokens.space.s12
            blurMax: K.Tokens.size.halo
            blurMultiplier: 1
            shadowOpacity: Math.min(1, K.Tokens.opacity.halo / haloed.fade)
        }

        Item {
            id: edged

            anchors.fill: parent
            layer.enabled: true
            layer.effect: Halo {
                shadowColor: haloed.tone
                reach: K.Tokens.space.s4
                blurMax: K.Tokens.size.halo_edge
                shadowOpacity: Math.min(1, K.Tokens.opacity.halo_edge / haloed.fade)
            }
        }
    }

    // A halo of `surface` round each letter, following the glyphs, so no shape shows: a text shadow
    // as CSS draws one, `blurMax` its radius. It reaches `reach` past the words on every side, a
    // whole number of device pixels at every scale the shell runs at, so the words are drawn on
    // the screen's pixels rather than between them.
    component Halo: MultiEffect {
        required property real reach

        shadowEnabled: true
        shadowColor: K.Tokens.color.surface
        shadowBlur: 1
        shadowHorizontalOffset: 0
        shadowVerticalOffset: 0
        autoPaddingEnabled: false
        paddingRect: Qt.rect(reach, reach, reach, reach)
    }
}
