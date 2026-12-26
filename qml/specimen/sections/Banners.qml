import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Banners" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/banners.rs` draws with `kubaos-ui`, box for box. The
// Banner mockup page's samples, with its words, in the rooms it draws them in.
K.Section {
    id: section

    readonly property var titles: ["Last chance.", "Last chance to not fuck this up. Everything on Samsung 990 Pro (nvme0n1, 2 TB) gets erased."]
    readonly property var bodies: ["There's no undo.", "All 3 partitions, Windows 11 included. There's no undo, and nothing on it comes back."]
    readonly property string erased: "All 3 partitions, Windows 11 included. There's no undo."
    readonly property string battery: "12% left. Plug the damn thing in."
    readonly property string spaces: "[Super] [Tab] goes to the next workspace."
    readonly property string resize: "Hold [Super] and drag with the right button to resize a window from anywhere on it; the left button moves it."
    // A feed's words, which name no keys: its brackets are words.
    readonly property string feed: "Gusts of 70 km/h [Bft 8] from the west."
    readonly property string overview: "Drag a window with the left button, a whole workspace with the right button."
    // How far the held samples' bars are.
    readonly property real held: 0.4

    title: "Banners"
    description: "A message that matters on the page itself, with what to do about it inside: info, a warning, danger and a tip, each a rail of its tone down the same flat box; small outside a card, and a line inside one."

    // A banner in a column of text's room.
    component Plain: Room {
        across: K.Tokens.size.column
    }

    component Beside: K.Banner {
        icon: "storage"
        title: "KubaOS goes into the free space on Samsung 990 Pro (nvme0n1, 2 TB)."
        body: "Windows 11 stays where it is."
    }

    component Battery: K.Banner {
        tone: "Warning"
        icon: "battery_1_bar"
        title: section.battery
    }

    // Erasing, with Back and the button that erases.
    component Erase: K.Banner {
        tone: "Danger"
        icon: "warning"
        title: section.titles[1]
        body: section.erased
        antagonists: [
            K.Button {
                text: "Back"
            }
        ]
        protagonists: [
            K.Button {
                text: "Hold to erase and install"
                icon: "download"
            }
        ]
    }

    // What Kōbō's Last chance holds, erasing, its button held to `held`.
    component Erasing: Erase {
        property alias held: timed.value

        foot: [
            K.ProgressBar {
                id: timed

                danger: true
            }
        ]
    }

    // The same going into the free space.
    component Installing: Beside {
        property alias held: timed.value

        antagonists: [
            K.Button {
                text: "Back"
            }
        ]
        protagonists: [
            K.Button {
                text: "Hold to install"
                icon: "download"
            }
        ]
        foot: [
            K.ProgressBar {
                id: timed
            }
        ]
    }

    component TipLine: K.Banner {
        tone: "Tip"
        size: "Line"
        icon: "lightbulb"
        body: section.spaces
    }

    component Tip: K.Banner {
        tone: "Tip"
        size: "Small"
        icon: "lightbulb"
        title: "Tip"
        body: section.spaces
    }

    K.Stack {
        fill: true
        gap: K.Tokens.space.s24

        Erasing {}

        K.Flow {
            gap: K.Tokens.space.s24

            Plain {
                Beside {
                    icon: "info"
                }
            }

            Plain {
                Battery {
                    body: "The install takes about ten minutes."
                }
            }

            Plain {
                K.Banner {
                    tone: "Danger"
                    icon: "warning"
                    title: section.titles[1]
                    body: section.erased
                }
            }

            Plain {
                Tip {
                    body: section.resize
                }
            }

            Plain {
                Battery {}
            }

            Plain {
                K.Banner {
                    tone: "Warning"
                    icon: "key"
                    title: "Enroll the key before you turn Secure Boot on"
                    body: "Turn it on first and the machine won't boot KubaOS."
                    paragraphs: ["Reboot into the firmware's setup, enroll the key from the USB stick, then turn Secure Boot on.", "Your password is asked for on the next boot."]
                }
            }

            Plain {
                K.Banner {
                    icon: "info"
                    title: "Reporting a problem?"
                    body: "Copy every fact on this page as text."
                    aside: [
                        K.Button {
                            text: "Copy all"
                            kind: "Tonal"
                            size: "Sm"
                            icon: "content_paste"
                        }
                    ]
                }
            }

            Plain {
                Tip {}
            }

            Plain {
                TipLine {}
            }

            Plain {
                TipLine {
                    body: section.resize
                }
            }

            Plain {
                TipLine {
                    body: section.overview
                }
            }

            Plain {
                TipLine {
                    icon: ""
                }
            }

            Plain {
                Battery {
                    protagonistKinds: ["Tonal"]
                    protagonists: [
                        K.Button {
                            text: "Install anyway"
                        }
                    ]
                }
            }

            Plain {
                K.Banner {
                    tone: "Warning"
                    icon: "warning"
                    title: "Strong wind until 18:00"
                    body: section.feed
                    plain: true
                }
            }

            Room {
                across: K.Tokens.size.find

                TipLine {
                    body: section.resize
                }
            }

            Repeater {
                model: [0, section.held]

                Room {
                    id: installing

                    required property real modelData

                    across: K.Tokens.size.app_min_width

                    Installing {
                        held: installing.modelData
                    }
                }
            }

            Repeater {
                model: [[section.titles[1], section.erased, 0], [section.titles[1], section.erased, section.held], [section.titles[0], section.erased, 0], [Samples.translated(section.titles[1]), section.erased, 0], [section.titles[1], section.bodies[0], 0], [section.titles[1], section.bodies[1], 0], [section.titles[1], Samples.translated(section.bodies[1]), 0]]

                Room {
                    id: erasing

                    required property var modelData

                    across: K.Tokens.size.app_min_width

                    Erasing {
                        title: erasing.modelData[0]
                        body: erasing.modelData[1]
                        held: erasing.modelData[2]
                    }
                }
            }

            Room {
                across: K.Tokens.size.app_min_width

                Erase {
                    title: section.titles[0]
                    body: section.bodies[0]
                }
            }
        }
    }
}
