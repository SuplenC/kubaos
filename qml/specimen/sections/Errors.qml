import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Errors" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/errors.rs` draws with `kubaos-ui`, box for box.
// The `ErrorBlock` mockup page's samples, with its words.
K.Section {
    id: section

    readonly property string message: "Fuck. The disk is busy."
    readonly property string hint: "Something still has /dev/nvme0n1 mounted. Unmount it and try again."
    readonly property string command: "sgdisk --zap-all /dev/nvme0n1 exited 2: Problem opening /dev/nvme0n1 for reading! Error is 16 (Device or resource busy)."
    readonly property string commandHint: "The log has the gory details. Try again, or save it and go read it."
    readonly property string longMessage: "Fuck. Couldn't partition /dev/nvme0n1: something still has it mounted, so the table can't be rewritten."
    readonly property string longHint: "Unmount it in a terminal and try again, or save the log and go read it: it has the gory details."
    readonly property string shortHint: "Try again."
    readonly property var errors: [[section.command, section.commandHint], [section.longMessage, section.hint], [Samples.translated(section.longMessage), section.hint], [section.message, section.shortHint], [section.message, section.longHint], [section.message, Samples.translated(section.longHint)], [section.message, section.shortHint], [section.longMessage, section.longHint]]

    title: "Errors"
    description: "What broke and what to do next, its rail lit in the error colour, with the screen's actions and the log behind it; a long message a step down; words long and translated."

    // The failed screen's actions under an error.
    component OnScreen: K.Stack {
        id: screen

        property string toggle

        fill: true
        gap: K.Tokens.space.s16

        K.ErrorBlock {
            message: section.message
            hint: section.hint
        }

        K.Row {
            gap: K.Tokens.space.s12
            align: "centre"

            K.Button {
                text: screen.toggle
                kind: "Text"
                icon: "terminal"
            }

            K.Fill {
            }

            K.Button {
                text: "Save log"
                kind: "Tonal"
                icon: "save"
            }

            K.Button {
                text: "Try again"
                icon: "restart_alt"
            }
        }
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Room {
            across: K.Tokens.size.column

            K.Stack {
                fill: true
                gap: K.Tokens.space.s16

                OnScreen {
                    toggle: "Hide log"
                }

                K.Log {
                    lines: Samples.install
                }
            }
        }

        Room {
            across: K.Tokens.size.column

            OnScreen {
                toggle: "Show log"
            }
        }

        Repeater {
            model: section.errors

            Room {
                id: error

                required property var modelData

                across: K.Tokens.size.column

                K.ErrorBlock {
                    message: error.modelData[0]
                    hint: error.modelData[1]
                }
            }
        }
    }
}
