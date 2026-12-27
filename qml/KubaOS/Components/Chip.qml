import QtQuick
import KubaOS.Components as K

// A short fact or pick, 24 tall at the control radius, which on a chip is a pill: `kubaos-ui`'s
// `chip::chip`. The label starts where the curve ends; an icon sits closer in. A removable chip
// ends in a close button, a circle as tall as the chip, so its state layer shares the chip's
// curve. A plain chip is a fact, its kind's colours at rest. A pressable chip takes a press of its
// own (a pick made the default, a setting turned on) and the keyboard, unless it is no stop for
// Tab, in the state model (`ControlFace`): lit in its kind's tone, quiet under the pointer. Its
// close button is a control of its own. Disabled (`enabled: false`), it is grey, and neither its
// press nor its close button takes the pointer or the keyboard.
Item {
    id: root

    signal removed
    signal activated

    property string text
    // `Neutral` (a fact), `Selected` (one of several picks), `Accent` (a tag that matters),
    // `Cold` (rarely: a demo, a preview), `Warning` (a fact to mind) or `Filled` (the accent's own
    // fill: an action among states, Reboot beside Done).
    property string kind: "Neutral"
    // A symbol before the label, or none.
    property string icon: ""
    // Only its symbol shows, a square chip, where a row of them would repeat what a symbol says;
    // its label is still its name, read by a screen reader. A chip with no symbol shows its label.
    property bool iconOnly: false
    // Whether it ends in a close button that sends `removed`.
    property bool removable: false
    // Whether a press on it sends `activated`.
    property bool pressable: false
    // It turns a setting on and off: its kind's colours while `checked`, Neutral's while not,
    // fading between them over `short`.
    property bool toggles: false
    property bool checked: true
    // How far what holds it has risen a container role at night (0 -> 1), a Neutral chip's fill with
    // it: a notification a group's preview lifts.
    property real lift: 0
    // Whether Tab stops on a pressable chip. Off where the field or the row beside the chips is
    // the stop and a click picks one (the clock's timer presets and settings).
    property bool tabStop: true
    // A pressable chip's name, in a hint under it while the pointer or the keyboard is on it.
    property string tooltip: ""
    // Whether the keyboard is on a pressable chip; Qt's focus by default, or the app's.
    property bool focused: body.activeFocus
    // A state shown whatever the pointer does, `hovered` or `pressed`: the specimen's view of them.
    property alias preview: body.preview
    // The close button's keyboard and its state shown whatever the pointer does.
    property alias closeFocused: close.focused
    property alias closePreview: close.preview
    // Whether it is grey, as a disabled chip is; not one that what it lies in fades in its own
    // colours.
    property bool grey: !root.enabled
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    // The widest it may be; past it, its label is cut at an ellipsis on its one line. A row sets
    // it to the room it leaves: words that aren't the shell's own (an app's name, its reason).
    property real room: Infinity

    // Whether the pointer is on a pressable chip: what a tooltip on it follows.
    readonly property bool pointerOver: root.pressable && body.pointerOver
    readonly property bool lit: root.pressable && root.focused && root.enabled
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool shownIconOnly: root.iconOnly && root.icon !== ""
    readonly property var own: root.colours(root.kind)
    readonly property var neutral: root.colours("Neutral")
    // How far on a toggling chip is, 0 Neutral to 1 its kind, over `short`.
    property real on: !root.toggles || root.checked ? 1 : 0
    readonly property var fill: root.mixed(root.neutral.fill, root.own.fill, ["rest", "lit", "litOff", "pressed"])
    readonly property var ink: root.mixed(root.neutral.ink, root.own.ink, ["rest", "lit", "litOff"])
    readonly property string tone: root.kind === "Cold" ? "cold" : root.kind === "Warning" ? "warning" : "accent"
    readonly property bool filled: root.kind === "Filled"
    // The colour its label and symbols show now.
    readonly property color shown: root.pressable ? face.shownInk : !root.grey ? root.ink.rest : K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
    readonly property real leftPadding: root.shownIconOnly ? 0 : root.icon === "" ? Tokens.space.s12 : Tokens.space.s8
    readonly property real rightPadding: root.shownIconOnly || root.removable ? 0 : Tokens.space.s12
    readonly property var probe: ({
            role: "component",
            name: "Chip",
            variant: [root.kind, root.icon === "" ? "" : root.shownIconOnly ? "icon-only" : "icon", root.removable ? "removable" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: true
            }
        })

    // `kind`'s fill and label in each state and its line's roles (`chip.rs`'s `colours`). Lit, a
    // chip's fill stays; only Filled's label brightens.
    function colours(kind: string): var {
        const c = Tokens.color;
        const steady = (fill, pressed) => ({
                rest: fill,
                lit: fill,
                litOff: fill,
                pressed
            });
        const plain = colour => ({
                rest: colour,
                lit: colour,
                litOff: colour
            });
        const tint = tone => K.Look.alpha(tone, Tokens.opacity.tint);
        switch (kind) {
        case "Selected":
            return {
                fill: steady(c.secondary_container, c.secondary_container_pressed),
                ink: plain(c.on_secondary_container),
                line: null
            };
        case "Accent":
            return {
                fill: steady(tint(c.primary), tint(c.primary)),
                ink: plain(c.primary),
                line: null
            };
        case "Cold":
            return {
                fill: steady(tint(c.cold), tint(c.cold)),
                ink: plain(c.cold),
                line: null
            };
        case "Warning":
            return {
                fill: steady(tint(c.warning), tint(c.warning)),
                ink: plain(c.warning),
                line: null
            };
        case "Filled":
            return {
                fill: steady(c.primary_fill, c.primary_fill_pressed),
                ink: {
                    rest: c.on_primary_fill,
                    lit: c.on_primary_fill_lit,
                    litOff: c.on_primary_fill
                },
                line: [c.primary_fill_line, c.primary_fill_glass]
            };
        default:
            return {
                fill: steady(K.Look.mix(c.surface_container_high, c[K.Look.lifted("surface_container_high")], root.lift), c.surface_container_highest),
                ink: plain(c.on_surface),
                line: null
            };
        }
    }

    // `from` faded to `to` as far as the chip is on, each of `keys`.
    function mixed(from: var, to: var, keys: var): var {
        const out = {};
        for (const key of keys)
            out[key] = K.Look.mix(from[key], to[key], root.on);
        return out;
    }

    implicitWidth: root.shownIconOnly ? Tokens.size.chip : Math.min(K.Look.snapUp(root.leftPadding + content.implicitWidth + root.rightPadding, root.dpr), Math.floor(root.room * root.dpr) / root.dpr)
    implicitHeight: Tokens.size.chip

    Behavior on on {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    // A plain chip's face: its kind's fill at rest, or grey.
    Rectangle {
        anchors.fill: parent
        visible: !root.pressable
        radius: Tokens.radius.control
        color: !root.grey ? root.fill.rest : K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_container)
    }

    K.Pressable {
        id: body

        anchors.fill: parent
        visible: root.pressable
        focused: root.focused
        activeFocusOnTab: root.tabStop && body.enabled && root.pressable
        Accessible.name: root.text
        Accessible.role: Accessible.Button
        onActivated: root.activated()

        K.ControlFace {
            id: face

            control: body
            radius: Tokens.radius.control
            fill: root.fill
            ink: root.ink
            lit: root.lit
            signs: root.signs
            // The close button takes the pointer from the chip: under it, the chip rests.
            hover: body.hovered && !close.hovered ? 1 : 0
            press: body.down && !close.down ? 1 : 0
            layerOver: root.kind === "Accent" || root.kind === "Cold" || root.kind === "Warning" ? root.on : 0
        }
    }

    K.Row {
        id: content

        x: root.shownIconOnly ? K.Look.centre(Tokens.size.chip - content.implicitWidth, root.dpr) : root.leftPadding
        gap: Tokens.space.s4
        align: "centre"
        fixedHeight: Tokens.size.chip
        // The label takes what the room leaves it beside the padding and the symbol.
        room: root.room - root.leftPadding - root.rightPadding
        yields: label

        K.Icon {
            visible: root.icon !== ""
            name: root.icon
            size: Tokens.type.label.icon
            color: root.shown
        }

        K.Text {
            id: label

            visible: !root.shownIconOnly
            text: root.text
            style: Tokens.type.label
            color: root.shown
            maximumLines: 1
        }

        K.Pressable {
            id: close

            visible: root.removable
            implicitWidth: Tokens.size.chip
            implicitHeight: Tokens.size.chip
            Accessible.name: qsTr("Remove")
            onActivated: root.removed()

            K.ControlFace {
                control: close
                radius: Tokens.radius.full
                lit: close.focused && close.enabled
                signs: root.signs
            }

            K.Icon {
                x: Tokens.space.s4
                y: Tokens.space.s4
                name: "close"
                size: Tokens.type.label.icon
                color: root.shown
            }

            K.FocusRing {
                shown: close.focused && close.enabled
                tone: root.tone
                filled: root.filled
                line: root.own.line
                hot: true
                pressed: close.keyDown
                signs: root.signs
                controlRadius: Tokens.radius.full
            }
        }
    }

    K.FocusRing {
        shown: root.lit
        tone: root.tone
        filled: root.filled
        line: root.own.line
        // A tube with nothing of its tone's fill under it runs to its core while a key holds it.
        hot: root.kind !== "Filled" && root.kind !== "Selected"
        pressed: body.keyDown
        signs: root.signs
        controlRadius: Tokens.radius.control
    }

    // Made only for a chip with a tooltip, so a row of plain chips builds no hints.
    Loader {
        anchors.fill: parent
        active: root.pressable && root.tooltip !== ""

        sourceComponent: K.Hint {
            objectName: "hint"
            text: root.tooltip
            shown: root.pointerOver || root.lit
        }
    }
}
