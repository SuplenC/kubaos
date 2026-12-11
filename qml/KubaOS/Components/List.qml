pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// Rows in a well: `kubaos-ui`'s `list::list`. A content box (16) with 8 inside and rows 4 apart, so
// the rows take 16 - 8 = 8, the row radius: concentric with the well. The focus tube lights
// the well's edge while the list has the keyboard; the rows show where it is themselves.
//
// A flush list (`flush`) has no well: its rows lie straight on the surface under it, with no
// fill, edge or padding of its own, where the surface is the list's only content (a Sheet of
// counters). The focus tube still lights its edge, at its rows' corner, as its edge is theirs: the
// tube and a lit or hovered row at it are one shape.
//
// A list may flow (`flow`): `model`'s rows, each a `delegate`, fill as many columns as its width
// holds, each two thirds of a text column wide at least, 16 apart: a list of things to tick.
Item {
    id: root

    default property alias rows: stack.data
    // Whether the list has the keyboard.
    property bool focused: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs
    property alias room: well.room
    // Its rows straight on the surface: no fill, edge or padding.
    property bool flush: false

    // Its rows in as many columns as fit: `delegate`s of `model`, in place of its children.
    property bool flow: false
    property var model: []
    property Component delegate

    // How many columns a flowing list's rows are in.
    readonly property int columns: {
        if (!root.flow)
            return 1;
        const least = Tokens.size.column * 2 / 3;
        const gap = Tokens.space.s16;
        return Math.max(1, Math.floor((root.width - well.leftPadding - well.rightPadding + gap) / (least + gap)));
    }
    // A flowing list's lines of rows, where it has more columns than one.
    readonly property var lines: root.columns === 1 ? [] : Array.from({
        length: Math.ceil(root.model.length / root.columns)
    }, (_, line) => root.model.slice(line * root.columns, (line + 1) * root.columns))
    readonly property bool fillWidth: true
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property var probe: ({
            role: "component",
            name: "List",
            variant: root.flush ? "Flush" : "",
            fixed: {
                width: false,
                height: false
            }
        })

    function relayout(): void {
        well.relayout();
    }

    implicitHeight: well.implicitHeight

    Rectangle {
        anchors.fill: parent
        visible: !root.flush
        radius: Tokens.radius.content
        color: K.Look.alpha(Tokens.color.surface_container_low, Tokens.opacity.well)
        border.width: K.Look.hairline(root.dpr)
        border.color: K.Look.over(K.Look.sunken("soft"), color)
    }

    K.Slot {
        id: well

        width: root.width
        fill: true
        leftPadding: root.flush ? 0 : Tokens.space.s8
        rightPadding: root.flush ? 0 : Tokens.space.s8
        topPadding: root.flush ? 0 : Tokens.space.s8
        bottomPadding: root.flush ? 0 : Tokens.space.s8

        K.Stack {
            id: stack

            fill: true
            gap: Tokens.space.s4

            Repeater {
                model: root.flow && root.columns === 1 ? root.model : []
                delegate: root.delegate
            }

            Repeater {
                model: root.lines

                K.Grid {
                    id: line

                    required property var modelData

                    columns: root.columns
                    gap: Tokens.space.s16

                    Repeater {
                        model: line.modelData
                        delegate: root.delegate
                    }
                }
            }
        }
    }

    K.FocusRing {
        shown: root.focused
        signs: root.signs
        controlRadius: root.flush ? K.Look.nested(Tokens.radius.content, Tokens.space.s8) : Tokens.radius.content
    }
}
