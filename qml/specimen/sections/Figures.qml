import QtQuick
import KubaOS.Components as K

// The components page's "Figures" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/figures.rs` draws with `kubaos-ui`, box for box.
K.Section {
    title: "Figures"
    description: "A number that ticks, in a box as wide as the same text with every digit a 0, so what sits beside it holds still: the clock's time, a timer, a stopwatch."

    K.Stack {
        gap: K.Tokens.space.s16

        K.Row {
            gap: K.Tokens.space.s32
            align: "end"

            K.Figure {
                text: "21:47"
                style: K.Tokens.type.hero_number
            }

            K.Figure {
                text: "4:59"
                style: K.Tokens.type.headline
            }

            K.Figure {
                text: "1:02:11.4"
                style: K.Tokens.type.body_strong
            }
        }

        K.Row {
            gap: K.Tokens.space.s32

            Repeater {
                model: ["0:00.3", "0:09", "59:59", "1:00:00", "1:02:11.4", "1:02:11.4 1:02:11.4"]

                K.Figure {
                    required property string modelData

                    text: modelData
                    style: K.Tokens.type.headline
                }
            }
        }
    }
}
