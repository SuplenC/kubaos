import QtQuick
import KubaOS.Components as K
import "sections" as S

// The specimen's components page, drawn with `KubaOS.Components`: the same page
// `kubaos-specimen` draws with `kubaos-ui` (`crates/kubaos-specimen/src/pages/components.rs` and
// the bar above it), box for box, so the cross-toolkit test can hold the two to the same frame and
// their screenshots can be laid side by side. Each section is a file of its own in sections/.
//
// `main.qml` lays the page out a part at a time: the bar and the header with no section, then
// each section alone, with no bar and no header, then, in the frames only, the bar and the header
// with the last two sections under them, so the gaps between them are held too, as
// `kubaos-specimen`'s `Part` does.
K.Stack {
    id: root

    // The scale the page is shown at, named in the bar.
    property real shownScale: 1
    // Whether the bar and the page's header are shown.
    property bool head: true
    // The first section shown: the one a part laid out alone shows, which its title names.
    readonly property Item firstSection: sections.children[0] ?? null

    fill: true

    // The bar above the page: the pages, then the mode and the scale it is shown at. A toolbar
    // band: the container padding at the sides, as the page under it, and a small control's room
    // above and below.
    K.Container {
        visible: root.head

        K.Row {
            gap: K.Tokens.space.s16
            align: "centre"
            fill: true
            topPadding: K.Tokens.space.s16
            bottomPadding: K.Tokens.space.s16

            K.Text {
                text: "KubaOS design specimen"
                style: K.Tokens.type.subheading
            }

            K.Row {
                gap: K.Tokens.space.s4
                align: "centre"

                Repeater {
                    model: ["Type", "Colour", "Space and shape", "Components", "Templates", "Icons", "Motion"]

                    K.Button {
                        required property string modelData

                        text: modelData
                        kind: modelData === "Components" ? "Tonal" : "Text"
                        size: "Sm"
                    }
                }
            }

            K.Fill {
            }

            K.KeyHints {
                hints: [["Tab", "next page"], ["← →", "pages"], ["M", "mode"]]
            }

            K.Chip {
                text: `${root.shownScale}×`
            }

            K.IconButton {
                icon: K.Tokens.mode === "dark" ? "light_mode" : "dark_mode"
                label: K.Tokens.mode === "dark" ? "Light mode" : "Dark mode"
                kind: "Text"
                size: "Sm"
            }
        }
    }

    K.Divider {
        visible: root.head
    }

    K.Page {
        K.Stack {
            gap: K.Tokens.space.s40

            K.Header {
                visible: root.head
                accent: "部品"
                title: "Components"
                subtitle: "The closed set: every kind and size, resting, hovered, pressed, focused and disabled."
            }

            K.Stack {
                id: sections

                visible: sections.children.length > 0
                gap: K.Tokens.space.s48

                // One file each under sections/, in the iced page's order
                // (`crates/kubaos-specimen/src/pages/components.rs`): a section adds its file and its
                // line in both.
                S.Buttons {
                }

                S.IconButtons {
                }

                S.ButtonBars {
                }

                S.Hints {
                }

                S.Fields {
                }

                S.Notes {
                }

                S.FocusRings {
                }

                S.Elevation {
                }

                S.Toggles {
                }

                S.Sliders {
                }

                S.Tabs {
                }

                S.Tiles {
                }

                S.IconTiles {
                }

                S.Badges {
                }

                S.Skeletons {
                }

                S.Lists {
                }

                S.ScrollingLists {
                }

                S.PageScroll {
                }

                S.Headers {
                }

                S.Containers {
                }

                S.Stacks {
                }

                S.Layouts {
                }

                S.Chips {
                }

                S.Keycaps {
                }

                S.RollingNumbers {
                }

                S.Figures {
                }

                S.Rings {
                }

                S.Marquees {
                }

                S.Pills {
                }

                S.Tooltips {
                }

                S.Shortcuts {
                }

                S.Cards {
                }

                S.ChoiceCards {
                }

                S.Sheets {
                }

                S.Backdrops {
                }

                S.Calendars {
                }

                S.Media {
                }

                S.PictureChoices {
                }

                S.Banners {
                }

                S.Steps {
                }

                S.Steppers {
                }

                S.Tasks {
                }

                S.OrderLists {
                }

                S.DescriptionLists {
                }

                S.Dialogs {
                }

                S.Toasts {
                }

                S.Progress {
                }

                S.ProgressPanels {
                }

                S.Meters {
                }

                S.EmptyStates {
                }

                S.Selects {
                }

                S.Menus {
                }

                S.Prompts {
                }

                S.Tables {
                }

                S.Collapsibles {
                }

                S.Errors {
                }

                S.Logs {
                }
            }
        }
    }
}
