import QtQuick
import KubaOS.Components as K

// The components page's "Elevation" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/elevation.rs` draws with `kubaos-ui`, box for box.
K.Section {
    title: "Elevation"
    description: "Each step of the ladder on its day fill, a role lighter at night, with its two shadows and its rim; a part with its own fill casting the glass's, a step's and the lifted shadow alone, and the glass lifted; a field's sunken edge; a shell card on the glass."

    K.Stack {
        gap: K.Tokens.space.s32

        K.Row {
            gap: K.Tokens.space.s24

            Repeater {
                model: 5

                StepSample {
                    required property int index

                    step: index
                }
            }
        }

        K.Row {
            gap: K.Tokens.space.s24

            ShadowedSample {
                cast: "glass"
            }

            ShadowedSample {
                cast: "step"
            }

            ShadowedSample {
                cast: "lifted"
            }

            // The glass lifted off what it lay on, as a carried part is: a large control square at
            // the control radius, casting the lifted shadow in place of the glass's two layers.
            K.Glass {
                readonly property var probe: ({
                        role: "component",
                        name: "Glass",
                        variant: "Lifted",
                        fixed: {
                            width: false,
                            height: false,
                            holds: true
                        }
                    })

                implicitWidth: K.Tokens.size.control_lg
                implicitHeight: K.Tokens.size.control_lg
                radius: K.Tokens.radius.control
                lifted: true
            }
        }

        // A field's edge, the input recipe: words in its room, a rail wide and a regular control
        // tall.
        Rectangle {
            readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
            readonly property var probe: ({
                    role: "component",
                    name: "Sunken",
                    variant: "Input",
                    fixed: {
                        width: true,
                        height: true
                    }
                })

            implicitWidth: K.Tokens.size.rail
            implicitHeight: K.Tokens.size.control_md
            radius: K.Tokens.radius.control
            color: K.Tokens.color.surface_container_high
            border.width: K.Look.hairline(dpr)
            border.color: K.Look.sunken("input")

            K.Text {
                x: K.Tokens.space.s12
                y: K.Look.centre(parent.height - height, parent.dpr)
                text: "Passphrase"
                style: K.Tokens.type.body_large
                color: K.Tokens.color.on_surface_variant
            }
        }

        // A shell card on the glass, as the Elevation page's desktop has it under the bar: a
        // heading over a card a thumbnail wide.
        Item {
            readonly property var probe: ({
                    role: "component",
                    name: "Glass",
                    variant: "",
                    fixed: {
                        width: false,
                        height: false,
                        holds: true
                    }
                })

            implicitWidth: K.Tokens.size.panel
            implicitHeight: panel.implicitHeight + 2 * K.Tokens.space.s16

            K.Glass {
                anchors.fill: parent
            }

            K.Stack {
                id: panel

                x: K.Tokens.space.s16
                y: K.Tokens.space.s16
                width: parent.width - 2 * K.Tokens.space.s16
                fill: true
                gap: K.Tokens.space.s16

                K.Text {
                    text: "Recent"
                    style: K.Tokens.type.subheading
                }

                Item {
                    implicitWidth: K.Tokens.size.thumbnail_width
                    implicitHeight: held.implicitHeight

                    K.Card {
                        id: held

                        width: parent.width

                        // A card holds its parts `space.s16` apart, as the mockups' card does,
                        // here a single one.
                        K.Stack {
                            fill: true
                            gap: K.Tokens.space.s16

                            K.Stack {
                                fill: true
                                gap: K.Tokens.space.s4

                                K.Text {
                                    text: "Projects"
                                    style: K.Tokens.type.body_strong
                                }

                                K.Text {
                                    text: "12 folders · 3.4 GB"
                                    style: K.Tokens.type.small
                                    color: K.Tokens.color.on_surface_variant
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // A step's sample: its number in a box a large control square, at the control radius, raised
    // to the step, or on the plane's own surface at step 0.
    component StepSample: Item {
        id: sample

        property int step

        readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
        // The fill a step's sample takes by day, as the Elevation page lays them out.
        readonly property string fill: sample.step % 2 === 1 ? "surface_container_high" : "surface_container"
        readonly property var probe: ({
                role: "component",
                name: "Raised",
                variant: `Step ${sample.step}`,
                fixed: {
                    width: true,
                    height: true
                }
            })

        implicitWidth: K.Tokens.size.control_lg
        implicitHeight: K.Tokens.size.control_lg

        Rectangle {
            anchors.fill: parent
            visible: sample.step === 0
            radius: K.Tokens.radius.control
            color: K.Tokens.color.surface
        }

        K.Raised {
            anchors.fill: parent
            visible: sample.step > 0
            step: sample.step
            fill: sample.fill
        }

        K.Text {
            x: K.Look.centre(sample.width - width, sample.dpr)
            y: K.Look.centre(sample.height - height, sample.dpr)
            text: String(sample.step)
            style: K.Tokens.type.label
        }
    }

    // A part with its own fill casting `cast` alone, at step 2 for a step's: a large control square
    // at the control radius, filled `surface_container_high`.
    component ShadowedSample: Item {
        id: part

        property string cast
        readonly property var probe: ({
                role: "component",
                name: "Shadowed",
                variant: part.cast === "glass" ? "Glass" : part.cast === "step" ? "Step 2" : "Lifted",
                fixed: {
                    width: true,
                    height: true
                }
            })

        implicitWidth: K.Tokens.size.control_lg
        implicitHeight: K.Tokens.size.control_lg

        K.Shadowed {
            anchors.fill: parent
            cast: part.cast
            step: 2
            corner: K.Tokens.radius.control
            opaque: true
        }

        Rectangle {
            anchors.fill: parent
            radius: K.Tokens.radius.control
            color: K.Tokens.color.surface_container_high
        }
    }
}
