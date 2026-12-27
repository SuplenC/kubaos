import QtQuick
import KubaOS.Components as K

// Lays the QML specimen out headless and reports it, a part at a time, for the cross-toolkit test
// (`kubaos-specimen parity`), the mockups' check, and screenshots to set beside
// `kubaos-specimen`'s:
//
//   qml main.qml -- WIDTH MODE PAGE MARGIN [BANDS HEIGHT]
//
// WIDTH is the page's width in logical pixels, MODE `dark` or `light`, PAGE `components` or
// `shell-only`; the scale is the display's (`QT_SCALE_FACTOR`). The window keeps MARGIN logical
// pixels round the part above and below, so a hint or a tooltip at its edge has the room it has on
// the page and opens the way it does there, where the next section is under it. The page is laid
// out a part at a time, each a page of its own: its header (the components page's with the bar
// above it), then each section of its list alone, made from the page's own file with the other
// sections taken out, so a part is laid out as it is on the page, and last, for the checks only,
// the gaps: the header with the last two sections under it. The whole components page is about
// 90,000 pixels tall, more than one render holds in memory or Qt takes down in good time.
//
// Once a part's layout has settled, one report of it held for a whole scene, its geometry frame
// is printed as one line starting `frame `, named `PAGE-PART`, PART `head`, `gaps` or the
// section's title in lower case with hyphens, as `kubaos-specimen`'s `Part` names the iced one.
// With BANDS, the window is at most HEIGHT logical pixels tall and the part is then grabbed down
// it a band at a time, into BANDS-PART-0.png, BANDS-PART-1.png and on, each band with MARGIN of
// what is round it above and below, for the same room; `shot PART WxH in N bands, still in T ms`
// then gives the part's size in device pixels, their number and how long the part took to hold
// still, for `qml-specimen` to cut the margins off and join them. A part shorter than a band is
// one band of its own height. After the last part, `parts NAME…` lists the parts in the order
// they were laid out and `parts done N` says how many there were, and the runner ends the
// process. A part that doesn't compile, settle or hold still prints why and exits non-zero.
Window {
    id: window

    readonly property var arguments: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property real pageWidth: Number(window.arguments[0])
    readonly property string pageName: window.arguments[2] ?? "components"
    readonly property real around: Number(window.arguments[3] ?? "0")
    readonly property string bands: window.arguments[4] ?? ""
    // How tall a band is, in logical pixels, as given.
    readonly property string band: window.arguments[5] ?? ""
    // The part's height with its margins, in whole logical pixels.
    readonly property int roomy: Math.ceil(page.height + 2 * window.around)
    // How far down the part one band is from the next.
    readonly property real step: window.height - 2 * window.around
    // The page's file, which each part is made from.
    readonly property url source: Qt.resolvedUrl(window.pageName === "shell-only" ? "ShellOnly.qml" : "Components.qml")
    readonly property var lines: window.read(window.source).split("\n")
    readonly property int sectionCount: window.lines.filter(line => window.sectionLine.test(line)).length
    // A line of the page's list that places a section: `S.Buttons {`.
    readonly property var sectionLine: /^(\s*)S\.\w+ \{$/
    // The part laid out: -1 for the header, each section by its place in the list, then
    // `sectionCount` for the gaps: the header with the last two sections under it, for the checks
    // only, so the gaps between them are held as well.
    property int at: -1
    property Item reported: null
    property string partName: ""
    // The parts' names in the order they were laid out, which `parts NAME…` reports at the end.
    property var order: []

    width: window.pageWidth
    // A part with its margins inside a band is grabbed in one band of its own height, in whole
    // logical pixels, as a window is.
    height: window.bands === "" ? window.roomy : Math.min(Number(window.band), window.roomy)
    visible: true
    color: K.Tokens.color.surface

    // The text of the file at `url`.
    function read(url: url): string {
        const request = new XMLHttpRequest();
        request.open("GET", url, false);
        request.send();
        return request.responseText;
    }

    // The page's file with every section of its list taken out but the one at `keep`, none for -1,
    // or the last two for `sectionCount`. Each line kept is listed in `from` by its line in the
    // page's file, counted from 1, so an error in the part is told where it is in the page.
    function partText(keep: int, from: var): string {
        const kept = [];
        let section = -1;
        let closing = "";
        for (const [index, line] of window.lines.entries()) {
            if (closing !== "") {
                if (line === closing)
                    closing = "";
                continue;
            }
            const opened = window.sectionLine.exec(line);
            if (opened && !window.shows(keep, ++section)) {
                closing = `${opened[1]}}`;
                continue;
            }
            kept.push(line);
            from.push(index + 1);
        }
        return kept.join("\n");
    }

    // Whether the part at `keep` shows the section at `section`: its own, or the last two for the
    // gaps.
    function shows(keep: int, section: int): bool {
        return keep === window.sectionCount ? section >= keep - 2 : section === keep;
    }

    // What made a part fail to compile, a line an error, each where it is: in the page's own file
    // for the part's lines, in a section's file for its own.
    function compileErrors(error: var, url: string, from: var): string {
        const errors = error.qmlErrors ?? [{
                fileName: url,
                lineNumber: 0,
                columnNumber: 0,
                message: String(error)
            }];
        return errors.map(one => {
            const inPart = one.fileName === url || one.fileName === "";
            const file = inPart ? window.source.toString() : one.fileName;
            const line = inPart ? from[one.lineNumber - 1] ?? one.lineNumber : one.lineNumber;
            return `${file}:${line}:${one.columnNumber}: ${one.message}`;
        }).join("\n");
    }

    // `title` in lower case, each run of characters but `a`–`z` and digits one hyphen, none at
    // either end: `kubaos-specimen`'s name for the same part.
    function slug(title: string): string {
        return title.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
    }

    // Makes the part at `at` and starts laying it out, the one before it taken down.
    function make(at: int): void {
        // Hidden and out of the window first: destroyed where it stands, a big part takes its
        // items out of the live scene one at a time, every layout and view around them answering
        // each, and the next part's first report waits minutes for it.
        if (window.reported) {
            window.reported.visible = false;
            window.reported.parent = null;
            window.reported.destroy();
        }
        // What Qt says from here on is said while this part is made and laid out, which
        // `qml-specimen` names it by.
        console.log("making part");
        window.at = at;
        // A file of its own beside the page's, so its relative imports resolve as the page's and
        // Qt never mistakes it for the page's file, which its cache of compiled files keys by.
        const url = window.source.toString().replace(/\.qml$/, `.part-${at + 1}.qml`);
        const from = [];
        const text = window.partText(at, from);
        let part = null;
        try {
            part = Qt.createQmlObject(text, page, url);
        } catch (error) {
            // Nothing else would end the render: no timer runs until the part is made.
            console.error(`${at < 0 ? "the head" : at === window.sectionCount ? "the gaps" : `section ${at + 1}`} of ${window.pageName} doesn't compile:\n${window.compileErrors(error, url, from)}`);
            Qt.exit(1);
            return;
        }
        part.width = Qt.binding(() => window.width);
        part.head = at < 0 || at === window.sectionCount;
        if ("shownScale" in part)
            part.shownScale = window.devicePixelRatio;
        window.reported = part;
        window.partName = at < 0 ? "head" : at === window.sectionCount ? "gaps" : window.slug(part.firstSection?.title ?? "");
        window.order.push(window.partName);
        settle.begin();
    }

    // The part after the one laid out, or the end once each has been. The shots draw no gaps: its
    // sections are drawn on their own.
    function next(): void {
        const last = window.bands === "" ? window.sectionCount : window.sectionCount - 1;
        if (window.at < last) {
            window.make(window.at + 1);
            return;
        }
        console.log(`parts ${window.order.join(" ")}`);
        console.log(`parts done ${window.order.length}`);
        Qt.quit();
    }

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

    // The part's frame, or null when its tree doesn't come down to one root, which the geometry
    // check needs, or its section has no title to name it by.
    function frame(): var {
        if (window.partName === "") {
            console.error(`section ${window.at + 1} of ${window.pageName} has no title`);
            return null;
        }
        const roots = [];
        window.node(window.reported, roots, 0, null, false);
        if (roots.length !== 1) {
            console.error(`${window.pageName}-${window.partName} has ${roots.length} roots, not one`);
            return null;
        }
        return {
            page: `${window.pageName}-${window.partName}`,
            mode: K.Tokens.mode,
            scale: window.devicePixelRatio,
            root: roots[0]
        };
    }

    Component.onCompleted: {
        K.Tokens.mode = window.arguments[1] === "light" ? "light" : "dark";
        // A breathing skeleton draws every frame, and the page is grabbed once it draws none.
        K.Breath.held = true;
        if (window.sectionCount === 0) {
            console.error(`${window.source} places no section`);
            Qt.exit(1);
            return;
        }
        window.make(-1);
    }

    // The part on the surface, as `kubaos-specimen` draws it.
    Rectangle {
        id: page

        y: window.around
        width: window.width
        height: window.reported?.height ?? 0
        color: K.Tokens.color.surface
    }

    // How many layouts the part has: every item that arranges children.
    function layouts(item: Item): int {
        let n = typeof item.arrange === "function" ? 1 : 0;
        for (const child of item.children)
            n += window.layouts(child);
        return n;
    }

    // One pass over the whole part, as a resize makes it: how many times a layout arranged its
    // children, printed as `passes N layouts M ms T part NAME` for `qml-specimen` to hold to a
    // bound.
    function measurePass(): void {
        const narrower = window.width - K.Tokens.space.s4;
        K.LayoutPasses.count = 0;
        const start = Date.now();
        window.reported.width = narrower;
        window.reported.relayout();
        const passes = K.LayoutPasses.count;
        const took = Date.now() - start;
        window.reported.width = Qt.binding(() => window.width);
        window.reported.relayout();
        console.log(`passes ${passes} layouts ${window.layouts(window.reported)} ms ${took} part ${window.pageName}-${window.partName}`);
    }

    // Grabs the band at INDEX and the ones under it. The part moves up under the window; the hints
    // that float over it place themselves over their controls as each frame is drawn, so the grab
    // waits for them to follow. A grab draws an item where it is in itself, so the content can't
    // move as one.
    function grabBand(index: int): void {
        // A grab holds its picture until the engine collects it, and a run of parts left
        // uncollected holds gigabytes: the pictures already saved are let go before the next.
        gc();
        page.y = window.around - index * window.step;
        following.index = index;
        following.restart();
    }

    function grabFollowed(index: int): void {
        window.contentItem.grabToImage(result => {
            const name = `${window.pageName}-${window.partName}`;
            result.saveToFile(`${window.bands}-${name}-${index}.png`);
            if ((index + 1) * window.step < page.height) {
                window.grabBand(index + 1);
                return;
            }
            // The part is as tall as a window of its height: whole logical pixels, the fraction
            // dropped, times the scale.
            const ratio = window.devicePixelRatio;
            console.log(`shot ${name} ${Math.round(window.width * ratio)}x${Math.round(Math.trunc(page.height) * ratio)} in ${index + 1} bands, still in ${still.took} ms`);
            window.next();
        });
    }

    // Waits for the part to hold still before it is grabbed: caught mid-move, two runs would
    // differ. Still is no frame drawn for `quiet` ms; a part still drawing after `longest` ms fails
    // rather than be grabbed half-way.
    Timer {
        id: still

        readonly property int quiet: K.Tokens.duration.slow + K.Tokens.duration.short
        readonly property int longest: 20000
        property real started: 0
        property real lastFrame: 0
        // How long the part took to hold still, which the shot's line reports: the part nearest
        // `longest` is the one to look at when a run fails.
        property real took: 0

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
                still.took = now - still.started;
                window.grabBand(0);
            } else if (now - still.started > still.longest) {
                still.stop();
                console.error(`${window.pageName}-${window.partName} was still drawing after ${still.longest} ms`);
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

    // Lays the part out until two reports in a row agree, measures a pass, then lays out until one
    // report has held for `quiet` ms and reports it.
    Timer {
        id: settle

        property string last: ""
        // When `last` was first reported.
        property real since: 0
        property bool measured: false
        // How long the report it gives must have held: the longest a move made once runs. Two
        // reports alike a tick apart may be a part between the steps of a move, or before one a
        // timer starts, as a workspace's landed row is held for a scene, and give another frame
        // each run.
        readonly property int quiet: K.Tokens.duration.scene
        // A part whose reports still differ after this many ms of reports never settles, and fails.
        readonly property int longest: 30000
        // When the part's first report was made, or 0 before it.
        property real started: 0

        function begin(): void {
            settle.last = "";
            settle.measured = false;
            settle.started = 0;
            settle.restart();
        }

        interval: 100
        repeat: true
        onTriggered: {
            // The clock starts at the first report, not when the part was made: making a part as
            // big as the Control Center's holds the event loop for seconds before its first tick,
            // more on a busy machine, and its rows are still arriving after it.
            if (settle.started === 0)
                settle.started = Date.now();
            window.reported.relayout();
            const frame = window.frame();
            if (frame === null) {
                settle.stop();
                Qt.exit(1);
                return;
            }
            const report = JSON.stringify(frame);
            if (report !== settle.last) {
                // Judged on a report that differs, so a part that has just settled on a slow
                // machine isn't failed for the time it took.
                if (settle.last !== "" && Date.now() - settle.started > settle.longest) {
                    settle.stop();
                    console.error(`${window.pageName}-${window.partName} hadn't settled after ${settle.longest} ms: its reports still differed`);
                    Qt.exit(1);
                    return;
                }
                settle.last = report;
                settle.since = Date.now();
                return;
            }
            if (!settle.measured) {
                settle.measured = true;
                settle.last = "";
                window.measurePass();
                return;
            }
            if (Date.now() - settle.since < settle.quiet)
                return;
            settle.stop();
            console.log(`frame ${report}`);
            if (window.bands === "") {
                window.next();
                return;
            }
            still.begin();
        }
    }
}
