import QtQuick
import KubaOS.Components as K

// A card's header: `kubaos-ui`'s `card::card_header`. Its symbol, when it has one, before its title
// on the first line, and a line under them from the card's padding. Both wrap.
K.Stack {
    id: root

    property string icon
    property string title
    property string subtitle

    fill: true
    gap: Tokens.space.s4
    // A title alone is its one line, so the stack reports nothing of its own.
    probe: root.subtitle === "" ? null : ({
            role: "layout",
            axis: "y",
            gap: root.gap,
            align: "start"
        })

    K.Row {
        fill: true
        gap: Tokens.space.s8

        K.Icon {
            visible: root.icon !== ""
            name: root.icon
            size: Tokens.type.subheading.icon
        }

        K.Text {
            text: root.title
            style: Tokens.type.subheading
        }
    }

    K.Text {
        visible: root.subtitle !== ""
        text: root.subtitle
        style: Tokens.type.small
        color: Tokens.color.on_surface_variant
    }
}
