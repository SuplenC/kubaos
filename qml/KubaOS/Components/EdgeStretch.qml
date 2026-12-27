import QtQuick
import KubaOS.Components as K

// Where the bar's edge light lies under an `item`, along `host`: the item's width and `size.gap`
// either side, on whole device pixels. On glass with rounded ends (an ancestor that says its
// `curve`) it stops where they begin to curve.
QtObject {
    id: root

    property Item item: null
    property Item host: null

    readonly property real dpr: root.host?.Window.window ? root.host.Window.window.devicePixelRatio : 1
    readonly property real gap: K.Look.snap(K.Tokens.size.gap, root.dpr)
    readonly property var ends: root.measure()
    // The item's own edges within the glass, which the light reaches `gap` past.
    readonly property real start: root.ends[0]
    readonly property real end: root.ends[1]

    // Where `item` starts along the host, added up its parents rather than mapped, so a binding on
    // it follows the item as the bar's layout moves it.
    function leftOf(item: Item): real {
        let x = 0;
        for (let at = item; at && at !== root.host; at = at.parent)
            x += at.x;
        return x;
    }

    function measure(): var {
        if (!root.item)
            return [0, 0];
        const start = root.leftOf(root.item);
        const end = start + root.item.width;
        for (let at = root.item.parent; at && at !== root.host; at = at.parent) {
            if (typeof at.curve !== "number")
                continue;
            const left = root.leftOf(at);
            return [Math.max(start, left + at.curve + root.gap), Math.min(end, left + at.width - at.curve - root.gap)];
        }
        return [start, end];
    }
}
