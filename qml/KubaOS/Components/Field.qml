import QtQuick
import KubaOS.Components as K

// One line of text: `kubaos-ui`'s `field::field`. As tall as a regular button, the control
// radius, a hairline the focus tube takes over, `body_large` text. An optional 20 icon leads it,
// the text starting past it. A placeholder is a hint, never a value that looks typed.
//
// States: `Normal`; `Invalid`, in the error colour with the reason in the note under it; `Locked`,
// read-only, dimmed and never focused; and `Disabled`, not usable now: the content at the disabled
// opacity, the field at its own, no hover and no stop for Tab.
FocusScope {
    id: root

    // Enter in the field: what was typed is done.
    signal accepted
    // A key pressed while the field has the keyboard, before the field takes it: accept it to keep
    // it from the text, as a search box over a list does with its arrows and Ctrl keys.
    signal keyPressed(var event)

    property alias text: input.text
    property alias cursorPosition: input.cursorPosition
    property string placeholder
    // A symbol inside the field, before the text, or none.
    property string icon: ""
    // Bullets instead of the value: a password.
    property bool secret: false
    // `Normal`, `Invalid`, `Locked` or `Disabled`.
    property string status: "Normal"
    // Whether the keyboard is on it; Qt's focus by default, or the app's where it owns focus.
    property bool focused: input.activeFocus
    // Items that see each key before the text does: a list under a search, which takes the
    // arrows, Ctrl+J/K/N/P and Enter.
    property list<Item> forwardTo

    readonly property bool fillWidth: true
    readonly property bool locked: root.status === "Locked"
    readonly property bool disabled: root.status === "Disabled"
    // Takes no input: no caret, no hover, no focus.
    readonly property bool inert: root.locked || root.disabled
    readonly property color disabledContent: K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // Where the text starts: 12 in, or past the icon and 8 more.
    readonly property real textStart: root.icon === "" ? Tokens.space.s12 : Tokens.space.s12 + Tokens.type.body_large.icon + Tokens.space.s8
    readonly property var probe: ({
            role: "component",
            name: "Field",
            variant: root.icon === "" ? "" : "icon",
            fixed: {
                width: false,
                height: true
            }
        })

    // Selects the whole value, the caret at its end: a prompt opening on a value to replace.
    function selectAll(): void {
        input.selectAll();
    }

    implicitHeight: Tokens.size.control_md
    activeFocusOnTab: !root.inert

    Rectangle {
        // The hairline inside its edge, laid over its fill.
        readonly property color line: {
            const c = Tokens.color;
            if (root.disabled)
                return K.Look.alpha(c.on_surface, Tokens.opacity.disabled_container);
            if (root.locked)
                return K.Look.alpha(c.outline_variant, Tokens.opacity.locked);
            if (root.status === "Invalid")
                return c.error;
            if (root.focused)
                return c.primary;
            return hover.hovered ? c.outline : c.outline_variant;
        }

        anchors.fill: parent
        radius: Tokens.radius.control
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.over(line, color)
        color: {
            const c = Tokens.color;
            if (root.disabled)
                return K.Look.alpha(c.on_surface, Tokens.opacity.disabled_container);
            if (root.locked)
                return K.Look.alpha(c.surface_container_high, Tokens.opacity.locked);
            if (root.status === "Normal" && (root.focused || hover.hovered))
                return c.surface_container_highest;
            return c.surface_container_high;
        }

        Behavior on border.color {
            ColorAnimation {
                duration: Tokens.duration.micro
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.standard
            }
        }
    }

    // The icon in a box 12 wider than itself on each side, so it centres on the field's height on
    // a whole device pixel.
    Item {
        readonly property var probe: ({
                role: "box"
            })

        visible: root.icon !== ""
        width: Tokens.space.s12 * 2 + Tokens.type.body_large.icon
        height: root.height

        K.Icon {
            x: Tokens.space.s12
            y: K.Look.snap((root.height - Tokens.type.body_large.icon) / 2, root.dpr)
            name: root.icon
            size: Tokens.type.body_large.icon
            color: root.disabled ? root.disabledContent : Tokens.color.on_surface_variant
        }
    }

    TextInput {
        id: input

        x: root.textStart
        y: Tokens.space.s8
        width: root.width - root.textStart - Tokens.space.s12
        height: Tokens.type.body_large.line
        focus: true
        readOnly: root.inert
        enabled: !root.inert
        clip: true
        echoMode: root.secret ? TextInput.Password : TextInput.Normal
        // iced's bullet; Qt's default is the heavier black circle.
        passwordCharacter: "•"
        verticalAlignment: TextInput.AlignVCenter
        color: root.disabled ? root.disabledContent : root.locked ? Tokens.color.on_surface_variant : Tokens.color.on_surface
        selectionColor: K.Look.alpha(Tokens.color.primary, Tokens.opacity.selection)
        selectedTextColor: Tokens.color.on_surface
        font.family: Tokens.type.body_large.family
        font.weight: Tokens.type.body_large.weight
        font.pixelSize: Tokens.type.body_large.size
        font.kerning: false
        font.preferShaping: false
        font.hintingPreference: Font.PreferNoHinting
        // Drawn by the font engine as `Text` draws its words, so typed text and its placeholder
        // set in the same glyphs as the labels round the field.
        renderType: TextInput.NativeRendering
        onAccepted: root.accepted()
        // The `forwardTo` items see a key first, then a `keyPressed` handler, then the text.
        Keys.forwardTo: root.forwardTo
        Keys.onPressed: event => {
            event.accepted = false;
            root.keyPressed(event);
        }

        Text {
            anchors.fill: parent
            visible: input.text === "" && input.preeditText === ""
            text: root.placeholder
            verticalAlignment: Text.AlignVCenter
            color: root.disabled ? root.disabledContent : K.Look.alpha(Tokens.color.on_surface_variant, Tokens.opacity.placeholder_text)
            font: input.font
            renderType: Text.NativeRendering
        }
    }

    // The caret shows where the app owns the focus too; with Qt's, the input sets it itself.
    Binding {
        target: input
        property: "cursorVisible"
        value: true
        when: root.focused && !root.inert && !input.activeFocus
    }

    HoverHandler {
        id: hover

        enabled: !root.inert
        cursorShape: Qt.IBeamCursor
    }

    K.FocusRing {
        shown: root.focused && !root.inert
        tone: root.status === "Invalid" ? "error" : "accent"
        controlRadius: Tokens.radius.control
    }
}
