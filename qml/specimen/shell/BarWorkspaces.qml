pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// The "Shell only" page's workspaces and the Command menu button: the Workspaces page's samples
// and the Bar page's (`design/mockups/src/pages/shell/workspaces-page.ts`, `bar.ts`), with their
// words.
K.Section {
    id: root

    readonly property var forms: [
        {
            marks: "dotdash"
        },
        {
            marks: "numbers"
        },
        {
            marks: "numbers",
            kanji: true
        },
        {
            marks: "numbers",
            kanji: true,
            onlyCurrent: true
        },
        {
            marks: "dots"
        },
        {
            marks: "dashes"
        }
    ]
    readonly property var own: root.group(0, 2, "")
    readonly property var desk: root.group(1, 1, "Desk")

    // A group of `count` workspaces with windows, borrowed when its `block` is past the first, and
    // its `+`.
    function group(block: int, count: int, name: string): var {
        return {
            block,
            borrowed: block > 0,
            name,
            spaces: Array.from({
                length: count
            }, (_, at) => ({
                        id: block * 10 + at + 1,
                        number: at + 1,
                        occupied: true,
                        urgent: false
                    })),
            plus: count < 10 ? block * 10 + count + 1 : 0
        };
    }

    // `of`, its last workspace with no windows.
    function emptied(of: var): var {
        const spaces = [...of.spaces];
        spaces[spaces.length - 1] = Object.assign({}, spaces[spaces.length - 1], {
            occupied: false
        });
        return Object.assign({}, of, {
            spaces
        });
    }

    // `of`, its third workspace asking for attention.
    function urgent(of: var): var {
        return Object.assign({}, of, {
            spaces: of.spaces.map(space => Object.assign({}, space, {
                        urgent: space.number === 3
                    }))
        });
    }

    title: "Workspaces"
    description: "The bar's workspaces in each mark, resting and with the pointer on the third; one urgent; one group, an unnamed one, three, one workspace and ten; then the Command menu button resting, hovered, pressed and open."

    component Spaces: GlassStrip {
        property alias groups: spaces.groups
        property alias active: spaces.active
        property alias marks: spaces.marks
        property alias kanji: spaces.kanji
        property alias onlyCurrent: spaces.onlyCurrent
        property alias preview: spaces.preview
        property alias hintAbove: spaces.hintAbove

        K.Workspaces {
            id: spaces

            groups: [root.own, root.desk]
            active: 2
            pointed: 3
            tooltip: "Workspaces"
        }
    }

    K.Stack {
        gap: K.Tokens.space.s16

        Repeater {
            model: ["", "hovered", "pressed", "above"]

            K.Flow {
                id: line

                required property string modelData

                gap: K.Tokens.space.s16

                Repeater {
                    model: root.forms

                    Spaces {
                        required property var modelData

                        marks: modelData.marks
                        kanji: modelData.kanji === true
                        onlyCurrent: modelData.onlyCurrent === true
                        preview: line.modelData === "above" ? "hovered" : line.modelData
                        hintAbove: line.modelData === "above"
                    }
                }
            }
        }

        K.Flow {
            gap: K.Tokens.space.s16

            Repeater {
                model: root.forms

                Spaces {
                    required property var modelData

                    groups: [root.group(0, 4, ""), root.group(1, 2, "Desk")]
                    marks: modelData.marks
                    kanji: modelData.kanji === true
                    onlyCurrent: modelData.onlyCurrent === true
                }
            }
        }

        K.Flow {
            gap: K.Tokens.space.s16

            Repeater {
                model: ["dotdash", "dashes", "numbers", "dots"]

                Spaces {
                    required property string modelData

                    groups: [root.urgent(root.group(0, 4, "")), root.group(1, 2, "Desk")]
                    marks: modelData
                }
            }
        }

        K.Flow {
            gap: K.Tokens.space.s16

            Spaces {
                groups: [root.own]
            }

            Spaces {
                groups: [root.group(0, 4, ""), root.group(1, 2, "Desk")]
                preview: "hovered"
            }

            Spaces {
                groups: [root.own, root.group(1, 1, "")]
                preview: "hovered"
            }

            Spaces {
                groups: [root.own, root.group(1, 1, "Living room")]
                preview: "hovered"
            }

            Spaces {
                groups: [root.own, root.desk, root.group(2, 1, "TV")]
            }

            Spaces {
                groups: [root.emptied(root.group(0, 1, ""))]
                active: 1
            }

            Spaces {
                groups: [root.emptied(root.group(0, 4, ""))]
                active: 4
            }

            Spaces {
                groups: [root.emptied(root.group(0, 10, ""))]
                active: 4
            }
        }

        K.Flow {
            gap: K.Tokens.space.s16

            Repeater {
                model: ["", "pressed", "open", "hovered"]

                GlassStrip {
                    id: button

                    required property string modelData

                    K.CommandButton {
                        open: button.modelData === "open"
                        preview: button.modelData === "open" ? "" : button.modelData
                        tooltip: "Command menu  ·  SUPER+Space"
                    }
                }
            }
        }
    }
}
