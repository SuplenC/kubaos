import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Notes" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/notes.rs` draws with `kubaos-ui`, box for box.
K.Section {
    title: "Notes"
    description: "The small line under a field: muted, or the error colour when the value is wrong."

    K.Stack {
        gap: K.Tokens.space.s16

        Repeater {
            model: [
                {
                    name: "A note",
                    short: "Optional.",
                    long: "Letters, digits and dashes, up to 63 characters: it names this computer to every device on your network.",
                    invalid: false
                },
                {
                    name: "An error note",
                    short: "Required.",
                    long: "That's not an email address: it needs an @ and a domain after it, like kuba@example.com. Typo?",
                    invalid: true
                }
            ]

            FieldShelf {
                id: shelf

                required property var modelData

                name: shelf.modelData.name

                Repeater {
                    model: [shelf.modelData.short, shelf.modelData.long, Samples.translated(shelf.modelData.long)]

                    FieldRoom {
                        id: place

                        required property string modelData

                        K.Note {
                            text: place.modelData
                            invalid: shelf.modelData.invalid
                        }
                    }
                }
            }
        }
    }
}
