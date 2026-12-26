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
    // The page's live sample: four with windows and Desk's two; and Desk full, ten.
    readonly property var live: [root.group(0, 4, ""), root.group(1, 2, "Desk")]
    readonly property var full: [root.group(0, 4, ""), root.group(1, 10, "Desk")]
    // The page's carries held still, and its menus: on workspace 3, or on a group, its delete held
    // `holding` of the way.
    readonly property var carries: [
        {
            groups: root.live,
            still: {
                id: 4,
                loose: true
            }
        },
        {
            groups: root.live,
            still: {
                id: 4,
                to: {
                    block: 0,
                    index: 1
                }
            }
        },
        {
            groups: root.live,
            still: {
                id: 4,
                to: {
                    block: 1,
                    index: 1
                }
            }
        },
        {
            groups: root.live,
            still: {
                id: 4,
                to: {
                    block: 1,
                    index: 2
                }
            }
        },
        {
            groups: root.full,
            still: {
                id: 3,
                over: 1
            }
        }
    ]
    readonly property var menus: [
        {
            workspace: 3,
            block: 0
        },
        {
            workspace: 0,
            block: 1
        },
        {
            workspace: 3,
            block: 0,
            holding: 0.6
        },
        {
            workspace: 0,
            block: 1,
            holding: 0.6
        },
        {
            workspace: 0,
            block: 0,
            holding: 0.6
        },
        {
            workspace: 3,
            block: 0,
            list: "group"
        },
        {
            workspace: 0,
            block: 0,
            list: "screen"
        },
        {
            workspace: 0,
            block: 1,
            list: "screen"
        },
        {
            workspace: 0,
            block: 0,
            screens: ["Laptop"]
        }
    ]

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

    // The menu of `on`, as the bar's builds it: a workspace's actions, then its group's; or the list
    // it opens, `on.list`, Back first. The screens are the laptop's and one external, this pill's
    // first, unless `on.screens`.
    function menuOf(on: var): var {
        const screens = on.screens ?? ["Laptop", "External 1"];
        const targets = on.block === 1 ? screens : screens.slice(1);
        if (on.list !== undefined)
            return [
                {
                    text: "Back",
                    icon: "arrow_back"
                },
                {
                    separator: true
                },
                ...(on.list === "group" ? ["Desk"] : targets).map(text => ({
                        text
                    }))
            ];
        const named = on.block === 0 ? "Group 1" : "Desk";
        const own = on.workspace > 0 ? [
            {
                heading: `Workspace ${on.workspace}`
            },
            {
                text: "Move to group",
                submenu: true
            },
            {
                text: "Close all windows"
            },
            {
                text: "Delete workspace",
                held: true
            },
            {
                separator: true
            }
        ] : [];
        const entries = [...own,
            {
                heading: on.workspace > 0 ? "This group" : named
            },
            {
                text: "Rename",
                enabled: on.block === 1
            },
            {
                text: "Move to screen",
                submenu: true,
                enabled: targets.length > 0
            },
            {
                text: "Delete group",
                held: true
            }
        ];
        if (on.holding === undefined)
            return entries;
        const held = entries.findIndex(entry => entry.held === true);
        entries[held] = Object.assign({}, entries[held], {
            reach: on.holding
        });
        return entries;
    }

    title: "Workspaces"
    description: "The bar's workspaces in each mark, resting and with the pointer on the third; one urgent; one group, an unnamed one, three, one workspace and ten; one carried, lifted, snapped onto 2, taken by Desk, onto Desk's ghost and refused by a full Desk; the menu on workspace 3 and on Desk, each delete held, Move to group open, Move to screen open on the screen's own group and on Desk, and off with one screen; Desk's name typed over; then the Command menu button resting, hovered, pressed and open."

    component Spaces: GlassStrip {
        property alias groups: spaces.groups
        property alias active: spaces.active
        property alias marks: spaces.marks
        property alias kanji: spaces.kanji
        property alias onlyCurrent: spaces.onlyCurrent
        property alias preview: spaces.preview
        property alias hintAbove: spaces.hintAbove
        property alias carryStill: spaces.carryStill
        property alias marked: spaces.marked
        property alias menuOpen: spaces.menuOpen
        property alias renaming: spaces.renaming
        readonly property Item workspaces: spaces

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
                model: root.carries

                Spaces {
                    required property var modelData

                    groups: modelData.groups
                    carryStill: modelData.still
                }
            }
        }

        // Each menu under the pill, its start at the cell or the `+` it opened on.
        K.Flow {
            gap: K.Tokens.space.s16

            Repeater {
                model: root.menus

                Item {
                    id: opened

                    required property var modelData
                    readonly property var entries: root.menuOf(opened.modelData)
                    readonly property int held: opened.entries.findIndex(entry => entry.reach !== undefined)
                    // What it opened on, as the page's: the workspace, a named group's name, or the
                    // last workspace of a group with none.
                    readonly property string under: opened.modelData.workspace > 0 ? `${opened.modelData.workspace}` : opened.modelData.block === 1 ? "label1" : "4"
                    readonly property var placed: strip.workspaces.layoutOf(strip.workspaces.entries).find(each => each.entry.key === opened.under)

                    implicitWidth: Math.max(strip.implicitWidth, menu.x + menu.implicitWidth)
                    implicitHeight: menu.y + menu.implicitHeight

                    Spaces {
                        id: strip

                        groups: root.live
                        marked: opened.modelData.workspace
                        menuOpen: true
                    }

                    K.Popover {
                        id: menu

                        x: K.Tokens.space.s12 + (opened.placed?.x ?? 0)
                        y: strip.height + K.Tokens.space.s12 - K.Tokens.space.s4
                        menu: true
                        fixedWidth: K.Tokens.size.menu

                        K.Menu {
                            currentIndex: opened.held
                            entries: opened.entries
                        }
                    }
                }
            }

            // Rename chosen: Desk's name typed over in place, all of it selected.
            Spaces {
                groups: root.live
                renaming: 1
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
