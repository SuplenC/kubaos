import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Prompts" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/prompts.rs` draws with `kubaos-ui`, box for box.
K.Section {
    id: root

    readonly property string longName: "Times I reached for the phone before getting out of bed this week"
    readonly property string longRule: "every Monday at 8 in the morning"
    readonly property string phrases: "Try “every day at 9”, “mondays 8am”, “every 2 hours”, “1st of the month”"
    readonly property string empty: "A name can't be empty."
    readonly property string whole: "A whole number, 0 or more."

    title: "Prompts"
    description: "One value asked for in a popover, a menu wide: its label and Enter, the field with all of it selected, its note. It floats under the text it changes, or sits inside a menu."

    K.Grid {
        columns: 3
        gap: K.Tokens.space.s24

        Repeater {
            model: [["Rename", "Coffee", ""], ["Rename", "", ""], ["Rename", "", root.empty], ["Set value", "3", ""], ["Set value", "", ""], ["Set value", "3.5", root.whole], ["Rename", root.longName, ""], ["Rename", Samples.translated(root.longName), ""]]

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

        // Auto reset's menu, its type box a prompt between its separators.
        Repeater {
            model: [["every day at 9", "Resets every day at 9:00. Next: tomorrow, Fri 13 Nov, 9:00"], ["", root.phrases], ["whenever", `Can't read that. ${root.phrases}`, true], ["daily", "Resets every day at 0:00. Next: tomorrow, Fri 13 Nov, 0:00"], [root.longRule, root.phrases], [Samples.translated(root.longRule), root.phrases]]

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
                        text: auto.modelData[0]
                        focused: true
                        invalid: auto.modelData[2] ?? false
                        check: typed => auto.modelData[2] ? auto.modelData[1] : ""
                        note: typed => auto.modelData[1]
                        Component.onCompleted: selectValue()
                    }

                    K.MenuItem {
                        separator: true
                    }

                    K.Menu {
                        entries: [
                            {
                                text: "Never",
                                checkable: true
                            },
                            {
                                text: "When it reaches",
                                value: "10",
                                checkable: true
                            }
                        ]
                    }
                }
            }
        }
    }
}
