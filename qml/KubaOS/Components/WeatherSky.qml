import QtQuick
import KubaOS.Components as K
import "falling.js" as Falling
import "sky.js" as Sky

// A live sky for an hour and a weather, drawn behind a weather card's words, with the rain, snow or
// hail of its readings falling across it and landing on the tops of those words. The sky is
// `shaders/weathersky.frag`; what falls is `falling.js`, drawn a `FallingPiece` each.
//
// Its owner gives it the hour, the weather and the readings. Every value the sky draws eases
// toward what they ask for, so a change of weather is a blend; `land()` goes there at once, as an
// hour being dragged does. It fills its box and cuts nothing but what falls past it: a card rounds
// it (`Rounded`).
//
// It draws a frame only while it is live: shown, on screen and not `paused`. `still`, or with
// motion reduced, it is one picture: nothing falls, no lightning, nothing moves.
Item {
    id: root

    // What its owner lays over the sky: what falls behind the words is under it, what falls in
    // front over it.
    default property alias content: between.data
    readonly property alias over: between
    // The hour, 0 to 24, with its minutes as a fraction.
    property real hour: 12
    // One of `sky.js`'s nine: "clear", "fair", "partly", "overcast", "fog", "rain", "thunderstorm",
    // "snow" or "hail".
    property string weather: "clear"
    // The readings the forecast gives, by `sky.js`'s names; one left out is the weather's usual.
    property var readings: ({})
    property bool still: false
    property bool reduced: K.Motion.reduced
    // Held where it is until it isn't: in a popup that is shut.
    property bool paused: false
    // The words what falls lands on: `Text`s, or parts with their `text`, `style` and
    // `baselineOffset`.
    property var landOn: []
    // Where its clouds and stars stand at the start, in seconds of its clock: skies side by side
    // take different seeds, so no two are the same picture.
    property real seed: 0
    // Shown as it is this many seconds in, held there: a live sky's sample. Live under 0.
    property real moment: -1
    // Being carried from one card's place to another's (`WeatherCarry`): what falls keeps its
    // density while the box changes, and lands on nothing.
    property bool carried: false
    // The box what falls falls over, from its top left: its own, or while it is carried the larger
    // of the two cards', so as many fall all the way and none starts over as the box changes.
    property size room: Qt.size(root.width, root.height)

    readonly property var probe: ({
            role: "component",
            name: "WeatherSky",
            variant: root.still ? "still" : "",
            fixed: {
                width: false,
                height: false
            }
        })
    readonly property bool moving: !root.still && !root.reduced
    readonly property bool held: root.moving && root.moment >= 0
    readonly property bool live: root.moving && !root.held && !root.paused && root.visible && Window.window !== null && Window.window.visible && root.onScreen()

    readonly property var told: Sky.readingsOf(root.weather, root.readings)
    readonly property var goal: Sky.target(root.hour, root.weather, root.told)
    readonly property string kind: root.moving ? Sky.falling(root.weather, root.told) : ""
    readonly property var wanted: root.kind !== "" ? Sky.fallOf(root.kind, root.told, root.width * root.height) : null
    readonly property var boxes: root.moving && !root.carried ? root.landOn.reduce((boxes, words) => boxes.concat(root.boxesOf(words)), []) : []
    // Each named line's ink, which bright cloud dims behind; none while it is carried.
    readonly property var lines: root.carried ? [] : root.landOn.map(words => root.lineOf(words)).filter(line => line !== null)

    // Its clock in seconds, how far the clouds have drifted, and the lightning: how bright it is,
    // when its echo comes and when the next may strike.
    property real time: root.seed
    property real drift: 0
    property real flash: 0
    property real echo: 0
    property real nextFlash: 0
    // What it draws now, every value on its way to `goal`.
    property var now: root.goal
    property var fall: null
    property var random: Math.random
    // The pieces drawn, made as they are needed and kept.
    readonly property var pieces: ({
            drops: [],
            splashes: [],
            settled: []
        })

    // From this size a figure is landed on one by one; smaller words are each one box.
    // design-allow(size): a threshold the type styles are compared with, never drawn.
    readonly property int figureSize: 32
    // How soft what falls is, behind the words and before them: their layers' blur in `atmos-fx`.
    readonly property var softness: [0.8, 0.6]
    // Where each piece of it is in the sky's stack: under the words' layer or over it.
    readonly property int behind: 0
    readonly property int before: 2

    // Goes to what the hour, the weather and the readings ask for at once.
    function land(): void {
        root.now = root.goal;
    }

    // Goes on from where `other`, another sky, is: its clock, its clouds, its colours and all that
    // falls.
    function take(other: WeatherSky): void {
        root.time = other.time;
        root.drift = other.drift;
        root.flash = other.flash;
        root.echo = other.echo;
        root.nextFlash = other.nextFlash;
        root.now = root.moving ? other.now : root.goal;
        root.fall = other.fall;
        other.fall = null;
        other.drawFall();
        root.settle();
    }

    // Whether any of it shows in the window and in every ancestor that clips it.
    function onScreen(): bool {
        let x = 0;
        let y = 0;
        for (let item = root; item; item = item.parent) {
            if (item !== root && (item.clip || !item.parent) && (x >= item.width || y >= item.height || x + root.width <= 0 || y + root.height <= 0))
                return false;
            x += item.x;
            y += item.y;
        }
        return true;
    }

    // The boxes of `words`' ink, one to a figure or a word, from the sky's corner:
    // what falls lands on the ink, not on the line's box, which reaches well above it.
    function boxesOf(words: Item): var {
        let x = 0;
        let y = words.baselineOffset;
        for (let item = words; item && item !== root; item = item.parent) {
            x += item.x;
            y += item.y;
        }
        const style = words.style;
        const shaped = /[^\x00-\x7f]/.test(words.text);
        const metrics = K.Advances.metricsFor(K.Advances.fontKey(style, shaped, false), style, shaped, false);
        const boxes = [];
        let at = 0;
        // Cut at its spaces, or between every figure. Qt's strings have no `matchAll`.
        for (const part of style.size >= root.figureSize ? Array.from(words.text) : words.text.split(/(\s+)/)) {
            const before = words.text.slice(0, at);
            at += part.length;
            if (part.trim() === "")
                continue;
            const ink = metrics.tightBoundingRect(part);
            const left = x + K.Advances.of(style, shaped, before) + ink.x / K.Advances.precisionOf(style);
            const top = y + ink.y / K.Advances.precisionOf(style);
            boxes.push({
                x: left,
                y: top,
                right: left + ink.width / K.Advances.precisionOf(style),
                bottom: top + ink.height / K.Advances.precisionOf(style)
            });
        }
        return boxes;
    }

    // The box of `words`' ink on its line, from the sky's corner, or null for no words.
    function lineOf(words: Item): var {
        const boxes = root.boxesOf(words);
        if (boxes.length === 0)
            return null;
        return boxes.reduce((line, each) => ({
                    x: Math.min(line.x, each.x),
                    y: Math.min(line.y, each.y),
                    right: Math.max(line.right, each.right),
                    bottom: Math.max(line.bottom, each.bottom)
                }));
    }

    // Line `index` as the shader reads it, its corners; an empty one where there is none.
    function lineAt(index: int): vector4d {
        const line = root.lines[index];
        return line ? Qt.vector4d(line.x, line.y, line.right, line.bottom) : Qt.vector4d(0, 0, 0, 0);
    }

    // Sets what falls as the weather, the box and the words ask now, and draws it. It falls in
    // logical pixels: a drop is as big beside the words on every display.
    function settle(): void {
        if (!root.wanted || root.room.width <= 0 || root.room.height <= 0) {
            root.fall = null;
        } else {
            if (root.fall?.kind !== root.wanted.kind)
                root.fall = Falling.make(root.wanted.kind, root.random);
            Falling.set(root.fall, root.carried && root.fall.drops.length > 0 ? root.fall : root.wanted, root.room.width, root.room.height);
            Falling.land(root.fall, root.boxes);
        }
        root.drawFall();
    }

    // Once for all that changed together, when every binding has followed.
    function changed(): void {
        Qt.callLater(root.refresh);
    }

    function refresh(): void {
        if (root.held)
            root.hold();
        else
            root.settle();
    }

    // `seconds` on: every value eased toward its goal, the clouds and the lightning.
    function pass(seconds: real): void {
        root.time += seconds;
        if (root.now !== root.goal)
            root.now = Sky.eased(root.now, root.goal, 1 - Math.exp(-seconds * 2.2));
        root.drift += seconds * root.now.drift;
        // Lightning: a flash at a random moment, a second flicker after it, both dying fast.
        let flash = root.flash;
        if (root.now.thunder > 0.3 && root.time > root.nextFlash) {
            flash = 1;
            root.echo = root.time + 0.12;
            root.nextFlash = root.time + 2.5 + root.random() * 6;
        }
        if (root.echo > 0 && root.time > root.echo) {
            flash = Math.max(flash, 0.7);
            root.echo = 0;
        }
        root.flash = flash < 1e-4 ? 0 : flash * Math.exp(-seconds * 9);
    }

    // Plays the sky from its start to `moment`, the same each time, and holds it there.
    function hold(): void {
        const frame = 1 / 60;
        root.random = Falling.numbers(root.seed);
        root.time = root.seed;
        root.drift = 0;
        root.flash = 0;
        root.echo = 0;
        root.nextFlash = 0;
        root.now = root.goal;
        root.fall = null;
        root.settle();
        for (let at = frame; at <= root.moment + frame / 2; at += frame) {
            root.pass(frame);
            if (root.fall)
                Falling.step(root.fall, frame);
        }
        root.drawFall();
    }

    function drawFall(): void {
        const fall = root.fall;
        const drops = root.piecesFor("drops", fall?.drops ?? []);
        const splashes = root.piecesFor("splashes", (fall?.splashes ?? []).filter(drop => drop.active));
        const settled = root.piecesFor("settled", (fall?.settled ?? []).filter(piece => piece.active));
        for (const [piece, drop] of drops)
            root.drawDrop(piece, drop);
        for (const [piece, drop] of splashes) {
            piece.tail = piece.head = 0.7 * drop.width;
            piece.strength = drop.alpha * (1 - drop.age / drop.lifetime);
            piece.point(drop.vx * 0.012, drop.vy * 0.012 + drop.length);
            piece.place(drop.x, drop.y);
        }
        for (const [piece, flake] of settled) {
            piece.tail = piece.head = root.discOf(flake.radius * (0.85 + flake.depth * 0.2));
            piece.strength = flake.alpha;
            piece.place(flake.x, flake.y - flake.radius * 0.45);
        }
    }

    // The radius of a disc whose edge fades over the last pixel of `radius`, as the library's does.
    function discOf(radius: real): real {
        return Math.max(0, radius - 0.5);
    }

    // A falling one. Its shape changes only when it starts over.
    function drawDrop(piece: FallingPiece, drop: var): void {
        const kind = root.fall.kind;
        if (drop.turned || piece.drop !== drop) {
            piece.drop = drop;
            drop.turned = false;
            piece.streak = kind === "rain";
            piece.stone = kind === "hail";
            piece.strength = drop.alpha;
            if (kind === "rain") {
                piece.head = (drop.behind ? 1.3 * (0.48 + drop.depth * 0.52) : 1.45 * drop.depth) * (1 + root.fall.speed * 0.15) * 0.8;
                piece.tail = 0.22 * piece.head;
                piece.point(drop.vx * 0.018, drop.length);
            } else {
                piece.tail = piece.head = root.discOf(drop.radius);
                piece.point(0, 0);
            }
        }
        piece.z = drop.under ? root.behind : root.before;
        piece.blur = root.softness[drop.under ? 0 : 1];
        piece.place(drop.shownX ?? drop.x, drop.y);
    }

    // Each of `shapes` with the piece that draws it, the spare pieces hidden.
    function piecesFor(name: string, shapes: var): var {
        const pool = root.pieces[name];
        while (pool.length < shapes.length)
            pool.push(piece.createObject(root));
        pool.forEach((each, i) => each.visible = i < shapes.length);
        const [red, green, blue, alpha] = Falling.KINDS[root.fall?.kind ?? "rain"].color;
        return shapes.map((shape, i) => {
            const each = pool[i];
            if (each.kindOf !== root.fall.kind) {
                each.kindOf = root.fall.kind;
                each.color = Qt.vector4d(red / 255, green / 255, blue / 255, alpha);
            }
            return [each, shape];
        });
    }

    onGoalChanged: {
        if (!root.moving)
            root.now = root.goal;
        root.changed();
    }
    onMovingChanged: {
        if (!root.moving) {
            root.now = root.goal;
            root.flash = 0;
        }
        root.changed();
    }
    onWantedChanged: root.changed()
    onBoxesChanged: root.changed()
    onMomentChanged: root.changed()
    onRoomChanged: root.changed()
    Component.onCompleted: {
        // From here on it goes to its goal by easing.
        root.now = root.goal;
        root.changed();
    }

    FrameAnimation {
        // Nothing has passed on the first frame after a stop.
        property bool fresh: true

        running: root.live
        onRunningChanged: fresh = true
        onTriggered: {
            const seconds = fresh ? 0 : frameTime;
            root.pass(Math.min(0.1, seconds));
            if (root.fall) {
                Falling.step(root.fall, fresh ? 1 / 60 : seconds);
                root.drawFall();
            }
            fresh = false;
        }
    }

    ShaderEffect {
        readonly property vector4d topCover: root.painted(root.now.top, root.now.cover)
        readonly property vector4d bottomFog: root.painted(root.now.bottom, root.now.fog)
        readonly property vector4d litHaze: root.painted(root.now.lit, root.now.haze)
        readonly property vector4d shadeGlare: root.painted(root.now.shade, root.now.glare)
        readonly property vector4d sunHalo: root.painted(root.now.sun, root.now.halo)
        readonly property vector4d places: Qt.vector4d(...root.now.sunAt, ...root.now.moonAt)
        readonly property vector4d strengths: Qt.vector4d(root.now.sunUp, root.now.moonUp, root.now.stars, root.now.smog)
        readonly property vector4d clock: Qt.vector4d(root.time, root.drift, root.flash * root.now.thunder, width / Math.max(height, 1))
        readonly property vector4d wordsA: root.lineAt(0)
        readonly property vector4d wordsB: root.lineAt(1)
        readonly property vector4d wordsC: root.lineAt(2)
        readonly property vector4d wordsD: root.lineAt(3)
        readonly property vector4d box: Qt.vector4d(width, height, 0, 0)

        z: -1
        anchors.fill: parent
        blending: false
        fragmentShader: "shaders/weathersky.frag.qsb"
    }

    // A colour as the screen shows it, with a strength in its fourth place.
    function painted(color: var, strength: real): vector4d {
        return Qt.vector4d(...Sky.shown(color), strength);
    }

    Component {
        id: piece

        FallingPiece {
            property var drop: null
            property string kindOf: ""

            z: root.before
            blur: root.softness[1]
        }
    }

    Item {
        id: between

        z: 1
        anchors.fill: parent
    }
}
