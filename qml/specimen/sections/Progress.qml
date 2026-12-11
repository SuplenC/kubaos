import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Progress" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/progress.rs` draws with `kubaos-ui`, box for box.
K.Section {
    id: section

    readonly property string longLabel: "Downloading the system image from the mirror closest to you"
    readonly property string longCaption: "Noch ungefähr vier Minuten, bis die Installation auf dieser Festplatte fertig ist"
    // The bars under a label: its words, how far it is, as a number and a share, and whether it
    // destroys something.
    readonly property var parts: [["Downloading", "42%", 0.42, false], ["Downloading the system image", "42%", 0.42, false], [section.longLabel, "42%", 0.42, false], [Samples.translated(section.longLabel), "42%", 0.42, false], ["Erasing the disk", "42%", 0.42, true], ["Downloading the system image", "38%", 0.375, false]]

    title: "Progress"
    description: "Work that knows how far it is, as a bar: nothing, a sliver, part and all of it; on a danger banner; labelled, long and translated; with a count, with a caption over its end, and in a row. Work that doesn't, as a spinner."

    // A bar under its label and how far it is.
    component Labelled: K.Stack {
        id: labelled

        property string label
        property string number
        property alias value: bar.value
        property alias danger: bar.danger

        fill: true
        gap: K.Tokens.space.s8

        K.Row {
            gap: K.Tokens.space.s12
            align: "centre"

            K.Stack {
                fill: true
                gap: K.Tokens.space.s4

                K.Text {
                    text: labelled.label
                    style: K.Tokens.type.label
                    color: K.Tokens.color.on_surface_variant
                    maximumLines: 1
                }
            }

            K.Figure {
                text: labelled.number
                style: K.Tokens.type.label_number
                color: K.Tokens.color.on_surface_variant
            }
        }

        K.ProgressBar {
            id: bar
        }
    }

    // The Progress bar mockup page's samples, with its words.
    component Bars: K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: [[0, false], [0.005, false], [0.42, false], [1, false], [0, true], [0.42, true]]

            Room {
                id: plain

                required property var modelData

                across: K.Tokens.size.column

                K.ProgressBar {
                    value: plain.modelData[0]
                    danger: plain.modelData[1]
                }
            }
        }

        Repeater {
            model: section.parts

            Room {
                id: part

                required property var modelData

                across: K.Tokens.size.column

                Labelled {
                    label: part.modelData[0]
                    number: part.modelData[1]
                    value: part.modelData[2]
                    danger: part.modelData[3]
                }
            }
        }

        Room {
            across: K.Tokens.size.column

            K.Stack {
                fill: true
                gap: K.Tokens.space.s4

                K.ProgressBar {
                    value: 0.6
                }

                K.Text {
                    text: "3 of 5"
                    style: K.Tokens.type.small
                    color: K.Tokens.color.on_surface_variant
                }
            }
        }

        Room {
            across: K.Tokens.size.column

            K.Row {
                gap: K.Tokens.space.s12
                align: "centre"

                K.Stack {
                    fill: true

                    K.Row {
                        gap: K.Tokens.space.s8
                        align: "centre"

                        K.Icon {
                            name: "hourglass_top"
                            size: K.Tokens.icon.s16
                            color: K.Tokens.color.primary
                        }

                        K.Text {
                            text: "Updating KubaOS · Fetching packages"
                            style: K.Tokens.type.small
                            color: K.Tokens.color.on_surface_variant
                            maximumLines: 1
                        }
                    }
                }

                Room {
                    across: K.Tokens.size.column / 4

                    K.ProgressBar {
                        value: 0.62
                    }
                }
            }
        }

        Room {
            across: K.Tokens.size.column

            K.CaptionedBar {
                value: 0.01
            }
        }

        Repeater {
            model: ["About 3 minutes left", section.longCaption, Samples.translated(section.longCaption)]

            Room {
                id: captioned

                required property string modelData

                across: K.Tokens.size.column

                K.CaptionedBar {
                    value: 0.41
                    icon: "timer"
                    caption: captioned.modelData
                }
            }
        }

        K.Button {
            text: "Fetch a chunk"
            kind: "Tonal"
            size: "Sm"
            icon: "download"
        }
    }

    K.Stack {
        gap: K.Tokens.space.s32

        Bars {
        }

        K.Row {
            gap: K.Tokens.space.s48

            K.Stack {
                fill: true
                gap: K.Tokens.space.s16

                K.Stack {
                    gap: K.Tokens.space.s16

                    K.ProgressBar {
                        value: 0
                    }

                    K.ProgressBar {
                        value: 0.42
                    }

                    K.ProgressBar {
                        value: 1
                    }
                }

                K.Stack {
                    // Held 0.7 of a turn in, as the mockups' shots hold theirs.
                    readonly property real held: 0.7 * K.Tokens.spinner.turn / 1000

                    gap: K.Tokens.space.s16

                    K.Row {
                        gap: K.Tokens.space.s24
                        align: "centre"

                        Repeater {
                            model: [K.Tokens.icon.s16, K.Tokens.icon.s20, K.Tokens.icon.s24]

                            K.Spinner {
                                required property int modelData

                                size: modelData
                                running: false
                                seconds: parent.parent.held
                            }
                        }

                        K.Text {
                            text: "Poking at the hardware…"
                            color: K.Tokens.color.on_surface_variant
                        }
                    }

                    K.Row {
                        gap: K.Tokens.space.s48
                        align: "centre"

                        K.Spinner {
                            size: K.Tokens.icon.s32
                            running: false
                            seconds: parent.parent.held
                        }

                        K.Spinner {
                            size: K.Tokens.icon.s48
                            running: false
                            seconds: parent.parent.held
                        }

                        K.Spinner {
                            size: K.Tokens.icon.s20
                            tone: "error"
                            running: false
                            seconds: parent.parent.held
                        }
                    }
                }
            }

            K.Stack {
                fill: true

                K.Stack {
                    gap: K.Tokens.space.s12

                    K.Row {
                        gap: K.Tokens.space.s12
                        align: "end"

                        K.Text {
                            text: "Installing"
                            style: K.Tokens.type.title
                        }

                        K.Fill {
                        }

                        K.Text {
                            text: "42%"
                            style: K.Tokens.type.hero_number
                        }
                    }

                    K.ProgressBar {
                        value: 0.42
                    }

                    K.Row {
                        gap: K.Tokens.space.s12
                        align: "centre"

                        K.Text {
                            text: "Unpacking the system"
                            style: K.Tokens.type.body_strong
                        }

                        K.Text {
                            text: "1.8 / 4.2 GB"
                            style: K.Tokens.type.mono
                            color: K.Tokens.color.primary
                        }

                        K.Fill {
                        }

                        K.Text {
                            text: "01:42"
                            style: K.Tokens.type.mono
                            color: K.Tokens.color.on_surface_variant
                        }
                    }
                }
            }
        }
    }
}
