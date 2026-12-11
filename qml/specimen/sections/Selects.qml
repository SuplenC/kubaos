pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Selects" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/selects.rs` draws with `kubaos-ui`, box for box. The
// Select page's samples (`design/mockups/src/pages/molecules/select.ts`), with their words.
K.Section {
    id: section

    readonly property string long: "Every 5 minutes while on AC power, hourly on battery"
    readonly property var poland: ({
            options: ["None", "Germany", "Italy", "Poland"],
            picked: 3,
            icon: "flag",
            placeholder: "Pick a country"
        })
    readonly property var many: ({
            options: ["None", "Austria", "Belgium", "Czechia", "Denmark", "Finland", "France", "Germany", "Greece", "Italy", "Netherlands", "Poland", "Portugal", "Spain"],
            picked: 11,
            icon: "flag"
        })
    readonly property var devices: ({
            options: ["Built-in speakers", "WH-1000XM4", "Arctis Nova Pro Wireless", "Headphones", "LG ULTRAGEAR"],
            icons: ["device_laptop", "bluetooth", "usb", "headphones", "device_tv"],
            picked: 1
        })
    readonly property var codecs: ({
            options: ["LDAC", "AAC", "SBC"],
            descriptions: ["The best sound; drops out sooner far from the PC", "Very good sound, steady", "Plain sound; every headset has it, so it is the one left when the headset and the computer share no better codec"]
        })
    readonly property var often: ({
            options: ["Every 5 minutes", "Hourly", "Daily"]
        })
    readonly property var inline: ({
            options: ["Default", ...section.devices.options],
            icons: ["bluetooth", ...section.devices.icons],
            inline: true
        })
    readonly property var small: section.and(section.poland, {
        size: "Sm"
    })

    // `sample` with `extra` over it.
    function and(sample: var, extra: var): var {
        return Object.assign({}, sample, extra);
    }

    // `sample` drawn open, `at` highlighted.
    function open(sample: var, at: int): var {
        return section.and(sample, {
            drawn: 1,
            at: at
        });
    }

    // The table's states of `sample`, `at` highlighted while it is open.
    function states(sample: var, at: int): var {
        return [sample, section.and(sample, {
                preview: "hovered"
            }), section.and(sample, {
                focused: true
            }), section.and(sample, {
                focused: true,
                signs: 0
            }), section.and(sample, {
                focused: true,
                preview: "pressed"
            }), section.open(sample, at), section.and(sample, {
                enabled: false
            })];
    }

    function alone(words: string): var {
        return {
            options: [words],
            icon: "schedule"
        };
    }

    // A select drawn as `sample` says.
    component Sample: K.Select {
        required property var sample

        options: sample.options
        icons: sample.icons ?? []
        descriptions: sample.descriptions ?? []
        trailing: sample.trailing ?? []
        currentIndex: sample.picked ?? 0
        placeholder: sample.placeholder ?? ""
        icon: sample.icon ?? ""
        inline: sample.inline ?? false
        size: sample.size ?? "Md"
        enabled: sample.enabled ?? true
        focused: sample.focused ?? false
        signs: sample.signs ?? K.Look.signs
        preview: sample.preview ?? ""
        drawn: sample.drawn ?? -1
        drawnAt: sample.at ?? 0
        drawnUp: sample.up ?? false
    }

    // `samples` under their name, each in the page's room.
    component Shelf: FieldShelf {
        id: shelf

        property var selects: []

        Repeater {
            model: shelf.selects

            FieldRoom {
                id: place

                required property var modelData

                Sample {
                    sample: place.modelData
                }
            }
        }
    }

    title: "Selects"
    description: "One of a list too long for radio rows or tabs, each resting, focused, focused with the signs off, pressed, open and disabled; its sizes; inline in a line of text; its lists."

    K.Stack {
        gap: K.Tokens.space.s32

        Shelf {
            name: "With a symbol"
            selects: section.states(section.poland, 3)
        }

        Shelf {
            name: "Without"
            selects: section.states(section.often, 0)
        }

        FieldShelf {
            name: "Inline"

            Repeater {
                // Its open words stand last but one, over their menu.
                model: {
                    const all = section.states(section.inline, 0);
                    const [open] = all.splice(5, 1);
                    return [...all, open, {
                            options: [section.long],
                            inline: true
                        }];
                }

                FieldRoom {
                    id: named

                    required property var modelData

                    K.Stack {
                        fill: true
                        gap: K.Tokens.space.s4

                        K.Text {
                            text: "Spotify"
                            style: K.Tokens.type.body_strong
                        }

                        Sample {
                            sample: named.modelData
                        }

                        Loader {
                            readonly property bool fillWidth: true

                            active: (named.modelData.drawn ?? -1) >= 0
                            visible: active
                            sourceComponent: K.Popover {
                                menu: true
                                fixedWidth: K.Tokens.size.menu

                                K.Menu {
                                    bare: true
                                    picked: 0
                                    currentIndex: 0
                                    entries: section.inline.options.map((text, index) => ({
                                                text,
                                                icon: section.inline.icons[index]
                                            }))
                                }
                            }
                        }
                    }
                }
            }
        }

        Shelf {
            name: "Its list"
            selects: [section.devices, section.open(section.devices, 1), section.codecs, section.open(section.codecs, 0), section.and(section.open(section.devices, 1), {
                    trailing: ["mic_off", "", "", "mic_off", "mic_off"]
                }), section.open(section.poland, 1), section.and(section.open(section.poland, 1), {
                    picked: 1
                }), section.open(section.many, 11), section.and(section.open(section.poland, 3), {
                    up: true
                }), section.and(section.poland, {
                    drawn: 0
                })]
        }

        Shelf {
            name: "Waiting for a pick"
            selects: [section.and(section.poland, {
                    picked: -1
                })]
        }

        Shelf {
            name: "Small, beside a regular one"
            selects: [section.poland, section.small, section.open(section.small, 3),
                {
                    options: ["Right or below", "Left or above"],
                    size: "Sm"
                }]
        }

        Shelf {
            name: "The picked option"
            selects: ["Daily", section.long, Samples.translated(section.long)].map(words => section.alone(words))
        }
    }
}
