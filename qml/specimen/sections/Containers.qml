pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Pages and containers" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/containers.rs` draws with `kubaos-ui`, box for box.
// The Page and Container mockup page's samples, with its words.
K.Section {
    id: section

    readonly property string longTitle: "Appearance, wallpapers and the colours they bring"
    // Each title, and how many lines it takes in a panel.
    readonly property var titles: [["Appearance", 1], [section.longTitle, 3], [Samples.translated(section.longTitle), 5]]
    // How tall the page's samples are: half an app's least height.
    readonly property real tall: K.Tokens.size.app_min_height / 2

    title: "Pages and containers"
    description: "A whole page at each step of the container's padding, and a clear one over a surface of its own; a toolbar's band and a panel's body; a window's bar over its page; a page's title long and translated."

    // A room of a set size for one page.
    component Sized: Item {
        id: sized

        required property real across
        property real down: section.tall
        default property Item page

        function relayout(): void {
            sized.page.relayout();
        }

        implicitWidth: sized.across
        implicitHeight: sized.down
        children: [sized.page]

        Binding {
            target: sized.page
            property: "width"
            value: sized.across
        }

        Binding {
            target: sized.page
            property: "height"
            value: sized.down
        }
    }

    component Appearance: K.Header {
        accent: "外観"
        title: "Appearance"
        subtitle: "Make it yours."
    }

    component Content: K.Stack {
        fill: true
        gap: K.Tokens.space.s24

        Appearance {
        }

        K.Text {
            text: "The page's body, where its sections go."
            color: K.Tokens.color.on_surface_variant
        }
    }

    component Filled: K.Page {
        Content {
        }
    }

    component Band: K.Container {
        K.Row {
            fill: true
            gap: K.Tokens.space.s8
            align: "centre"
            topPadding: K.Tokens.space.s16
            bottomPadding: K.Tokens.space.s16

            K.Button {
                text: "Back"
                kind: "Text"
                size: "Sm"
            }

            K.Button {
                text: "Save"
                size: "Sm"
            }
        }
    }

    // A window's bar over its page.
    component Barred: Room {
        id: barred

        K.Stack {
            fill: true

            Band {
            }

            K.Divider {
            }

            Sized {
                across: barred.across

                Filled {
                }
            }
        }
    }

    K.Flow {
        gap: K.Tokens.space.s32

        Sized {
            across: K.Tokens.size.column

            Filled {
            }
        }

        Item {
            id: over

            function relayout(): void {
                clear.relayout();
            }

            implicitWidth: clear.implicitWidth
            implicitHeight: clear.implicitHeight

            Rectangle {
                anchors.fill: parent
                color: K.Tokens.color.surface_container_low
            }

            Sized {
                id: clear

                across: K.Tokens.size.column

                K.Page {
                    clear: true

                    Content {
                    }
                }
            }
        }

        Sized {
            across: K.Tokens.size.panel

            Filled {
            }
        }

        Room {
            across: K.Tokens.size.panel

            Band {
            }
        }

        Room {
            across: K.Tokens.size.panel

            K.Container {
                K.Stack {
                    fill: true
                    gap: K.Tokens.space.s8
                    topPadding: K.Tokens.space.s16
                    bottomPadding: K.Tokens.space.s16

                    K.Text {
                        text: "Wi-Fi"
                        style: K.Tokens.type.heading
                    }

                    K.Text {
                        text: "Home network · secured"
                        color: K.Tokens.color.on_surface_variant
                    }
                }
            }
        }

        Repeater {
            model: section.titles

            Sized {
                id: titled

                required property var modelData
                readonly property real words: K.Tokens.type.accent.line + titled.modelData[1] * K.Tokens.type.title.line + K.Tokens.type.body.line

                across: K.Tokens.size.panel
                down: Math.max(section.tall, K.Tokens.space.s32 + titled.words + K.Tokens.space.s8 + K.Tokens.space.s24)

                K.Page {
                    K.Stack {
                        fill: true
                        gap: K.Tokens.space.s24

                        Appearance {
                            title: titled.modelData[0]
                        }
                    }
                }
            }
        }

        Barred {
            across: K.Tokens.size.column
        }

        Barred {
            across: K.Tokens.size.app_min_width
        }

        Sized {
            across: K.Tokens.size.app_width - K.Tokens.size.sidebar

            Filled {
            }
        }

        Barred {
            across: 2 * K.Tokens.size.column + K.Tokens.space.s32
        }
    }
}
