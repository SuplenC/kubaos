import QtQuick
import KubaOS.Components as K

// The components page's "Rings" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/rings.rs` draws with `kubaos-ui`, box for box.
K.Section {
    title: "Rings"
    description: "A timer's time left: an arc emptying clockwise from the top over a faint track, at a row lead's size and a pill's."

    K.Row {
        gap: K.Tokens.space.s32
        align: "end"

        Repeater {
            model: ["running", "paused", "ended"]

            K.Stack {
                id: timer

                required property string modelData

                gap: K.Tokens.space.s12
                centred: true

                K.Row {
                    gap: K.Tokens.space.s16
                    align: "centre"

                    Repeater {
                        model: ["lead", "pill"]

                        K.Ring {
                            required property string modelData

                            size: modelData
                            share: 0.8
                            phase: timer.modelData
                        }
                    }
                }

                K.Text {
                    text: timer.modelData
                    style: K.Tokens.type.small
                    color: K.Tokens.color.on_surface_variant
                }
            }
        }

        Repeater {
            model: [1, 0.02]

            K.Ring {
                required property real modelData

                share: modelData
            }
        }
    }
}
