pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "counters.js" as Data

// The "Shell only" page's counters' parts that float over their sheet, as their mockup page draws
// them (`design/mockups/src/pages/shell/counters.ts`): a counter's menu, Auto reset in
// its place as it reads, can't read and is ticked, and the prompts for a counter's stop and for a
// new counter's name.
K.Section {
    id: root

    readonly property string phrases: "Try “every day at 9”, “mondays 8am”, “every 2 hours”, “1st of the month”"
    // Auto reset for each sample: what is typed, its note, whether Enter found it unreadable, and
    // the counter whose choices it ticks.
    readonly property var autos: [{
            typed: "whenever I feel like it",
            note: root.phrases,
            counter: Data.COUNTERS[1]
        }, {
            typed: "whenever I feel like it",
            note: `Can't read that. ${root.phrases}`,
            invalid: true,
            counter: Data.COUNTERS[1]
        }, {
            typed: "",
            note: root.phrases,
            counter: Data.COUNTERS[3]
        }, {
            typed: "",
            note: root.phrases,
            counter: Data.COUNTERS[1]
        }]
    // The prompts: label, what is typed, and why it can't be taken.
    readonly property var prompts: [["When it reaches", "8", ""], ["When it reaches", "0", "A whole number, 1 or more."], ["New counter", "Counter 2", ""], ["New counter", "", "A name can't be empty."]]

    title: "Counters' menus and prompts"
    description: "A counter's menu, Auto reset in its place as it can't read what is typed, can't take it, and ticks Never or When it reaches, and the prompts for a stop and for a new counter's name."

    K.Flow {
        gap: K.Tokens.space.s24

        K.Popover {
            menu: true
            fixedWidth: K.Tokens.size.menu

            K.Menu {
                entries: Data.menuEntries(Data.COUNTERS[1])
            }
        }

        Repeater {
            model: root.autos

            K.Popover {
                id: auto

                required property var modelData

                menu: true
                fixedWidth: K.Tokens.size.menu

                K.Stack {
                    fill: true

                    K.Menu {
                        entries: [
                            {
                                text: "Back",
                                icon: "arrow_back"
                            }
                        ]
                    }

                    K.MenuItem {
                        separator: true
                    }

                    K.Prompt {
                        inMenu: true
                        label: "When it resets"
                        text: auto.modelData.typed
                        focused: true
                        invalid: auto.modelData.invalid ?? false
                        check: typed => auto.modelData.invalid ? auto.modelData.note : ""
                        note: typed => auto.modelData.note
                        Component.onCompleted: selectValue()
                    }

                    K.MenuItem {
                        separator: true
                    }

                    K.Menu {
                        entries: Data.autoEntries(auto.modelData.counter)
                    }
                }
            }
        }

        Repeater {
            model: root.prompts

            K.Prompt {
                required property var modelData

                label: modelData[0]
                text: modelData[1]
                focused: true
                invalid: modelData[2] !== ""
                check: typed => modelData[2]
                Component.onCompleted: selectValue()
            }
        }
    }
}
