import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import qs.settings
import "panel.js" as Panel

// The system monitor's panel, a card under its pill from the bar to the screen's foot, a
// twin of the notifications panel and the control center, laid out on `PanelPage`: the title, a
// line saying how the machine is doing from its worst reading, and btop. Under it, one column: each
// reading in a card of its own (`Readings`), then the busiest processes, which take the room left;
// on a short screen the whole body scrolls. Uptime and the kernel sit behind the info button in the
// bottom right corner. While it is open the engine samples every second, and as it opens the engine
// sends its last detailed sample, so it opens on its last readings. Every line is in place from the
// first frame: one still on its way is a placeholder, and nothing moves as the readings arrive.
K.Sheet {
    id: root

    // The sample shown. It holds still while the panel leaves, so nothing changes shape as it goes:
    // the engine's lighter samples resume the moment it closes.
    property var s: null
    // Whether readings fade in over their placeholders: once the content shows whole. While it is
    // still coming in with the panel, or from a twin's place, the engine's last detailed sample
    // takes their place at once.
    readonly property bool fades: root.contentOpacity >= 1 && root.presence >= 1

    // The colour of a reading's colour step (Sysmon.level).
    function tint(level: int, fine: color): color {
        return level === 2 ? K.Tokens.color.error : level === 1 ? K.Tokens.color.warning : fine;
    }

    contentWidth: page.implicitWidth
    // It reaches the screen's foot whatever it holds (`least`), so its height is the room alone,
    // never the rows', which are counted from it.
    contentHeight: root.room
    onOpened: {
        page.contentY = 0;
        processes.clear();
        if (Sysmon.pendingPid > 0)
            processes.show(Sysmon.pendingPid);
        Sysmon.pendingPid = 0;
    }

    Binding {
        target: root
        property: "s"
        value: Sysmon.sample
        when: root.shown
        restoreMode: Binding.RestoreNone
    }

    Connections {
        target: Sysmon

        function onProcessRequested(pid: int): void {
            if (root.shown) {
                processes.show(pid);
                Sysmon.pendingPid = 0;
            }
        }
    }

    K.PanelPage {
        id: page

        anchors.fill: parent
        title: "System"
        // How the machine is doing, from its worst reading, in that reading's colour.
        subtitle: Panel.mood(Sysmon.worstLevel)
        subtitleColor: root.tint(Sysmon.worstLevel, K.Tokens.color.on_surface_variant)
        tallest: root.room
        least: root.room
        // The button and its card side by side, the card floating from the button's end.
        actions: Item {
            implicitWidth: btop.implicitWidth
            implicitHeight: btop.implicitHeight

            K.IconButton {
                id: btop

                icon: "terminal"
                label: "Open btop"
                kind: "Text"
                size: "Sm"
                explained: true
                onActivated: {
                    Panels.close();
                    Quickshell.execDetached(["ghostty", "--class=dot.float", "-e", "btop"]);
                }
            }

            // Below the button: the header leaves no room above it.
            K.Tooltip {
                title: "Open btop"
                body: "Every process and sensor, in a terminal."
                held: "end"
                within: page
                shown: btop.pointerOver || btop.focused
            }
        }

        K.Stack {
            id: body

            width: parent.width
            fill: true
            gap: K.Tokens.space.s16
            // Room to scroll the last row clear of the info button.
            bottomPadding: K.Tokens.size.control_sm + K.Tokens.space.s16

            K.Text {
                visible: !Sysmon.available
                text: "kubaos-sysmon isn't running: the monitor needs it"
                style: K.Tokens.type.small
                color: K.Tokens.color.error
            }

            K.Text {
                visible: Sysmon.problem !== ""
                text: `${UserLayer.shown("sysmon", "sysmon.toml")}: ${Sysmon.problem}`
                style: K.Tokens.type.small
                color: K.Tokens.color.error
            }

            Readings {
                sample: root.s
                fades: root.fades
                within: page
            }

            Processes {
                id: processes

                sample: root.s
                fades: root.fades
                // The rows take what is left of the room the body shows, above its foot.
                tallest: page.height - page.bands - processes.y - body.bottomPadding
            }
        }
    }

    // Uptime, the kernel and the load, behind a button floating in the bottom right corner of the
    // page, over the body, its card above it.
    Item {
        parent: page
        z: 2
        x: page.width - K.Tokens.space.s16 - width
        y: page.height - K.Tokens.space.s16 - height
        width: about.implicitWidth
        height: about.implicitHeight

        K.IconButton {
            id: about

            icon: "info"
            label: "Uptime and kernel"
            kind: "Tonal"
            size: "Sm"
            explained: true
            activeFocusOnTab: false
        }

        K.Tooltip {
            title: root.s ? `Up ${Sysmon.duration(root.s.uptime)}` : "Uptime"
            body: root.s ? `Linux ${root.s.kernel}` : "Waiting for the monitor's first reading."
            held: "end"
            within: page
            shown: about.pointerOver

            // What waits for the CPU, over 1, 5 and 15 minutes.
            Line {
                visible: root.s?.cpu?.load != null
                text: root.s?.cpu?.load ? `Load ${root.s.cpu.load.map(l => l.toFixed(2)).join("  ")}` : ""
            }
        }
    }
}
