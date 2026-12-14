pragma Singleton

import QtQuick

// What the apps' icons draw, as `kubaos-ui`'s `icon_tile::drawing` measures it: the box of what an
// icon draws, without the margin its theme leaves round it, and whether that box is a plate, a
// square it covers, which fills its `IconTile`, or a shape, which sits inside it. An icon is
// measured once, the first time it shows (`DrawingMeasure`), and kept here by its address.
QtObject {
    id: drawings

    // The long side an icon is drawn at to be measured, in pixels, as iced and the mockup draw it:
    // a pixel of the box is under one of the largest tile's.
    // design-allow(size): a size icons are measured at, never drawn.
    readonly property int measuredAt: 256
    // The most drawings kept; past it they are all let go, as `Ink` lets its middles go.
    readonly property int kept: 1024
    // One pixel in this many, across and down, says how much of a box is covered: a script reads a
    // pixel slowly, and a share of a large box needs few.
    readonly property int step: 4

    // Drawings measured, by the icon's address; null for one that draws nothing.
    property var known: new Map()

    // What the icon at `source` draws: its `x`, `y`, `width` and `height` as shares of its picture's
    // long side, the picture's own `across` and `down` as the same, and whether it is a `plate`.
    // Undefined until it is measured. `measured` changes nothing here: a binding names a count it
    // raises once the icon has been, to ask again.
    function of(source: url, measured: int): var {
        return drawings.known.get(source.toString());
    }

    function keep(source: url, drawing: var): void {
        if (drawings.known.size >= drawings.kept)
            drawings.known.clear();
        drawings.known.set(source.toString(), drawing);
    }

    // What `pixels`, `width` by `height` of them as a canvas gives them, draw, or null for nothing.
    function measure(pixels: var, width: int, height: int): var {
        const drawn = drawings.over(pixels, width, height, Tokens.icon_tile.ink * 255);
        if (drawn === null)
            return null;
        // A plate is judged, and placed, by its solid pixels alone: the soft shadow many themes
        // draw under one reaches further on one side, and a box that took it in would sit the plate
        // off the tile's centre, the tile's corners cutting some of its corners and not the others.
        const least = Tokens.icon_tile.opaque * 255;
        const solid = drawings.over(pixels, width, height, least);
        const plate = solid !== null && Math.min(solid.width, solid.height) / Math.max(solid.width, solid.height) >= Tokens.icon_tile.square && drawings.covered(pixels, width, solid, least) >= Tokens.icon_tile.plate;
        const box = plate ? solid : drawn;
        const long = Math.max(width, height);
        return {
            x: box.x / long,
            y: box.y / long,
            width: box.width / long,
            height: box.height / long,
            across: width / long,
            down: height / long,
            plate: plate
        };
    }

    // The box of the pixels more opaque than `least`, or null where there are none. Each side is
    // looked for from its edge inwards, so an icon that fills its picture is read in a few rows.
    function over(pixels: var, width: int, height: int, least: real): var {
        const inRow = (y, from, to) => {
            for (let at = (y * width + from) * 4 + 3, end = (y * width + to) * 4; at < end; at += 4) {
                if (pixels[at] > least)
                    return true;
            }
            return false;
        };
        let top = 0;
        while (top < height && !inRow(top, 0, width))
            top += 1;
        if (top === height)
            return null;
        let bottom = height - 1;
        while (!inRow(bottom, 0, width))
            bottom -= 1;
        const inColumn = x => {
            for (let at = (top * width + x) * 4 + 3, end = ((bottom + 1) * width) * 4; at < end; at += width * 4) {
                if (pixels[at] > least)
                    return true;
            }
            return false;
        };
        let left = 0;
        while (!inColumn(left))
            left += 1;
        let right = width - 1;
        while (!inColumn(right))
            right -= 1;
        return {
            x: left,
            y: top,
            width: right + 1 - left,
            height: bottom + 1 - top
        };
    }

    // The share of `box` whose pixels are more opaque than `least`.
    function covered(pixels: var, width: int, box: var, least: real): real {
        let solid = 0;
        let read = 0;
        for (let y = box.y; y < box.y + box.height; y += drawings.step) {
            for (let x = box.x; x < box.x + box.width; x += drawings.step) {
                read += 1;
                if (pixels[(y * width + x) * 4 + 3] > least)
                    solid += 1;
            }
        }
        return solid / read;
    }

    // Where the picture of `drawing` goes on a tile `side` device pixels across, in device pixels,
    // so its box lands centred on whole ones, an odd one before it, as the symbol is: filling the
    // tile for a plate, `inset` inside it for a shape.
    function place(drawing: var, side: real, inset: real): rect {
        const room = drawing.plate ? side : side - 2 * inset;
        // The picture's long side, at which the long side of its box is the room.
        const long = room / Math.max(drawing.width, drawing.height);
        const from = (start, length) => Math.floor((side - Math.round(length * long)) / 2 + 0.5) - start * long;
        return Qt.rect(from(drawing.x, drawing.width), from(drawing.y, drawing.height), drawing.across * long, drawing.down * long);
    }
}
