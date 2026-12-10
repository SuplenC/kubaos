import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Switches, checkboxes and radio buttons" section, drawn with
// `KubaOS.Components`: the section `crates/kubaos-specimen/src/pages/components/toggles.rs` draws
// with `kubaos-ui`, box for box. The Switch, Checkbox and Radio pages' samples
// (`design/mockups/src/pages/atoms/`), with their words.
K.Section {
    id: section

    // The states each is shown in, left to right.
    readonly property var states: ["Resting", "Focused", "Signs off", "Pressed", "Disabled"]
    // A table's cells: each row's name, then the row in every state.
    function cells(rows: var): var {
        return rows.reduce((cells, row) => cells.concat([-1, 0, 1, 2, 3, 4].map(state => ({
                            row,
                            state
                        }))), []);
    }

    title: "Switches, checkboxes and radio buttons"
    description: "A switch off and on, a checkbox empty, partial and full, a radio picked and not, each resting, focused, focused with the signs off, pressed and disabled; a switch halfway across; their words long and translated; a form's checkboxes and a group of radios."

    component Label: K.Text {
        style: K.Tokens.type.label
        color: K.Tokens.color.on_surface_variant
    }

    component Title: K.Text {
        style: K.Tokens.type.subheading
    }

    // The states' heads over a table, after the rows' names.
    component Heads: Repeater {
        model: [""].concat(section.states)

        Label {
            required property string modelData

            text: modelData
        }
    }

    K.Stack {
        gap: K.Tokens.space.s32

        K.Stack {
            gap: K.Tokens.space.s16

            Title {
                text: "Switches"
            }

            K.Stack {
                gap: K.Tokens.space.s16

                K.Split {
                    weights: [1, 1, 1, 1, 1, 1]
                    gap: K.Tokens.space.s16
                    centred: true

                    Heads {}

                    Repeater {
                        model: section.cells([
                            {
                                name: "Off",
                                value: false
                            },
                            {
                                name: "On",
                                value: true
                            }
                        ])

                        Loader {
                            required property var modelData

                            readonly property var row: modelData.row
                            readonly property int shownState: modelData.state

                            sourceComponent: shownState < 0 ? switchName : switchSample

                            Component {
                                id: switchName

                                Label {
                                    text: row.name
                                }
                            }

                            Component {
                                id: switchSample

                                K.Switch {
                                    checked: row.value
                                    focused: shownState === 1 || shownState === 2
                                    preview: shownState === 3 ? "pressed" : ""
                                    signs: shownState === 2 ? 0 : K.Look.signs
                                    enabled: shownState !== 4
                                }
                            }
                        }
                    }
                }

                K.Stack {
                    gap: K.Tokens.space.s8

                    Label {
                        text: "Halfway"
                    }

                    K.Switch {
                        checked: true
                        position: 0.5
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s16

            Title {
                text: "Checkboxes"
            }

            K.Stack {
                gap: K.Tokens.space.s24

                K.Split {
                    weights: [1, 1, 1, 1, 1, 1]
                    gap: K.Tokens.space.s16
                    centred: true

                    Heads {}

                    Repeater {
                        model: section.cells([
                            {
                                name: "empty",
                                tick: "Empty"
                            },
                            {
                                name: "partial",
                                tick: "Partial"
                            },
                            {
                                name: "full",
                                tick: "Full"
                            }
                        ])

                        Loader {
                            required property var modelData

                            readonly property var row: modelData.row
                            readonly property int shownState: modelData.state

                            sourceComponent: shownState < 0 ? checkName : checkSample

                            Component {
                                id: checkName

                                Label {
                                    text: row.name
                                }
                            }

                            Component {
                                id: checkSample

                                K.Checkbox {
                                    text: "Wi-Fi"
                                    tick: row.tick
                                    focused: shownState === 1 || shownState === 2
                                    preview: shownState === 3 ? "pressed" : ""
                                    signs: shownState === 2 ? 0 : K.Look.signs
                                    enabled: shownState !== 4
                                }
                            }
                        }
                    }
                }

                K.Stack {
                    gap: K.Tokens.space.s8

                    Label {
                        text: "Its label"
                    }

                    K.Stack {
                        gap: K.Tokens.space.s16

                        Repeater {
                            model: ["Wi-Fi", "Connect to known networks automatically", Samples.translated("Connect to known networks automatically")]

                            K.Checkbox {
                                required property string modelData

                                text: modelData
                                tick: "Full"
                            }
                        }
                    }
                }

                K.Stack {
                    gap: K.Tokens.space.s8

                    Label {
                        text: "A form"
                    }

                    K.Row {
                        gap: K.Tokens.space.s32

                        K.Checkbox {
                            text: "Select all"
                            tick: "Partial"
                        }

                        K.Checkbox {
                            text: "Wi-Fi"
                            tick: "Full"
                        }

                        K.Checkbox {
                            text: "Bluetooth"
                        }

                        K.Checkbox {
                            text: "VPN"
                            tick: "Full"
                            enabled: false
                        }
                    }
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s16

            Title {
                text: "Radio buttons"
            }

            K.Stack {
                gap: K.Tokens.space.s24

                K.Split {
                    weights: [1, 1, 1, 1, 1, 1]
                    gap: K.Tokens.space.s16
                    centred: true

                    Heads {}

                    Repeater {
                        model: section.cells([
                            {
                                name: "Not picked",
                                picked: false
                            },
                            {
                                name: "Picked",
                                picked: true
                            }
                        ])

                        Loader {
                            required property var modelData

                            readonly property var row: modelData.row
                            readonly property int shownState: modelData.state

                            sourceComponent: shownState < 0 ? radioName : radioSample

                            Component {
                                id: radioName

                                Label {
                                    text: row.name
                                }
                            }

                            Component {
                                id: radioSample

                                K.Radio {
                                    text: "Dark"
                                    checked: row.picked
                                    focused: shownState === 1 || shownState === 2
                                    preview: shownState === 3 ? "pressed" : ""
                                    signs: shownState === 2 ? 0 : K.Look.signs
                                    enabled: shownState !== 4
                                }
                            }
                        }
                    }
                }

                K.Stack {
                    gap: K.Tokens.space.s8

                    Label {
                        text: "Its label"
                    }

                    K.Stack {
                        gap: K.Tokens.space.s16

                        Repeater {
                            model: ["Dark", "Follow the time of day, dark after sunset", Samples.translated("Follow the time of day, dark after sunset")]

                            K.Radio {
                                required property string modelData

                                text: modelData
                                checked: true
                            }
                        }
                    }
                }

                K.Stack {
                    gap: K.Tokens.space.s8

                    Label {
                        text: "A group"
                    }

                    K.Row {
                        gap: K.Tokens.space.s24

                        Repeater {
                            model: ["Light", "Dark", "Follow the time of day"]

                            K.Radio {
                                required property int index
                                required property string modelData

                                text: modelData
                                checked: index === 1
                            }
                        }
                    }
                }
            }
        }
    }
}
