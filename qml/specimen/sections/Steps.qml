import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Steps" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/steps.rs` draws with `kubaos-ui`, box for box. The
// Step mockup page's samples, with its words, in the rooms it draws them in.
K.Section {
    id: section

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real roomy: Math.floor(1070.4 * section.dpr) / section.dpr
    readonly property real railRoom: K.Tokens.size.rail - 2 * K.Tokens.space.s12
    readonly property real column: K.Tokens.size.column
    readonly property var reboot: ({
            status: "action",
            actionLabel: "Reboot",
            actionIcon: "restart_alt"
        })
    readonly property string longSummary: "Unlock the disk, sudo and the lock screen with a finger on the laptop's reader, and keep the password for when it fails."
    // First boot's cards as steps: to do, done, waiting on a reboot, and waiting.
    readonly property var cards: [
        {
            title: "Fingerprint",
            subtitle: "Unlock with a finger on the laptop's reader.",
            icon: "fingerprint",
            status: "done"
        },
        {
            title: "YubiKey",
            subtitle: "Touch the key to unlock the disk and sudo.",
            icon: "key",
            selected: true
        },
        Object.assign({
            title: "Secure Boot",
            subtitle: "Enroll the key, then turn it on in the firmware.",
            icon: "lock"
        }, section.reboot),
        {
            title: "Snapshots",
            subtitle: "Roll back a bad update from the boot menu.",
            icon: "schedule",
            words: "Waiting",
            wordsIcon: "schedule"
        }
    ]
    // Kōbō's screens as steps: done, the current one, and those to come.
    readonly property var screens: [
        {
            title: "Language",
            icon: "language",
            status: "done"
        },
        {
            title: "Network",
            icon: "wifi",
            status: "done"
        },
        {
            title: "Disk",
            icon: "storage",
            status: "current"
        },
        {
            title: "Account",
            icon: "person"
        },
        {
            title: "Install",
            icon: "download"
        }
    ]
    readonly property var network: ({
            title: "Network",
            icon: "wifi",
            status: "done",
            box: "rail",
            mark: true
        })
    // The states table's rows, and the shapes shown with the signs off.
    readonly property var rows: [
        {
            title: "YubiKey",
            subtitle: "Touch the key to unlock the disk.",
            icon: "key"
        },
        {
            title: "Fingerprint",
            subtitle: "Unlock with a finger.",
            icon: "fingerprint",
            status: "done"
        },
        Object.assign({
            title: "Secure Boot",
            subtitle: "Enroll the key, then turn it on.",
            icon: "lock"
        }, section.reboot)
    ]

    // `spec` in the state `state` of the page's states table.
    function inState(spec: var, state: string, row: int): var {
        const selected = state === "selected";
        const shown = Object.assign({}, spec, {
            pressable: true,
            failed: state === "error",
            focused: state === "lit" || state === "signs-off",
            preview: state === "pressed" ? "pressed" : "",
            signs: state === "signs-off" ? 0 : K.Look.signs
        });
        if (selected && row === 0)
            shown.status = "current";
        else if (selected)
            shown.selected = true;
        return shown;
    }

    title: "Steps"
    description: "One step of a flow: Kōbō's rail and first boot's checklist; failed; one line and two; each state resting, lit, pressed, selected and failed, and with the signs off; a subtitle short, long and translated; no symbol, other words, and a whole rail."

    // A step as `spec` says.
    component Shown: K.Step {
        required property var spec

        title: spec.title
        subtitle: spec.subtitle ?? ""
        icon: spec.icon ?? ""
        status: spec.status ?? "todo"
        actionLabel: spec.actionLabel ?? ""
        actionIcon: spec.actionIcon ?? ""
        words: spec.words ?? ""
        wordsIcon: spec.wordsIcon ?? ""
        mark: spec.mark ?? false
        box: spec.box ?? "well"
        selected: spec.selected ?? false
        failed: spec.failed ?? false
        pressable: spec.pressable ?? false
        focused: spec.focused ?? false
        preview: spec.preview ?? ""
        signs: spec.signs ?? K.Look.signs
    }

    // Steps in Kōbō's rail: marks at their end, back to back, the first two taking a press where
    // `pressable`. Its id is no name a step has: inside the delegate a step's own `rail` would
    // answer for it, which the step's `spec` sets.
    component Rail: Room {
        id: railSample

        required property var steps
        property bool pressable: false

        across: section.railRoom

        K.Stack {
            fill: true

            Repeater {
                model: railSample.steps

                Shown {
                    required property var modelData
                    required property int index

                    spec: Object.assign({}, modelData, {
                        box: "rail",
                        mark: true,
                        pressable: railSample.pressable && index < 2
                    })
                }
            }
        }
    }

    // Steps in a list's well, each taking a press.
    component Checklist: Room {
        id: checklist

        required property var steps

        across: section.column

        K.List {
            Repeater {
                model: checklist.steps

                Shown {
                    required property var modelData

                    spec: Object.assign({}, modelData, {
                        pressable: true
                    })
                }
            }
        }
    }

    // One step in a room.
    component One: Room {
        id: one

        required property var spec

        across: one.spec.box === "rail" ? section.railRoom : section.column

        Shown {
            spec: one.spec
        }
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Rail {
            steps: section.screens
            pressable: true
        }

        Checklist {
            steps: section.cards
        }

        Rail {
            steps: section.screens
        }

        Rail {
            steps: section.screens.slice(0, 4).map(each => Object.assign({}, each, {
                        status: "done"
                    })).concat([
                {
                    title: "Install",
                    icon: "download",
                    failed: true,
                    status: "current"
                }
            ])
        }

        One {
            spec: ({
                    title: "Language",
                    icon: "language",
                    status: "done"
                })
        }

        One {
            spec: ({
                    title: "Fingerprint",
                    subtitle: "Unlock with a finger on the laptop's reader.",
                    icon: "fingerprint"
                })
        }

        Repeater {
            // Each state of each row, then the rows with the signs off. Qt's JavaScript has no
            // `flatMap`.
            model: ["rest", "lit", "pressed", "selected", "error"].reduce((all, state) => all.concat(section.rows.concat([section.network]).map((spec, row) => section.inState(spec, state, row))), []).concat(section.rows.concat([section.network]).map((spec, row) => section.inState(spec, "signs-off", row)))

            One {
                required property var modelData

                spec: modelData
            }
        }

        Repeater {
            model: ["Unlock with a finger.", section.longSummary, Samples.translated(section.longSummary)]

            One {
                required property var modelData

                spec: ({
                        title: "Fingerprint",
                        subtitle: modelData,
                        icon: "fingerprint"
                    })
            }
        }

        One {
            spec: ({
                    title: "Account"
                })
        }

        Checklist {
            steps: [
                {
                    title: "Snapshots",
                    subtitle: "Roll back a bad update.",
                    icon: "schedule",
                    words: "Running",
                    wordsIcon: "progress_activity"
                },
                {
                    title: "Fingerprint",
                    subtitle: "No reader on this machine.",
                    icon: "fingerprint",
                    words: "Not here"
                }
            ]
        }

        One {
            spec: Object.assign({
                pressable: true
            }, section.network)
        }

        Checklist {
            steps: section.cards.slice(0, 2)
        }

        Rail {
            steps: section.screens.slice(2, 4)
        }

        Checklist {
            across: section.roomy
            steps: [
                {
                    title: "Fingerprint",
                    subtitle: "Unlock with a finger.",
                    icon: "fingerprint",
                    status: "done"
                }
            ].concat(section.cards.slice(1))
        }
    }
}
