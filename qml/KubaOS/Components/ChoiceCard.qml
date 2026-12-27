import QtQuick
import KubaOS.Components as K

// One of a set to pick from, saying what the choice means: `kubaos-ui`'s `card::choice_card`.
// Picked as radios (`picks: "one"`, one of the set) or as checkboxes (`"many"`, any of it), its
// mark at the end of its title's first line is a radio's disc or a checkbox's box, lit and pressed
// with the card. Picked or pressed, its title and symbol are the accent's words (`primary_lit`),
// fading over `short`, with the label glow round them at night while the signs are on; its tube is
// cold, since the accent already means picked. It lies flat as a card does, one container role
// above what it sits on with the sunken soft hairline, the state layer over its fill under the
// pointer. Disabled, it keeps its resting surface and its words, symbols and mark go grey, an lg
// card's tile symbol and foot too.
//
// An lg card is a page's whole question: its symbol on an lg icon tile with the mark at the line's
// end, its title in `heading` over its line in `body`, and what picking it brings at its foot
// (`foot`, `{glyph, label}` a line). Picked, it is lit as the neon is: the tube in `primary` inside
// its edge, glowing near and far at night while the signs are on, its tile tinted and glowing far,
// its symbol, its title and its box glowing near, its foot's symbols lit and its fill touched with
// the accent, each as far as its light; it strikes on through `neon.strike`
// over `strike` (over `short` without the flicker, at once with reduce motion) and goes out over
// `short`.
//
// In a `ChoiceGroup` the cards of a row are one height, an lg card's foot at its bottom.
K.Pressable {
    id: root

    signal picked

    property string title
    property string subtitle: ""
    property string glyph: ""
    // `one`, as radios, or `many`, as checkboxes.
    property string picks: "one"
    property bool checked: false
    // `Md`, its symbol before its title, or `Lg`, its symbol on a tile above it.
    property string size: "Md"
    property var foot: []
    // Whether it shows its disc or box: an lg card may go without, its light saying it is picked.
    property bool mark: true
    // The colour role of the surface it sits on, a window's unless it says otherwise.
    property string on: "surface"
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property bool fillWidth: true
    readonly property bool fillHeight: true
    readonly property bool lg: root.size === "Lg"
    readonly property bool lit: root.focused && root.enabled
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool day: Tokens.mode === "light"
    // How far it is picked, over `short`, and pressed, over `micro`.
    property real pickedness: root.checked ? 1 : 0
    // Whether it has been made: one made picked is lit from its first frame, never striking.
    property bool ready: false
    property real pressing: root.down ? 1 : 0
    // How brightly an lg card's light burns as it strikes on: 0 dark, 1 lit.
    property real burn: 1
    readonly property real lightness: root.lg && root.enabled ? root.pickedness * root.burn : 0
    readonly property real glow: root.day ? 0 : root.lightness * root.signs
    readonly property color grey: K.Look.alpha(Tokens.color.on_surface, Tokens.opacity.disabled_content)
    readonly property color titleInk: root.enabled ? K.Look.mix(Tokens.color.on_surface, Tokens.color.primary_lit, Math.max(root.pickedness, root.pressing)) : root.grey
    readonly property color lineInk: root.enabled ? Tokens.color.on_surface_variant : root.grey
    readonly property color fill: Tokens.color[K.Look.above(root.on)]
    readonly property var probe: ({
            role: "component",
            name: "ChoiceCard",
            variant: root.lg ? "Lg" : "",
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    // The glow outside an lg card's edge at the middle of the `i`th device pixel out: near and far,
    // each at the near glow's opacity, so the light reads round the whole card.
    function shine(i: int): real {
        const d = (i + 0.5) / root.dpr;
        const fade = reach => d >= reach ? 0 : Tokens.focus.near_opacity * Math.pow(1 - d / reach, 2);
        return 1 - (1 - fade(Tokens.focus.near)) * (1 - fade(Tokens.focus.far));
    }

    // The `i`th ring's opacity: what takes the glow from the next pixel out's to its own.
    function ring(i: int, at: var): real {
        return 1 - (1 - at(i)) / Math.max(1e-6, 1 - at(i + 1));
    }

    function relayout(): void {
        held.width = root.width - Tokens.space.s16 * 2;
        held.room = held.width;
        held.relayout();
    }

    readonly property bool footed: root.lg && root.foot.length > 0

    // Without the room above an lg card's foot, which only a taller row gives it.
    implicitHeight: K.Look.snapUp(root.footed ? held.rest : held.implicitHeight, root.dpr) + Tokens.space.s16 * 2
    activeFocusOnTab: root.enabled
    Accessible.role: root.picks === "one" ? Accessible.RadioButton : Accessible.CheckBox
    Accessible.name: root.title
    Accessible.checked: root.checked
    onActivated: root.picked()
    onWidthChanged: root.relayout()
    onCheckedChanged: {
        if (!root.ready || !root.checked || !root.lg)
            return;
        striking.stop();
        burning.stop();
        if (K.Motion.strikes) {
            root.burn = Tokens.neon.strike[0];
            striking.start();
        } else if (!K.Motion.reduced) {
            root.burn = 0;
            burning.start();
        } else {
            root.burn = 1;
        }
    }

    Component.onCompleted: root.ready = true

    Behavior on pickedness {
        enabled: root.ready

        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    Behavior on pressing {
        NumberAnimation {
            duration: Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    Timer {
        id: striking

        property int step: 0

        interval: Tokens.duration.strike / Tokens.neon.strike.length
        repeat: true
        onRunningChanged: {
            if (running)
                step = 0;
        }
        onTriggered: {
            step += 1;
            if (step < Tokens.neon.strike.length) {
                root.burn = Tokens.neon.strike[step];
            } else {
                root.burn = 1;
                stop();
            }
        }
    }

    NumberAnimation {
        id: burning

        target: root
        property: "burn"
        to: 1
        duration: Tokens.duration.short
    }

    // An lg card's light outside its edge, at night.
    Item {
        id: halo

        readonly property int bands: Math.ceil(Tokens.focus.far * root.dpr - 1e-3)

        anchors.fill: parent
        visible: root.glow > 0

        Repeater {
            model: halo.visible ? halo.bands : 0

            Rectangle {
                required property int index
                readonly property real out: (index + 1) / root.dpr

                x: -out
                y: -out
                width: halo.width + out * 2
                height: halo.height + out * 2
                radius: K.Look.outset(Tokens.radius.content, out)
                color: "transparent"
                border.width: out
                border.color: K.Look.alpha(Tokens.color.primary, root.ring(index, root.shine) * root.glow)
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.content
        color: K.Look.mix(root.fill, Tokens.color.primary, Tokens.opacity.hover * root.lightness)
    }

    K.ControlFace {
        control: root
        radius: Tokens.radius.content
        lit: root.lit
        signs: root.signs
    }

    // Over the state layer, so the edge stands as it does at rest.
    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius.content
        color: "transparent"
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.sunken("soft")
    }

    // An lg tile's far glow, under it.
    Item {
        id: tileHalo

        readonly property int bands: Math.ceil(Tokens.focus.far * root.dpr - 1e-3)

        x: Tokens.space.s16
        y: Tokens.space.s16
        width: Tokens.size.control_lg
        height: Tokens.size.control_lg
        visible: root.lg && root.glow > 0

        Repeater {
            model: tileHalo.visible ? tileHalo.bands : 0

            Rectangle {
                required property int index
                readonly property real out: (index + 1) / root.dpr

                x: -out
                y: -out
                width: tileHalo.width + out * 2
                height: tileHalo.height + out * 2
                radius: K.Look.outset(Tokens.radius.control, out)
                color: "transparent"
                border.width: out
                border.color: K.Look.alpha(Tokens.color.primary, root.ring(index, i => {
                    const d = (i + 0.5) / root.dpr;
                    return d >= Tokens.focus.far ? 0 : Tokens.focus.near_opacity * Math.pow(1 - d / Tokens.focus.far, 2);
                }) * root.glow)
            }
        }
    }

    K.Stack {
        id: held

        x: Tokens.space.s16
        y: Tokens.space.s16
        fill: true
        gap: Tokens.space.s16

        // A md card's header: its symbol, its title and its mark, over its line.
        K.Stack {
            visible: !root.lg
            fill: true
            gap: Tokens.space.s4
            probe: root.subtitle === "" ? null : ({
                    role: "layout",
                    axis: "y",
                    gap: Tokens.space.s4,
                    align: "start"
                })

            K.Row {
                fill: true
                gap: Tokens.space.s8

                K.Icon {
                    id: symbol

                    visible: root.glyph !== ""
                    name: root.glyph
                    size: Tokens.type.subheading.icon
                    color: root.titleInk

                    K.LitContent {
                        shown: root.checked && root.enabled
                        which: "label"
                        signs: root.signs
                        copy: K.Icon {
                            name: root.glyph
                            size: Tokens.type.subheading.icon
                        }
                    }
                }

                Words {
                    style: Tokens.type.subheading
                    which: "label"
                }

                Mark {
                    visible: root.mark
                }
            }

            K.Text {
                readonly property bool fillWidth: true

                visible: root.subtitle !== ""
                text: root.subtitle
                style: Tokens.type.small
                color: root.lineInk
            }
        }

        // An lg card's tile with its mark at the line's end.
        K.Row {
            visible: root.lg
            fill: true

            K.IconTile {
                size: "Lg"
                icon: root.glyph === "" ? "check" : root.glyph
                lit: root.lightness
                disabled: !root.enabled
                kept: root.lg && root.checked && root.enabled
                signs: root.signs
            }

            K.Fill {
                visible: root.mark
            }

            Mark {
                visible: root.mark
            }
        }

        // An lg card's title over its line.
        K.Stack {
            visible: root.lg
            fill: true
            gap: Tokens.space.s4

            Words {
                style: Tokens.type.heading
                which: "near"
            }

            K.Text {
                readonly property bool fillWidth: true

                visible: root.subtitle !== ""
                text: root.subtitle
                style: Tokens.type.body
                color: root.lineInk
            }
        }

        // The room between an lg card's words and its foot, which a taller row of the set gives.
        Item {
            readonly property bool fillWidth: true
            readonly property var probe: ({
                    role: "spacer",
                    fill: true
                })

            visible: root.footed
            implicitHeight: Math.max(0, root.height - Tokens.space.s16 * 2 - K.Look.snapUp(held.rest, root.dpr))
        }

        // What picking an lg card brings, a line each.
        K.Stack {
            visible: root.footed
            fill: true
            gap: Tokens.space.s8

            Repeater {
                model: root.lg ? root.foot : []

                K.Row {
                    required property var modelData

                    gap: Tokens.space.s8
                    align: "centre"

                    K.Icon {
                        name: modelData.glyph
                        size: Tokens.type.small.icon
                        color: root.enabled ? K.Look.mix(Tokens.color.on_surface_variant, Tokens.color.primary, root.lightness) : root.grey
                    }

                    K.Text {
                        text: modelData.label
                        style: Tokens.type.small
                        color: root.lineInk
                    }
                }
            }
        }

        // How tall it is without the room above the foot: what it holds and the gaps round the
        // room.
        readonly property real rest: {
            let total = 0;
            let shown = 0;
            for (const kid of held.children) {
                if (!kid.visible || kid.probe?.role === "spacer")
                    continue;
                total += kid.implicitHeight;
                shown += 1;
            }
            return total + Tokens.space.s16 * shown;
        }
    }

    // An lg card's tube, inside its edge, as far as it is lit, under the
    // keyboard's cold ring, which is drawn last.
    Rectangle {
        anchors.fill: parent
        visible: root.lightness > 0
        radius: Tokens.radius.content
        color: "transparent"
        border.width: K.Look.stroke(Tokens.focus.tube, root.dpr)
        border.color: K.Look.alpha(Tokens.color.primary, root.lightness)
    }

    K.FocusRing {
        shown: root.lit
        hot: true
        pressed: root.keyDown
        signs: root.signs
        tone: "cold"
        controlRadius: Tokens.radius.content
    }

    // The title, wrapped, in the picked words, with its glow round it.
    component Words: K.Text {
        id: words

        property string which

        readonly property bool fillWidth: true

        text: root.title
        color: root.titleInk

        K.LitContent {
            shown: root.checked && root.enabled
            follows: root.lg
            light: root.lightness
            kept: root.lg && root.checked && root.enabled
            which: words.which
            signs: root.signs
            copy: K.Text {
                text: root.title
                style: words.style
                room: words.width
                width: words.width
            }
        }
    }

    // The mark's slot: the title's first line, the disc or box centred on it on a whole device
    // pixel, `size.check` wide.
    component Mark: Item {
        implicitWidth: Tokens.size.check
        implicitHeight: Tokens.type.subheading.line

        K.CheckShape {
            id: shape

            y: Math.floor((Tokens.type.subheading.line - Tokens.size.check) / 2 * root.dpr) / root.dpr
            control: root
            picked: root.checked
            ringed: false
            radius: root.picks === "one" ? Tokens.radius.full : Tokens.radius.small
            signs: root.signs

            Rectangle {
                visible: root.picks === "one"
                x: K.Look.snap((Tokens.size.check - Tokens.size.radio_dot) / 2, root.dpr)
                y: K.Look.snap((Tokens.size.check - Tokens.size.radio_dot) / 2, root.dpr)
                width: Tokens.size.radio_dot
                height: Tokens.size.radio_dot
                radius: Tokens.radius.full
                opacity: shape.shown
                color: shape.mark
            }

            K.Icon {
                visible: root.picks === "many"
                x: K.Look.snap((Tokens.size.check - Tokens.icon.s16) / 2, root.dpr)
                y: K.Look.snap((Tokens.size.check - Tokens.icon.s16) / 2, root.dpr)
                opacity: shape.shown
                name: "check"
                size: Tokens.icon.s16
                color: shape.mark
            }

            // An lg card's box glows near as far as the card is lit.
            K.LitContent {
                follows: true
                light: root.lightness
                kept: root.lg && root.checked && root.enabled
                which: "near"
                signs: root.signs
                copy: Rectangle {
                    width: Tokens.size.check
                    height: Tokens.size.check
                    radius: shape.radius
                }
            }
        }
    }
}
