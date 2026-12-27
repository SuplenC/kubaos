pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Backdrops" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/backdrops.rs` draws with `kubaos-ui`, box for box. The
// Backdrop mockup page's samples, with its words, on screens as tall as its own and just wider than
// Kōbō's column, so two stand side by side.
K.Section {
    id: section

    readonly property url wallpaper: section.asset("wallpaper.jpg")
    readonly property string shortHero: "Let's fix this shit."
    readonly property string longHero: "Let's fix this shit, once and for all, properly this time."
    readonly property string shortLede: "Whatever's on here, it's had its chance."
    readonly property string longLede: "Whatever's on here, it's had its chance. Kuba's own Linux: a fast, keyboard-driven desktop for writing Rust all day without the OS getting in the way. I update when you say so, I never nag, and if you break me there's always a way back."
    readonly property string longDone: "Fixed, finally. You're very welcome, by the way."
    // PAM's message as the Polkit page asks it, short and long, and what it adds for anything but a
    // password: whom it is for.
    readonly property string asked: "Authentication is needed to run `/usr/bin/apt-get install btop' as the super user"
    readonly property string askedAs: `${section.asked}\nAs Jakub Wasilczyk`
    readonly property string shortMessage: "Authentication is needed to mount the disk."
    readonly property string longMessage: "Authentication is needed to run `/usr/bin/apt-get install btop' as the super user, so the package manager can write to the system's folders and leave a record of what it changed."
    // The Polkit page's prompts, in its order.
    readonly property list<var> prompts: [
        {},
        {
            message: section.askedAs,
            label: "Verification code"
        },
        {
            reader: false
        },
        {
            went: "unknown"
        },
        {
            cue: "Touch the fingerprint sensor"
        },
        {
            went: "again",
            cue: "Touch the fingerprint sensor"
        },
        {
            message: section.askedAs,
            label: "PIN",
            cue: "Touch the key to confirm the PIN"
        },
        {
            waiting: true
        },
        {
            reader: false,
            waiting: true
        },
        {
            went: "wrong"
        },
        {
            reader: false,
            went: "wrong"
        },
        {
            message: section.shortMessage
        },
        {
            message: section.longMessage
        },
        {
            message: Samples.translated(section.longMessage)
        },
        {
            narrow: true
        }
    ]
    readonly property string finished: "That's it. Done in 4 min 12 s. Pull the stick and reboot. Type the disk passphrase at boot and you're on the desktop as kuba."
    // The welcome's samples: its moment, its hero line and its lede.
    readonly property var welcomes: [["rest", section.shortHero, section.longLede], ["loading", section.shortHero, section.longLede], ["error", section.shortHero, section.longLede], ["rest", section.longHero, section.longLede], ["rest", Samples.translated(section.longHero), section.longLede], ["rest", section.shortHero, section.shortLede], ["rest", section.shortHero, Samples.translated(section.longLede)]]

    function asset(name: string): url {
        return Qt.resolvedUrl(`../../../crates/kubaos-kobo/assets/${name}`);
    }

    title: "Backdrops"
    description: "A whole screen's moment: polkit's prompt over a dimmed desktop, Kōbō's welcome and its done screen on the band behind their words, the questions' glass over the picture blurred; waiting and after an error; words long and translated; with no picture yet, and with the picture come toward you and gone half dark."

    // A sample's screen: the column with room beside it, and an app's default height, so Kōbō's sign
    // shows.
    component Screen: Item {
        implicitWidth: K.Tokens.size.column + K.Tokens.space.s32
        implicitHeight: K.Tokens.size.app_height
    }

    component Shown: K.Backdrop {
        anchors.fill: parent
        still: true
        picture: section.wallpaper
    }

    // A column of the thing's parts, centred under one another.
    component Column: Room {
        id: column

        default property alias parts: parts.data

        across: K.Tokens.size.column

        K.Stack {
            id: parts

            centred: true
        }
    }

    component Hero: K.CentredText {
        style: K.Tokens.type.hero
    }

    component Lede: K.CentredText {
        style: K.Tokens.type.body_large
        color: K.Tokens.color.on_surface_variant
    }

    component Large: K.Button {
        size: "Lg"
    }

    component Welcome: Column {
        id: welcome

        property string moment: "rest"
        property string hero: section.shortHero
        property string lede: section.longLede

        K.Text {
            text: "ようこそ"
            style: K.Tokens.type.accent
            color: K.Tokens.color.primary
        }

        K.Gap {
            space: K.Tokens.space.s8
        }

        K.GivesWay {
            after: K.Tokens.space.s20

            // As tall as the sign's own proportion at the column's width, on a whole device pixel.
            Item {
                id: sign

                readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
                readonly property real proportion: drawn.implicitHeight / Math.max(drawn.implicitWidth, 1)

                implicitWidth: K.Tokens.size.column
                implicitHeight: K.Look.snap(K.Tokens.size.column * sign.proportion, sign.dpr)

                Image {
                    id: drawn

                    anchors.fill: parent
                    source: section.asset("logo/kubaos-sign-1024.png")
                    mipmap: true
                }
            }
        }

        Hero {
            text: welcome.hero
        }

        K.Gap {
            space: K.Tokens.space.s16
        }

        Lede {
            text: welcome.lede
        }

        K.Gap {
            space: K.Tokens.space.s40
        }

        Large {
            visible: welcome.moment === "rest"
            text: "Let's go"
            icon: "arrow_forward"
            trailing: true
        }

        K.Row {
            visible: welcome.moment === "loading"
            gap: K.Tokens.space.s20
            align: "centre"

            Large {
                text: "Let's go"
                icon: "arrow_forward"
                trailing: true
                enabled: false
            }

            K.Row {
                gap: K.Tokens.space.s8
                align: "centre"

                K.Spinner {
                    size: K.Tokens.icon.s20
                    running: false
                    // Held 0.7 of a turn in, as the mockups' shots hold theirs.
                    seconds: 0.7 * K.Tokens.spinner.turn / 1000
                }

                K.Text {
                    text: "Poking at the hardware…"
                    color: K.Tokens.color.on_surface_variant
                }
            }
        }

        K.Row {
            visible: welcome.moment === "error"
            gap: K.Tokens.space.s20
            align: "centre"

            Large {
                text: "Try again"
                icon: "restart_alt"
            }

            K.Text {
                text: "Couldn't read this machine."
                color: K.Tokens.color.error
            }
        }

        K.Gap {
            space: K.Tokens.space.s16
        }

        K.KeyHints {
            hints: [["Enter", welcome.moment === "error" ? "try again" : "start"]]
        }
    }

    component Done: Column {
        id: done

        property string headline

        K.GivesWay {
            after: K.Tokens.space.s24

            Item {
                implicitWidth: K.Tokens.size.neon_mark
                implicitHeight: K.Tokens.size.neon_mark

                Image {
                    anchors.fill: parent
                    source: section.asset("logo/kubaos-mark.svg")
                    // Drawn at the largest scale, so it is sharp at every one.
                    sourceSize: Qt.size(2 * K.Tokens.size.neon_mark, 2 * K.Tokens.size.neon_mark)
                }
            }
        }

        Hero {
            text: done.headline
        }

        K.Gap {
            space: K.Tokens.space.s16
        }

        Lede {
            text: section.finished
        }

        K.Gap {
            space: K.Tokens.space.s40
        }

        K.Row {
            gap: K.Tokens.space.s8
            align: "centre"

            Large {
                text: "Reboot"
                icon: "power_settings_new"
            }

            Large {
                text: "Stay in the live system"
                kind: "Text"
            }
        }

        K.Gap {
            space: K.Tokens.space.s16
        }

        K.KeyHints {
            hints: [["Enter", "reboot"], ["Tab", "move"]]
        }
    }

    component Glyph: K.Icon {
        size: K.Tokens.icon.s16
    }

    component Words: K.Text {
        style: K.Tokens.type.button_small
    }

    // The desktop a prompt asks on: the wallpaper, and the end of the bar on its band of glass.
    component Desk: Item {
        id: desk

        anchors.fill: parent
        clip: true

        Image {
            id: picture

            anchors.fill: parent
            source: section.wallpaper
            fillMode: Image.PreserveAspectCrop
        }

        K.Glass {
            width: desk.width
            height: K.Tokens.size.bar
            flush: true
            behind: picture
        }

        Bar {
            width: desk.width
        }
    }

    // A prompt of the Polkit page: what PAM asks, whether a security key with a fingerprint sensor
    // answers too, what went wrong (`wrong`, `unknown`, or `again`, a wrong password with the key waiting again), and PAM's cue, or `waiting` with none.
    component Asking: K.Backdrop {
        id: asking

        property string message: section.asked
        property string label: "Password for Jakub Wasilczyk"
        property bool reader: true
        property string went
        property string cue
        property bool waiting: asking.cue !== ""

        anchors.fill: parent
        scrim: "dim"
        still: true

        K.Dialog {
            takesFocus: false
            caller: "KubaOS"
            glyph: "admin_panel_settings"
            title: "Authentication required"
            body: asking.message
            bar: K.ButtonBar {
                antagonists: [
                    K.Button {
                        text: "Cancel"
                    }
                ]
                protagonists: [
                    K.Button {
                        text: "Authenticate"
                        enabled: !asking.waiting
                    }
                ]
            }

            K.Labelled {
                label: asking.label
                note: asking.went === "wrong" ? "That didn't work. Fat fingers? Try again." : asking.cue
                invalid: asking.went === "wrong"

                K.Field {
                    icon: "key"
                    trailing: asking.reader ? "fingerprint" : ""
                    trailingColor: asking.went === "unknown" ? K.Tokens.color.error : K.Tokens.color.primary
                    placeholder: asking.went === "unknown" ? "Finger not recognised" : ""
                    secret: true
                    focused: true
                    status: asking.went === "wrong" || asking.went === "again" ? "Invalid" : "Normal"
                }
            }
        }
    }

    // The end of the desktop's bar: the system monitor, the bell and the status.
    component Bar: K.Row {
        gap: K.Tokens.space.s8
        align: "centre"
        leftPadding: K.Tokens.space.s4
        rightPadding: K.Tokens.space.s4
        topPadding: K.Tokens.space.s4
        bottomPadding: K.Tokens.space.s4

        K.Fill {
        }

        K.Pill {
            interactive: true

            K.Row {
                gap: K.Tokens.space.s4
                align: "centre"

                Glyph {
                    name: "memory"
                }

                Words {
                    text: "34%"
                }
            }
        }

        K.Pill {
            lone: true
            interactive: true

            Glyph {
                name: "notifications"
            }
        }

        K.Pill {
            interactive: true

            Glyph {
                name: "wifi"
            }

            Glyph {
                name: "volume_up"
            }

            K.Row {
                gap: K.Tokens.space.s4
                align: "centre"

                Glyph {
                    name: "battery_full"
                }

                Words {
                    text: "87%"
                }
            }
        }
    }

    K.Flow {
        gap: K.Tokens.space.s32

        // Polkit's prompt over the desktop it asks on, the desktop dimmed under it.
        Repeater {
            model: ["rest", "loading", "error"]

            Screen {
                id: asking

                required property string modelData
                readonly property bool wrong: asking.modelData === "error"

                Desk {
                    id: under
                }

                K.Backdrop {
                    anchors.fill: parent
                    scrim: "dim"
                    still: true
                    behind: under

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
                                    enabled: asking.modelData !== "loading"
                                }
                            ]
                        }

                        K.Labelled {
                            label: "Password for Kuba"
                            note: asking.wrong ? "That didn't work. Fat fingers? Try again." : ""
                            invalid: asking.wrong

                            K.Field {
                                text: asking.wrong ? "hunter" : ""
                                cursorPosition: asking.wrong ? 6 : 0
                                icon: "key"
                                secret: true
                                focused: true
                                status: asking.wrong ? "Invalid" : "Normal"
                            }
                        }
                    }
                }
            }
        }

        Repeater {
            model: section.welcomes

            Screen {
                id: started

                required property var modelData

                Shown {
                    Welcome {
                        moment: started.modelData[0]
                        hero: started.modelData[1]
                        lede: started.modelData[2]
                    }
                }
            }
        }

        Repeater {
            model: ["Fixed. You're welcome.", section.longDone, Samples.translated(section.longDone)]

            Screen {
                id: finished

                required property string modelData

                Shown {
                    Done {
                        headline: finished.modelData
                    }
                }
            }
        }

        // The room StepRailPage fills.
        Screen {
            Shown {
                scrim: "glass"
                picture: section.asset("wallpaper-blur.jpg")

                Item {
                    id: questions

                    K.Text {
                        x: K.Look.centre(questions.width - width, dpr)
                        y: K.Look.centre(questions.height - height, dpr)
                        width: implicitWidth
                        height: implicitHeight
                        text: "StepRailPage, on its own page"
                        style: K.Tokens.type.small
                        color: K.Tokens.color.on_surface_variant
                    }
                }
            }
        }

        Screen {
            Shown {
                picture: ""

                Welcome {
                }
            }
        }

        Screen {
            Shown {
                push: 1
                dark: 0.5

                Welcome {
                }
            }
        }

        // The Polkit page's prompts, on a screen the bar and a prompt stand clear of each other on.
        Repeater {
            model: section.prompts

            Item {
                id: prompted

                required property var modelData

                // A narrow screen is a prompt with `space.s64` beside it.
                implicitWidth: prompted.modelData.narrow ? K.Tokens.size.dialog + 2 * K.Tokens.space.s64 : K.Tokens.size.column + K.Tokens.space.s32
                implicitHeight: K.Tokens.size.app_min_height

                Desk {
                    id: desktop
                }

                Asking {
                    behind: desktop
                    message: prompted.modelData.message ?? section.asked
                    label: prompted.modelData.label ?? "Password for Jakub Wasilczyk"
                    reader: prompted.modelData.reader ?? true
                    went: prompted.modelData.went ?? ""
                    cue: prompted.modelData.cue ?? ""
                    waiting: prompted.modelData.waiting ?? (prompted.modelData.cue ?? "") !== ""
                }
            }
        }
    }
}
