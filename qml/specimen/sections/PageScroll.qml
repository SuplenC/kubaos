import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Page scroll" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/page_scroll.rs` draws with `kubaos-ui`, box for box:
// the samples of the mockups' Scroll and HeaderFade page.
K.Section {
    id: section

    readonly property var lines: ["Screenshot saved to Pictures", "Firefox finished downloading kubaos-0.4.iso", "Battery at 20%: plug in soon", "Kissa asked to share your screen", "Updates installed: restart to finish", "Hoshi 5G connected", "Backup to the NAS done in 4 minutes", "Bluetooth: WH-1000XM5 connected", "Calendar: stand-up in 10 minutes", "Disk nearly full: 6 GB left"]
    readonly property string longLine: "Firefox finished downloading kubaos 0.4 x86_64 installer with everything.iso to Downloads"

    title: "Page scroll"
    description: "A panel's content taller than its room: at its top with its first control lit, scrolled halfway, to its end and a little, and content that fits. It reaches past its box into the room around it, so the lit control keeps its whole glow; away from its top, the gap under the header is clear and what scrolls into it fades out."

    K.Grid {
        columns: 2
        gap: K.Tokens.space.s24

        Panel {
            lit: true
        }

        // Half the way down, all of it and about a third of it.
        Panel {
            down: 44
        }

        Panel {
            down: 88
        }

        Panel {
            down: 28
        }

        Panel {
            lines: section.lines.slice(0, 3)
        }

        Panel {
            lines: ["Saved"].concat(section.lines.slice(1))
        }

        Panel {
            lines: [section.longLine].concat(section.lines.slice(1))
        }

        Panel {
            lines: [Samples.translated(section.longLine)].concat(section.lines.slice(1))
        }
    }

    // The notifications panel: its header, then `lines` under a button in a scroll six rows tall,
    // the header's fade between them.
    component Panel: Item {
        id: panel

        property var lines: section.lines
        property bool lit: false
        // How far down it is scrolled.
        property real down: 0
        readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

        implicitWidth: K.Tokens.size.panel
        implicitHeight: panelBody.implicitHeight + K.Tokens.space.s16 * 2

        Rectangle {
            width: K.Tokens.size.panel
            height: panel.implicitHeight
            radius: K.Tokens.radius.surface
            color: K.Tokens.color.surface
            border.width: K.Look.hairline(panel.dpr)
            border.color: K.Look.over(K.Look.sunken("soft"), color)
            clip: true

            K.Stack {
                id: panelBody

                x: K.Tokens.space.s16
                y: K.Tokens.space.s16
                width: parent.width - K.Tokens.space.s16 * 2
                fill: true
                gap: K.Tokens.space.s16

                K.Text {
                    text: "Notifications"
                    style: K.Tokens.type.heading
                }

                K.Scroll {
                    id: scroll

                    implicitHeight: K.Tokens.size.row * 6
                    roomAbove: K.Tokens.space.s16
                    roomBelow: K.Tokens.space.s16
                    headFade: true
                    contentY: panel.down

                    K.Stack {
                        // The thumb's room, at its end.
                        width: scroll.width - K.Tokens.space.s16
                        fill: true
                        room: width
                        gap: K.Tokens.space.s12

                        K.Button {
                            text: "Clear all"
                            kind: "Tonal"
                            size: "Sm"
                            focused: panel.lit
                        }

                        Repeater {
                            model: panel.lines

                            K.Text {
                                required property string modelData

                                text: modelData
                                style: K.Tokens.type.body
                                color: K.Tokens.color.on_surface_variant
                            }
                        }
                    }
                }
            }
        }
    }
}
