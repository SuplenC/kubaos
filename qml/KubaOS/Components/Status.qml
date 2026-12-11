import QtQuick
import KubaOS.Components as K

// A status message's box and its rail, which `Banner` and `ErrorBlock` are drawn in: `kubaos-ui`'s
// `component::status`. The box lies flat in the page: a fill, the sunken soft hairline and the
// content radius. Its tone is a rail of neon down its start side, from the top padding to the
// bottom one with round ends: the tone's core with a lit control's near and far glow round it at night while
// the signs are on, its glass while they are off, and the tone with no glow by day.
Item {
    id: root

    // What the rail is lit in, by its colour's name: `primary`, `warning`, `error` or `cold`.
    property string tone: "primary"
    // `Regular`, a page's; `Small`, outside a card; or `Line`, inside one: no fill, no hairline and
    // nothing inside.
    property string size: "Regular"
    // The box's fill, by its role's name.
    property string fill: "surface_container"
    // Its fill, when it isn't a role's own.
    property color fillColour: Tokens.color[root.fill]
    default property alias content: slot.data

    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real signs: K.Look.signs
    readonly property var measures: {
        const s = Tokens.space;
        switch (root.size) {
        case "Small":
            return {
                inset: s.s12,
                lane: s.s8,
                past: s.s8
            };
        case "Line":
            return {
                inset: 0,
                lane: 0,
                past: s.s8
            };
        default:
            return {
                inset: s.s16,
                lane: s.s12,
                past: s.s12
            };
        }
    }
    // The rail's thickness: a banner's fills its lane, a smaller one's is the tabs'.
    readonly property real thickness: {
        const rails = root.size === "Regular" ? Tokens.banner : Tokens.tabs;
        return K.Look.stroke(Tokens.mode === "light" ? rails.rail_day : rails.rail, root.dpr);
    }

    implicitHeight: slot.implicitHeight

    function relayout(): void {
        slot.relayout();
    }

    Rectangle {
        anchors.fill: parent
        visible: root.size !== "Line"
        radius: Tokens.radius.content
        color: root.fillColour
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.over(K.Look.sunken("soft"), color)
    }

    Item {
        id: rail

        x: root.measures.lane + K.Look.snap((Tokens.space.s4 - root.thickness) / 2, root.dpr)
        y: root.measures.inset
        width: root.thickness
        height: root.height - 2 * root.measures.inset

        Repeater {
            model: root.signs > 0 ? K.Look.lineRings(K.Look.controlBlurs, root.dpr) : 0

            Rectangle {
                required property int index
                readonly property real out: (index + 1) / root.dpr

                // Shorter past the ends than past the sides: the glow is half as bright there.
                anchors.centerIn: parent
                width: rail.width + 2 * out
                height: rail.height + 2 * (out - Tokens.focus.near)
                visible: height > 0
                radius: width / 2
                color: "transparent"
                border.width: K.Look.hairline(root.dpr)
                border.color: K.Look.alpha(Tokens.color[root.tone], K.Look.lineRing(index, rail.width, K.Look.controlBlurs, root.dpr) * root.signs)
            }
        }

        Rectangle {
            anchors.fill: parent
            radius: width / 2
            color: K.Look.mix(Tokens.color[`${root.tone}_glass`], Tokens.color[`${root.tone}_core`], root.signs)
        }
    }

    K.Slot {
        id: slot

        width: root.width
        fill: true
        topPadding: root.measures.inset
        bottomPadding: root.measures.inset
        rightPadding: root.measures.inset
        leftPadding: root.measures.lane + Tokens.space.s4 + root.measures.past
    }
}
