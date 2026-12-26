import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Collapsibles" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/collapsibles.rs` draws with `kubaos-ui`, box for
// box. The Collapsible mockup page's samples, with its words, in the room it draws them in.
K.Section {
    id: section

    // A panel's body: the system monitor's width less its padding.
    readonly property real across: K.Tokens.size.panel - 2 * K.Tokens.containerPadding(K.Tokens.size.panel)
    readonly property string shortTitle: "Hyprland · pid 1203"
    readonly property string longTitle: "firefox -contentproc · pid 4127 · Isolated Web Content"
    readonly property string shortSummary: "3 · 310 MB"
    readonly property string longSummary: "92 threads · 2.1 GB resident · 4 % CPU"
    readonly property string firefox: "firefox · pid 4127"
    readonly property var threads: ["firefox", "Gecko_IOThread", "Timer", "Socket Thread", "JS Watchdog", "Backgro~Pool #1", "Backgro~Pool #2", "DOM Worker", "ImageIO", "Renderer", "Compositor", "Cache2 IO", "dconf worker", "gmain"]
    // The page's matrix: open, focused, how brightly the signs burn (or the scene's), pressed,
    // enabled, and the rail's own state.
    readonly property var states: [false, true].reduce((all, open) => all.concat([[open, false, -1, "", true, ""], [open, true, -1, "", true, ""], [open, true, 0, "", true, ""], [open, false, -1, "pressed", true, ""], [open, false, -1, "", false, ""]]), []).concat([[true, false, -1, "", true, "lit"], [true, false, 0, "", true, "lit"], [true, false, -1, "", true, "pressed"]])
    // Closed ones: title, summary, enabled.
    readonly property var closed: [["kdeconnectd · pid 2210", "3 devices", true], ["systemd · pid 1", "", false], [section.longTitle, "", true], [Samples.translated(section.longTitle), "", true], [section.shortTitle, section.longSummary, true], [section.shortTitle, Samples.translated(section.longSummary), true]]

    title: "Collapsibles"
    description: "A titled part that opens to show more: closed and open, resting, focused, focused with the signs off, pressed and disabled; its rail lit, with the signs off and pressed; then what it holds, and its words long and translated."

    component Line: K.Text {
        style: K.Tokens.type.small
        color: K.Tokens.color.on_surface_variant
    }

    // A process's details: its command and what it is doing.
    component Details: K.Stack {
        fill: true
        gap: K.Tokens.space.s4

        K.Text {
            text: "/usr/lib/firefox/firefox -contentproc"
            style: K.Tokens.type.mono
            color: K.Tokens.color.on_surface_variant
        }

        Line {
            text: "kuba · sleeping · 92 threads · 2.1 GB"
        }
    }

    // A process's details and what can be done to it.
    component Actions: K.Stack {
        fill: true
        gap: K.Tokens.space.s12

        Details {}

        K.Row {
            gap: K.Tokens.space.s8
            align: "centre"

            K.Button {
                text: "Stop"
                kind: "Tonal"
                size: "Sm"
            }

            K.Button {
                text: "End"
                kind: "Text"
                size: "Sm"
            }
        }
    }

    // One in the page's room, holding a process's details.
    component Part: Room {
        id: part

        property alias title: collapsible.title
        property alias summary: collapsible.summary
        property alias open: collapsible.open
        property alias focused: collapsible.focused
        property alias preview: collapsible.preview
        property alias railPreview: collapsible.railPreview
        property alias signs: collapsible.signs

        across: section.across

        K.Collapsible {
            id: collapsible

            title: section.shortTitle
            enabled: part.enabled

            Details {}
        }
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: section.states

            Part {
                required property var modelData

                summary: section.shortSummary
                open: modelData[0]
                focused: modelData[1]
                signs: modelData[2] < 0 ? K.Look.signs : modelData[2]
                preview: modelData[3]
                enabled: modelData[4]
                railPreview: modelData[5]
            }
        }

        Part {}

        Part {
            open: true
        }

        Part {
            title: section.firefox
        }

        Part {
            title: section.firefox
            open: true
        }

        Room {
            across: section.across

            K.Collapsible {
                title: section.shortTitle
                open: true

                Line {
                    text: "kuba · running · 18 threads · 310 MB"
                }
            }
        }

        Room {
            across: section.across

            K.Collapsible {
                title: section.firefox
                open: true

                Actions {}
            }
        }

        Repeater {
            model: ["", "lit"]

            Room {
                id: railed

                required property string modelData

                across: section.across

                K.Collapsible {
                    title: section.firefox
                    summary: "12 · 4.1 GB"
                    open: true
                    railPreview: railed.modelData

                    Actions {}
                }
            }
        }

        Room {
            across: section.across

            K.Collapsible {
                title: section.firefox
                summary: "14 · 2.1 GB"
                open: true

                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s4

                    Repeater {
                        model: section.threads

                        Line {
                            required property string modelData
                            required property int index

                            text: `${4127 + index} · ${modelData} · sleeping`
                        }
                    }
                }
            }
        }

        Repeater {
            model: section.closed

            Part {
                required property var modelData

                title: modelData[0]
                summary: modelData[1]
                enabled: modelData[2]
            }
        }
    }
}
