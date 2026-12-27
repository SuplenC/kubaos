import QtQuick
import KubaOS.Components as K
import "../sections/samples.js" as Samples

// The "Shell only" page's `ListDetail`: the Command menu's samples on the mockups' ListDetail page
// (`design/mockups/src/pages/templates/list-detail.ts`), with their words.
K.Section {
    id: root

    readonly property string longTitle: "Files, the file manager that opens where you last were"
    readonly property var open: ({
            title: "Open",
            keys: ["↵"]
        })
    // A Full HD screen, a 1080p laptop's at 1.25, which has the pane too, and one too narrow for it:
    // resolutions, which the panel is measured by.
    readonly property size full: Qt.size(1920, 1080)
    readonly property size laptop: Qt.size(1536, 864)
    readonly property size narrow: Qt.size(1280, 800)

    title: "ListDetail"
    description: "The Command menu: its Results beside the selected one, on the first row and on the second; with no pane, as tall as its screen and three rows; a title too long for its row, and translated; nothing found, on two screens; one Result; and the Action panel."

    // The Results for "fi", the second one's title as given.
    function results(files: string): var {
        return [root.result("Firefox", 2, "Web browser", "public", "Application", [root.open, {
                    title: "Open in a new window",
                    keys: ["⌃", "↵"]
                }, {
                    title: "Forget",
                    keys: ["⌃", "D"]
                }]), root.result(files, 2, "Browse the disk", "folder", "Application · fi", [root.open, {
                    title: "Open the home folder",
                    keys: ["⌃", "H"]
                }]), root.result("Neon flicker: off", [[5, 6], [7, 8]], "", "bolt", "Setting", [
                {
                    title: "Turn it on",
                    keys: ["↵"]
                }
            ], "↵ Turn on"), root.result("Find on screen", 2, "Search what's showing", "travel_explore", "Command", [root.open], "↵ Run"), root.result("Fingerprint", 2, "First boot's card", "fingerprint", "Setting", [root.open], "↵ Open"), root.result("Fix the clock", 2, "Sync with the network", "schedule", "Command", [root.open], "↵ Run"), root.result("Flight mode", 1, "Every radio off", "wifi_off", "Setting", [root.open], "↵ Turn on"), root.result("Fan curve", 1, "System monitor", "mode_fan", "Setting", [root.open], "↵ Open")];
    }

    // A Result whose title the query matched in the runs `lit`, each its start and end; a number is
    // the one run from its start.
    function result(title: string, lit: var, subtitle: string, icon: string, kind: string, actions: var, hints: var): var {
        return {
            key: title,
            title: title,
            matched: (typeof lit === "number" ? [[0, lit]] : lit).map(([start, end]) => ({
                        start: start,
                        end: end
                    })),
            subtitle: subtitle,
            unavailable: "",
            icon: icon,
            kind: kind,
            actions: actions.map(action => Object.assign({
                    group: ""
                }, action)),
            hints: hints ?? "↵ Open · ⌃K Actions"
        };
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Sample {
            rows: root.results("Files")
        }

        Sample {
            rows: root.results("Files")
            current: 1
        }

        Sample {
            screen: root.narrow
            rows: root.results("Files")
        }

        Sample {
            screen: root.narrow
            few: 3
            rows: root.results("Files")
        }

        Sample {
            rows: root.results(root.longTitle)
            current: 1
        }

        Sample {
            rows: root.results(Samples.translated(root.longTitle))
            current: 1
        }

        Sample {
            query: "fiq"
            rows: []
        }

        Sample {
            screen: root.full
            query: "fiq"
            rows: []
        }

        Sample {
            query: "firef"
            rows: root.results("Files").slice(0, 1)
        }

        // The Command menu's Action panel, half its panel's width.
        K.Popover {
            menu: true
            // design-allow(size): half the panel on a Full HD screen.
            fixedWidth: 480

            K.Menu {
                activeFocusOnTab: false
                currentIndex: 0
                entries: [
                    {
                        text: "Open",
                        shortcut: ["↵"]
                    },
                    {
                        text: "Open in new window",
                        shortcut: ["⌃", "↵"]
                    },
                    {
                        text: "Copy path",
                        shortcut: ["⌃", "⇧", "C"]
                    },
                    {
                        text: "Forget",
                        shortcut: ["⌃", "⇧", "⌫"]
                    },
                    {
                        separator: true
                    },
                    {
                        text: "Pin to the top",
                        shortcut: ["⌃", "P"]
                    },
                    {
                        separator: true
                    },
                    {
                        text: "Search the web for it"
                    }
                ]
            }
        }
    }

    component Sample: K.ListDetail {
        id: sample

        property size screen: root.laptop
        property var rows: []
        property int current: 0
        property string query: "fi"
        readonly property var picked: sample.rows[sample.current] ?? null

        screenWidth: sample.screen.width
        screenHeight: sample.screen.height
        empty: sample.rows.length === 0
        emptyTitle: "No results"
        emptyBody: "Nothing matches that. Fewer letters, or check the spelling."
        Component.onCompleted: sample.show(sample.picked, false)

        head: K.Field {
            icon: "search"
            placeholder: "Search apps, projects and windows. Sums work too"
            text: sample.query
            activeFocusOnTab: false
        }

        list: K.ListRows {
            id: rows

            anchors.fill: parent
            topMargin: K.Tokens.space.s12
            bottomMargin: K.Tokens.space.s12
            activeFocusOnTab: false
            currentIndex: sample.current
            // Every row is made, the ones past the well's foot too, as the mockup has them.
            cacheBuffer: sample.pitch * sample.maxRows
            model: sample.rows

            delegate: K.ListRow {
                required property var modelData
                required property int index

                width: rows.width
                title: modelData.title
                matched: modelData.matched
                subtitle: modelData.subtitle
                icon: modelData.icon
                tile: true
                tall: true
                clear: true
                tight: true
                selected: ListView.isCurrentItem
            }
        }

        foot: K.KeyHints {
            y: K.Look.centre(parent.height - height, sample.dpr)
            room: parent.width
            text: sample.paneShown ? "↑↓ Select · ⌃K Actions · Esc Clear" : sample.picked?.hints ?? ""
        }
    }
}
