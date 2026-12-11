import QtQuick
import KubaOS.Components as K

// One row of a `Table`: `kubaos-ui`'s `table::table_row`. A line of body text with 4 above and
// below, its `cells` in the table's `columns`: words on one line, ending in an ellipsis where
// they don't fit; numbers at their column's right edge in `mono_large`, so their digits line up.
// The whole row is one control on the shared state model: the pointer over it lays the state layer
// across every cell, the picked row takes the secondary container, and the row the keyboard is on
// lights its tube, hot while a key holds it down unless it is picked.
K.Pressable {
    id: root

    // `[{ title, weight, numeric }]`, the table's.
    property var columns: []
    property list<string> cells
    property bool selected: false
    // How brightly the signs burn, 0 to 1: the scene's, unless a sample shows another.
    property real signs: K.Look.signs

    readonly property bool fillWidth: true
    readonly property bool lit: root.focused && root.enabled
    readonly property color main: root.selected ? Tokens.color.on_secondary_container : Tokens.color.on_surface
    readonly property color muted: root.selected ? K.Look.alpha(Tokens.color.on_secondary_container, Tokens.opacity.subdued_text) : Tokens.color.on_surface_variant
    readonly property var probe: ({
            role: "component",
            name: "TableRow",
            variant: "",
            fixed: {
                width: false,
                height: true
            }
        })

    implicitHeight: Tokens.size.row_compact
    activeFocusOnTab: false
    Accessible.role: Accessible.Row
    Accessible.name: root.cells.join(", ")
    Accessible.selected: root.selected

    K.ControlFace {
        control: root
        radius: Tokens.radius.row
        lit: root.lit
        signs: root.signs
        fill: root.selected ? ({
                rest: Tokens.color.secondary_container,
                lit: Tokens.color.secondary_container,
                litOff: Tokens.color.secondary_container,
                pressed: Tokens.color.secondary_container_pressed
            }) : null
    }

    K.TableCells {
        x: Tokens.space.s12
        y: Tokens.space.s4
        width: root.width - Tokens.space.s12 * 2
        columns: root.columns
        words: root.cells
        main: root.main
        muted: root.muted
    }

    K.FocusRing {
        shown: root.lit
        hot: !root.selected
        pressed: root.keyDown
        signs: root.signs
        controlRadius: Tokens.radius.row
    }
}
