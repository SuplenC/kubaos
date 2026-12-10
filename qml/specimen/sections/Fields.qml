pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Fields" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/fields.rs` draws with `kubaos-ui`, box for box. The
// Field page's samples (`design/mockups/src/pages/atoms/field.ts`), with their words.
K.Section {
    id: section

    readonly property string longValue: "tuxedo-workstation-in-the-living-room"
    readonly property string longPlaceholder: "Your full name, as it appears on your ID"
    readonly property string longLabel: "Name on the network"

    // A field drawn as `sample` says.
    component Sample: K.Field {
        id: drawn

        required property var sample
        // What is selected in it, `[anchor, caret]`, or the caret at the value's end.
        readonly property var selected: drawn.sample.selected ?? null

        text: drawn.sample.text ?? ""
        placeholder: drawn.sample.placeholder ?? ""
        icon: drawn.sample.icon ?? ""
        trailing: drawn.sample.trailing ?? ""
        trailingColor: K.Tokens.color.primary
        secret: drawn.sample.secret ?? false
        size: drawn.sample.size ?? "Md"
        status: drawn.sample.status ?? "Normal"
        focused: drawn.sample.focused ?? false
        Component.onCompleted: {
            if (drawn.selected)
                drawn.select(drawn.selected[0], drawn.selected[1]);
        }
    }

    // `sample` in the `state`th of the table's states: resting, focused, focused with the signs
    // off, disabled and invalid.
    component InState: Sample {
        id: posed

        required property int state

        focused: posed.state === 1 || posed.state === 2
        signs: posed.state === 2 ? 0 : K.Look.signs
        status: posed.state === 3 ? "Disabled" : posed.state === 4 ? "Invalid" : posed.sample.status ?? "Normal"
    }

    // `samples` under their name, each in the page's room.
    component Shelf: FieldShelf {
        id: shelf

        property var fields: []

        Repeater {
            model: shelf.fields

            FieldRoom {
                id: place

                required property var modelData

                Sample {
                    sample: place.modelData
                }
            }
        }
    }

    // `sample` under its label, with its note.
    component Labelled: FieldRoom {
        id: room

        property string label
        property string note
        property bool invalid: false
        property var field: ({})

        K.Labelled {
            label: room.label
            note: room.note
            invalid: room.invalid

            Sample {
                sample: room.field
            }
        }
    }

    title: "Fields"
    description: "One line of text to type into, each resting, focused, focused with the signs off, disabled and invalid; its two sizes; under its label with a note; words long and translated."

    K.Stack {
        gap: K.Tokens.space.s32

        K.Stack {
            gap: K.Tokens.space.s16

            Repeater {
                model: [
                    {
                        name: "Empty",
                        sample: {}
                    },
                    {
                        name: "Placeholder",
                        sample: {
                            placeholder: "Your name"
                        }
                    },
                    {
                        name: "Typed",
                        sample: {
                            text: "tuxedo"
                        }
                    },
                    {
                        name: "With an icon",
                        sample: {
                            text: "Shinj",
                            placeholder: "Search",
                            icon: "search"
                        }
                    },
                    {
                        name: "A word selected",
                        sample: {
                            text: "Shinji Ikari",
                            selected: [7, 12]
                        }
                    },
                    {
                        name: "Password",
                        sample: {
                            text: "hunter2",
                            secret: true
                        }
                    },
                    {
                        name: "With a trailing mark",
                        sample: {
                            text: "hunter2",
                            icon: "lock",
                            trailing: "fingerprint",
                            secret: true
                        }
                    },
                    {
                        name: "A long value, scrolled",
                        sample: {
                            text: section.longValue
                        }
                    },
                    {
                        name: "Invalid",
                        sample: {
                            text: "not-an-email",
                            icon: "mail",
                            status: "Invalid"
                        }
                    },
                    {
                        name: "Read-only",
                        // Never invalid.
                        states: 4,
                        sample: {
                            text: "kuba",
                            icon: "lock",
                            status: "Locked"
                        }
                    }
                ]

                FieldShelf {
                    id: line

                    required property var modelData

                    name: line.modelData.name

                    Repeater {
                        model: line.modelData.states ?? 5

                        FieldRoom {
                            id: cell

                            required property int index

                            InState {
                                state: cell.index
                                sample: line.modelData.sample
                            }
                        }
                    }
                }
            }
        }

        Shelf {
            name: "Waiting to be typed in"
            fields: [
                {
                    placeholder: "Search"
                },
                {
                    placeholder: "Password",
                    icon: "lock",
                    trailing: "fingerprint",
                    secret: true
                }
            ]
        }

        FieldShelf {
            name: "Labelled"

            Labelled {
                label: "Full name"
                field: ({
                        placeholder: "Your name"
                    })
            }

            Labelled {
                label: "Full name"
                field: ({
                        text: "Shinji Ikari"
                    })
            }

            FieldRoom {
                K.Labelled {
                    label: "Password"
                    action: Component {
                        K.Button {
                            text: "Show"
                            kind: "Text"
                            size: "Sm"
                            icon: "visibility"
                        }
                    }

                    K.Field {
                        text: "hunter2"
                        secret: true
                    }
                }
            }

            Labelled {
                label: "Hostname"
                note: "Optional."
                field: ({
                        text: "tuxedo",
                        icon: "computer"
                    })
            }

            Labelled {
                label: "Email for git"
                note: "Required."
                invalid: true
                field: ({
                        text: "not-an-email",
                        icon: "mail",
                        status: "Invalid"
                    })
            }

            Labelled {
                label: "User name"
                note: "Set when you installed; read-only here."
                field: ({
                        text: "kuba",
                        icon: "lock",
                        status: "Locked"
                    })
            }

            Labelled {
                label: "Proxy"
                note: "Turn the proxy on to set it."
                field: ({
                        text: "proxy.example.com:3128",
                        icon: "lan",
                        status: "Disabled"
                    })
            }
        }

        Shelf {
            name: "Small, beside a regular one"
            fields: [
                {
                    text: "tuxedo",
                    icon: "search"
                },
                {
                    text: "tuxedo",
                    icon: "search",
                    size: "Sm"
                },
                {
                    text: "tuxedo",
                    size: "Sm"
                },
                {
                    placeholder: "Hold a key here",
                    size: "Sm"
                }
            ]
        }

        FieldShelf {
            name: "A value"

            Repeater {
                model: ["tuxedo", "tuxedo", section.longValue, section.longValue, Samples.translated(section.longValue), Samples.translated(section.longValue)]

                FieldRoom {
                    id: value

                    required property string modelData
                    required property int index

                    Sample {
                        sample: ({
                                text: value.modelData,
                                icon: "computer",
                                focused: value.index % 2 === 1
                            })
                    }
                }
            }
        }

        Shelf {
            name: "A placeholder"
            fields: ["Name", section.longPlaceholder, Samples.translated(section.longPlaceholder)].map(words => ({
                        placeholder: words
                    }))
        }

        FieldShelf {
            name: "A label"

            Repeater {
                model: ["Hostname", section.longLabel, Samples.translated(section.longLabel)]

                Labelled {
                    required property string modelData

                    label: modelData
                    field: ({
                            text: "tuxedo"
                        })
                }
            }
        }

        FieldShelf {
            name: "Filling a column"

            Labelled {
                roomWidth: K.Tokens.size.column
                label: "Hostname"
                note: "Optional."
                field: ({
                        text: "tuxedo",
                        icon: "computer"
                    })
            }
        }
    }
}
