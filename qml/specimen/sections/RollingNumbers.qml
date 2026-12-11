import QtQuick
import KubaOS.Components as K

// The components page's "Rolling numbers" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/rolling_numbers.rs` draws with `kubaos-ui`, box for
// box.
K.Section {
    id: root

    // A kanji numeral's figures, 一 to 十.
    readonly property string kanji: "一二三四五六七八九十"

    // `seconds` as a player's time, its hour in front.
    function clock(seconds: int): string {
        const two = n => String(n).padStart(2, "0");
        return `${Math.floor(seconds / 3600)}:${two(Math.floor(seconds % 3600 / 60))}:${two(seconds % 60)}`;
    }

    title: "Rolling numbers"
    description: "A count that rolls only the figures that change, each in a slot a whole device pixel wide, in a box as wide as its widest value: a clock's colons hold still between them, and a kanji numeral rolls as a digit does."

    K.Stack {
        gap: K.Tokens.space.s16

        K.Row {
            gap: K.Tokens.space.s32
            align: "centre"

            Repeater {
                model: [0, 7, 9, 10, 42, 99, 100, 999, 1000]

                K.RollingNumber {
                    required property int modelData

                    value: modelData
                    widest: "000"
                }
            }
        }

        K.Row {
            gap: K.Tokens.space.s32
            align: "centre"

            K.Row {
                gap: K.Tokens.space.s8
                align: "centre"

                K.RollingNumber {
                    value: 128
                    widest: "000"
                }

                K.Text {
                    text: "glasses"
                    style: K.Tokens.type.body
                    color: K.Tokens.color.on_surface_variant
                }
            }

            K.RollingNumber {
                value: 3659
                widest: "0:00:00"
                format: root.clock
                style: K.Tokens.type.label_number
            }

            K.RollingNumber {
                value: 9
                style: K.Tokens.type.button_small
            }

            K.RollingNumber {
                value: 9
                widest: "一"
                format: value => root.kanji[value - 1]
                figures: root.kanji
                style: K.Tokens.type.accent
            }
        }
    }
}
