import QtQuick
import KubaOS.Components as K

// A progress bar with a caption over its end (how long is left): `kubaos-ui`'s
// `progress::captioned`. The caption's line is `space.s8` above the bar and as wide as it, and
// keeps a line's height with nothing on it, so the bar never moves as the caption comes and goes.
K.Stack {
    id: root

    // How far the work is, 0 to 1.
    property alias value: bar.value
    // Drawn where the clock puts it: `ProgressBar.timed`.
    property alias timed: bar.timed
    // What the caption says, after a symbol if it has one.
    property string caption
    property string icon: ""

    fill: true
    gap: Tokens.space.s8

    K.Layout {
        id: line

        function arrange(kids: list<Item>): void {
            let height = Tokens.type.small.line;
            for (const kid of kids) {
                line.fit(kid, line.width, NaN);
                kid.height = K.Look.snapUp(kid.implicitHeight, line.dpr);
                kid.x = line.width - kid.width;
                kid.y = 0;
                height = Math.max(height, kid.height);
            }
            line.implicitHeight = height;
        }

        fill: true

        K.Row {
            id: words

            visible: root.caption !== ""
            gap: Tokens.space.s8
            align: "centre"

            K.Icon {
                visible: root.icon !== ""
                name: root.icon
                size: Tokens.type.small.icon
                color: Tokens.color.on_surface_variant
            }

            K.Text {
                text: root.caption
                style: Tokens.type.small
                color: Tokens.color.on_surface_variant
                horizontalAlignment: Text.AlignRight
            }
        }
    }

    K.ProgressBar {
        id: bar
    }
}
