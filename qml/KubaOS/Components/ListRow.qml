import QtQuick
import KubaOS.Components as K

// One row of a list: `kubaos-ui`'s `list::list_row`. `size.row` tall with one line and
// `size.row_two_line` with two, `space.s16` inside: a symbol or a tile, the title over its
// subtitle, then at its end what it carries (chips, a detail, keys, a switch, the controls a
// composed row holds) and what taking it does (a chevron, a tick, a box, a +). Each part is centred
// on the row's whole height, so a chip moves nothing else, and the room for a tick is kept when
// there is none, so the rows' ends line up.
//
// The row the keyboard is on is lit, on the secondary container, or on the error colour where its
// action can't be taken back (`danger`); one the pointer put it on is quiet. A picked row's title
// and tick are in `primary_lit`. Its corners are concentric inside the list's well.
//
// A row with a `tip` keeps that line as it is and grows downward to hold the tip under it, across
// the row inside its padding; a press on the tip leaves the row as it is.
//
// A row still being found (`loading`) is a tiled two-line row's box with its tile and its two
// lines as skeletons, so the row that arrives takes the place it kept and nothing moves.
K.Pressable {
    id: root

    // Its × was pressed, where it can be forgotten.
    signal forgotten

    property string title
    // The characters of the title a query matched, lit in the accent: `{ start, end }`, up to and
    // without `end`.
    property var matched: []
    property string subtitle
    // A symbol before the subtitle, the subtitle's 16, 4 from its words: a fact about it at a
    // glance (a lock on a secured network, a device's battery).
    property string subtitleIcon: ""
    // A short fact at the row's end, in mono: a device path, a size, a code.
    property string detail
    // Chips near the row's end, as `{ kind, text }`, or `{ kind, text, icon }` for one whose symbol
    // already says its words: facts that matter at a glance (Default).
    property var chips: []
    property string icon: ""
    // The icon on an icon tile, `Sm` beside one line and `Md` beside two, as the Command menu's
    // rows show theirs: a list of things of one kind, where the symbol tells one from the others.
    property bool tile: false
    // What stands in the tile's place where the row's lead is live, not a symbol: a timer's Ring.
    // It takes the tile's room, the icon being what the row is about for whoever reads it.
    property Component lead: null
    // On a tile, an app's name, whose initial stands in for a symbol it doesn't name.
    property string initial: ""
    // The tile's symbol in the accent: the one in use, the network connected.
    property bool accent: false
    // Two lines tall with a title alone too, so every row's words start in one column.
    property bool tall: false
    // The subtitle right under the title, with no gap.
    property bool tight: false
    // `space.s16` after its tile, clear of an app's own icon.
    property bool clear: false
    // The keys that take it from anywhere, a keycap each.
    property list<string> keys
    // Whether it ends in a switch, the row its control, and whether that is on.
    property bool toggles: false
    property bool on: false
    // Taking it opens a page of its own: a chevron at its end.
    property bool opens: false
    // Whether the row shows a check at its end, and whether it is ticked.
    property bool checkable: false
    property bool checked: false
    // A checkbox's box at its end in place of the check: one of many things to tick.
    property bool boxed: false
    // Taking it adds it: a + in its tick's room while the row is current.
    property bool adds: false
    // Saved, so it can be forgotten: a × over its tick's room, shown while the row is current.
    property bool forgets: false
    // The row the keyboard is on.
    property bool selected: false
    // The current row, put there by the pointer: it shows what the current row shows, quiet.
    property bool pointed: false
    // Its action can't be taken back (Shut down).
    property bool danger: false
    // Carried by a drag: what it passes over shows through.
    property bool lifted: false
    // Still being found: skeletons in a tiled two-line row's place, taking no press.
    property bool loading: false
    // How much of the words' room a loading row's title takes, so rows one under another don't
    // read as one block.
    property real share: 0.6
    // How to do what it is about faster, on a line of its own under the row's: one whole sentence
    // naming its keys as `[Key]`.
    property string tip: ""
    // Whether the tip leads with its symbol.
    property bool tipSymbol: true
    // Controls at the row's end, side by side, `space.s12` from the title.
    default property alias end: endSlot.data
    // The title's text, for what a composed row lays over it: its hint, a double-click on it.
    readonly property alias titleItem: titleText

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool twoLines: root.loading || root.tall || root.subtitle !== ""
    // The row's own line, which what it holds is centred on: all of it, but for a tip.
    readonly property real lineHeight: root.twoLines ? Tokens.size.row_two_line : Tokens.size.row
    readonly property bool tiled: root.tile && (root.icon !== "" || root.initial !== "")
    readonly property bool parted: root.clear && root.tiled
    readonly property bool picked: root.checked && (root.checkable || root.boxed)
    readonly property bool current: root.enabled && (root.selected || root.pointed || root.hovered || (cross.item?.pointerOver ?? false))
    // How far it is lit by the keyboard, 0 to 1, and how far pressed.
    property real lit: root.selected && root.enabled ? 1 : 0
    property real press: root.down ? 1 : 0
    readonly property color dim: K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
    readonly property color litInk: root.danger ? Tokens.color.on_error : Tokens.color.on_secondary_container
    readonly property color main: root.inked(root.danger ? Tokens.color.error : Tokens.color.on_surface, root.litInk)
    readonly property color titled: root.picked ? root.inked(Tokens.color.primary_lit, root.litInk) : root.main
    readonly property color muted: root.inked(root.danger ? Tokens.color.error : Tokens.color.on_surface_variant, K.Look.alpha(root.litInk, Tokens.opacity.subdued_text))
    readonly property color litFill: root.danger ? K.Look.mix(Tokens.color.error, Tokens.color.error_pressed, root.press) : K.Look.mix(Tokens.color.secondary_container, Tokens.color.secondary_container_pressed, root.press)
    readonly property var probe: ({
            role: "component",
            name: "ListRow",
            variant: [root.twoLines ? "two-line" : "one-line", root.loading ? "loading" : root.tiled ? "tile" : root.icon === "" ? "" : "icon", root.standing()].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: root.tip === ""
            }
        })

    // `rest`'s ink, as far toward the `lit` one as the row is lit.
    function inked(rest: color, lit: color): color {
        return !root.enabled && !root.loading ? root.dim : K.Look.mix(rest, lit, root.lit);
    }

    // What sets where its parts are, besides its lines and what leads it.
    function standing(): string {
        if (root.loading)
            return "";
        if (root.tip !== "")
            return "tip";
        if (root.danger)
            return "danger";
        if (root.subtitle === "")
            return root.tall ? "title-alone" : "";
        return root.subtitleIcon !== "" ? "subtitle-icon" : root.tight ? "tight" : "";
    }

    // The title as `StyledText` with the characters the query matched in the accent.
    function marked(): string {
        const escape = words => words.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
        let out = "";
        let at = 0;
        for (const run of root.matched) {
            out += `${escape(root.title.slice(at, run.start))}<font color="${Tokens.color.primary}">${escape(root.title.slice(run.start, run.end))}</font>`;
            at = run.end;
        }
        return out + escape(root.title.slice(at));
    }

    // Laid out by its parent, so a tip's lines are counted in the same pass.
    function relayout(): void {
        under.item?.relayout();
    }

    // Under a tip it keeps what its line keeps under its words.
    implicitHeight: root.lineHeight + (under.item ? under.item.implicitHeight + (root.twoLines ? Tokens.space.s8 : Tokens.space.s12) : 0)
    enabled: !root.loading
    opacity: root.lifted ? Tokens.opacity.subdued : 1
    // The list's well shows where the keyboard is; a row draws no ring of its own.
    activeFocusOnTab: false

    Behavior on lit {
        Comes {
            duration: Tokens.duration.short
        }
    }

    Behavior on press {
        Comes {
            duration: Tokens.duration.micro
        }
    }

    component Comes: NumberAnimation {
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.standard
    }

    Rectangle {
        anchors.fill: parent
        radius: K.Look.nested(Tokens.radius.content, Tokens.space.s8)
        color: K.Look.alpha(root.litFill, root.lit)

        K.StateLayer {
            radius: parent.radius
            content: Tokens.color.on_surface
            active: root.enabled
            hovered: root.hovered || root.pointed
            pressed: root.down && root.lit === 0
        }
    }

    // Its lead set further apart from the rest, where it is an app's own icon (`clear`); else the
    // parts in one row, which is all this holds.
    K.Row {
        visible: !root.loading
        x: Tokens.space.s16
        width: root.width - Tokens.space.s16 * 2
        fixedHeight: root.lineHeight
        gap: Tokens.space.s16
        align: "centre"
        probe: root.parted ? ({
                role: "layout",
                axis: "x",
                gap: gap,
                align: align
            }) : null

        Loader {
            active: root.parted
            visible: active
            sourceComponent: tileLead
        }

        K.Row {
            fill: true
            fixedHeight: root.lineHeight
            gap: Tokens.space.s12
            align: "centre"

            // Made only on a row that shows one: most rows have none, and a tile carries an image
            // of its own.
            Loader {
                active: (root.tiled || root.lead !== null) && !root.parted
                visible: active
                sourceComponent: root.lead ?? tileLead
            }

            K.Icon {
                visible: root.icon !== "" && !root.tile
                name: root.icon
                // Beside a title over a subtitle, the icon spans both lines.
                size: root.twoLines ? Tokens.icon.two_line : Tokens.type.body_strong.icon
                color: root.main
            }

            K.Stack {
                fill: true
                gap: root.tight ? 0 : Tokens.space.s4

                K.Text {
                    id: titleText

                    text: root.title
                    markup: root.matched.length > 0 ? root.marked() : ""
                    style: Tokens.type.body_strong
                    maximumLines: 1
                    color: root.titled

                    Loader {
                        anchors.fill: parent
                        z: -1
                        active: root.picked && root.enabled
                        sourceComponent: K.LitContent {
                            shown: !root.selected
                            which: "label"
                            copy: K.Text {
                                text: root.title
                                style: Tokens.type.body_strong
                                maximumLines: 1
                                width: titleText.width
                            }
                        }
                    }
                }

                K.Text {
                    visible: root.subtitle !== "" && root.subtitleIcon === ""
                    text: root.subtitle
                    style: Tokens.type.small
                    maximumLines: 1
                    color: root.muted
                }

                // The subtitle after its symbol, as iced's row of the two.
                K.Row {
                    visible: root.subtitle !== "" && root.subtitleIcon !== ""
                    fill: true
                    gap: Tokens.space.s4
                    align: "centre"

                    K.Icon {
                        name: root.subtitleIcon
                        size: Tokens.type.small.icon
                        color: root.muted
                    }

                    K.Text {
                        text: root.subtitle
                        style: Tokens.type.small
                        maximumLines: 1
                        color: root.muted
                    }
                }
            }

            Repeater {
                model: root.chips

                K.Chip {
                    required property var modelData

                    kind: modelData.kind
                    text: modelData.text
                    icon: modelData.icon ?? ""
                    iconOnly: icon !== ""
                    grey: false
                    opacity: root.enabled ? 1 : Tokens.opacity.disabled_content
                }
            }

            K.Text {
                visible: root.detail !== ""
                text: root.detail
                style: Tokens.type.mono
                maximumLines: 1
                color: root.muted
            }

            Loader {
                active: root.keys.length > 0
                visible: active
                sourceComponent: caps
            }

            Loader {
                active: root.toggles
                visible: active

                sourceComponent: K.Switch {
                    checked: root.on
                    activeFocusOnTab: false
                    onToggled: root.activated()
                }
            }

            K.Row {
                id: endSlot

                // Its parts lie in the row's own line, `space.s12` apart as the line's are, so the
                // geometry check reads them there, as the mockups lay them out, with no box round them.
                readonly property bool seamless: true

                probe: null
                visible: endSlot.children.length > 0
                gap: Tokens.space.s12
                align: "centre"
            }

            K.Icon {
                visible: root.opens
                name: "chevron_right"
                size: Tokens.type.body_strong.icon
                color: root.muted
            }

            Loader {
                active: root.boxed
                visible: active

                sourceComponent: K.CheckShape {
                    id: box

                    control: root
                    picked: root.checked

                    K.Icon {
                        x: K.Look.snap((box.width - width) / 2, root.dpr)
                        y: K.Look.snap((box.height - height) / 2, root.dpr)
                        opacity: box.shown
                        name: "check"
                        size: Tokens.icon.s16
                        color: box.mark
                    }
                }
            }

            Item {
                visible: !root.boxed && (root.checkable || root.adds || root.forgets)
                implicitWidth: Tokens.type.body_strong.icon
                implicitHeight: Tokens.type.body_strong.icon

                K.Icon {
                    visible: root.checked || (root.adds && root.current)
                    name: root.checked ? "check" : "add"
                    size: Tokens.type.body_strong.icon
                    color: root.titled
                }
            }
        }
    }

    Component {
        id: tileLead

        K.IconTile {
            icon: root.initial === "" ? root.icon : ""
            name: root.initial
            size: root.twoLines ? "Md" : "Sm"
            accent: root.accent
            opacity: root.enabled ? 1 : Tokens.opacity.disabled_content
        }
    }

    Component {
        id: caps

        K.Row {
            gap: Tokens.space.s4
            align: "centre"

            Repeater {
                model: root.keys

                K.Keycap {
                    required property string modelData

                    key: modelData
                    lit: root.selected && root.enabled && !root.danger
                    opacity: root.enabled ? 1 : Tokens.opacity.disabled_content
                }
            }
        }
    }

    // Over the row, centred on its tick's room; its press is its own.
    Loader {
        id: cross

        readonly property real room: Tokens.type.body_strong.icon - Tokens.size.control_sm

        active: root.forgets
        x: root.width - Tokens.space.s16 - Tokens.type.body_strong.icon + K.Look.centre(cross.room, root.dpr)
        y: K.Look.centre(root.lineHeight - Tokens.size.control_sm, root.dpr)

        sourceComponent: K.IconButton {
            kind: "Text"
            size: "Sm"
            icon: "close"
            label: qsTr("Forget")
            explained: true
            activeFocusOnTab: false
            opacity: root.current ? 1 : 0
            visible: opacity > 0
            onActivated: root.forgotten()

            Behavior on opacity {
                Comes {
                    duration: Tokens.duration.micro
                }
            }
        }
    }

    Loader {
        id: under

        active: root.tip !== ""
        x: Tokens.space.s16
        y: root.lineHeight
        width: root.width - Tokens.space.s16 * 2

        sourceComponent: K.Banner {
            tone: "Tip"
            size: "Line"
            icon: root.tipSymbol ? "lightbulb" : ""
            body: root.tip

            // Takes the press, so the row under it doesn't.
            MouseArea {
                anchors.fill: parent
            }
        }
    }

    Loader {
        anchors.fill: parent
        active: root.loading
        sourceComponent: skeletons
    }

    Component {
        id: skeletons

        Item {
            id: bones

            readonly property real words: bones.width - Tokens.space.s16 * 2 - Tokens.space.s12 - Tokens.size.control_md

            function relayout(): void {
                found.relayout();
            }

            K.Row {
                id: found

                x: Tokens.space.s16
                width: bones.width - Tokens.space.s16 * 2
                y: K.Look.centre(bones.height - height, root.dpr)
                gap: Tokens.space.s12
                align: "centre"

                Item {
                    implicitWidth: Tokens.size.control_md
                    implicitHeight: Tokens.size.control_md

                    K.Skeleton {
                        anchors.fill: parent
                        bone: "block"
                        size: Tokens.size.control_md
                        radius: Tokens.radius.control
                    }
                }

                K.Stack {
                    fill: true
                    gap: Tokens.space.s4

                    Line {
                        share: root.share
                        style: Tokens.type.body_strong
                    }

                    Line {
                        share: root.share * root.share
                        style: Tokens.type.small
                    }
                }
            }

            component Line: Item {
                id: shared

                required property real share
                required property QtObject style

                implicitWidth: Math.floor(bones.words * shared.share * root.dpr) / root.dpr
                implicitHeight: shared.style.line

                K.Skeleton {
                    anchors.fill: parent
                    style: shared.style
                }
            }
        }
    }
}
