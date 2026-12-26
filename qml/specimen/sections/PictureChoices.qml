import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Picture choices" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/picture_choices.rs` draws with `kubaos-ui`, box for
// box. The PictureChoice mockup page's samples, with its words, in the rooms it draws them in.
K.Section {
    id: section

    readonly property string longName: "Shinjuku, night: the alley behind the station after the rain"
    readonly property url photo: Samples.picture(K.Tokens.color.primary, K.Tokens.color.cold)

    title: "Picture choices"
    description: "Pictures to pick, each as large as its tile. Not picked and picked, the name under the picture and over its foot: resting, focused, focused with the signs off, hovered, pressed, disabled, and with the picture on its way. Then the rest of a set, one whose picture can't be read, and a name long and translated."

    // A picture to pick in a thumbnail's room: the shell's picker applies one, Current on it, and
    // Kōbō's grid picks several.
    component Tile: Room {
        id: tile

        // Its name, whether that is over the picture, whether it is picked, whether it is a video.
        required property var shown
        // Whether its picture is there.
        property bool arrived: true
        property alias focused: choice.focused
        property alias preview: choice.preview
        property alias signs: choice.signs

        across: K.Tokens.size.thumbnail_width

        K.PictureChoice {
            id: choice

            source: tile.arrived ? section.photo : ""
            enabled: tile.enabled
            name: tile.shown[0]
            namePlace: tile.shown[1] ? "over" : "under"
            picked: tile.shown[2]
            markIcon: "check"
            markText: tile.shown[1] ? "Picked" : "Current"
            badgeIcon: "play_arrow"
            badgeText: tile.shown[3] ? "Video" : ""
            focused: false
        }
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            // Each tile in every state: resting, focused, focused with the signs off, hovered,
            // pressed, disabled, and with its picture on its way. Qt's JavaScript has no `flatMap`.
            model: [["Golden Gai", false, false, false], ["Shinjuku, night", false, true, false], ["Omoide Yokocho", true, false, true], ["Shinjuku, night", true, true, false]].reduce((tiles, shown) => tiles.concat(["", "lit", "signs-off", "hovered", "pressed", "disabled", "loading"].map(state => [shown, state])), [])

            Tile {
                required property var modelData
                readonly property string state: modelData[1]

                shown: modelData[0]
                focused: state === "lit" || state === "signs-off"
                signs: state === "signs-off" ? 0 : K.Look.signs
                preview: state === "hovered" || state === "pressed" ? state : ""
                enabled: state !== "disabled"
                arrived: state !== "loading"
            }
        }

        Repeater {
            // The rest of a set, and the names long and translated.
            model: [[["Omoide Yokocho", false, false, true]], [["Kabukicho, rain", false, false, false]], [["Ebisu", false, false, false], "missing"], [["Shimokita", false, false, false], "disabled"], [["Golden Gai", true, false, false]], [["Omoide Yokocho", true, true, true]], [["Ebisu", true, false, false], "missing"], [["Shinjuku", false, true, false]], [[section.longName, false, true, false]], [[Samples.translated(section.longName), false, true, false]], [["Shinjuku", true, false, false]], [[section.longName, true, false, false]], [[Samples.translated(section.longName), true, false, false]]]

            Tile {
                required property var modelData

                shown: modelData[0]
                enabled: modelData[1] !== "disabled"
                arrived: modelData[1] !== "missing"
            }
        }
    }
}
