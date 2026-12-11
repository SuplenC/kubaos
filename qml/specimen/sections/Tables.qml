import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Tables" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/tables.rs` draws with `kubaos-ui`, box for box.
// The Table mockup page's samples, with its words.
K.Section {
    id: section

    // A panel's body: its width less its padding.
    readonly property real across: K.Tokens.size.panel - 2 * K.Tokens.space.s16
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The inside of the mockups' window, down to a whole device pixel.
    readonly property real roomy: Math.floor(1070.4 * section.dpr) / section.dpr
    readonly property string longName: "firefox -contentproc -isForBrowser -prefsLen 31744"
    readonly property var processes: [["firefox", "12.4%", "2104 MB"], ["Hyprland", "3.1%", "310 MB"], ["quickshell", "1.8%", "182 MB"], ["kitty", "0.6%", "96 MB"], ["pipewire", "0.4%", "24 MB"], ["systemd", "0.0%", "12 MB"]]
    // The busiest process's readings at their widest.
    readonly property var widest: ["stress-ng", "100.0%", "1023 MB"]
    // One row in each of its states: resting, hovered, pressed, lit, lit and pressed, and lit with
    // the signs off.
    readonly property var states: [
        {},
        {
            preview: "hovered"
        },
        {
            preview: "pressed"
        },
        {
            lit: 0
        },
        {
            lit: 0,
            keyDown: true
        },
        {
            lit: 0,
            signs: 0
        }
    ]
    readonly property var samples: {
        const all = section.processes;
        const named = name => [[name, "0.6%", "96 MB"], all[0]];
        const drawn = [
            {
                rows: all
            },
            {
                rows: all,
                lit: 3
            },
            {
                rows: named(section.longName)
            },
            {
                rows: named(Samples.translated(section.longName))
            },
            {
                rows: named(all[3][0])
            },
            {
                rows: [section.widest, all[3]]
            },
            {
                rows: all.slice(0, 3),
                lit: 0
            }
        ];
        for (const process of [all[0], all[1]])
            drawn.push(...section.states.map(state => Object.assign({
                    rows: [process]
                }, state)));
        return drawn.concat([
            {
                rows: all.slice(0, 3),
                across: K.Tokens.size.panel / 2
            },
            {
                rows: all,
                across: K.Tokens.size.column
            },
            {
                rows: all.slice(0, 3),
                across: section.roomy
            }
        ]);
    }

    title: "Tables"
    description: "Readings in columns, a line of text with 4 above and below a row: numbers line up at their column's right edge. The keyboard on one; names long and translated; the widest readings; then a row resting, hovered, pressed, lit, lit and pressed, and lit with the signs off, unpicked and picked."

    // A name between two readings' widths, the readings a share each.
    component Processes: K.Table {
        columns: [
            {
                title: "Name",
                weight: 2
            },
            {
                title: "CPU",
                weight: 1,
                numeric: true
            },
            {
                title: "Memory",
                weight: 1,
                numeric: true
            }
        ]
        activeFocusOnTab: false
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: section.samples

            Room {
                id: room

                required property var modelData

                across: modelData.across ?? section.across

                Processes {
                    rows: room.modelData.rows.map(cells => ({
                                cells: cells,
                                selected: cells[0] === section.processes[1][0],
                                preview: room.modelData.preview ?? ""
                            }))
                    focused: room.modelData.lit !== undefined
                    currentIndex: room.modelData.lit ?? -1
                    keyDown: room.modelData.keyDown ?? false
                    signs: room.modelData.signs ?? K.Look.signs
                }
            }
        }
    }
}
