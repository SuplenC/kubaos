import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Marquees" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/marquees.rs` draws with `kubaos-ui`, box for box.
K.Section {
    id: root

    // A song's name too long for the room.
    readonly property string song: "Everything You Wanted, Nothing You Needed (Live at the Roundhouse)"

    title: "Marquees"
    description: "Words in a fixed room that scroll when they run past it: words that fit, words past it at their start and under way, short ones and translated ones."

    K.Stack {
        gap: K.Tokens.space.s16

        Repeater {
            model: [[["Into the Light", "BerryDeep", -1], [root.song, "The Lanterns", 0], [root.song, "The Lanterns", 3]], [["Halo", "BerryDeep", -1], [root.song, "BerryDeep", 0], [Samples.translated(root.song), "BerryDeep", 0]]]

            K.Row {
                id: line

                required property var modelData

                gap: K.Tokens.space.s32

                Repeater {
                    model: line.modelData

                    K.Marquee {
                        id: playing

                        required property var modelData

                        pinned: playing.modelData[2]
                        parts: [
                            {
                                words: playing.modelData[0],
                                style: K.Tokens.type.body,
                                color: K.Tokens.color.on_surface
                            },
                            {
                                words: " · ",
                                style: K.Tokens.type.body,
                                color: K.Tokens.color.on_surface_variant
                            },
                            {
                                words: playing.modelData[1],
                                style: K.Tokens.type.body,
                                color: K.Tokens.color.on_surface_variant
                            }
                        ]
                    }
                }
            }
        }
    }
}
