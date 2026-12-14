import QtQuick
import KubaOS.Components as K

// A titled part that opens to show more: `kubaos-ui`'s `collapsible::collapsible`. The header is a
// control as tall as a list row: a chevron pointing on while it is shut and down while it is open,
// its title, and a few words at its end when it has a `summary`. Open, what it holds sits 8 under
// it in line with the title, an unlit rail of neon down its start side under the chevron. Enter,
// Space or a click on the header toggles it (`toggled`), and a click on the rail closes it,
// scrolling the header back into its view; the owner keeps `open`.
//
// The room under the header eases open over `medium` on `standard_decel` and shut over `short` on
// `standard_accel`, the chevron turning with it, and cuts what it holds only while it moves. With
// reduce motion it opens at once and what it holds fades in. Disabled (`enabled: false`), the
// header's words, its chevron and the rail are at the disabled opacity, and it takes no hover,
// press or focus. What it holds takes no input either, since Qt's `enabled` passes down, but keeps
// its look: the owner dims it.
Item {
    id: root

    property string title
    property string summary: ""
    property bool open: false
    // Its header reaches past the edges of its room by the header's inset, so its chevron stands
    // where the words above and under it start.
    property bool hangs: false
    // Whether the keyboard is on the header; Qt's focus by default, or the app's where it owns
    // focus.
    property alias focused: header.focused
    // The header shown `hovered` or `pressed`, and the rail `lit` or `pressed`, its hint shown,
    // whatever the pointer does: the specimen's view of them.
    property alias preview: header.preview
    property string railPreview: ""
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    default property alias content: slot.data

    signal toggled

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real hang: root.hangs ? Tokens.space.s12 : 0
    readonly property color quiet: root.enabled ? Tokens.color.on_surface_variant : face.shownInk
    // How far open its room is, 0 to 1.
    property real revealed: root.open ? 1 : 0
    readonly property var probe: ({
            role: "component",
            name: "Collapsible",
            variant: root.open ? "open" : "",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    implicitHeight: header.height + body.height

    function relayout(): void {
        line.relayout();
        slot.relayout();
    }

    // Scrolls the header back into the view its own scroll cuts, that view alone, over `medium`, or
    // at once with reduced motion.
    function bringBack(): void {
        let view = root.parent;
        while (view && !(view instanceof Flickable))
            view = view.parent;
        if (!view)
            return;
        const top = header.mapToItem(view.contentItem, 0, 0).y;
        const past = top + header.height - view.height;
        if (top >= view.contentY && past <= view.contentY)
            return;
        back.target = view;
        back.to = top < view.contentY ? top : past;
        back.duration = K.Motion.reduced ? 0 : Tokens.duration.medium;
        back.restart();
    }

    NumberAnimation {
        id: back

        property: "contentY"
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.standard
    }

    Behavior on revealed {
        enabled: !K.Motion.reduced

        NumberAnimation {
            duration: root.open ? Tokens.duration.medium : Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: root.open ? Tokens.easing.standard_decel : Tokens.easing.standard_accel
        }
    }

    onOpenChanged: {
        if (root.open && K.Motion.reduced)
            appearing.restart();
    }

    NumberAnimation {
        id: appearing

        target: slot
        property: "opacity"
        from: 0
        to: 1
        duration: Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.standard
    }

    K.Pressable {
        id: header

        readonly property bool lit: header.focused && header.enabled

        x: -root.hang
        width: root.width + 2 * root.hang
        height: Tokens.size.row
        Accessible.role: Accessible.Button
        Accessible.name: root.title
        Accessible.description: root.summary
        Accessible.checkable: true
        Accessible.checked: root.open
        onActivated: root.toggled()

        K.ControlFace {
            id: face

            control: header
            radius: Tokens.radius.control
            lit: header.lit
            signs: root.signs
        }

        K.Row {
            id: line

            x: Tokens.space.s12
            y: K.Look.centre(header.height - line.implicitHeight, root.dpr)
            width: header.width - Tokens.space.s12 * 2
            gap: Tokens.space.s12
            align: "centre"

            K.Icon {
                name: "expand_more"
                size: Tokens.type.body_strong.icon
                color: root.quiet
                turned: (root.revealed - 1) * 90
            }

            K.Stack {
                fill: true

                K.Text {
                    text: root.title
                    style: Tokens.type.body_strong
                    color: face.shownInk
                    maximumLines: 1
                }
            }

            // A row sets the room of the text it holds; this one's is never more than half the row.
            Item {
                visible: root.summary !== ""
                implicitWidth: words.implicitWidth
                implicitHeight: words.implicitHeight

                K.Text {
                    id: words

                    text: root.summary
                    style: Tokens.type.label
                    color: root.quiet
                    room: line.width / 2
                    maximumLines: 1
                }
            }
        }

        K.FocusRing {
            shown: header.lit
            hot: true
            pressed: header.keyDown
            signs: root.signs
            controlRadius: Tokens.radius.control
        }
    }

    // The content's room: as tall as the content while open, nothing while shut, moving between
    // the two.
    Item {
        id: body

        y: header.height
        width: root.width
        height: K.Look.snap(slot.implicitHeight * root.revealed, root.dpr)
        visible: root.open || root.revealed > 0
        // Open and still, it cuts nothing, so a lit control's glow runs past it.
        clip: root.revealed < 1

        K.Slot {
            id: slot

            width: body.width
            fill: true
            topPadding: Tokens.space.s8
            leftPadding: Tokens.space.s12 * 2 + Tokens.type.body_strong.icon
            rightPadding: Tokens.space.s12
        }

        // The rail: a strip that takes the pointer, its line down the middle. The keyboard has the
        // header.
        K.Pressable {
            id: rail

            readonly property bool lit: rail.enabled && root.railPreview === "lit"

            x: K.Look.snap(Tokens.space.s12 + (Tokens.type.body_strong.icon - width) / 2, root.dpr)
            y: Tokens.space.s8
            width: Tokens.size.collapsible_rail
            height: Math.max(0, slot.implicitHeight - Tokens.space.s8)
            activeFocusOnTab: false
            preview: root.railPreview === "pressed" ? "pressed" : ""
            Accessible.ignored: true
            onActivated: {
                root.toggled();
                root.bringBack();
            }

            K.ControlFace {
                id: strip

                control: rail
                radius: Tokens.radius.full
                lit: rail.lit
                signs: root.signs
            }

            // The line's glow, as `kubaos-ui`'s `focus::line_glow`: rings from the line out, each a
            // device pixel thick.
            Repeater {
                id: glow

                readonly property real on: strip.light * root.signs

                model: glow.on > 0 ? K.Look.lineRings(K.Look.contentBlurs, root.dpr) : 0

                Rectangle {
                    required property int index
                    readonly property real out: (index + 1) / root.dpr

                    // Shorter past the ends than past the sides: the glow is half as bright there.
                    anchors.centerIn: railLine
                    width: railLine.width + 2 * out
                    height: railLine.height + 2 * (out - Tokens.focus.content_near)
                    visible: height > 0
                    radius: out
                    color: "transparent"
                    border.width: K.Look.hairline(root.dpr)
                    border.color: K.Look.alpha(Tokens.color.primary, K.Look.lineRing(index, railLine.width, K.Look.contentBlurs, root.dpr) * glow.on)
                }
            }

            Rectangle {
                id: railLine

                readonly property color lit: K.Look.mix(Tokens.color.primary_glass, Tokens.color.primary_core, root.signs)

                x: K.Look.snap((rail.width - width) / 2, root.dpr)
                width: K.Look.stroke(Tokens.mode === "dark" ? Tokens.tabs.rail : Tokens.tabs.rail_day, root.dpr)
                height: rail.height
                color: {
                    const unlit = K.Look.alpha(Tokens.color.primary, Tokens.opacity.spinner_track);
                    return K.Look.mix(unlit, railLine.lit, strip.light);
                }
                opacity: rail.enabled ? 1 : Tokens.opacity.disabled_content
            }

            K.Hint {
                text: `Close ${root.title}`
                held: "beside"
                at: rail.pointerOver ? rail.pointerY : -1
                shown: rail.enabled && root.open && (rail.hovered || root.railPreview !== "")
            }
        }
    }
}
