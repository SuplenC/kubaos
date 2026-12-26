import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Steppers" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/steppers.rs` draws with `kubaos-ui`, box for box.
// The Stepper mockup page's samples, with its words, in the rooms it draws them in.
K.Section {
    id: section

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real roomy: Math.floor(1070.4 * section.dpr) / section.dpr
    readonly property var steps: ["What for", "Your apps", "Go"]
    readonly property string longLabel: "Check what goes on, then install it all"

    title: "Steppers"
    description: "A page's own few steps on one line, with Back and Next under them; at the first, along the way and at the last; four steps; a last label short, long and translated; two and five steps; and a long label wrapping in a window."

    K.Flow {
        gap: K.Tokens.space.s24

        // The page's stage: Make it yours' steps at the first, with Back and Next under them.
        Room {
            across: K.Tokens.size.column

            K.Stack {
                fill: true
                gap: K.Tokens.space.s24

                K.Stepper {
                    steps: section.steps
                    current: 0
                }

                K.Row {
                    gap: K.Tokens.space.s16
                    align: "centre"

                    K.Button {
                        text: "Back"
                        kind: "Text"
                        icon: "arrow_back"
                    }

                    K.Button {
                        text: "Next"
                        icon: "arrow_forward"
                        trailing: true
                    }
                }
            }
        }

        Repeater {
            // Each sample's steps, where it is, whether its done steps go back, and its room.
            model: [0, 1, 2].map(current => [section.steps, current, true, K.Tokens.size.column]).concat([[["What", "Why", "Yours", "Try it"], 3, true, K.Tokens.size.column]], ["Go", section.longLabel, Samples.translated(section.longLabel)].map(label => [["What for", "Your apps", label], 2, true, K.Tokens.size.column]), [[["Pick", "Go"], 1, true, K.Tokens.size.column], [["One", "Two", "Three", "Four", "Five"], 2, true, K.Tokens.size.column], [["Go", "Your apps", "Go"], 1, false, section.roomy]])

            Room {
                id: room

                required property var modelData

                across: room.modelData[3]

                K.Stepper {
                    steps: room.modelData[0]
                    current: room.modelData[1]
                    backs: room.modelData[2]
                }
            }
        }
    }
}
