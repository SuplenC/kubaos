import QtQuick
import KubaOS.Components as K

// One thing in a flat `Pill`'s row in a capsule of its own: a timer ended or an alarm ringing, on
// `primary` in `on_primary` until it is answered, so it is found at a glance while the pill's other
// things lie flat beside it. `size.bar_capsule` tall at the full radius, `space.s8` at each end,
// taking `pill`'s state layer; its content takes `ink`.
Item {
    id: root

    default property alias content: row.data
    // The pill it lies in.
    required property K.Pill pill
    readonly property color ink: K.Tokens.color.on_primary

    implicitWidth: row.implicitWidth
    implicitHeight: row.implicitHeight

    CapsuleFace {
        width: root.width
        control: root.pill.pointer
        fill: K.Tokens.color.primary
    }

    K.Row {
        id: row

        leftPadding: K.Tokens.space.s8
        rightPadding: K.Tokens.space.s8
        fixedHeight: K.Tokens.size.bar_capsule
        gap: K.Tokens.space.s4
        align: "centre"
    }
}
