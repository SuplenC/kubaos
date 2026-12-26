import QtQuick

// One screen's desktop, with no frame round it: the bar along its top and the cards (`Sheet`)
// floating over it, in the layers that let them read as separate pieces of glass. From the back:
// the cards' glass, the bar over it, so the bar's shadow falls on a card and never a card's on the
// bar, the edge lights on the bar, then what the cards hold.
//
// It is as large as the screen, and its coordinates are the screen's: every `Sheet` given it as
// its `desk` stands in them.
Item {
    id: root

    // The bar's lower edge, which the cards hang `size.gap` under.
    property real barFoot: Tokens.size.bar
    // How far the bar has slid up off the screen's top, with the lights on it; the cards stay.
    property real barLift: 0
    property alias bar: barLayer.data
    default property alias cards: cardLayer.data

    // The layers a `Sheet` puts its glass and its light in.
    readonly property alias glass: glassLayer
    readonly property alias lights: lightLayer

    Item {
        id: glassLayer

        anchors.fill: parent
    }

    Item {
        id: barLayer

        width: root.width
        height: root.height
        y: -root.barLift
    }

    Item {
        id: lightLayer

        width: root.width
        height: root.height
        y: -root.barLift
    }

    Item {
        id: cardLayer

        anchors.fill: parent
    }
}
