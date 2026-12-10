pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Sliders" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/sliders.rs` draws with `kubaos-ui`, box for box. The
// Slider page's samples (`design/mockups/src/pages/molecules/slider.ts`), with their words.
K.Section {
    id: section

    readonly property var names: ["Super Saver", "Power Saver", "Balanced", "Performance", "Max Performance"]
    readonly property var power: ["bedtime", "eco", "balance", "bolt", "rocket_launch"]
    // Volume at 62%, whose icon mutes it; and muted.
    readonly property var volume: ({
            icon: "volume_up",
            value: 0.62,
            toggledIcon: "volume_off",
            toggledWords: "Muted",
            toggleLabel: "Mute",
            toggledLabel: "Unmute"
        })
    readonly property var muted: Object.assign({}, section.volume, {
        toggled: true
    })
    // Volume boosted up to 150%, on its sticky 100%.
    readonly property var boosted: ({
            icon: "volume_up",
            value: 2 / 3,
            sticky: 2 / 3,
            number: "100%",
            widest: "150%"
        })
    readonly property var centred: section.balance(0.5, "Centre")
    readonly property var leftward: section.balance(0.35, "Left 30%")

    // Brightness on Auto at 55%, saying `words`.
    function auto(words: string): var {
        return {
            icon: "brightness_medium",
            value: 0.55,
            toggled: true,
            toggledIcon: "motion_photos_auto",
            toggledWords: words,
            toggleLabel: "Auto brightness",
            toggledLabel: "Manual brightness"
        };
    }

    // The power stops, on the `index`th.
    function profiles(index: int): var {
        return {
            icon: "balance",
            stops: 5,
            index: index,
            names: section.names,
            icons: section.power
        };
    }

    // The power stops with one icon, the last called `words`.
    function stop(words: string): var {
        return {
            icon: "balance",
            stops: 5,
            index: 4,
            names: section.names.slice(0, 4).concat([words])
        };
    }

    // Balance at `value`, saying `words`.
    function balance(value: real, words: string): var {
        return {
            icon: "arrow_range",
            value: value,
            knob: true,
            sticky: 0.5,
            number: words
        };
    }

    // Volume at `value`, its waves by its level.
    function level(value: real): var {
        return Object.assign({}, section.volume, {
            value: value,
            icons: ["volume_mute", "volume_down", "volume_up"]
        });
    }

    // Brightness in `count` stops, on the `index`th.
    function scale(count: int, index: int): var {
        return {
            icon: "brightness_medium",
            stops: count,
            index: index
        };
    }

    function compact(sample: var): var {
        return Object.assign({}, sample, {
            size: "Compact"
        });
    }

    // A slider drawn as `sample` says.
    component Sample: K.Slider {
        id: drawn

        required property var sample

        size: drawn.sample.size ?? "Regular"
        icon: drawn.sample.icon
        icons: drawn.sample.icons ?? []
        value: drawn.sample.value ?? 0
        stops: drawn.sample.stops ?? 0
        index: drawn.sample.index ?? 0
        names: drawn.sample.names ?? []
        number: drawn.sample.number ?? ""
        widest: drawn.sample.widest ?? "100%"
        sticky: drawn.sample.sticky ?? -1
        knob: drawn.sample.knob ?? false
        toggled: drawn.sample.toggled ?? false
        toggledIcon: drawn.sample.toggledIcon ?? ""
        toggledWords: drawn.sample.toggledWords ?? ""
        toggleLabel: drawn.sample.toggleLabel ?? ""
        toggledLabel: drawn.sample.toggledLabel ?? ""
    }

    // `sample` in the `state`th of the table's states.
    component InState: Sample {
        id: posed

        required property int state

        focused: posed.state === 1 || posed.state === 2
        signs: posed.state === 2 ? 0 : K.Look.signs
        preview: posed.state === 3 ? "pressed" : ""
        enabled: posed.state !== 4
    }

    // `sample` with its icon's button in the `state`th of the table's states.
    component IconInState: Sample {
        id: posed

        required property int state

        iconFocused: posed.state === 1 || posed.state === 2
        signs: posed.state === 2 ? 0 : K.Look.signs
        iconPreview: posed.state === 3 ? "pressed" : ""
        enabled: posed.state !== 4
    }

    // `sample` under its `name`.
    component Labelled: K.Stack {
        property alias name: label.text

        gap: K.Tokens.space.s8

        K.Text {
            id: label

            style: K.Tokens.type.label
            color: K.Tokens.color.on_surface_variant
        }
    }

    // What it holds in the room the page's sliders fill.
    component Room: Item {
        id: room

        default property alias content: stack.data
        property alias gap: stack.gap
        property int roomWidth: K.Tokens.size.menu

        function relayout(): void {
            stack.relayout();
        }

        implicitWidth: room.roomWidth
        implicitHeight: stack.implicitHeight

        K.Stack {
            id: stack

            width: room.roomWidth
            height: implicitHeight
            fill: true
            gap: K.Tokens.space.s8
        }
    }

    // `samples` under their `name`, each in the page's room.
    component Shelf: Labelled {
        id: shelf

        property var samples: []

        K.Flow {
            gap: K.Tokens.space.s16

            Repeater {
                model: shelf.samples

                Room {
                    id: place

                    required property var modelData

                    Sample {
                        sample: place.modelData
                    }
                }
            }
        }
    }

    title: "Sliders"
    description: "A value or one of a few stops as a pill whose fill is the value: volume, muted, brightness on Auto, the power stops, a sticky point and a knob, regular above compact, each resting, focused, focused with the signs off, pressed and disabled; its icon's button; a symbol by stop and by level; words long and translated."

    K.Stack {
        gap: K.Tokens.space.s32

        K.Stack {
            gap: K.Tokens.space.s16

            Repeater {
                model: [
                    {
                        name: "Volume, 62%",
                        sample: section.volume
                    },
                    {
                        name: "Volume toggled (Muted)",
                        sample: section.muted
                    },
                    {
                        name: "Brightness toggled (Auto)",
                        sample: section.auto("Auto · 55%")
                    },
                    {
                        name: "Five stops",
                        sample: section.profiles(2)
                    },
                    {
                        name: "Sticky at 100% of 150%",
                        sample: section.boosted
                    },
                    {
                        name: "Knob at the centre",
                        sample: section.centred
                    },
                    {
                        name: "Knob, left 30%",
                        sample: section.leftward
                    }
                ]

                Labelled {
                    id: line

                    required property var modelData

                    name: line.modelData.name

                    K.Flow {
                        gap: K.Tokens.space.s16

                        Repeater {
                            model: 5

                            Room {
                                id: cell

                                required property int index

                                InState {
                                    state: cell.index
                                    sample: line.modelData.sample
                                }

                                InState {
                                    state: cell.index
                                    sample: section.compact(line.modelData.sample)
                                }
                            }
                        }
                    }
                }
            }
        }

        // Under each, the room its hint floats in.
        K.Stack {
            gap: K.Tokens.space.s16

            Repeater {
                model: [
                    {
                        name: "Volume, its icon",
                        sample: section.volume
                    },
                    {
                        name: "Muted, its icon",
                        sample: section.muted
                    },
                    {
                        name: "Five stops, its icon",
                        sample: section.profiles(2)
                    }
                ]

                Labelled {
                    id: iconLine

                    required property var modelData

                    name: iconLine.modelData.name

                    K.Flow {
                        gap: K.Tokens.space.s16

                        Repeater {
                            model: 5

                            Room {
                                id: iconCell

                                required property int index

                                gap: K.Tokens.space.s40

                                IconInState {
                                    state: iconCell.index
                                    sample: iconLine.modelData.sample
                                }

                                IconInState {
                                    state: iconCell.index
                                    sample: section.compact(iconLine.modelData.sample)
                                }

                                K.Gap {
                                    space: K.Tokens.space.s4
                                }
                            }
                        }
                    }
                }
            }
        }

        Shelf {
            name: "A symbol per stop"
            samples: [0, 2, 4].map(section.profiles)
        }

        Shelf {
            name: "A symbol by level"
            samples: [0.12, 0.5, 0.88].map(section.level)
        }

        Shelf {
            name: "Knob"
            samples: [section.centred, section.leftward, section.balance(0.575, "Right 15%"), section.balance(0, "Left 100%"), section.balance(1, "Right 100%")]
        }

        Shelf {
            name: "How many stops"
            samples: [
                {
                    icon: "bedtime",
                    stops: 2,
                    names: ["Off", "On"]
                },
                section.profiles(2),
                section.scale(8, 5),
                section.scale(11, 6)
            ]
        }

        Shelf {
            name: "A stop's name"
            samples: ["Saver", "Max Performance", Samples.translated("Max Performance")].map(section.stop)
        }

        Shelf {
            id: toggledNames

            readonly property string words: "Automatic brightness · 55%"
            readonly property string translated: Samples.translated(toggledNames.words)

            name: "A toggled value's name"
            samples: [section.auto(toggledNames.words), section.compact(section.auto(toggledNames.words)), section.auto(toggledNames.translated), section.compact(section.auto(toggledNames.translated))]
        }

        Shelf {
            name: "A knob's words"
            samples: ["Centre", "Right 100%", Samples.translated("Right 100%")].map(words => section.balance(0.15, words))
        }

        Labelled {
            name: "Filling a column"

            Room {
                roomWidth: K.Tokens.size.column
                gap: K.Tokens.space.s16

                Repeater {
                    model: [section.volume, section.profiles(2), section.boosted, section.auto("Auto · 55%"), section.centred, section.compact(section.volume), section.compact(section.profiles(2)), section.compact(section.balance(0.575, "Right 15%"))]

                    Sample {
                        required property var modelData

                        sample: modelData
                    }
                }
            }
        }
    }
}
