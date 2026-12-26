import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Tasks" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/tasks.rs` draws with `kubaos-ui`, box for box. The
// Task mockup page's samples, with its words, in the rooms it draws them in.
K.Section {
    id: section

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real roomy: Math.floor(1070.4 * section.dpr) / section.dpr
    readonly property var open: ({
            before: "Open it",
            line: "Super + Space"
        })
    readonly property var wifi: ({
            before: "Try",
            typed: "wifi",
            after: ", then Enter",
            line: "A setting, no Settings app"
        })
    readonly property string longLine: "Sums answer as you type, units and currencies too, and Enter copies the answer"

    function sum(line: string): var {
        return {
            before: "Try",
            typed: "12*7",
            line: line
        };
    }

    title: "Tasks"
    description: "Things to try, ticked once done: words alone, something to type, done, a list of three with one done and with two, and a line short, long and translated, then wrapping in a window."

    // One task in its room.
    component One: Room {
        id: one

        required property var modelData

        across: one.modelData[1] ?? K.Tokens.size.panel

        K.Task {
            before: one.modelData[0].before
            typed: one.modelData[0].typed ?? ""
            after: one.modelData[0].after ?? ""
            line: one.modelData[0].line
            done: one.modelData[0].done ?? false
        }
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: [[section.open], [section.wifi], [Object.assign({
                            done: true
                        }, section.wifi)]]

            One {
            }
        }

        Repeater {
            // First boot's Try it, one done and two.
            model: [[true, false, false], [true, true, false]]

            Room {
                id: three

                required property var modelData

                across: K.Tokens.size.panel

                K.Stack {
                    gap: K.Tokens.space.s12
                    fill: true

                    Repeater {
                        model: [section.open, section.wifi, section.sum("Sums answer as you type")]

                        K.Task {
                            required property var modelData
                            required property int index

                            before: modelData.before
                            typed: modelData.typed ?? ""
                            after: modelData.after ?? ""
                            line: modelData.line
                            done: three.modelData[index]
                        }
                    }
                }
            }
        }

        Repeater {
            model: ["Sums", section.longLine, Samples.translated(section.longLine)].map(line => [section.sum(line)]).concat([[section.sum("Sums answer as you type"), section.roomy]])

            One {
            }
        }
    }
}
