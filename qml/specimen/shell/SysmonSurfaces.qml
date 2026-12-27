pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "../sections/samples.js" as Samples

// The "Shell only" page's system monitor, as its mockup pages draw it
// (`design/mockups/src/pages/shell/sysmon.ts` and `sysmon-processes.ts`): at its top and scrolled
// to its processes, each in its readings' states, with its cards shown, a process's details and
// the stops they ask about.
K.Section {
    id: root

    readonly property string firefox: "/usr/lib/firefox/firefox -contentproc -childID 12 -isForBrowser -prefsLen 31000 -prefMapSize 244787"
    // Each sample's settings, at the top of the panel and at its foot.
    readonly property var samples: {
        const top = [{}, {
                tips: ["btop"]
            }, {
                tips: ["about"]
            }, {
                tips: ["btop", "about"]
            }, {
                heat: 0,
                disk: 0
            }, {
                heat: 0,
                disk: 2
            }, {
                heat: 2,
                disk: 0
            }, {
                bare: true
            }, {
                quotasOff: true,
                tips: ["quotas"]
            }, {
                light: true
            }, {
                unavailable: true
            }, {
                short: true
            }, {
                down: 0.3
            }, {
                down: 0.6
            }];
        const foot = [{}, {
                tips: ["btop"]
            }, {
                tips: ["about"]
            }, {
                tips: ["btop", "about"]
            }, {
                picked: 0
            }, {
                picked: 0,
                confirming: "term"
            }, {
                picked: 0,
                confirming: "kill"
            }, {
                picked: 0,
                command: "Hyprland"
            }, {
                picked: 0,
                command: Samples.translated(root.firefox)
            }, {
                order: "memory"
            }, {
                short: true
            }, {
                light: true
            }, {
                noProcesses: true
            }].map(sample => Object.assign({
                down: 1
            }, sample));
        return top.concat(foot);
    }

    title: "System monitor"
    description: "The system monitor's panel at its top: at rest, its cards shown, cool, a disk nearly full, too hot, no GPU or battery, Btrfs quotas off, a light sample, the engine down, a short screen and scrolled. Then at its processes: at rest, its cards shown, a process's details, End and Kill asking, its command short and translated, by memory, a short screen, counting and none."

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: root.samples

            SystemMonitor {
                required property var modelData

                light: modelData.light ?? false
                heat: modelData.heat ?? 0
                disk: modelData.disk ?? 1
                bare: modelData.bare ?? false
                quotasOff: modelData.quotasOff ?? false
                down: modelData.down ?? 0
                picked: modelData.picked ?? -1
                confirming: modelData.confirming ?? ""
                order: modelData.order ?? "cpu"
                tips: modelData.tips ?? []
                unavailable: modelData.unavailable ?? false
                command: modelData.command ?? ""
                noProcesses: modelData.noProcesses ?? false
                short: modelData.short ?? false
            }
        }
    }
}
