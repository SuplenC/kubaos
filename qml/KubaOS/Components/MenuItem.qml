import QtQuick
import QtQuick.Effects
import KubaOS.Components as K

// One item of a menu, or the hairline between two groups: `kubaos-ui`'s `menu::menu_item` and
// `menu::menu_separator`. An item is a small control tall, 8 inside: an optional symbol, app's icon (`picture`) or initial (`initial`), its
// words on one line, an optional `description` under them on two at most, an optional value of its own at their end (When it reaches 10), the keys that
// do the same as keycaps, a check whose room is kept when unchecked, and a chevron on one that opens a
// `submenu`. Its corners are concentric inside the popover. The item the keyboard is on takes
// the secondary container. One that destroys something (Kill) is in the error colour, and lights
// in the error itself with its words `on_error`, pressed to `error_pressed`, so lit it reads as what
// it is.
//
// A held item destroys something that can't be taken back (Hold to remove), so it is taken only
// by holding it for `duration.hold`: the pointer pressed on it, or Enter while the keyboard is on
// it (`keyHolding`, which its menu sets). While it is held, the error colour sweeps across it from
// its start on `linear`, its words `on_error` under the sweep, and it is taken when the sweep
// reaches its end; let go or left early, the sweep runs back over `short`. It is in the error
// colour lit or not, and lit it lies on the error at `opacity.tint`, so the sweep has room to
// show. The sweep is a timer, not a move: reduce motion keeps it.
K.Pressable {
    id: root

    property string text
    property string icon: ""
    // An app's own icon in the symbol's place, kept whole.
    property url picture: ""
    // The picture is drawn in the item's ink, in its own shape: an app's grey icon that would vanish
    // into the popover, as the bar's tray draws it.
    property bool lifted: false
    // The label's initial in the symbol's place: an app with no icon.
    property bool initial: false
    // It opens a submenu.
    property bool submenu: false
    // The pointer put the keyboard on it: it is quiet, under the state layer alone.
    property bool pointed: false
    // A group's name over its items, in place of an item: never lit or taken.
    property string heading: ""
    // The keys that do the same, one keycap each.
    property list<string> shortcut
    // A figure the item is about, set apart at the end of its words; a prompt that changes it opens
    // under it (`valueItem`).
    property string value: ""
    // Whether it shows a check at its end, and whether it is ticked.
    property bool checkable: false
    property bool checked: false
    property bool danger: false
    property bool highlighted: false
    // A short line under its words, at most two lines of it.
    property string description: ""
    // A quiet symbol at its end: a device's crossed-out mic.
    property string trailing: ""
    // The choice a select has picked: its words and symbol in the accent, its words glowing while
    // the signs are on, until it is lit.
    property bool picked: false
    // A hairline between two groups, in place of an item.
    property bool separator: false
    // Taken only once held for `duration.hold`; a held item is a danger item.
    property bool held: false
    // How far the sweep reaches across it, 0 to 1. The hold moves it; a sample pins it.
    property real hold: 0
    // Enter is down while the keyboard is on it: its menu holds it from the keyboard.
    property bool keyHolding: false

    readonly property bool marked: root.icon !== "" || root.picture.toString() !== "" || root.initial
    readonly property bool dangerous: root.danger || root.held
    // The value's box, for a prompt to open under; null without a value.
    readonly property Item valueItem: root.value === "" ? null : line.valueItem
    // How far it is lit by the keyboard, 0 to 1. Lit, it lies on a fill, and its press is a fill of
    // its own, not the state layer.
    property real lit: root.highlighted && root.enabled ? 1 : 0
    readonly property bool plain: !root.separator && root.heading === ""
    // Held by the pointer only while the pointer stays on it: leaving it lets go.
    readonly property bool holding: root.held && root.enabled && (root.keyHolding || (root.pointerDown && root.pointerOver))
    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property color ink: {
        if (!root.enabled)
            return K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content);
        if (root.held)
            return Tokens.color.error;
        return root.danger ? K.Look.mix(Tokens.color.error, Tokens.color.on_error, root.lit) : K.Look.mix(root.picked ? Tokens.color.primary_lit : Tokens.color.on_surface, Tokens.color.on_secondary_container, root.lit);
    }
    // Its description's and its end symbol's colour.
    readonly property color muted: {
        if (!root.enabled || root.dangerous)
            return root.ink;
        return K.Look.mix(Tokens.color.on_surface_variant, K.Look.alpha(Tokens.color.on_secondary_container, Tokens.opacity.subdued_text), root.lit);
    }
    readonly property color litFill: {
        if (root.held)
            return K.Look.alpha(Tokens.color.error, Tokens.opacity.tint);
        if (root.danger)
            return K.Look.mix(Tokens.color.error, Tokens.color.error_pressed, root.press);
        return K.Look.mix(Tokens.color.secondary_container, Tokens.color.secondary_container_pressed, root.press);
    }
    property real press: root.down ? 1 : 0
    readonly property var probe: root.separator ? null : root.heading !== "" ? {
        role: "component",
        name: "MenuHeading",
        variant: "",
        fixed: {
            width: false,
            height: false
        }
    } : {
        role: "component",
        name: "MenuItem",
        variant: [root.marked ? "icon" : "", root.checkable ? "check" : "", root.dangerous ? "danger" : "", root.submenu ? "submenu" : "", root.description === "" ? "" : "two-line"].filter(word => word !== "").join(" "),
        fixed: {
            width: false,
            height: root.description === ""
        }
    }

    function relayout(): void {
        if (root.separator)
            rule.relayout();
        else if (root.heading !== "")
            named.relayout();
        else
            line.relayout();
    }

    implicitHeight: root.separator ? rule.implicitHeight : root.heading !== "" ? named.implicitHeight : root.description === "" ? Tokens.size.control_sm : line.wrapped ? Tokens.size.row_three_line : Tokens.size.row_two_line
    activeFocusOnTab: false
    instant: !root.held

    // Pressed on, the sweep goes on to the end over what is left of `duration.hold`; let go, it
    // runs back.
    onHoldingChanged: {
        sweeping.stop();
        if (root.holding) {
            sweeping.to = 1;
            sweeping.duration = Tokens.duration.hold * (1 - root.hold);
            sweeping.easing.bezierCurve = Tokens.easing.linear;
        } else if (root.hold > 0) {
            sweeping.to = 0;
            sweeping.duration = Tokens.duration.short;
            sweeping.easing.bezierCurve = Tokens.easing.standard;
        } else {
            return;
        }
        sweeping.start();
    }

    Behavior on lit {
        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    Behavior on press {
        NumberAnimation {
            duration: Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    NumberAnimation {
        id: sweeping

        target: root
        property: "hold"
        easing.type: Easing.BezierSpline
        onFinished: {
            if (root.holding && root.hold >= 1)
                root.activated();
        }
    }

    Rectangle {
        anchors.fill: parent
        visible: root.plain
        radius: K.Look.nested(Tokens.radius.control, Tokens.space.s4)
        color: K.Look.alpha(root.litFill, root.litFill.a * root.lit)

        K.StateLayer {
            radius: parent.radius
            content: root.ink
            active: root.enabled
            hovered: root.hovered || root.pointed
            pressed: root.down && (root.held || root.lit === 0)
        }
    }

    K.Stack {
        id: rule

        visible: root.separator
        width: root.width
        fill: true
        topPadding: Tokens.space.s4
        bottomPadding: Tokens.space.s4
        leftPadding: Tokens.space.s8
        rightPadding: Tokens.space.s8

        K.Divider {
        }
    }

    K.Slot {
        id: named

        visible: root.heading !== ""
        width: root.width
        fill: true
        leftPadding: Tokens.space.s8
        rightPadding: Tokens.space.s8
        topPadding: Tokens.space.s8
        bottomPadding: Tokens.space.s12

        K.Text {
            text: root.heading
            style: Tokens.type.label
            color: Tokens.color.on_surface_variant
            maximumLines: 1
        }
    }

    Content {
        id: line

        visible: root.plain
        x: Tokens.space.s8
        width: root.width - Tokens.space.s8 * 2
        y: K.Look.centre(root.height - implicitHeight, root.dpr)
        ink: root.ink
        muted: root.muted
        glows: root.picked && root.enabled && !root.highlighted
        text: root.text
        description: root.description
        trailing: root.trailing
        icon: root.icon
        picture: root.picture
        lifted: root.lifted
        initial: root.initial
        submenu: root.submenu
        lit: root.highlighted && root.enabled && !root.dangerous
        dimmed: !root.enabled
        value: root.value
        shortcut: root.shortcut
        checkable: root.checkable
        checked: root.checked
    }

    // The sweep, from the item's start to `hold` of its width: the error colour with the item's
    // content again in `on_error`, cut at its edge, so the words read on either side of it.
    Item {
        // Paint over the item, not a part of the page: the geometry check reads the item's own
        // content.
        readonly property bool overlay: true

        visible: root.held && root.hold > 0
        width: K.Look.snap(root.width * root.hold, root.dpr)
        height: root.height
        clip: true

        Rectangle {
            width: root.width
            height: root.height
            radius: K.Look.nested(Tokens.radius.control, Tokens.space.s4)
            color: Tokens.color.error

            Content {
                x: Tokens.space.s8
                width: root.width - Tokens.space.s8 * 2
                y: K.Look.centre(root.height - implicitHeight, root.dpr)
                ink: Tokens.color.on_error
                muted: Tokens.color.on_error
                text: root.text
                description: root.description
                trailing: root.trailing
                icon: root.icon
                picture: root.picture
        lifted: root.lifted
                initial: root.initial
                submenu: root.submenu
                lit: root.highlighted && root.enabled && !root.dangerous
                dimmed: !root.enabled
                value: root.value
                shortcut: root.shortcut
                checkable: root.checkable
                checked: root.checked
            }
        }
    }

    // An item's symbol, words, value, keys and check in `ink`, across `width`.
    component Content: K.Row {
        id: content

        property color ink
        property color muted
        // Whether its words glow.
        property bool glows
        property string text
        property string description
        property string trailing
        property string icon
        property url picture
        property bool lifted
        property bool initial
        property bool submenu
        property bool lit
        property bool dimmed
        property string value
        readonly property Item valueItem: figure
        // Whether its description takes a second line.
        readonly property bool wrapped: about.lines.length > 1
        property list<string> shortcut
        property bool checkable
        property bool checked

        gap: Tokens.space.s8
        align: "centre"

        K.Icon {
            visible: content.icon !== ""
            name: content.icon
            size: Tokens.icon.s16
            color: content.ink
        }

        Item {
            visible: content.picture.toString() !== ""
            implicitWidth: Tokens.icon.s16
            implicitHeight: Tokens.icon.s16

            Image {
                id: drawing

                anchors.fill: parent
                source: content.picture
                sourceSize: Qt.size(Tokens.icon.s16 * content.dpr, Tokens.icon.s16 * content.dpr)
                fillMode: Image.PreserveAspectFit
                asynchronous: true
                mipmap: true
                visible: !content.lifted
                // A texture for the ink to take its shape from, only while it is lifted.
                layer.enabled: content.lifted
            }

            // The ink exactly, in the picture's shape: a colourising effect keeps the drawing's own
            // lightness, so it can't land on the colour.
            Loader {
                anchors.fill: parent
                active: content.lifted

                sourceComponent: MultiEffect {
                    source: ink
                    maskEnabled: true
                    maskSource: drawing
                    maskThresholdMin: 0.5
                    maskSpreadAtMin: 1

                    Rectangle {
                        id: ink

                        width: drawing.width
                        height: drawing.height
                        visible: false
                        layer.enabled: true
                        color: content.ink
                    }
                }
            }
        }

        Loader {
            active: content.initial
            visible: active

            sourceComponent: SmallInitial {
                name: content.text
                color: content.ink
            }
        }

        K.Slot {
            visible: content.description === ""
            fill: true

            Label {
                of: content
            }
        }

        K.Stack {
            visible: content.description !== ""
            fill: true

            Label {
                of: content
            }

            K.Text {
                id: about

                readonly property bool fillWidth: true

                text: content.description
                style: Tokens.type.small
                color: content.muted
                maximumLines: 2
            }
        }

        // With the row's own gap, the value is 12 after its words.
        K.Slot {
            visible: content.value !== ""
            leftPadding: Tokens.space.s4

            K.Text {
                id: figure

                text: content.value
                style: Tokens.type.mono_large
                color: content.ink
            }
        }

        K.Icon {
            visible: content.trailing !== ""
            name: content.trailing
            size: Tokens.icon.s16
            color: content.muted
        }

        K.Row {
            visible: content.shortcut.length > 0
            gap: Tokens.space.s4
            align: "centre"

            Repeater {
                model: content.shortcut

                K.Keycap {
                    required property string modelData

                    key: modelData
                    lit: content.lit
                    opacity: content.dimmed ? Tokens.opacity.disabled_content : 1
                }
            }
        }

        Item {
            visible: content.checkable
            implicitWidth: Tokens.icon.s16
            implicitHeight: Tokens.icon.s16

            K.Icon {
                visible: content.checked
                name: "check"
                size: Tokens.icon.s16
                color: content.ink
            }
        }

        K.Icon {
            visible: content.submenu
            name: "chevron_right"
            size: Tokens.icon.s16
            color: content.ink
        }
    }

    // An item's words, on one line.
    component Label: K.Text {
        id: label

        required property Content of

        text: label.of.text
        style: Tokens.type.body
        color: label.of.ink
        maximumLines: 1

        K.LitContent {
            which: "label"
            shown: label.of.glows
            copy: K.Text {
                width: label.width
                room: label.room
                text: label.text
                style: label.style
                maximumLines: 1
            }
        }
    }
}
