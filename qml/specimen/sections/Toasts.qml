import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Toasts" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/toasts.rs` draws with `kubaos-ui`, box for box. The
// Toast mockup page's samples, with its words, at the bottom of the surface it draws them on.
K.Section {
    id: section

    readonly property string longWords: "Copied the path of the file you saved to Downloads this morning."
    // Each one's words, its symbol and the key that undoes it.
    readonly property var samples: [["Saved.", "", []], ["Copied. Evidence secured.", "check", []], ["Forgot Home 5G.", "", ["Ctrl+Z", "Undo"]], ["Copied.", "check", []], ["Copied.", "", []], [section.longWords, "", []], [Samples.translated(section.longWords), "", []]]

    title: "Toasts"
    description: "One line saying what just happened, at the bottom of the surface it happened in: alone, with a symbol, with the keys that undo it, long and translated."

    // A little of a toast's surface.
    component Surface: Rectangle {
        implicitWidth: K.Tokens.size.column
        implicitHeight: K.Tokens.space.s64 + K.Tokens.space.s32
        radius: K.Tokens.radius.surface
        color: K.Tokens.color.surface_container_low
    }

    K.Flow {
        gap: K.Tokens.space.s24

        // The surface's actions, which a toast confirms.
        Surface {
            K.Row {
                x: K.Tokens.space.s24
                y: K.Tokens.space.s24
                gap: K.Tokens.space.s8
                align: "centre"

                K.Button {
                    text: "Copy the path"
                    kind: "Tonal"
                    size: "Sm"
                }

                K.Button {
                    text: "Forget Home 5G"
                    kind: "Text"
                    size: "Sm"
                }
            }
        }

        Repeater {
            model: section.samples

            Surface {
                id: surface

                required property var modelData

                K.Toast {
                    x: K.Look.centre(surface.width - width, dpr)
                    y: surface.height - K.Tokens.space.s24 - height
                    width: implicitWidth
                    height: implicitHeight
                    room: surface.implicitWidth - K.Tokens.space.s24 * 2
                    text: surface.modelData[0]
                    icon: surface.modelData[1]
                    undo: surface.modelData[2]
                }
            }
        }
    }
}
