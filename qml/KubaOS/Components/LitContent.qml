import QtQuick
import KubaOS.Components as K

// The glow round a control's lit content, under its parent (a label or a symbol drawn in the
// control's tone, or a label on its fill): `kubaos-ui`'s `focus::lit_content`. `copy` draws the
// content once more; its copies, in the tone, are moved out from it a device pixel further each
// band, in the four sides' and four corners' directions, so that beside a straight stroke three of
// each band cover a pixel (`focus::content_rings`), and laid over one another they give the glow.
// Only with the signs on; it fades in and out with the line, over `short` on `standard`.
Item {
    id: root

    // Whether the control is lit.
    property bool shown: false
    // Whether it follows the light of a lit surface it lies on (`light`, 0 to 1), striking on with
    // it, rather than fading on its own: a picked lg choice card's symbol, title and mark.
    property bool follows: false
    property real light: 0
    // Whether its copies stay made while it is out for a moment: a picked lg card's, whose light
    // steps through nothing as it strikes. A copy whose parent is hidden is never kept.
    property bool kept: false
    // The tone the glow lights in, as `FocusRing`'s.
    property string tone: "accent"
    // `content` for content drawn in its tone with nothing under it, `label` for a label on a fill,
    // `near` for words lit as the neon is, glowing as far as a control's near glow, `control` for a
    // sign lit on its own (a reached step's bead), a control's whole glow, near and far.
    property string which: "content"
    // How brightly the signs burn, 0 to 1.
    property real signs: K.Look.signs
    // The content drawn again: an item with a `color` the copy sets.
    property Component copy
    // A picture of the content, not more of it: the geometry check leaves it out, as it leaves out
    // what floats over the window.
    readonly property bool overlay: true

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The tone's own colour, as `FocusRing`'s tube.
    readonly property color colour: {
        const c = Tokens.color;
        switch (root.tone) {
        case "cold":
            return c.cold;
        case "error":
            return c.error;
        case "success":
            return c.success;
        case "warning":
            return c.warning;
        case "sharing":
            return c.sharing;
        case "burn_error":
            return c.burn_error;
        case "burn_success":
            return c.burn_success;
        case "burn_warning":
            return c.burn_warning;
        default:
            return c.primary;
        }
    }
    readonly property real reach: root.which === "label" ? Tokens.focus.label_near : root.which === "near" ? Tokens.focus.near : root.which === "control" ? Tokens.focus.far : Tokens.focus.content_near
    readonly property real strength: root.which === "label" ? Tokens.focus.label_glow : root.which === "near" ? Tokens.focus.near_opacity : Tokens.focus.content_glow
    readonly property int bands: Math.ceil(root.reach * root.dpr - 1e-3)
    // The sides' and corners' directions, as how far across and down for each device pixel out.
    readonly property var directions: [[1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1], [0, -1], [1, -1]].map(([across, down]) => ({
                across,
                down
            }))

    // The glow at the middle of the `i`th device pixel out: a control's, the near and the far laid
    // over each other.
    function at(i: int): real {
        const d = (i + 0.5) / root.dpr;
        const fade = (reach, strength) => d >= reach ? 0 : strength * Math.pow(1 - d / reach, 2);
        if (i >= root.bands)
            return 0;
        if (root.which === "control")
            return 1 - (1 - fade(Tokens.focus.near, Tokens.focus.near_opacity)) * (1 - fade(Tokens.focus.far, Tokens.focus.far_opacity));
        return fade(root.reach, root.strength);
    }

    // The `i`th band's opacity: what takes the glow from the next pixel out's to its own, shared by
    // the three copies that cover a pixel beside a straight stroke.
    function band(i: int): real {
        return 1 - Math.pow((1 - root.at(i)) / Math.max(1e-6, 1 - root.at(i + 1)), 1 / 3);
    }

    anchors.fill: parent
    z: -1
    opacity: root.follows ? root.light : root.shown ? 1 : 0
    visible: root.opacity > 0 && root.signs > 0

    Behavior on opacity {
        enabled: !root.follows

        NumberAnimation {
            duration: Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Tokens.easing.standard
        }
    }

    Repeater {
        model: root.signs > 0 && (root.visible || root.kept && root.parent.visible) ? root.bands * root.directions.length : 0

        Loader {
            required property int index
            readonly property int ring: Math.floor(index / root.directions.length)
            readonly property var direction: root.directions[index % root.directions.length]
            // How far out the band is, a device pixel further than the last.
            readonly property real out: (ring + 1) / root.dpr

            x: direction.across * out
            y: direction.down * out
            opacity: root.band(ring) * root.signs
            sourceComponent: root.copy
            onLoaded: item.color = Qt.binding(() => root.colour)
        }
    }
}
