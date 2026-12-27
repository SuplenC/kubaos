pragma Singleton
import QtQuick
import Quickshell
import KubaOS.Components as K

// Stand-in for Stills: the set taken of a desktop holding the Lock page's two windows, Files and
// Terminal, tiled side by side `size.gap` from the bar's band, from the screen's edges and from
// each other, each its share of the row in whole pixels and the last taking what is left. A shot
// holds a window's capture back by its address (`late`), or lays out windows of its own
// (`windows`, the power menu's three); a test reads who holds the set and how often it was taken.
// The set of the whole desk holds nothing: an Overview shot gives its own desk, its windows drawn
// as their surface.
QtObject {
    id: root

    readonly property ShellScreen screen: ShellScreen {}
    // The addresses of the windows whose capture never lands.
    property var late: []
    readonly property real gap: K.Tokens.size.gap
    readonly property real top: K.Tokens.size.bar + root.gap
    readonly property real row: root.screen.width - 2 * root.gap
    readonly property real share: Math.floor((root.row - root.gap) / 2)
    property var windows: [
        {
            address: "0xf11e5",
            pid: 4101,
            title: "Files",
            line: "~/Projects/kubaos",
            x: root.gap,
            width: root.share
        },
        {
            address: "0x7e2a1",
            pid: 4102,
            title: "Terminal",
            line: "cargo build --release",
            x: root.gap * 2 + root.share,
            width: root.row - root.share - root.gap
        }
    ]
    readonly property var taken: root.windows.map(window => ({
                toplevel: {
                    title: window.title,
                    line: window.line,
                    late: root.late.includes(window.address)
                },
                address: window.address,
                pid: window.pid,
                x: window.x,
                y: window.y ?? root.top,
                width: window.width,
                height: window.height ?? root.screen.height - root.top - root.gap
            }))

    // Who holds the set, as `take` and `forget` name them, and how often it was taken.
    property var holders: []
    property int takes: 0

    function take(who: string): void {
        console.log(`stills: take for ${who}`);
        root.takes += 1;
        if (!root.holders.includes(who))
            root.holders = root.holders.concat([who]);
    }

    function forget(who: string): void {
        console.log(`stills: forget for ${who}`);
        root.holders = root.holders.filter(each => each !== who);
    }

    function on(screen: var): var {
        return root.taken;
    }

    readonly property var everywhere: []

    function takeEverywhere(): void {
    }

    function forgetEverywhere(): void {
    }

    function toplevelOf(address: string): var {
        return null;
    }
}
