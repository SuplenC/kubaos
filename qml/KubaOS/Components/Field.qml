import QtQuick
import KubaOS.Components as K

// One line of text: `kubaos-ui`'s `field::field`. As tall as a regular button (`Md`), or a small
// one in a list row (`Sm`), the control radius, its input hairline inside its edge. An optional
// icon leads it, the text starting past it, and another may trail it. A placeholder is a hint,
// never a value that looks typed.
//
// With the keyboard in it it is lit: the tube over its hairline, its fill a step on, and a steady
// caret that strikes on as the keyboard comes and glows while you type.
//
// States: `Normal`; `Invalid`, in the error colour with the reason in the note under it; `Locked`,
// read-only: dimmed, it lights and selects and never edits; and `Disabled`, not usable now: grey,
// with no hover, no caret and no stop for Tab, though the pointer still selects its value.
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
    // A symbol after the text, or none, in a role of its own: another way in, as the lock's
    // fingerprint reader is.
    property string trailing: ""
    property color trailingColor: Tokens.color.on_surface_variant
    // Bullets instead of the value: a password.
    property bool secret: false
    // `Normal`, `Invalid`, `Locked` or `Disabled`.
    property string status: "Normal"
    // `Md`, or `Sm` in a list row.
    property string size: "Md"
    // Whether the keyboard is on it; Qt's focus by default, or the app's where it owns focus.
    property bool focused: input.activeFocus
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    // Items that see each key before the text does: a list under a search, which takes the
    // arrows, Ctrl+J/K/N/P and Enter.
    property list<Item> forwardTo

    readonly property bool fillWidth: true
    readonly property bool locked: root.status === "Locked"
    readonly property bool disabled: root.status === "Disabled"
    readonly property bool lit: root.focused && !root.disabled
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The type the value and the placeholder are set in, and the icons sized by.
    readonly property QtObject style: root.size === "Sm" ? Tokens.type.body : Tokens.type.body_large
    readonly property color disabledContent: K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
    readonly property color valueColor: root.disabled ? root.disabledContent : root.locked ? Tokens.color.on_surface_variant : Tokens.color.on_surface
    // What it says: the value, its bullets, or the placeholder while it is empty.
    readonly property bool empty: input.text === "" && input.preeditText === ""
    readonly property string words: root.empty ? root.placeholder : input.displayText
    // How far its tone has gone from the accent's to the error's, how far lit, and how far under
    // the pointer, 0 to 1.
    property real invalid: root.status === "Invalid" ? 1 : 0
    property real light: root.lit ? 1 : 0
    property real hovering: hover.hovered && !root.disabled ? 1 : 0
    readonly property var probe: ({
            role: "component",
            name: "Field",
            variant: [root.icon === "" ? "" : "icon", root.size === "Sm" ? "Sm" : ""].filter(word => word !== "").join(" "),
            fixed: {
                width: false,
                height: true
            }
        })

    // Selects the whole value, the caret at its end: a prompt opening on a value to replace.
    function selectAll(): void {
        input.selectAll();
    }

    // Selects from one character to another, the caret at the second.
    function select(from: int, to: int): void {
        input.select(from, to);
    }

    // Whether words are shaped, as `Text` shapes them: only past plain ASCII.
    function shaped(words: string): bool {
        return /[^\x00-\x7f]/.test(words);
    }

    // How far in the text starts or ends: past an icon there, or at the field's own inset.
    function inset(icon: string): real {
        return icon === "" ? Tokens.space.s12 : Tokens.space.s12 + root.style.icon + Tokens.space.s8;
    }

    implicitHeight: root.size === "Sm" ? Tokens.size.control_sm : Tokens.size.control_md
    activeFocusOnTab: !root.disabled

    onLitChanged: {
        if (root.lit)
            caret.arrive();
    }

    Behavior on invalid {
        Fade {}
    }

    Behavior on light {
        Fade {}
    }

    Behavior on hovering {
        Fade {}
    }

    component Fade: NumberAnimation {
        duration: Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Tokens.easing.standard
    }

    // An icon in a box 12 wider than itself on each side, so it centres on the field's height on
    // a whole device pixel.
    component Mark: Item {
        id: mark

        required property string name
        required property color color
        readonly property var probe: ({
                role: "box"
            })

        visible: mark.name !== ""
        width: Tokens.space.s12 * 2 + root.style.icon
        height: root.height

        K.Icon {
            x: Tokens.space.s12
            y: K.Look.centre(root.height - root.style.icon, root.dpr)
            name: mark.name
            size: root.style.icon
            color: mark.color
        }
    }

    Rectangle {
        // The hairline inside its edge, laid over its fill.
        readonly property color line: {
            const c = Tokens.color;
            if (root.disabled)
                return K.Look.alpha(c.on_surface, Tokens.opacity.disabled_container);
            return K.Look.mix(K.Look.sunken(root.locked ? "locked" : "input"), c.error, root.invalid);
        }

        anchors.fill: parent
        radius: Tokens.radius.control
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.over(line, color)
        color: {
            const c = Tokens.color;
            if (root.disabled)
                return K.Look.alpha(c.on_surface, Tokens.opacity.disabled_container);
            const rest = c.surface_container_high;
            // A field that is wrong keeps its own fill: the error's line is what shows.
            const lifted = K.Look.mix(c.surface_container_highest, rest, root.invalid);
            const rise = root.hovering * Tokens.opacity.hover / Tokens.opacity.press;
            return K.Look.alpha(K.Look.mix(rest, lifted, Math.max(root.light, rise)), root.locked ? Tokens.opacity.locked : 1);
        }
    }

    Mark {
        name: root.icon
        color: root.disabled ? root.disabledContent : Tokens.color.on_surface_variant
    }

    Mark {
        x: root.width - width
        name: root.trailing
        color: root.disabled ? root.disabledContent : root.trailingColor
    }

    // A press beside the text puts the caret at the text's nearest place.
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton
        cursorShape: Qt.IBeamCursor
        onPressed: mouse => {
            input.forceActiveFocus(Qt.MouseFocusReason);
            const at = input.positionAt(mapToItem(input, mouse.x, 0).x);
            if (mouse.modifiers & Qt.ShiftModifier)
                input.moveCursorSelection(at);
            else
                input.cursorPosition = at;
        }
        onPositionChanged: mouse => input.moveCursorSelection(input.positionAt(mapToItem(input, mouse.x, 0).x))
        onDoubleClicked: input.selectAll()
    }

    // The room the value has, between the icons: the text is clipped to it.
    Item {
        id: room

        readonly property real drop: K.Advances.drop(root.style, root.dpr)
        // What the field says is its room's: longer than that it scrolls, or ends in an ellipsis,
        // so it is never wider than the room.
        readonly property var probe: root.words === "" ? null : ({
                role: "text",
                content: root.words,
                natural: {
                    width: Math.min(K.Advances.of(root.style, /[^\x00-\x7f]/.test(root.words), root.words), room.width),
                    height: root.style.line
                }
            })

        x: root.inset(root.icon)
        y: Math.floor((root.height - root.style.line) / 2 * root.dpr) / root.dpr
        width: Math.max(0, root.width - x - root.inset(root.trailing))
        height: root.style.line
        clip: true

        Rectangle {
            // Read with the text and its width, which move where a character is.
            function at(position: int): real {
                return input.contentWidth >= 0 && input.displayText !== "" ? input.positionToRectangle(position).x : 0;
            }

            x: input.x + at(input.selectionStart)
            width: at(input.selectionEnd) - at(input.selectionStart)
            height: root.style.line
            radius: Tokens.radius.small
            visible: root.focused && width > 0
            color: K.Look.alpha(Tokens.color.primary, Tokens.opacity.selection)
        }

        TextInput {
            id: input

            readonly property bool shaped: root.shaped(input.displayText)
            // Where the caret's middle may stand, its whole width inside the room.
            readonly property real reach: root.focused ? room.width - caret.width / 2 : Infinity

            // Scrolls left until the caret ends inside the room; the value's start shows otherwise.
            // A binding would loop: reading where the caret is lays the text out, which says the
            // caret moved.
            function scroll(): void {
                input.x = Math.min(0, input.reach - input.cursorRectangle.x);
            }

            onCursorRectangleChanged: input.scroll()
            onReachChanged: input.scroll()
            // Its glyphs sit as a `Text`'s do.
            y: room.drop
            width: Math.max(room.width, input.contentWidth + caret.width)
            height: root.style.line
            focus: true
            readOnly: root.locked || root.disabled
            autoScroll: false
            echoMode: root.secret ? TextInput.Password : TextInput.Normal
            // iced's bullet; Qt's default is the heavier black circle.
            passwordCharacter: "•"
            verticalAlignment: TextInput.AlignVCenter
            color: root.valueColor
            // The field draws its own selection and its own caret.
            selectionColor: "transparent"
            // HAZARD: Qt draws a selected word over the same word unselected. Any colour here sets it
            // twice, so it reads bold; the unselected one already shows through the selection.
            selectedTextColor: "transparent"
            cursorDelegate: Item {}
            font.family: root.style.family
            font.weight: root.style.weight
            font.pixelSize: root.style.size
            font.kerning: input.shaped
            font.preferShaping: input.shaped
            font.hintingPreference: Font.PreferNoHinting
            // Drawn by the font engine as `Text` draws its words, so typed text and its placeholder
            // set in the same glyphs as the labels round the field.
            renderType: TextInput.NativeRendering
            onAccepted: {
                if (!input.readOnly)
                    root.accepted();
            }
            onDisplayTextChanged: {
                // Nothing is typed into a read-only field, so its caret never glows.
                if (root.lit && !root.locked)
                    caret.typed();
            }
            // The `forwardTo` items see a key first, then a `keyPressed` handler, then the text.
            Keys.forwardTo: root.forwardTo
            Keys.onPressed: event => {
                event.accepted = false;
                root.keyPressed(event);
            }
        }

        Text {
            id: hint

            readonly property bool shaped: root.shaped(root.placeholder)

            y: room.drop
            width: room.width
            height: room.height
            visible: root.empty
            text: root.placeholder
            elide: Text.ElideRight
            verticalAlignment: Text.AlignVCenter
            color: root.disabled ? root.disabledContent : K.Look.alpha(Tokens.color.on_surface_variant, Tokens.opacity.placeholder_text)
            font.family: root.style.family
            font.weight: root.style.weight
            font.pixelSize: root.style.size
            font.kerning: hint.shaped
            font.preferShaping: hint.shaped
            font.hintingPreference: Font.PreferNoHinting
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

        cursorShape: Qt.IBeamCursor
    }

    // The caret, over the field and past the text's clip so its glow is never cut: the tone by
    // day, its core at night, and its glass at night with the signs off.
    Rectangle {
        id: caret

        readonly property color tone: K.Look.mix(Tokens.color.primary, Tokens.color.error, root.invalid)
        readonly property color core: K.Look.mix(Tokens.color.primary_core, Tokens.color.error_core, root.invalid)
        readonly property color glass: K.Look.mix(Tokens.color.primary_glass, Tokens.color.error_glass, root.invalid)
        readonly property int bands: Math.ceil(Tokens.caret.near * root.dpr - 1e-3)
        // How much of the glow shows, 0 to 1.
        property real glowing: 0

        // The glow's opacity at the middle of the `i`th device pixel out.
        function glow(i: int): real {
            const d = (i + 0.5) / root.dpr;
            return d >= Tokens.caret.near ? 0 : Tokens.caret.glow * Math.pow(1 - d / Tokens.caret.near, 2);
        }

        // The keyboard comes in: the caret strikes on, its glow with it, then held and faded as
        // after typing.
        function arrive(): void {
            striking.stop();
            fading.stop();
            caret.opacity = 1;
            if (K.Motion.strikes) {
                caret.opacity = Tokens.neon.strike[0];
                striking.start();
            } else if (!K.Motion.reduced) {
                caret.opacity = 0;
                fading.start();
            }
            if (!root.locked)
                caret.light(K.Motion.reduced ? 0 : K.Motion.strikes ? Tokens.duration.medium : Tokens.duration.short);
        }

        function typed(): void {
            caret.light(0);
        }

        // Lights its glow for the caret's hold and `besides` milliseconds more.
        function light(besides: int): void {
            held.duration = Tokens.duration.caret_hold + besides;
            glows.restart();
        }

        x: K.Look.snap(room.x + Math.min(input.cursorRectangle.x, room.width - width / 2) - width / 2, root.dpr)
        y: K.Look.snap((root.height - height) / 2, root.dpr)
        width: K.Look.thin(root.dpr)
        height: Tokens.caret.height
        radius: width / 2
        visible: root.lit && input.selectionStart === input.selectionEnd
        color: Tokens.mode === "light" ? caret.tone : K.Look.mix(caret.glass, caret.core, root.signs)

        Timer {
            id: striking

            property int step: 0

            interval: Tokens.duration.medium / Tokens.neon.strike.length
            repeat: true
            onRunningChanged: {
                if (running)
                    step = 0;
            }
            onTriggered: {
                step += 1;
                if (step < Tokens.neon.strike.length)
                    caret.opacity = Tokens.neon.strike[step];
                else
                    stop();
            }
        }

        NumberAnimation {
            id: fading

            target: caret
            property: "opacity"
            to: 1
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }

        SequentialAnimation {
            id: glows

            NumberAnimation {
                target: caret
                property: "glowing"
                to: 1
                duration: K.Motion.reduced ? Tokens.duration.instant : Tokens.duration.caret_glow
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.standard
            }

            PauseAnimation {
                id: held
            }

            NumberAnimation {
                target: caret
                property: "glowing"
                to: 0
                duration: K.Motion.reduced ? Tokens.duration.instant : Tokens.duration.caret_fade
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Tokens.easing.standard
            }
        }

        Repeater {
            model: caret.visible && caret.glowing > 0 && root.signs > 0 ? caret.bands : 0

            Rectangle {
                required property int index
                // The band's reach outside the caret's edge.
                readonly property real out: (index + 1) / root.dpr

                x: -out
                y: -out
                width: caret.width + out * 2
                height: caret.height + out * 2
                radius: caret.radius + out
                color: "transparent"
                border.width: out
                border.color: K.Look.alpha(caret.tone, (1 - (1 - caret.glow(index)) / (1 - caret.glow(index + 1))) * root.signs * caret.glowing)
            }
        }
    }

    K.FocusRing {
        shown: root.lit
        toward: "error"
        turned: root.invalid
        signs: root.signs
        controlRadius: Tokens.radius.control
    }
}
