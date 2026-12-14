import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Media" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/media.rs` draws with `kubaos-ui`, box for box. The
// Media mockup page's samples, with its words, in the rooms it draws them in.
K.Section {
    id: section

    readonly property string longCaption: "Shinjuku, night: the neon sign over the alley behind the station, after the rain"
    readonly property url photo: Samples.picture(K.Tokens.color.primary, K.Tokens.color.cold)
    // A picture's room in a picker, and on a page: half a column, less half the gap between two.
    readonly property real thumbnail: K.Tokens.size.thumbnail_width
    readonly property real half: (K.Tokens.size.column - K.Tokens.space.s16) / 2

    title: "Media"
    description: "Pictures in a box of a fixed aspect, reserved before they load, so nothing moves when they arrive. Alone and with a caption: the picture, on its way, one that can't be read and one of a control that can't be used now. Then the caption long and translated, half a column and a column wide, and in a card, at the row radius."

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            // Each state alone, then with the caption, then its words long and translated: the
            // caption, whether the picture is there, and whether it is dimmed. With no source the
            // placeholder is held still, as it is for a picture that can't be read; a still page
            // shows one on its way the same.
            model: [["", true, false], ["", false, false], ["", false, false], ["", true, true], ["Shinjuku, night", true, false], ["Shinjuku, night", false, false], ["Shinjuku, night", false, false], ["Shinjuku, night", true, true], [section.longCaption, true, false], [Samples.translated(section.longCaption), true, false]]

            Room {
                id: state

                required property var modelData

                across: section.thumbnail

                K.Media {
                    source: state.modelData[1] ? section.photo : ""
                    caption: state.modelData[0]
                    dimmed: state.modelData[2]
                }
            }
        }

        Room {
            across: section.half

            K.Media {
                source: section.photo
            }
        }

        Room {
            across: section.half

            K.Card {
                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s16

                    K.CardHeader {
                        title: "Wallpaper"
                    }

                    K.Media {
                        source: section.photo
                        radius: K.Tokens.radius.row
                    }
                }
            }
        }

        Room {
            across: K.Tokens.size.column

            K.Stack {
                gap: K.Tokens.space.s16

                K.Media {
                    source: section.photo
                    caption: "Kōbō's wallpaper, 16:10"
                }

                K.Button {
                    text: "Load again"
                    kind: "Tonal"
                    size: "Sm"
                    icon: "restart_alt"
                }
            }
        }

        Room {
            across: K.Tokens.size.column

            K.Media {
                source: section.photo
            }
        }
    }
}
