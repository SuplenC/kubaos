import QtQuick
import KubaOS.Components as K

// The row of buttons that ends a surface: `kubaos-ui`'s `button_bar::button_bar`
// (`docs/design/components/button-bar.md`). It holds the rules of their roles, order, kinds and
// spacing in one place, so every surface ends the same way.
//
// The protagonists go forward and sit at the end, the lead last: the one Enter presses, `Filled`
// (`Danger` on a Danger surface), every other one `Tonal`. The antagonists back out or throw away
// and sit at the start, the lead first: the one Esc presses, every one a `Text` button. The bar sets
// each button's kind and size; a caller makes each button with its label, icon and action. The
// groups are `space.s8` apart at least twice over, the room the line has spare between them. A
// `Text` button at the start hangs its own padding outside the bar, so its label is on the
// content's edge. Where the buttons don't fit on one line they stack, each the bar's full width,
// the lead protagonist on top and the lead antagonist at the foot, and go back to one line as soon
// as they fit.
//
// Tab goes through the buttons antagonists first, start to end, so stacked it runs from the foot
// up. Enter and Esc elsewhere on the surface are the surface's: it calls `accept` and `back`.
Item {
    id: root

    // The buttons that go forward, lead first: drawn at the end, the lead last. A bar holds at
    // least one; it may hold no antagonist (a lone OK), never antagonists alone.
    property list<Item> protagonists
    // The buttons that back out, lead first: drawn at the start. One that destroys something
    // (Delete) wears `Error`; it is never the lead, since Esc never destroys anything.
    property list<Item> antagonists
    // `Normal`, or `Danger` where the surface is about destroying something: its lead protagonist
    // burns on the error's red, naming what it destroys.
    property string tone: "Normal"
    // `Md`, or `Sm` where its surface's controls are small.
    property string size: "Md"
    // Set in as one box, as a dialog ends: every button takes the bar's button padding, a `Text`
    // one too, and the box reaches that far past the content's edges, so both end labels' outer
    // ends are on them. The surface keeps its content padding less that under the box. Nothing
    // hangs.
    property bool inset: false
    // Whether a `Text` button at the start hangs its padding outside the bar. Off where a hung box
    // would meet something in the surface's padding: a banner's rail.
    property bool hangs: true
    // The kinds a surface names in place of the protagonists' roles, by their index (a card's lone
    // action is `Tonal`); a missing or empty one keeps the role's.
    property var protagonistKinds: []
    // The widest the bar may grow, offered by its layout.
    property real room: Infinity

    // The one Enter presses.
    readonly property Item lead: root.protagonists.length > 0 ? root.protagonists[0] : null
    // The one Esc presses, or none.
    readonly property Item leadAntagonist: root.antagonists.length > 0 ? root.antagonists[0] : null
    readonly property bool stacked: line.stacked
    // The width the buttons need on one line, the groups `space.s8` apart twice over: what a bar
    // that hugs its buttons (a toolbar's end) is given.
    readonly property real natural: line.needed
    readonly property bool fillWidth: true
    readonly property var metrics: K.ButtonMetrics.of(root.size)
    // How far an inset bar's box reaches past the content's edges.
    readonly property real reach: root.inset ? root.metrics.padding : 0
    // How far the lead antagonist hangs past the start.
    readonly property real hang: root.antagonists.length > 0 && root.hangs && !root.inset ? root.metrics.textPadding : 0
    readonly property var probe: ({
            role: "component",
            name: "ButtonBar",
            variant: line.stacked ? "stacked" : "",
            fixed: {
                width: false,
                height: false
            }
        })

    // Presses the lead protagonist, as Enter elsewhere on its surface does.
    function accept(): void {
        if (root.lead && root.lead.enabled)
            root.lead.activated();
    }

    // Presses the lead antagonist, as Esc on its surface does.
    function back(): void {
        if (root.leadAntagonist && root.leadAntagonist.enabled)
            root.leadAntagonist.activated();
    }

    function relayout(): void {
        line.relayout();
    }

    // The buttons and the fill start to end on one line: the antagonists lead first, the fill, the
    // protagonists lead last. Tab goes through them in this order.
    function order(): var {
        return [...root.antagonists, spacer, ...[...root.protagonists].reverse()];
    }

    // Gives each button the kind its role names, the bar's size, and its padding where the bar is
    // set in.
    function wear(): void {
        const padding = root.inset ? root.metrics.padding : 0;
        for (const button of root.antagonists) {
            button.kind = "Text";
            button.size = root.size;
            button.barPadding = padding;
        }
        root.protagonists.forEach((button, index) => {
            const named = root.protagonistKinds[index] ?? "";
            const role = index > 0 ? "Tonal" : root.tone === "Danger" ? "Danger" : "Filled";
            button.kind = named !== "" ? named : role;
            button.size = root.size;
            button.barPadding = padding;
        });
    }

    // Puts the buttons on the line in `order`, which is the order Tab goes through them.
    function place(): void {
        for (const item of root.order())
            item.parent = null;
        for (const item of root.order())
            item.parent = line;
    }

    implicitHeight: line.implicitHeight

    onProtagonistsChanged: {
        root.wear();
        root.place();
    }
    onAntagonistsChanged: {
        root.wear();
        root.place();
    }
    onToneChanged: root.wear()
    onSizeChanged: root.wear()
    onInsetChanged: root.wear()
    onProtagonistKindsChanged: root.wear()
    Component.onCompleted: {
        root.wear();
        root.place();
    }

    K.Layout {
        id: line

        // Whether the buttons are one above the other, as they last laid out.
        property bool stacked: false
        // What they need on one line, as they last laid out.
        property real needed: 0
        // The geometry check lists a stacked line's buttons as they are drawn, top to bottom.
        readonly property bool drawnReversed: line.stacked

        x: -root.reach
        width: root.width + 2 * root.reach
        fill: true
        probe: ({
                role: "layout",
                axis: line.stacked ? "y" : "x",
                gap: Tokens.space.s8,
                align: "centre"
            })

        function arrange(kids: list<Item>): void {
            const dpr = line.dpr;
            const gap = Tokens.space.s8;
            const parts = root.order().filter(item => item === spacer || item.visible);
            const buttons = parts.filter(item => item !== spacer);
            let needed = gap * Math.max(parts.length - 1, 0) - root.hang;
            let tallest = 0;
            for (const button of buttons) {
                line.fit(button, Infinity, NaN);
                button.height = K.Look.snapUp(button.implicitHeight, dpr);
                needed += button.width;
                tallest = Math.max(tallest, button.height);
            }
            line.needed = needed;
            line.stacked = needed > line.width + 1e-3;
            // HAZARD: hidden while stacked, so the check sees no fill, and still counted above, so
            // stacking never depends on it.
            spacer.visible = !line.stacked;
            if (line.stacked) {
                let y = 0;
                for (const button of [...buttons].reverse()) {
                    button.width = line.width;
                    button.x = 0;
                    button.y = y;
                    y += button.height + gap;
                }
                line.implicitHeight = K.Look.snapUp(Math.max(y - gap, 0), dpr);
                return;
            }
            let x = -root.hang;
            for (const part of parts) {
                if (part === spacer) {
                    spacer.width = Math.max(line.width - needed, 0);
                    spacer.height = 0;
                    spacer.y = K.Look.centre(tallest, dpr);
                } else {
                    part.y = K.Look.centre(tallest - part.height, dpr);
                }
                part.x = x;
                x += part.width + gap;
            }
            line.implicitHeight = K.Look.snapUp(tallest, dpr);
        }
    }

    // Between the groups, taking the room the line has spare.
    K.Fill {
        id: spacer
    }
}
