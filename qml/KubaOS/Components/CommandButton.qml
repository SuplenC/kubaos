pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Shapes
import KubaOS.Components as K

// The Command menu's button at the bar's start: the クバ mark, `size.bar_mark` in a `size.bar_row`
// square target, drawn as the sign switched off. Only the shell draws a bar, so `kubaos-ui` has
// none.
//
// At rest its tubes are unlit glass with a glint along each; hovered the glass warms over `short`;
// pressed a disc of the state layer comes up behind the mark and the mark dips, over `micro`. While
// the menu is `open`, by a click or by its key, the strokes light in the order a hand writes them,
// each over `short`, `duration.swap_lag` after the one before: the tube in its tone, its core, and
// by night its glow. Closing, they go out together over `short`. It takes no edge light.
K.Pressable {
    id: root

    property bool open: false
    property string tooltip: ""

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property QtObject mark: K.Tokens.neon.mark
    // How far the pointer has warmed it, and how far down a press is, 0 to 1.
    property real hover: root.hovered ? 1 : 0
    property real press: root.down ? 1 : 0
    readonly property var probe: ({
            role: "component",
            name: "CommandButton",
            variant: "",
            fixed: {
                width: true,
                height: true
            }
        })

    implicitWidth: K.Tokens.size.bar_row
    implicitHeight: K.Tokens.size.bar_row
    activeFocusOnTab: false

    Behavior on hover {
        NumberAnimation {
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }

    Behavior on press {
        NumberAnimation {
            duration: K.Tokens.duration.micro
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: K.Tokens.radius.full
        color: K.Look.alpha(K.Tokens.color.on_surface, K.Tokens.opacity.press * root.press)
    }

    Item {
        id: sign

        // How far it is dipped: what a geometry dump lays it out without.
        readonly property real drawnScale: sign.scale

        x: K.Look.centre(root.width - width, root.dpr)
        y: K.Look.centre(root.height - height, root.dpr)
        width: K.Tokens.size.bar_mark
        height: K.Tokens.size.bar_mark
        scale: 1 - (1 - K.Tokens.scale.press_dip) * root.press

        Repeater {
            model: root.mark.strokes

            Stroke {}
        }
    }

    Loader {
        anchors.fill: parent
        active: root.tooltip !== ""

        sourceComponent: K.Hint {
            text: root.tooltip
            shown: root.hovered || root.preview !== ""
        }
    }

    // A line along a stroke, in the mark's units.
    component Line: ShapePath {
        id: line

        required property string path

        fillColor: "transparent"
        capStyle: ShapePath.RoundCap
        joinStyle: ShapePath.RoundJoin

        PathSvg {
            path: line.path
        }
    }

    // One stroke of the mark: its glow, its tube, its core and its glint.
    component Stroke: Item {
        id: stroke

        required property var modelData
        required property int index

        // How far it has lit, 0 to 1.
        property real lit: 0
        readonly property string path: stroke.modelData.path
        readonly property bool cold: stroke.modelData.cold
        readonly property real wide: root.mark.width * (stroke.cold ? root.mark.cold_width : 1)
        readonly property color tone: stroke.cold ? K.Tokens.color.cold : K.Tokens.color.primary
        readonly property color glass: stroke.cold ? K.Look.mix(K.Tokens.color.cold_unlit, K.Tokens.color.cold_glass, root.hover) : K.Look.mix(K.Tokens.color.primary_unlit, K.Tokens.color.primary_glass, root.hover)
        readonly property color core: stroke.cold ? K.Tokens.color.logo_core_cold : K.Tokens.color.logo_core_warm
        readonly property bool open: root.open

        // The glow of a line blurred, as lines over one another, a device pixel of reach each: how
        // much each one adds to the wider ones under it.
        readonly property var glow: {
            const unit = root.mark.units / K.Tokens.size.bar_mark;
            const half = stroke.wide * root.mark.glow / 2;
            // The share of a normal distribution up to `x` deviations.
            const share = x => 1 / (1 + Math.exp(-1.702 * x));
            const at = d => share((d + half) / root.mark.glow_blur) - share((d - half) / root.mark.glow_blur);
            const step = unit / root.dpr;
            const count = Math.ceil((half + 2 * root.mark.glow_blur) / step);
            const bands = [];
            for (let i = count - 1; i >= 0; i--) {
                const own = K.Tokens.focus.near_opacity * at((i + 0.5) * step);
                const wider = i === count - 1 ? 0 : K.Tokens.focus.near_opacity * at((i + 1.5) * step);
                bands.push({
                    across: 2 * (i + 1) * step,
                    opacity: 1 - (1 - own) / (1 - wider)
                });
            }
            return bands;
        }

        // Puts the stroke where the menu has it at once, or lights it in its turn.
        function light(): void {
            lighting.stop();
            going.stop();
            if (stroke.open)
                lighting.start();
            else
                going.start();
        }

        width: root.mark.units
        height: root.mark.units
        transformOrigin: Item.TopLeft
        scale: K.Tokens.size.bar_mark / root.mark.units
        Component.onCompleted: stroke.lit = stroke.open ? 1 : 0
        onOpenChanged: stroke.light()

        SequentialAnimation {
            id: lighting

            PauseAnimation {
                duration: stroke.index * K.Tokens.duration.swap_lag
            }

            NumberAnimation {
                target: stroke
                property: "lit"
                to: 1
                duration: K.Tokens.duration.short
                easing.type: Easing.BezierSpline
                easing.bezierCurve: K.Tokens.easing.standard
            }
        }

        NumberAnimation {
            id: going

            target: stroke
            property: "lit"
            to: 0
            duration: K.Tokens.duration.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: K.Tokens.easing.standard
        }

        Repeater {
            model: stroke.lit > 0 && K.Look.signs > 0 ? stroke.glow : []

            Shape {
                id: band

                required property var modelData

                x: root.mark.margin
                y: root.mark.margin
                preferredRendererType: Shape.CurveRenderer
                opacity: band.modelData.opacity * stroke.lit * K.Look.signs

                Line {
                    path: stroke.path
                    strokeWidth: band.modelData.across
                    strokeColor: stroke.tone
                }
            }
        }

        Shape {
            x: root.mark.margin
            y: root.mark.margin
            preferredRendererType: Shape.CurveRenderer

            Line {
                path: stroke.path
                strokeWidth: stroke.wide
                strokeColor: K.Look.mix(stroke.glass, stroke.tone, stroke.lit)
            }

            Line {
                path: stroke.path
                strokeWidth: stroke.wide * root.mark.core
                strokeColor: K.Look.alpha(stroke.core, stroke.lit)
            }
        }

        Shape {
            x: root.mark.margin - root.mark.glint_left
            y: root.mark.margin - root.mark.glint_up
            preferredRendererType: Shape.CurveRenderer

            Line {
                path: stroke.path
                strokeWidth: stroke.wide * root.mark.glint
                strokeColor: K.Look.alpha(K.Tokens.color.on_surface, K.Tokens.opacity.glass_highlight * (1 - stroke.lit))
            }
        }
    }
}
