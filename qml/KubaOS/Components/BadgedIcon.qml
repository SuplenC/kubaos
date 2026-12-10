import QtQuick
import KubaOS.Components as K

// `kubaos-ui`'s `badge::badged_icon`: a symbol, the bar's 16 or a row's 20 or 24, with a badge
// centred on its top right corner: a count, or a dot when `count` is 0, in the error colour, the
// accent (`accent`) or a fixed `meaning`. While it shows, the box takes the half of the badge past
// the symbol on both sides, so the badge keeps the row's gap from the symbol beside it and the
// symbol stays centred in a pill of its own.
Item {
    id: root

    property alias name: glyph.name
    property alias color: glyph.color
    property alias size: glyph.size
    property bool badged: false
    property alias count: badge.count
    property alias accent: badge.accent
    property alias meaning: badge.meaning

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "BadgedIcon",
            variant: (root.badged ? (badge.dot ? "dot " : "count ") : "") + root.size,
            fixed: {
                width: false,
                height: true
            }
        })

    // The room the badge takes past the symbol, on each side.
    readonly property real overhang: root.badged ? K.Look.snapUp(badge.width / 2, root.dpr) : 0

    implicitWidth: glyph.width + root.overhang * 2
    implicitHeight: glyph.height

    K.Icon {
        id: glyph

        x: root.overhang
        size: K.Tokens.icon.s16
        color: K.Tokens.color.on_surface_variant
    }

    K.Badge {
        id: badge

        x: K.Look.snap(glyph.x + glyph.width - width / 2, root.dpr)
        y: K.Look.snap(-height / 2, root.dpr)
        visible: root.badged
    }
}
