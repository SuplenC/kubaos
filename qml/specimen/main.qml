import QtQuick
import KubaOS.Components as K

// Lays the QML specimen out headless and reports it, for the cross-toolkit test
// (`kubaos-specimen parity`) and for screenshots to set beside `kubaos-specimen`'s:
//
//   qml main.qml -- WIDTH MODE [BANDS HEIGHT MARGIN]
//   qml main.qml -- WIDTH MODE shell-only
//
// WIDTH is the page's width in logical pixels, MODE `dark` or `light`; the scale is the
// display's (`QT_SCALE_FACTOR`). Once the layout has settled, the page's geometry frame is printed
// as one line starting `frame `, and the runner quits. With BANDS, the window is HEIGHT logical
// pixels tall and the page is grabbed down it a band at a time, into BANDS-0.png, BANDS-1.png
// and on, each band with MARGIN of what is round it above and below, so a hint or a tooltip at a
// band's edge has the room it has on the page and opens the way it does there; `shot WxH in N bands` then gives the page's size in device pixels and their number,
// for `qml-specimen` to cut the margins off and join them. A GL renderer can't grab the whole page at once: it is taller
// than the largest texture llvmpipe makes.
//
// The "Shell only" page (`ShellOnly.qml`) is laid out under the components page and is in the
// screenshot, but not in the frame: its parts have no iced twin for parity to hold them to. With
// `shell-only` it is laid out alone and the frame is its own, for the mockups' check
// (`kubaos-specimen mockup`), without the minute the components page takes.
Window {
    id: window

    readonly property var arguments: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property real pageWidth: Number(window.arguments[0])
    // Whether only the "Shell only" page is laid out and reported.
    readonly property bool shellAlone: window.arguments[2] === "shell-only"
    // The page reported: the components page, or the "Shell only" one.
    readonly property Item reported: window.shellAlone ? shellOnly : specimen.item
    readonly property string bands: window.shellAlone ? "" : window.arguments[2] ?? ""
    // How tall a band is, in logical pixels, as given.
    readonly property string band: window.arguments[3] ?? ""
    readonly property real around: Number(window.arguments[4] ?? "")
    // How far down the page one band is from the next.
    readonly property real step: window.height - 2 * window.around
    readonly property real pageHeight: specimen.height + shellOnly.height

    width: window.pageWidth
    height: window.bands === "" ? window.pageHeight : Number(window.band)
    visible: true
    color: K.Tokens.color.surface

    // The page's boxes as the geometry check reads them: every item that says what it is, from
    // the page's top left, with the items that say nothing left out and their children kept. A
    // layout's child that says nothing is a plain box, since the layout's rules hold its edges,
    // and a plain box around one child with its bounds is that child, as iced reports them.
    //
    // `moved` is how far the item's floating ancestor has moved aside from where it is held (a
    // hint's bubble moved into the box that cuts its control), taken back off: it is read where it
    // is held, as iced reports it. `part` is whether a component holds the item.
    function node(item: Item, into: var, moved: real, dip: var, part: bool): void {
        // Clear, it is drawn nowhere: a busy dialog's buttons, which iced doesn't report.
        if (!item.visible || item.opacity === 0)
            return;
        // A floating part (a hint's bubble) is read where it floats, as part of its control, as
        // iced reports its overlay.
        if (item.overlay === true) {
            if (item.floated)
                window.node(item.floated, into, item.floated.moved ?? 0, null, part);
            return;
        }
        // A part drawn smaller than it is laid out (a pressed pill's content) is read as it is laid
        // out, as iced reports it.
        const centre = item.mapToItem(page, item.width / 2, item.height / 2);
        const inside = item.drawnScale > 0 && item.drawnScale !== 1 ? {
            x: centre.x,
            y: centre.y,
            scale: item.drawnScale
        } : dip;
        // A seamless one (a row's end, its parts in the row's own line) is no box of its own.
        const laidOut = item.parent && typeof item.parent.managed === "function" && typeof item.itemAt !== "function" && item.seamless !== true;
        const role = item.probe ? item.probe : laidOut ? {
            role: "box"
        } : null;
        if (!role) {
            // A view's rows are read top to bottom; it holds them in the order it made them.
            const rows = item.parent?.contentItem === item && typeof item.parent.itemAtIndex === "function";
            const kids = rows ? Array.from(item.children).sort((one, other) => one.y - other.y) : item.children;
            for (const child of kids)
                window.node(child, into, moved, inside, part);
            return;
        }
        // A layout whose children a view places (a scrolling list's rows) says where it is itself.
        const box = item.readBox ?? Qt.rect(0, 0, item.width, item.height);
        const at = item.mapToItem(page, box.x, box.y);
        const bounds = {
            x: (dip ? dip.x + (at.x - dip.x) / dip.scale : at.x) - (moved ?? 0),
            y: dip ? dip.y + (at.y - dip.y) / dip.scale : at.y,
            width: box.width,
            height: box.height
        };
        // What a part's scroll cut to nothing holds is drawn nowhere, as the site reads it: a list's
        // well with no room left on a short screen.
        const shut = part && role.role === "scroll" && Math.min(box.width, box.height) < 1 / 64;
        let children = [];
        for (const child of shut ? [] : item.children)
            window.node(child, children, moved, inside, part || role.role === "component");
        // A layout drawn the other way round (a stacked `ButtonBar`'s line) lists its children in
        // the order they are drawn, as the toolkits' columns hold them.
        if (item.drawnReversed === true)
            children.reverse();
        const same = other => ["x", "y", "width", "height"].every(edge => other.bounds[edge] === bounds[edge]);
        while (children.length === 1 && children[0].role === "box" && same(children[0]))
            children = children[0].children;
        if (role.role === "box" && children.length === 1 && same(children[0])) {
            into.push(children[0]);
            return;
        }
        into.push(Object.assign({}, role, {
            bounds: bounds,
            children: children
        }));
    }

    // The page's frame, or null when its tree doesn't come down to one root, which the geometry
    // check needs.
    function frame(): var {
        const roots = [];
        window.node(window.reported, roots, 0, null, false);
        if (roots.length !== 1) {
            console.error(`the page has ${roots.length} roots, not one`);
            return null;
        }
        return {
            page: window.shellAlone ? "shell-only" : "components",
            mode: K.Tokens.mode,
            scale: window.devicePixelRatio,
            root: roots[0]
        };
    }

    Component.onCompleted: {
        K.Tokens.mode = window.arguments[1] === "light" ? "light" : "dark";
        // A breathing skeleton draws every frame, and the page is grabbed once it draws none.
        K.Breath.held = true;
    }

    // The page on the surface, as `kubaos-specimen` draws it.
    Rectangle {
        id: page

        width: window.width
        height: window.pageHeight
        color: K.Tokens.color.surface

        Loader {
            id: specimen

            active: !window.shellAlone

            sourceComponent: Components {
                width: window.width
                shownScale: window.devicePixelRatio
            }
        }

        ShellOnly {
            id: shellOnly

            y: specimen.height
            width: window.width
            height: shellOnly.implicitHeight
        }
    }

    // How many layouts the page has: every item that arranges children.
    function layouts(item: Item): int {
        let n = typeof item.arrange === "function" ? 1 : 0;
        for (const child of item.children)
            n += window.layouts(child);
        return n;
    }

    // One pass over the whole page, as a resize makes it: how many times a layout arranged its
    // children, printed as `passes N layouts M ms T` for `qml-specimen` to hold to a bound.
    function measurePass(): void {
        const narrower = window.width - K.Tokens.space.s4;
        K.LayoutPasses.count = 0;
        const start = Date.now();
        window.reported.width = narrower;
        window.reported.relayout();
        const passes = K.LayoutPasses.count;
        const took = Date.now() - start;
        window.reported.width = window.width;
        window.reported.relayout();
        console.log(`passes ${passes} layouts ${window.layouts(window.reported)} ms ${took}`);
    }

    // Grabs the band at INDEX and the ones under it. The page moves up under the window; the hints
    // that float over it place themselves over their controls as each frame is drawn, so the grab
    // waits for them to follow. A grab draws an item where it is in itself, so the content can't
    // move as one.
    function grabBand(index: int): void {
        page.y = window.around - index * window.step;
        following.index = index;
        following.restart();
    }

    function grabFollowed(index: int): void {
        window.contentItem.grabToImage(result => {
            result.saveToFile(`${window.bands}-${index}.png`);
            if ((index + 1) * window.step < window.pageHeight) {
                window.grabBand(index + 1);
                return;
            }
            // The page is as tall as a window of its height: whole logical pixels, the fraction
            // dropped, times the scale.
            const ratio = window.devicePixelRatio;
            console.log(`shot ${Math.round(window.width * ratio)}x${Math.round(Math.trunc(window.pageHeight) * ratio)} in ${index + 1} bands`);
            Qt.quit();
        });
    }

    // Waits for the page to hold still before it is grabbed: caught mid-move, two runs would
    // differ. Still is no frame drawn for `quiet` ms; a page still drawing after `longest` ms fails
    // rather than be grabbed half-way.
    Timer {
        id: still

        readonly property int quiet: K.Tokens.duration.slow + K.Tokens.duration.short
        readonly property int longest: 20000
        property real started: 0
        property real lastFrame: 0

        function begin(): void {
            still.started = Date.now();
            still.lastFrame = still.started;
            still.restart();
        }

        interval: 50
        repeat: true
        onTriggered: {
            const now = Date.now();
            if (now - still.lastFrame >= still.quiet) {
                still.stop();
                window.grabBand(0);
            } else if (now - still.started > still.longest) {
                still.stop();
                console.error(`the page was still drawing after ${still.longest} ms`);
                Qt.exit(1);
            }
        }
    }

    onFrameSwapped: still.lastFrame = Date.now()

    Timer {
        id: following

        property int index: 0

        interval: K.Tokens.duration.short
        onTriggered: window.grabFollowed(following.index)
    }

    // Lays out until two reports in a row agree, measures a pass, then lays out until two reports
    // agree again and reports.
    Timer {
        property string last: ""
        property bool measured: false

        interval: 100
        repeat: true
        running: true
        onTriggered: {
            specimen.item?.relayout();
            shellOnly.relayout();
            const frame = window.frame();
            if (frame === null) {
                Qt.exit(1);
                return;
            }
            // The "Shell only" page settles with the frame: its height is in what is compared.
            const report = `${JSON.stringify(frame)} ${shellOnly.height}`;
            if (report !== last) {
                last = report;
                return;
            }
            if (!measured) {
                measured = true;
                last = "";
                window.measurePass();
                return;
            }
            running = false;
            console.log(`frame ${JSON.stringify(frame)}`);
            if (window.bands === "") {
                Qt.quit();
                return;
            }
            still.begin();
        }
    }
}
