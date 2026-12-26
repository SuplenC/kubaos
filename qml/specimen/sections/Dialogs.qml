import QtQuick
import KubaOS.Components as K

// The components page's "Dialogs" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/dialogs.rs` draws with `kubaos-ui`, box for box:
// the Dialog and Scrim mockup page's samples, with its words, each over its scrim in a room.
K.Section {
    id: root

    // KubaOS's mark, Kōbō's too.
    readonly property url mark: Qt.resolvedUrl("../../../crates/kubaos-kobo/assets/logo/kubaos-mark.svg")

    title: "Dialogs"
    description: "A question over a dimmed screen, raised to step 3, with the keyboard kept inside until it is answered."

    // A dialog over its scrim in a room as wide as it is with `space.s32` either side: a picture,
    // already there, that leaves the keyboard where it is.
    component Room: K.Scrim {
        implicitWidth: K.Tokens.size.dialog + 2 * K.Tokens.space.s32
        hugging: true
        still: true
    }

    // Forty files to delete, in a room as tall as the smallest window, which caps it: its middle
    // scrolls, `down` of the way.
    component Long: Room {
        id: long

        property real down: 0

        hugging: false
        fillWidth: false
        implicitHeight: K.Tokens.size.app_min_height

        K.Dialog {
            takesFocus: false
            tone: "Danger"
            caller: "Files"
            glyph: "folder"
            title: "Delete 40 files?"
            body: "These go for good, not to the bin:"
            lists: Array.from({
                length: 40
            }, (_, n) => `holiday-${String(n + 1).padStart(2, "0")}.jpg`)
            contentY: Math.round(travel * long.down)
            bar: K.ButtonBar {
                antagonists: [
                    K.Button {
                        text: "Cancel"
                        focused: true
                    }
                ]
                protagonists: [
                    K.Button {
                        text: "Delete 40 files"
                        icon: "warning"
                    }
                ]
            }
        }
    }

    K.Stack {
        gap: K.Tokens.space.s24

        Room {
            K.Dialog {
                takesFocus: false
                caller: "KubaOS"
                picture: root.mark
                title: "Restart now?"
                body: "Everything open closes. I'll be back in a few seconds."
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Restart"
                            icon: "restart_alt"
                            focused: true
                        },
                        K.Button {
                            text: "Shut down"
                            icon: "power_settings_new"
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "KubaOS"
                picture: root.mark
                title: "Restart now?"
                body: "Everything open closes."
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Restart"
                            icon: "restart_alt"
                            focused: true
                        },
                        K.Button {
                            text: "Shut down"
                            icon: "power_settings_new"
                        }
                    ]
                }
            }
        }

        Long {}

        Long {
            down: 0.5
        }

        Long {
            down: 1
        }

        Room {
            K.Dialog {
                takesFocus: false
                tone: "Danger"
                caller: "Kōbō"
                picture: root.mark
                title: "Last chance"
                body: "Everything on Samsung SSD 990 PRO (nvme0n1, 2 TB) gets erased. There's no undo."
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                            focused: true
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Erase and install"
                            icon: "warning"
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "KubaOS"
                glyph: "admin_panel_settings"
                title: "Authentication required"
                body: "Installing btop needs your password."
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Authenticate"
                        }
                    ]
                }

                K.Labelled {
                    label: "Password for Kuba"

                    K.Field {
                        icon: "key"
                        secret: true
                        focused: true
                    }
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "KubaOS"
                glyph: "admin_panel_settings"
                title: "Authentication required"
                body: "Installing btop needs your password."
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Authenticate"
                        }
                    ]
                }

                K.Labelled {
                    label: "Password for Kuba"
                    note: "That didn't work. Fat fingers? Try again."
                    invalid: true

                    K.Field {
                        text: "hunter"
                        cursorPosition: 6
                        icon: "key"
                        secret: true
                        focused: true
                        status: "Invalid"
                    }
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "KubaOS"
                glyph: "admin_panel_settings"
                title: "Authentication required"
                body: "Installing btop needs your password."
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Authenticate"
                            enabled: false
                        }
                    ]
                }

                K.Labelled {
                    label: "Password for Kuba"

                    K.Field {
                        icon: "key"
                        secret: true
                        focused: true
                    }
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "Kōbō"
                picture: root.mark
                title: "Power off or restart?"
                body: "Nothing has been written to any disk yet."
                busy: "Powering off…"
                turning: false
                turned: 0.7
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Power off"
                            icon: "power_settings_new"
                        },
                        K.Button {
                            text: "Restart"
                            icon: "restart_alt"
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "backup.sh"
                title: "Backup"
                body: "Backup finished: 12,480 files, 38.2 GB, in 4 min 12 s."
                bar: K.ButtonBar {
                    protagonists: [
                        K.Button {
                            text: "OK"
                            focused: true
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "Lutris"
                title: "Lutris"
                body: "Wine 9.0 is not installed. The game may not start."
                kind: "Warning"
                bar: K.ButtonBar {
                    protagonists: [
                        K.Button {
                            text: "OK"
                            focused: true
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "Steam"
                picture: Qt.resolvedUrl("../../../design/mockups/src/assets/apps/steam.svg")
                title: "Steam - Fatal Error"
                body: "Steam requires the 32-bit graphics driver, which is missing or broken."
                kind: "Error"
                bar: K.ButtonBar {
                    protagonists: [
                        K.Button {
                            text: "OK"
                            focused: true
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "update.sh"
                title: "Restart"
                body: "Updates are installed. Restart now?"
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Restart"
                            focused: true
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "KubaOS"
                picture: Qt.resolvedUrl("../../../branding/png/kubaos-icon-128.png")
                title: "Restart"
                body: "Updates are installed. Restart now?"
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Restart"
                            focused: true
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "update.sh"
                title: "Restart"
                body: "Updates are installed. Restart now?"
                timeout: 30
                remaining: 18
                counting: false
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Restart"
                            focused: true
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                body: "Wine could not find a Gecko package, which is needed for applications embedding HTML. Install it?"
                kind: "Warning"
                bar: K.ButtonBar {
                    protagonists: [
                        K.Button {
                            text: "OK"
                            focused: true
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "backup.sh"
                title: "Backup"
                body: "nvme0n1   2.0 TB   41% used\nsda       4.0 TB   87% used"
                noWrap: true
                bar: K.ButtonBar {
                    protagonists: [
                        K.Button {
                            text: "OK"
                            focused: true
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "backup.sh"
                title: "Backup"
                body: 'Installed <b>14 updates</b>, <i>one needs a restart</i>. Notes at <a href="https://kubaos.dev/notes">kubaos.dev/notes</a> &amp; in the log.'
                markup: true
                bar: K.ButtonBar {
                    protagonists: [
                        K.Button {
                            text: "OK"
                            focused: true
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "KubaOS"
                picture: root.mark
                title: "Restart now to finish installing the updates you downloaded?"
                body: "Everything open closes. I'll be back in a few seconds."
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Restart"
                            icon: "restart_alt"
                            focused: true
                        },
                        K.Button {
                            text: "Shut down"
                            icon: "power_settings_new"
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "KubaOS"
                picture: root.mark
                title: "Restart now?"
                body: "Everything open closes, and anything you haven't saved is lost. The updates install while the screen is dark, and I'll be back in about a minute."
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Restart"
                            icon: "restart_alt"
                            focused: true
                        },
                        K.Button {
                            text: "Shut down"
                            icon: "power_settings_new"
                        }
                    ]
                }
            }
        }

        Room {
            K.Dialog {
                takesFocus: false
                caller: "KubaOS"
                picture: root.mark
                title: "Restart now?"
                body: "Everything open closes, and anything you haven't saved is lost. The updates install while the screen is dark, and I'll be back in about a minute."
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Restart and install the updates"
                            icon: "restart_alt"
                            focused: true
                        },
                        K.Button {
                            text: "Shut down"
                            icon: "power_settings_new"
                        }
                    ]
                }
            }
        }
    }
}
