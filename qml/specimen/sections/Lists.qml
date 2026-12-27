pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Lists" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/lists.rs` draws with `kubaos-ui`, box for box: the
// samples of the mockups' List page.
K.Section {
    id: root

    readonly property string longTitle: "English (United States, international with dead keys)"
    readonly property string longSubtitle: "Secured · WPA2 Enterprise · connected automatically"
    readonly property var english: root.layout("English (US)", "us", {
        accent: true,
        checked: true
    })
    readonly property var polish: root.layout("Polish", "Programmer", {
        checked: false
    })
    readonly property var japanese: root.layout("Japanese", "Kana", {
        checked: false
    })
    readonly property var hoshi: ({
            title: "Hoshi 5G",
            subtitle: "Connected · WPA2",
            subtitleIcon: "lock",
            icon: "wifi",
            checked: true
        })
    readonly property var kissa: ({
            title: "Kissa",
            subtitle: "Secured · WPA3",
            subtitleIcon: "lock",
            icon: "network_wifi_3_bar"
        })
    readonly property var station: ({
            title: "Station Free Wi-Fi",
            subtitle: "Open",
            icon: "network_wifi_1_bar",
            checked: false
        })
    readonly property var networks: [root.hoshi, root.and(root.kissa, {
            checked: false
        }), root.station]
    readonly property var bluetooth: ({
            title: "Bluetooth",
            subtitle: "2 connected",
            icon: "bluetooth"
        })
    readonly property var firefox: root.result("Firefox", "public", {
        subtitle: "Web browser",
        matched: [root.run(0, 3)],
        keys: ["Enter"]
    })
    readonly property var files: root.result("Files", "folder", {
        subtitle: "Browse the disk",
        matched: [root.run(0, 1), root.run(2, 3)],
        keys: ["Enter"]
    })
    readonly property var flicker: root.result("Neon flicker: off", "bolt", {
        matched: [root.run(5, 6)],
        keys: ["Enter"]
    })
    readonly property var shutDown: ({
            title: "Shut down",
            icon: "power_settings_new",
            danger: true
        })

    function and(row: var, more: var): var {
        return Object.assign({}, row, more);
    }

    function run(start: int, end: int): var {
        return {
            start,
            end
        };
    }

    // A keyboard layout: its symbol on a tile.
    function layout(title: string, subtitle: string, more: var): var {
        return root.and({
            title,
            subtitle,
            icon: "keyboard",
            tile: true
        }, more);
    }

    function disk(title: string): var {
        return {
            title,
            subtitle: "2 TB · NVMe",
            icon: "hard_drive",
            chips: [
                {
                    kind: "Accent",
                    text: "Default"
                }
            ],
            detail: "nvme0n1"
        };
    }

    function plain(title: string): var {
        return {
            title,
            icon: "keyboard",
            checked: false
        };
    }

    // The Command menu's Result: tall, tiled and tight, its key at its end.
    function result(title: string, icon: string, more: var): var {
        return root.and({
            title,
            icon,
            tile: true,
            tall: true,
            clear: true,
            tight: true
        }, more);
    }

    // A device that sends no name.
    function unnamed(title: string): var {
        return {
            title,
            subtitle: "Not paired",
            icon: "bluetooth",
            tile: true,
            checked: false
        };
    }

    function bones(share: real): var {
        return {
            loading: true,
            share
        };
    }

    function drawer(open: bool): var {
        return {
            drawer: "2 unnamed devices",
            open
        };
    }

    // Known and Nearby under their labels, the saved network forgettable, Nearby empty.
    function sections(saved: var): var {
        return [
            {
                label: "Known"
            }, root.hoshi, root.and(root.kissa, Object.assign({
                forgets: true
            }, saved)),
            {
                label: "Nearby",
                after: true
            },
            {
                note: "No other networks in range"
            }
        ];
    }

    // The kinds of well, as the List page's variants show them, then those with parts between
    // their rows: each `[rows, whether the list has the keyboard]`.
    function kinds(): var {
        return [[[root.and(root.english, {
                    selected: true
                }), root.polish, root.japanese, root.layout("German", "No dead keys", {
                    checked: false,
                    disabled: true
                })], true], [root.networks], [[
                {
                    title: "Wi-Fi",
                    subtitle: "Hoshi 5G",
                    icon: "wifi",
                    opens: true
                }, root.and(root.bluetooth, {
                    opens: true
                }),
                {
                    title: "Displays",
                    subtitle: "2 screens",
                    icon: "desktop_windows",
                    opens: true
                }
            ]], [[
                {
                    title: "Lock",
                    icon: "lock",
                    keys: ["Super", "L"]
                },
                {
                    title: "Sleep",
                    icon: "bedtime"
                },
                {
                    title: "Restart",
                    icon: "restart_alt"
                }, root.shutDown]], [[root.and(root.bluetooth, {
                    toggles: true,
                    on: true
                }),
                {
                    title: "Do not disturb",
                    icon: "notifications_off",
                    toggles: true
                }
            ]], [[root.disk("Samsung 990 Pro"),
                {
                    title: "WD Blue",
                    subtitle: "500 GB · SATA",
                    icon: "hard_drive",
                    chips: [
                        {
                            kind: "Neutral",
                            text: "Too small"
                        }
                    ],
                    detail: "sda"
                }
            ]], [[root.and(root.firefox, {
                    selected: true
                }), root.files, root.flicker]], [[root.bones(0.6), root.bones(0.45), root.bones(0.75)]], [root.sections({})], [[
                {
                    label: "Nearby"
                },
                {
                    note: "Discovery failed: the adapter is busy",
                    failed: true
                }
            ]], [[root.station, root.drawer(false)]], [[root.drawer(true), root.unnamed("4C:2F:9A:01:BE:77"), root.unnamed("D8:3A:DD:5E:10:C2")]], [root.sections({
                selected: true
            }), true], [[
                {
                    drop: true
                }, root.english, root.and(root.polish, {
                    lifted: true
                }), root.japanese]], [[root.layout("Polish", "pl", {
                    adds: true,
                    selected: true
                }), root.layout("Polish (legacy)", "pl(legacy)", {
                    adds: true
                })], true], [[...root.sections({}), root.drawer(false)]]];
    }

    // Rows with a tip and one without: a tip that fits its line, one that wraps, a tile's row.
    function tipped(tipSymbol: bool): var {
        return [
            {
                title: "Workspaces wrap around",
                subtitle: "Past the last, back to the first.",
                toggles: true,
                tipSymbol,
                tip: "[Super] [Tab] goes to the next workspace."
            },
            {
                title: "Resize by the edges",
                subtitle: "Drag a window's edge or corner to resize it.",
                toggles: true,
                on: true,
                tipSymbol,
                tip: "Hold [Super] and drag with the right button to resize a window from anywhere on it; the left button moves it."
            },
            {
                title: "Start on login",
                subtitle: "Files, Signal and Spotify",
                icon: "rocket_launch",
                tile: true,
                opens: true,
                tipSymbol,
                tip: "Press [Ctrl] [K] on an app in the Command menu to find Start on login among its actions."
            },
            {
                title: "Swipe between workspaces",
                subtitle: "Three fingers sideways step through them.",
                toggles: true,
                on: true
            }
        ];
    }

    // Wells of one row or two, and their words, long and translated.
    function few(): var {
        const titles = ["Polish", root.longTitle, Samples.translated(root.longTitle)];
        const subtitles = ["WPA2", root.longSubtitle, Samples.translated(root.longSubtitle)];
        const unpicked = root.and(root.kissa, {
            checked: false
        });
        return [[unpicked], [root.flicker], [unpicked, root.station], [root.firefox, root.files], [root.hoshi], [root.and(root.disk("Samsung 990 Pro"), {
                checked: false
            })], [root.result("Obscure tool", "deployed_code", {
                subtitle: "No icon of its own"
            })], [
            {
                title: "English (US)",
                checked: true
            },
            {
                title: "Polish",
                checked: false
            }
        ], [root.bones(0.6)], ...titles.map(title => [root.plain(title), root.plain("Polish")]), ...subtitles.map(subtitle => [
                {
                    title: "Hoshi 5G",
                    subtitle,
                    subtitleIcon: "lock",
                    icon: "wifi"
                }
            ]), ...titles.map(title => [root.disk(title)])];
    }

    // Each kind of row at rest, under the pointer, lit, lit with the signs off, pressed, picked and disabled.
    function states(): var {
        const rows = [root.plain("Polish"), root.and(root.bluetooth, {
                opens: true
            }), root.firefox, root.and(root.disk("Samsung 990 Pro"), {
                checked: false
            }), root.and(root.bluetooth, {
                toggles: true,
                on: true
            }), root.shutDown];
        const shown = [];
        for (const row of rows) {
            const lit = root.and(row, {
                selected: true
            });
            shown.push([row, false], [root.and(row, {
                    preview: "hovered"
                }), false], [lit, true], [lit, true, 0], [root.and(lit, {
                    preview: "pressed",
                    pointed: true
                }), true], ["checked" in row ? root.and(row, {
                    checked: true
                }) : row, false], [root.and(row, {
                    disabled: true
                }), false]);
        }
        return shown;
    }

    title: "Lists"
    description: "Rows in a well at the content radius, 8 inside, so the rows' corners are concentric in it. The focus tube lights the well's edge; the row the keyboard is on is lit, and a row the pointer put there is quiet. Two-line rows of every kind, one-line ones, rows in as many columns as fit, rows with a tip, the Command menu's, rows still being found, and the parts between them: labels, notes, a drawer's line and where a dragged row lands; then each kind of row under the pointer, lit, pressed, picked and disabled."

    K.Stack {
        fill: true
        gap: K.Tokens.space.s24

        K.Grid {
            columns: 3
            gap: K.Tokens.space.s24

            Repeater {
                model: root.kinds()

                ListWell {
                    required property var modelData

                    rows: modelData[0]
                    focused: modelData[1] ?? false
                }
            }
        }

        K.Grid {
            columns: 2
            gap: K.Tokens.space.s24

            Flowing {
                implicitWidth: K.Tokens.size.column
            }

            K.Stack {
                gap: K.Tokens.space.s24

                ListWell {
                    flush: true
                    focused: true
                    rows: [
                        {
                            title: "Coffee",
                            detail: "3",
                            selected: true
                        },
                        {
                            title: "Glasses of water",
                            detail: "128"
                        }
                    ]
                }

                Repeater {
                    model: root.networks

                    Item {
                        id: alone

                        required property var modelData

                        implicitWidth: K.Tokens.size.panel - K.Tokens.space.s16 * 2 - K.Tokens.space.s8 * 2
                        implicitHeight: lone.implicitHeight

                        SampleRow {
                            id: lone

                            width: alone.width
                            sample: alone.modelData
                        }
                    }
                }
            }
        }

        Flowing {
            implicitWidth: K.Tokens.size.column * 2
        }

        // With the tip's symbol, then without, each in a well a column wide and a narrow one.
        K.Grid {
            columns: 2
            gap: K.Tokens.space.s24

            Repeater {
                // Each width with the symbol and without it.
                model: [
                    {
                        symbol: true,
                        across: K.Tokens.size.column
                    },
                    {
                        symbol: true,
                        across: K.Tokens.size.find
                    },
                    {
                        symbol: false,
                        across: K.Tokens.size.column
                    },
                    {
                        symbol: false,
                        across: K.Tokens.size.find
                    }
                ]

                ListWell {
                    required property var modelData

                    implicitWidth: modelData.across
                    rows: root.tipped(modelData.symbol)
                }
            }
        }

        K.Grid {
            columns: 3
            gap: K.Tokens.space.s24

            Repeater {
                model: root.few()

                ListWell {
                    required property var modelData

                    rows: modelData
                }
            }
        }

        K.Grid {
            columns: 3
            gap: K.Tokens.space.s24

            Repeater {
                model: root.states()

                ListWell {
                    required property var modelData

                    rows: [modelData[0]]
                    focused: modelData[1]
                    signs: modelData[2] ?? K.Look.signs
                }
            }
        }
    }

    // The apps of a list that flows, ticked one in two.
    component Flowing: Item {
        id: sample

        function relayout(): void {
            flowing.relayout();
        }

        implicitHeight: flowing.implicitHeight

        K.List {
            id: flowing

            width: sample.width
            flow: true
            model: ["Firefox", "Signal", "Spotify", "Steam", "Krita", "Zed"].map((title, index) => ({
                        title,
                        subtitle: "One line about it",
                        icon: "check_circle",
                        tile: true,
                        checked: index % 2 === 0
                    }))

            delegate: SampleRow {
                required property var modelData

                sample: modelData
            }
        }
    }
}
