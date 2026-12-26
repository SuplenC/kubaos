import QtQuick
import KubaOS.Components as K

// A message that matters on the page itself, with what to do about it inside: `kubaos-ui`'s
// `banner::banner`. Every tone is the same flat box (`Status`), one container role above what it
// lies on; its tone is the rail down its start side and its symbol.
//
// Regular, a page's: the symbol on the title's first line, 16 from a `subheading` title over `body`
// lines, which wrap; its button bar 16 under the words, or one button beside them at the end
// (`aside`); its foot, a held button's bar, 16 under the rest. Small, outside a card: the symbol
// and the title in the tone over `small` lines. Line, inside a card under the row it is about: the
// rail and one `small` sentence alone. Any line names keys as `[Key]`, each a keycap where it
// stands, unless it is `plain`.
Item {
    id: root

    // `Info`, `Warning`, `Danger` or `Tip`.
    property string tone: "Info"
    // `Regular`, `Small` or `Line`.
    property string size: "Regular"
    // Its symbol; a Line may go without.
    property string icon: ""
    // A Line has none.
    property string title: ""
    // The line under the title, or a Line's one line; empty, the title stands alone.
    property string body: ""
    // More of the body, a paragraph each, 4 apart: the steps of what to do.
    property list<string> paragraphs
    // Its words as they are, a `[…]` in them words and never a key: words from outside, such as a
    // feed's, which name no keys.
    property bool plain: false
    // The role it lies on, by its name.
    property string on: "surface"
    // Its button bar's buttons and the kinds it names, as `ButtonBar` takes them.
    property alias protagonists: bar.protagonists
    property alias antagonists: bar.antagonists
    property alias protagonistKinds: bar.protagonistKinds
    // Its button bar's size, `Md` or `Sm`: a banner in a card of small buttons holds small ones.
    property alias barSize: bar.size
    // One button beside the words in place of a bar under them.
    property alias aside: asideSlot.data
    // A line across the foot: how far a held button is.
    property alias foot: footSlot.data

    // How wide a Regular one's words run, for words fitted to it.
    readonly property real wordsWidth: words.width
    readonly property bool fillWidth: true
    readonly property bool regular: root.size === "Regular"
    readonly property bool small: root.size === "Small"
    readonly property string neon: ({
            Warning: "warning",
            Danger: "error",
            Tip: "cold"
        })[root.tone] ?? "primary"
    readonly property color ink: Tokens.color[root.neon]
    readonly property var lines: [root.body, ...root.paragraphs].filter(said => said !== "")
    readonly property var probe: ({
            role: "component",
            name: "Banner",
            variant: root.regular ? root.tone : `${root.tone} ${root.size}`,
            fixed: {
                width: false,
                height: false,
                holds: true
            }
        })

    implicitHeight: box.implicitHeight

    function relayout(): void {
        box.relayout();
    }

    K.Status {
        id: box

        width: root.width
        height: implicitHeight
        tone: root.neon
        size: root.size
        fill: K.Look.above(root.on)

        K.Stack {
            visible: root.size !== "Line"
            fill: true
            gap: root.small ? Tokens.space.s12 : Tokens.space.s16

            K.Row {
                id: beside

                visible: root.regular
                fill: true
                gap: Tokens.space.s16
                align: "centre"
                // Without a button beside them the words are all it holds.
                probe: asideSlot.visible ? {
                    role: "layout",
                    axis: "x",
                    gap: Tokens.space.s16,
                    align: "centre"
                } : null

                K.Row {
                    fill: true
                    gap: Tokens.space.s16

                    K.Icon {
                        name: root.icon
                        size: Tokens.type.subheading.icon
                        color: root.ink
                    }

                    K.Stack {
                        id: words

                        fill: true
                        gap: Tokens.space.s4

                        K.Sentence {
                            text: root.title
                            style: Tokens.type.subheading
                            plain: root.plain
                        }

                        Repeater {
                            model: root.regular ? root.lines : []

                            K.Sentence {
                                required property string modelData

                                text: modelData
                                color: Tokens.color.on_surface_variant
                                plain: root.plain
                            }
                        }
                    }
                }

                K.Slot {
                    id: asideSlot

                    visible: asideSlot.children.length > 0
                }
            }

            K.Stack {
                visible: root.small
                fill: true
                gap: Tokens.space.s4

                K.Row {
                    gap: Tokens.space.s8
                    align: "centre"

                    K.Icon {
                        visible: root.icon !== ""
                        name: root.icon
                        size: Tokens.type.label.icon
                        color: root.ink
                    }

                    K.Text {
                        text: root.title
                        style: Tokens.type.label
                        color: root.ink
                    }
                }

                Repeater {
                    model: root.small ? root.lines : []

                    K.Sentence {
                        required property string modelData

                        text: modelData
                        style: Tokens.type.small
                        color: Tokens.color.on_surface_variant
                        plain: root.plain
                    }
                }
            }

            K.ButtonBar {
                id: bar

                visible: bar.protagonists.length > 0
                hangs: false
                tone: root.tone === "Danger" ? "Danger" : "Normal"
            }

            K.Slot {
                id: footSlot

                visible: footSlot.children.length > 0
                fill: true
            }
        }

        K.Row {
            visible: root.size === "Line"
            fill: true
            gap: Tokens.space.s8

            // Two device pixels shorter than a line: a symbol's ink is heaviest at its foot, and
            // set dead on the line's middle it looks low beside the words.
            Item {
                id: symbol

                visible: root.icon !== ""
                implicitWidth: Tokens.type.small.icon
                implicitHeight: Tokens.size.keycap + Tokens.space.s4 - 2 * K.Look.hairline(box.dpr)

                K.Icon {
                    y: K.Look.centre(symbol.implicitHeight - height, box.dpr)
                    name: root.icon
                    size: Tokens.type.small.icon
                    color: root.ink
                }
            }

            K.Sentence {
                text: root.size === "Line" ? root.body : ""
                style: Tokens.type.small
                color: Tokens.color.on_surface_variant
                evenLines: true
                plain: root.plain
            }
        }
    }
}
