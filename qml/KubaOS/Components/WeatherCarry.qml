pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// Carries one weather card's live sky into another's place, over both: a city's card opening into
// the weather view's banner, and back. Its owner lays it over the two cards and calls `carry()`.
//
// The one sky changes box (place, size and corners) from the first card's to the second's, drawing
// every frame as it goes, what falls included, and the second card's sky goes on from it when it
// lands. The words ride on top, never cut by the box: a piece both cards have (the temperature,
// the condition) goes from its place and size on the one to its place and size on the other; a
// piece only the first has fades out as the move starts, and one only the second has fades in as
// it lands. Nothing is laid out or made again on the way.
//
// The first card keeps its room, empty (`WeatherCard.emptied`), until its owner clears that or the
// sky is carried back to it. With motion reduced it lands at once. Plain cards carry nothing.
Item {
    id: root

    readonly property bool carrying: root.from !== null
    // The cards it carries between, while it does.
    property WeatherCard from: null
    property WeatherCard to: null

    // The sky has landed in `to`'s place.
    signal landed(WeatherCard to)

    // How far the box has gone, 0 to 1 on its curve.
    property real gone: 0
    readonly property rect start: root.from ? root.boxOf(root.from) : Qt.rect(0, 0, 0, 0)
    readonly property rect end: root.to ? root.boxOf(root.to) : Qt.rect(0, 0, 0, 0)
    // The box now.
    readonly property rect box: Qt.rect(root.between(root.start.x, root.end.x), root.between(root.start.y, root.end.y), root.between(root.start.width, root.end.width), root.between(root.start.height, root.end.height))
    // Each piece of the words, and how it goes: `{ piece, way, from, to, scales }`, its place on
    // this and its size at the start and at the end.
    property var rides: []

    function between(a: real, b: real): real {
        return a + (b - a) * root.gone;
    }

    function boxOf(card: Item): rect {
        const at = card.mapToItem(root, 0, 0);
        return Qt.rect(at.x, at.y, card.width, card.height);
    }

    function carry(from: WeatherCard, to: WeatherCard): void {
        if (root.carrying)
            root.settle();
        if (from.plain || to.plain || from === to)
            return;
        to.emptied = false;
        root.gone = 0;
        fades.leaving = 0;
        fades.arriving = 0;
        root.from = from;
        root.to = to;
        if (K.Motion.reduced) {
            sky.take(from.sky);
            root.settle();
            return;
        }
        root.rides = root.ridesOf(from.pieces, to.pieces);
        sky.take(from.sky);
        from.words.parent = leaving;
        to.words.parent = coming;
        from.emptied = true;
        to.emptied = true;
        root.ride();
        moving.restart();
    }

    // How each piece goes from `mine` on the one card to `theirs` on the other.
    function ridesOf(mine: var, theirs: var): var {
        const placeOf = piece => piece.mapToItem(root, 0, 0);
        const rides = [];
        for (const piece of mine) {
            const other = theirs.find(each => each.name === piece.name);
            if (!other) {
                rides.push({
                    piece,
                    way: "leaves"
                });
                continue;
            }
            // The same words in the same style are one piece: it rides alone, and the other waits
            // unseen, since two copies fading across each other dim where they overlap.
            const same = piece.text === other.text && piece.style === other.style;
            const path = {
                from: placeOf(piece),
                to: placeOf(other)
            };
            rides.push(Object.assign({
                piece,
                way: same ? "alone" : "turns",
                scales: [1, other.style.size / piece.style.size]
            }, path), Object.assign({
                piece: other,
                way: same ? "waits" : "comes",
                scales: [piece.style.size / other.style.size, 1]
            }, path));
        }
        for (const piece of theirs) {
            if (!mine.some(each => each.name === piece.name))
                rides.push({
                    piece,
                    way: "arrives"
                });
        }
        return rides;
    }

    // Sets every piece on its way. One that only one card has keeps its place in the box by itself,
    // as the box changes size.
    // HAZARD: bindings, not values set as the move goes: the box and the words' layers move by
    // bindings of their own, and a handler reads some of them a frame old.
    function ride(): void {
        const opacities = {
            alone: () => 1,
            waits: () => 0,
            turns: () => 1 - root.gone,
            comes: () => root.gone,
            leaves: () => 1 - fades.leaving,
            arrives: () => fades.arriving
        };
        for (const each of root.rides) {
            const piece = each.piece;
            piece.opacity = Qt.binding(opacities[each.way]);
            if (!each.from)
                continue;
            piece.ride.x = Qt.binding(() => root.between(each.from.x, each.to.x) - root.box.x - piece.x);
            piece.ride.y = Qt.binding(() => root.between(each.from.y, each.to.y) - root.box.y - piece.y);
            piece.scale = Qt.binding(() => root.between(each.scales[0], each.scales[1]));
        }
    }

    // Puts the sky and the words in the place they were carried to.
    function settle(): void {
        moving.stop();
        for (const {piece} of root.rides) {
            piece.opacity = 1;
            piece.scale = 1;
            piece.ride.x = 0;
            piece.ride.y = 0;
        }
        root.rides = [];
        const from = root.from;
        const to = root.to;
        from.words.parent = from.wordsHome;
        to.words.parent = to.wordsHome;
        from.emptied = true;
        to.emptied = false;
        to.sky.take(sky);
        root.from = null;
        root.to = null;
        root.landed(to);
    }

    ParallelAnimation {
        id: moving

        onFinished: root.settle()

        NumberAnimation {
            target: root
            property: "gone"
            from: 0
            to: 1
            duration: Tokens.duration.long
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.emphasized_decel
        }

        NumberAnimation {
            target: fades
            property: "leaving"
            from: 0
            to: 1
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }

        SequentialAnimation {
            PropertyAction {
                target: fades
                property: "arriving"
                value: 0
            }

            PauseAnimation {
                duration: Tokens.duration.long - Tokens.duration.short
            }

            NumberAnimation {
                target: fades
                property: "arriving"
                from: 0
                to: 1
                duration: Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.standard
            }
        }
    }

    QtObject {
        id: fades

        property real leaving: 0
        property real arriving: 0
    }

    Rounded {
        id: carried

        x: root.box.x
        y: root.box.y
        width: root.box.width
        height: root.box.height
        visible: root.carrying
        corner: root.from && root.to ? root.between(root.from.corner, root.to.corner) : 0
        room: Qt.size(Math.max(root.start.width, root.end.width), Math.max(root.start.height, root.end.height))

        K.WeatherSky {
            id: sky

            anchors.fill: parent
            carried: true
            room: carried.room
            hour: root.to?.hour ?? 0
            weather: root.to?.weather ?? "clear"
            readings: root.to?.readings ?? ({})
        }
    }

    Item {
        id: leaving

        x: root.box.x
        y: root.box.y
        width: root.box.width
        height: root.box.height
    }

    Item {
        id: coming

        x: root.box.x
        y: root.box.y
        width: root.box.width
        height: root.box.height
    }
}
