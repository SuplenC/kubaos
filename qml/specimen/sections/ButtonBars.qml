import QtQuick
import KubaOS.Components as K

// The components page's "Button bars" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/button_bars.rs` draws with `kubaos-ui`, box for box.
// The Button bar mockup page's samples, with its words, in the rooms it draws them in: a dialog's
// and a panel's; last, one of each set in as a dialog sets it, which the page draws inside its
// dialogs.
K.Section {
    id: section

    // The room a dialog gives its bar: its width less its padding on both sides.
    readonly property real dialogRoom: K.Tokens.size.dialog - 2 * K.Tokens.space.s32
    // The room a panel's body gives it: the panel's width less the container's padding on both
    // sides.
    readonly property real panelRoom: K.Tokens.size.panel - 2 * K.Tokens.containerPadding(K.Tokens.size.panel)

    title: "Button bars"
    description: "The row that ends a surface: antagonists at the start, protagonists at the end, each led by one."

    K.Row {
        gap: K.Tokens.space.s48

        K.Stack {
            gap: K.Tokens.space.s24

            BarRoom {
                width: section.dialogRoom

                K.ButtonBar {
                    protagonists: [
                        K.Button {
                            text: "Done"
                        }
                    ]
                }
            }

            BarRoom {
                width: section.dialogRoom

                K.ButtonBar {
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
            }

            BarRoom {
                width: section.dialogRoom

                RestartBar {
                    lead: "Restart"
                }
            }

            BarRoom {
                width: section.dialogRoom

                K.ButtonBar {
                    protagonists: [
                        K.Button {
                            text: "Save"
                        },
                        K.Button {
                            text: "Save as"
                        },
                        K.Button {
                            text: "Copy and close"
                        }
                    ]
                }
            }

            BarRoom {
                width: section.dialogRoom

                K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Close"
                        },
                        K.Button {
                            text: "Close and forget"
                        },
                        K.Button {
                            text: "Delete"
                            wears: "Error"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Save"
                        }
                    ]
                }
            }

            BarRoom {
                width: section.dialogRoom

                K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Close"
                        },
                        K.Button {
                            text: "Close and forget"
                        },
                        K.Button {
                            text: "Delete"
                            wears: "Error"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Save"
                        },
                        K.Button {
                            text: "Save as"
                        },
                        K.Button {
                            text: "Copy and close"
                        }
                    ]
                }
            }

            BarRoom {
                width: section.dialogRoom

                EraseBar {}
            }

            BarRoom {
                width: section.dialogRoom

                RestartBar {
                    lead: "Restart and install the updates"
                }
            }

            BarRoom {
                width: section.dialogRoom

                RestartBar {
                    lead: "Réštárt áñd íñštáll thé üpdátéš Réštárt áñd íñštáll"
                }
            }

            BarRoom {
                width: section.dialogRoom

                K.ButtonBar {
                    inset: true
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
            }

            // A bar that hugs its buttons, at the start of the same room.
            Item {
                implicitWidth: section.dialogRoom
                implicitHeight: hugged.height

                RestartBar {
                    id: hugged

                    width: hugged.natural
                    lead: "Restart"
                }
            }
        }

        K.Stack {
            gap: K.Tokens.space.s24

            BarRoom {
                width: section.panelRoom

                K.ButtonBar {
                    size: "Sm"
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Connect"
                        }
                    ]
                }
            }

            BarRoom {
                width: section.panelRoom

                EraseBar {}
            }

            BarRoom {
                width: section.panelRoom

                RestartBar {
                    lead: "Restart and install the updates"
                }
            }
        }
    }

    // A room of a set width for one bar, which takes all of it.
    component BarRoom: Item {
        default property alias bar: holder.data

        implicitWidth: width
        implicitHeight: holder.childrenRect.height

        Item {
            id: holder

            width: parent.width
            onChildrenChanged: {
                for (const kid of holder.children)
                    kid.width = Qt.binding(() => holder.width);
            }
        }
    }

    // Cancel and two protagonists, the lead saying `lead`.
    component RestartBar: K.ButtonBar {
        id: restart

        property string lead

        antagonists: [
            K.Button {
                text: "Cancel"
            }
        ]
        protagonists: [
            K.Button {
                text: restart.lead
                icon: "restart_alt"
            },
            K.Button {
                text: "Shut down"
                icon: "power_settings_new"
            }
        ]
    }

    // A Danger lead naming what it destroys.
    component EraseBar: K.ButtonBar {
        tone: "Danger"
        antagonists: [
            K.Button {
                text: "Cancel"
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
