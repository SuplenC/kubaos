import QtQuick
import KubaOS.Components as K

// One of the power menu's five tiles: its symbol over its name, `space.s4` apart and `space.s16`
// above and below, `size.power_tile` wide on `surface_container_high` at the control radius. The
// tile the keyboard or the pointer is on is lit (`focused`, which the menu owns): its tube burns in
// the accent and its symbol turns to it over `short`. Under the pointer and pressed it takes the
// state layer.
//
// A held tile (`held`) acts only once it has been held for `duration.hold`, with the pointer or a
// key the menu holds it by (`keyDown`): it runs white-hot, and the accent's tint fills it from its
// start as the hold goes on; let go early, the tint drains over `short`. Its tooltip names it and
// its letter, and the words after them.
K.Pressable {
    id: root

    property string icon
    property string name
    property string key
    property string tip
    // What the tooltip adds after the name and its letter.
    property string tipBody: ""
    property bool held: false
    // Where its tooltip sits across it: "start" or, near the card's end, "end".
    property string tipHeld: "start"
    property bool tipShown: false
    // It takes no hold while the card asks first or an action is under way, and looks as it did.
    property bool still: false
    // How far the tint has filled it, 0 to 1.
    property real hold: 0

    readonly property bool lit: root.focused && root.enabled
    // Held to its end and not let go since: it takes no second hold until the key or the button
    // comes up, whatever the card does meanwhile.
    property bool spent: false
    // Telling the card its hold reached the end: it stays held through that, whatever the card
    // does in answer, so the card hears the end before any letting go.
    property bool ending: false
    readonly property bool down: root.keyDown || root.pointerDown
    readonly property bool holding: root.held && root.enabled && (root.ending || !root.still && !root.spent && (root.keyDown || (root.pointerDown && root.pointerOver)))

    // Held to the end.
    signal committed

    function fill(): void {
        filling.stop();
        filling.to = 1;
        filling.duration = K.Tokens.duration.hold * (1 - root.hold);
        filling.easing.bezierCurve = K.Tokens.easing.linear;
        filling.start();
    }

    function drain(): void {
        filling.stop();
        filling.to = 0;
        filling.duration = K.Tokens.duration.short;
        filling.easing.bezierCurve = K.Tokens.easing.standard;
        filling.start();
    }

    implicitWidth: K.Tokens.size.power_tile
    implicitHeight: content.implicitHeight
    instant: !root.held
    activeFocusOnTab: false
    Accessible.name: root.name
    Accessible.role: Accessible.Button

    onDownChanged: {
        if (!root.down)
            root.spent = false;
    }
    onHoldingChanged: {
        if (root.holding)
            root.fill();
        else if (root.hold > 0)
            root.drain();
    }

    NumberAnimation {
        id: filling

        target: root
        property: "hold"
        easing.type: Easing.BezierSpline
        onFinished: {
            if (!root.holding || root.hold < 1)
                return;
            root.hold = 0;
            root.ending = true;
            root.committed();
            // Still down, it waits for the release; let go meanwhile, it is free.
            root.spent = root.down;
            root.ending = false;
        }
    }

    K.ControlFace {
        id: face

        readonly property color base: K.Tokens.color.surface_container_high

        control: root
        radius: K.Tokens.radius.control
        fill: ({
                rest: face.base,
                lit: face.base,
                litOff: face.base,
                pressed: face.base
            })
        layerOver: 1
        lit: root.lit
    }

    // The tint, filling from the start: the tile's corners with a straight edge.
    Item {
        width: root.width * root.hold
        height: root.height
        clip: true
        visible: root.hold > 0

        Rectangle {
            width: root.width
            height: root.height
            radius: K.Tokens.radius.control
            color: K.Look.alpha(K.Tokens.color.primary, K.Tokens.opacity.tint)
        }
    }

    K.Stack {
        id: content

        width: root.width
        centred: true
        gap: K.Tokens.space.s4
        topPadding: K.Tokens.space.s16
        bottomPadding: K.Tokens.space.s16

        K.Icon {
            name: root.icon
            size: K.Tokens.icon.s24
            color: K.Look.mix(K.Tokens.color.on_surface_variant, K.Tokens.color.primary, face.light)
        }

        K.Text {
            text: root.name
            style: K.Tokens.type.button
            color: K.Tokens.color.on_surface
            maximumLines: 1
        }
    }

    K.FocusRing {
        shown: root.lit
        hot: true
        pressed: root.down
        controlRadius: K.Tokens.radius.control
    }

    K.Tooltip {
        title: root.tip
        combination: root.key
        body: root.tipBody
        held: root.tipHeld
        shown: root.tipShown
    }
}
