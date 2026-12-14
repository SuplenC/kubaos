import QtQuick
import KubaOS.Components as K

// Items of the bar that belong together, `space.s8` apart, and gone while none of them shows. A
// positioner, not `K.Row`: an item's width glides as its content changes, and a positioner follows
// it each frame without running script.
Row {
    id: root

    readonly property var items: Array.from(root.children).filter(child => child.wanted !== undefined)
    readonly property var showing: root.items.filter(item => item.shows)
    readonly property bool holds: root.showing.length > 0
    // Whether it starts and ends in a lone symbol, whose own room counts toward the gap to a hairline.
    readonly property bool startsLone: root.holds && root.showing[0].lone
    readonly property bool endsLone: root.holds && root.showing[root.showing.length - 1].lone
    readonly property Item pointed: root.items.find(item => item.pointed)?.pointed ?? null

    spacing: K.Tokens.space.s8
    visible: root.holds
}
