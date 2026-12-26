import QtQuick
import QtQuick.Effects
import KubaOS.Components as K

// A list whose rows scroll inside its well: `kubaos-ui`'s `list::scrolling_list`. The well of a
// `List`, a content box, as tall as its parent makes it, holding a `ListRows` (or a `LiveList`), which lays out
// and scrolls the rows a well alone can't, and whatever else the well holds beside it (a toolbar,
// a form in the list's place). The focus tube lights the well's edge while `focused`.
//
// What it holds fills the well across its rows' room, 12 in at the sides, and down its whole
// height: rows scroll right to the well's edge and are cut by its own rounded shape, not by a
// rectangle 12 in. The 12 above the first row and below the last is the view's scroll padding
// (`inset`, a ListView's `topMargin` and `bottomMargin`), so at rest they sit where `List` puts
// them.
//
// Its thumb runs in the well's padding at the right, clear of the rows and of the corners, while
// the rows are taller than the well.
//
// Flush (`flush`), it has no well, as a flush `List` has none: no fill, no edge and no padding,
// its rows straight on the surface under it from edge to edge, for a surface that holds the list
// alone (a sheet of counters). The thumb still runs `space.s4` in from its end, over the rows.
// Its rows scroll on `space.s8` past the last one, its own room (`roomBelow`, the view's
// `bottomMargin`): the reach of a lit control's near glow, so a focused button on the last row
// keeps its glow whole at the end, where the list has no edge to cut it at.
Item {
    id: root

    default property alias view: holder.data
    // Whether the list has the keyboard.
    property bool focused: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    // Its thumb shown as under the pointer, a sample's.
    property bool thumbLit: false
    // No well: the rows straight on the surface under it.
    property bool flush: false
    // The well's padding: the view's sides, and its scroll padding above and below. A flush list
    // has none.
    readonly property int inset: root.flush ? 0 : K.Tokens.space.s12
    // How far a flush list's rows scroll past the last one.
    readonly property int roomBelow: K.Tokens.space.s8
    // The box what it holds lies in: a view that moves here from a `List` once its rows outgrow
    // the room names it as its parent.
    readonly property alias content: holder

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool fillWidth: true
    // What scrolls in the well, whose place the thumb shows: none while it holds something else.
    readonly property Flickable scrolled: Array.from(holder.children).find(item => item instanceof Flickable && item.visible) ?? null
    // How much there is to scroll, its scroll padding included, and how far down it is.
    readonly property real total: root.scrolled ? root.scrolled.contentHeight + root.scrolled.topMargin + root.scrolled.bottomMargin : 0
    readonly property real at: root.scrolled ? root.scrolled.contentY - root.scrolled.originY + root.scrolled.topMargin : 0
    readonly property var probe: ({
            role: "component",
            name: "ScrollingList",
            variant: root.flush ? "Flush" : "",
            fixed: {
                width: false,
                height: false
            }
        })

    Binding {
        when: root.flush && root.scrolled !== null
        target: root.scrolled
        property: "bottomMargin"
        value: root.roomBelow
        restoreMode: Binding.RestoreBindingOrValue
    }

    Rectangle {
        anchors.fill: parent
        visible: !root.flush
        radius: K.Tokens.radius.content
        color: K.Look.alpha(K.Tokens.color.surface_container_low, K.Tokens.opacity.well)
    }

    Rectangle {
        id: shape

        anchors.fill: parent
        radius: K.Tokens.radius.content
        visible: false
        layer.enabled: true
    }

    // The rows drawn through the well's shape. A layer, not a hidden source, so they still take
    // the pointer.
    Item {
        readonly property var probe: root.scrolled ? ({
                role: "scroll"
            }) : null

        anchors.fill: parent
        layer.enabled: true
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: shape
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }

        Item {
            id: holder

            // What the geometry check reads: rows laid out one under another, in the well's
            // padding, as far up as they are scrolled. A live list's rows carry their own gaps,
            // so they are no layout.
            readonly property var probe: (root.scrolled?.spacing ?? 0) > 0 ? ({
                    role: "layout",
                    axis: "y",
                    gap: root.scrolled.spacing,
                    align: "start"
                }) : null
            readonly property rect readBox: Qt.rect(-root.inset, (root.scrolled?.y ?? 0) - root.at, root.width, root.total)

            x: root.inset
            width: parent.width - root.inset * 2
            height: parent.height
        }
    }

    K.Thumb {
        x: root.width - K.Tokens.space.s4 - width
        start: (root.scrolled?.y ?? 0) + K.Tokens.space.s8
        track: root.scrolled ? root.scrolled.height - K.Tokens.space.s8 * 2 : 0
        share: root.scrolled ? root.scrolled.height / root.total : 1
        travel: root.scrolled ? root.total - root.scrolled.height : 0
        least: K.Tokens.space.s24
        at: root.at
        lit: root.thumbLit
        onMoved: at => root.scrolled.contentY = at + root.scrolled.originY - root.scrolled.topMargin
    }

    // The hairline over the rows, so a row scrolled to the edge never covers it.
    Rectangle {
        anchors.fill: parent
        visible: !root.flush
        radius: K.Tokens.radius.content
        color: "transparent"
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.alpha(K.Tokens.color.outline_variant, K.Tokens.opacity.outline_soft)
    }

    K.FocusRing {
        shown: root.focused
        signs: root.signs
        // A flush list's edge is its rows', at their corners, as a flush `List`'s is.
        controlRadius: root.flush ? K.Look.nested(K.Tokens.radius.content, K.Tokens.space.s8) : K.Tokens.radius.content
    }
}
