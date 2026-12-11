import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Meters and sparklines" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/meters.rs` draws with `kubaos-ui`, box for box.
// The Meter and Sparkline mockup pages' samples, with their words.
K.Section {
    id: section

    // A panel's body: its width less its padding.
    readonly property real across: K.Tokens.size.panel - 2 * K.Tokens.space.s16
    readonly property string longDisk: "Samsung 990 Pro 2 TB, mounted at /run/media/kuba/projects"
    readonly property string longProcessor: "AMD Ryzen 7 PRO 7840U with Radeon 780M Graphics, all 16 threads"
    readonly property var meters: {
        const c = K.Tokens.color;
        const memory = (reading, share, cache, tint, ink) => ({
                    name: "Memory",
                    reading: reading,
                    ink: ink,
                    parts: [...section.part(share, tint), ...section.part(cache, c.tertiary)]
                });
        const drive = name => ({
                    name: name,
                    reading: "72%",
                    parts: section.part(0.72, c.primary)
                });
        const system = {
            name: "System",
            reading: "38%",
            parts: section.part(0.38, c.primary)
        };
        return [memory("42%", 0.42, 0.18, c.primary), memory("84%", 0.84, 0.1, c.warning, c.warning), memory("93%", 0.93, 0.05, c.error, c.error), memory("80%", 0.8, 0.4, c.primary), memory("0%", 0, 0, c.primary), system, drive(section.longDisk), drive(Samples.translated(section.longDisk))];
    }
    readonly property var sparklines: {
        const c = K.Tokens.color;
        const busy = section.minute(section.busy);
        const processor = (name, reading, points) => ({
                    name: name,
                    reading: reading,
                    points: points
                });
        return [processor("CPU", "31%", busy), processor(section.longProcessor, "31%", busy), processor(Samples.translated(section.longProcessor), "31%", busy),
            {
                name: "Network",
                reading: "7.4 MB/s",
                points: section.minute(section.download),
                second: section.minute(section.upload),
                max: 0
            },
            {
                name: "Temperature",
                reading: "84 °C",
                ink: c.warning,
                points: section.minute(section.hot),
                color: c.warning
            },
            {
                name: "CPU",
                reading: "94 °C",
                ink: c.error,
                points: section.minute(second => 52 + section.busy(second) * 0.6),
                color: c.error
            }, processor("CPU", "31%", busy.slice(-13)), processor("CPU", "–", busy.slice(-1))];
    }

    function part(share: real, tint: color): var {
        return [
            {
                value: share,
                color: tint
            }
        ];
    }

    // A minute of a reading, a sample a second to an hour in, whose value at a second is
    // `shape`'s.
    function minute(shape: var): var {
        return Array.from({
            length: 61
        }, (_, i) => [(3540 + i) * 1000, shape(3540 + i)]);
    }

    // A processor working, with a burst.
    function busy(second: real): real {
        const at = second % 60;
        const burst = at > 38 && at < 46 ? 30 : 0;
        return 24 + 14 * Math.sin(second / 6) + 9 * Math.sin(second * 1.3) + burst;
    }

    // A network's download and upload.
    function download(second: real): real {
        return Math.max(0, 6 + 5 * Math.sin(second / 4) + 3 * Math.sin(second * 2.1));
    }

    function upload(second: real): real {
        return Math.max(0, 1.2 + Math.sin(second / 3));
    }

    // A processor's heat near its limit.
    function hot(second: real): real {
        return 82 + 4 * Math.sin(second / 5) + 2 * Math.sin(second * 1.7);
    }

    title: "Meters and sparklines"
    description: "Readings at a glance: a reading in parts on a progress bar's track, fine, close to its limit and past it; a microphone's level as it comes, with its peak; the last minute of one as a line, placed by time; and both in the bar's pill."

    // One under its name and its reading, as a system monitor's card has it.
    component Named: Room {
        id: named

        property string name
        property string reading
        property color ink: K.Tokens.color.on_surface
        default property alias drawn: slot.data

        across: K.Tokens.size.panel - 4 * K.Tokens.space.s16

        K.Stack {
            fill: true
            gap: K.Tokens.space.s8

            K.Row {
                gap: K.Tokens.space.s12
                align: "centre"

                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s4

                    K.Text {
                        text: named.name
                        style: K.Tokens.type.label
                        maximumLines: 1
                    }
                }

                K.Text {
                    text: named.reading
                    style: K.Tokens.type.mono
                    color: named.ink
                }
            }

            K.Slot {
                id: slot

                fill: true
            }
        }
    }

    component InPill: K.Row {
        property alias icon: symbol.name
        property alias ink: symbol.color

        gap: K.Tokens.space.s4
        align: "centre"

        K.Icon {
            id: symbol

            size: K.Tokens.icon.s16
            color: K.Tokens.color.on_surface_variant
        }
    }

    component Live: K.Meter {
        live: true
    }

    K.Stack {
        gap: K.Tokens.space.s32

        K.Flow {
            gap: K.Tokens.space.s24

            Repeater {
                model: section.meters

                Named {
                    id: metered

                    required property var modelData

                    name: modelData.name
                    reading: modelData.reading
                    ink: modelData.ink ?? K.Tokens.color.on_surface

                    K.Meter {
                        parts: metered.modelData.parts
                    }
                }
            }

            Repeater {
                model: [[0.46, 0.68], [0.04, 0.12], [0.9, 1]]

                Room {
                    id: heard

                    required property var modelData

                    across: section.across

                    Live {
                        level: heard.modelData[0]
                        heldPeak: heard.modelData[1]
                    }
                }
            }

            Room {
                across: section.across

                Live {
                    muted: true
                }
            }

            Room {
                across: section.across

                Live {
                    enabled: false
                }
            }

            Room {
                across: section.across

                K.Stack {
                    gap: K.Tokens.space.s8

                    K.Slider {
                        icon: "mic"
                        value: 0.8
                        size: "Compact"
                        toggledIcon: "mic_off"
                        toggledWords: "Muted"
                        toggleLabel: "Mute"
                        toggledLabel: "Unmute"
                    }

                    Live {
                        level: 0.46
                        heldPeak: 0.68
                    }
                }
            }
        }

        K.Flow {
            gap: K.Tokens.space.s24

            Repeater {
                model: section.sparklines

                Named {
                    id: graphed

                    required property var modelData

                    name: modelData.name
                    reading: modelData.reading
                    ink: modelData.ink ?? K.Tokens.color.on_surface

                    K.Sparkline {
                        points: graphed.modelData.points
                        second: graphed.modelData.second ?? []
                        max: graphed.modelData.max ?? 100
                        color: graphed.modelData.color ?? K.Tokens.color.primary
                    }
                }
            }
        }

        K.Flow {
            gap: K.Tokens.space.s24

            InPill {
                icon: "memory"

                K.Meter {
                    compact: true
                    parts: section.part(0.23, K.Tokens.color.primary)
                }
            }

            InPill {
                icon: "memory_alt"
                ink: K.Tokens.color.warning

                K.Meter {
                    compact: true
                    parts: section.part(0.84, K.Tokens.color.warning)
                }
            }

            InPill {
                icon: "thermostat"
                ink: K.Tokens.color.error

                K.Meter {
                    compact: true
                    parts: section.part(0.96, K.Tokens.color.error)
                }
            }

            InPill {
                icon: "memory"

                K.Sparkline {
                    inline: true
                    points: section.minute(section.busy)
                }
            }

            InPill {
                icon: "thermostat"
                ink: K.Tokens.color.warning

                K.Sparkline {
                    inline: true
                    points: section.minute(section.hot)
                    color: K.Tokens.color.warning
                }
            }
        }

        K.Row {
            gap: K.Tokens.space.s24
            align: "centre"

            Repeater {
                model: ["42%", "17%"]

                K.Figure {
                    required property string modelData

                    text: modelData
                    style: K.Tokens.type.mono
                    color: K.Tokens.color.on_surface
                }
            }

            K.Button {
                text: "Open another tab"
                kind: "Tonal"
                size: "Sm"
                icon: "add"
            }
        }
    }
}
