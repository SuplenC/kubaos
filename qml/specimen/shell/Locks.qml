pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K
import "../sections/samples.js" as Samples

// The "Shell only" page's lock screens: the Lock page's samples
// (`design/mockups/src/pages/templates/lock.ts`, `locks.ts`), with its words and its wallpapers,
// each on a screen of the page's size. The page draws each in its wallpaper's night scheme; here
// they draw in the tokens' scheme, the specimen's, but for the two given a scheme of their own
// (`scheme`), as the wallpaper picker gives each picture its own; theirs takes the tokens'
// tertiary for the accent and a raised surface, so it stands apart from the rest. Last comes the
// picture alone, as the picker's wall hangs it.
K.Section {
    id: root

    title: "Lock"
    description: "The lock screen at rest and awake on a cut-out, a dark sky and a picture with no depth; a 12-hour clock; the desktop's still locking and unlocking play on; the field checking, after a wrong password and after an unknown finger; the longest date, the narrowest and widest times and the longest misses, in English and in the stand-in translation; no picture yet; a screen the size of an app's window; at rest and awake in a scheme of its owner's; and the picture alone, pushed in and eased back."

    // A screen of the page's samples: a 16:10 panel, 1536 by 960 logical pixels.
    // design-allow(size): a sample's room, as the page's.
    readonly property real screenWidth: 1536
    // design-allow(size): a sample's room, as the page's.
    readonly property real screenHeight: 960
    // A scheme its owner gives it, apart from the tokens': their tertiary for the accent and a
    // raised surface.
    readonly property var ownScheme: ({
            primary: K.Tokens.color.tertiary,
            surface: K.Tokens.color.surface_container_high,
            surface_container_lowest: K.Tokens.color.surface_container_low,
            on_surface: K.Tokens.color.on_surface,
            on_surface_variant: K.Tokens.color.on_surface_variant
        })

    component Screen: K.Lock {
        id: screen

        // Its file among the Lock page's wallpapers, or none, and whether it ships its depth.
        property string file: "shinjuku-purple-hour"
        property bool cut: true
        readonly property string path: `../../../design/mockups/src/assets/lock/${screen.file}`

        implicitWidth: root.screenWidth
        implicitHeight: root.screenHeight
        held: true
        picture: screen.file !== "" ? Qt.resolvedUrl(`${screen.path}.jpg`) : ""
        cutout: screen.cut ? Qt.resolvedUrl(`${screen.path}-cutout.webp`) : ""
        plate: screen.cut ? Qt.resolvedUrl(`${screen.path}-plate.webp`) : ""
        time: "21:47"
        place: "東京・月曜日"
        date: "Monday, 2 November"
        error: screen.moment === "unknown" ? "Finger not recognised" : "Wrong password"
        kanji: "月"
        barDate: "Mon 2 Nov"
        barDay: "Mon 2"
        whole: "Monday, 2 November 2026"
        weatherSymbol: "fair_night"
        temperature: "18°"

        // The desktop's windows, tiled `size.gap` from the band and the screen's edges and apart,
        // each its share of the row in whole device pixels, the last taking what is left.
        Row {
            id: windows

            readonly property real share: Math.floor((windows.width - K.Tokens.size.gap) / 2 * screen.dpr) / screen.dpr

            x: K.Tokens.size.gap
            y: screen.deskTop
            width: screen.width - 2 * K.Tokens.size.gap
            height: screen.height - screen.deskTop - K.Tokens.size.gap
            spacing: K.Tokens.size.gap

            AppWindow {
                width: windows.share
                title: "Files"
                line: "~/Projects/kubaos"
            }

            AppWindow {
                width: windows.width - windows.share - K.Tokens.size.gap
                title: "Terminal"
                line: "cargo build --release"
            }
        }
    }

    // An app's window on the shell's glass, its name and a line.
    component AppWindow: K.Glass {
        id: window

        property string title
        property string line

        height: parent.height

        Column {
            x: K.Tokens.space.s16
            y: K.Tokens.space.s16
            spacing: K.Tokens.space.s8

            K.Text {
                text: window.title
                style: K.Tokens.type.body_strong
            }

            K.Text {
                text: window.line
                style: K.Tokens.type.small
                color: K.Tokens.color.on_surface_variant
            }
        }
    }

    K.Stack {
        gap: K.Tokens.space.s24

        Screen {}

        Screen {
            file: "tokyo-tower-blue-hour"
        }

        Screen {
            file: "shibuya-rainy-corner"
            cut: false
        }

        Screen {
            phase: "awake"
        }

        Screen {
            phase: "awake"
            file: "shibuya-rainy-corner"
            cut: false
        }

        Screen {
            time: "9:47"
            twelve: true
            date: "Monday, 2 November · PM"
        }

        Screen {
            phase: "awake"
            time: "9:47"
            twelve: true
            date: "Monday, 2 November · PM"
        }

        Screen {
            phase: "desktop"
        }

        Screen {
            phase: "desktop"
            file: "shibuya-rainy-corner"
            cut: false
        }

        Screen {
            phase: "awake"
            moment: "loading"
        }

        Screen {
            phase: "awake"
            moment: "error"
        }

        Screen {
            phase: "awake"
            moment: "unknown"
        }

        Screen {
            place: "東京・水曜日"
            date: "Wednesday, 30 September"
        }

        Screen {
            phase: "awake"
            place: "東京・水曜日"
            date: "Wednesday, 30 September"
        }

        Screen {
            time: "1:11"
        }

        Screen {
            time: "23:58"
        }

        Screen {
            phase: "awake"
            moment: "error"
            error: "Wrong password, try again"
        }

        Screen {
            phase: "awake"
            moment: "unknown"
            error: "Finger not recognised, try again"
        }

        Screen {
            date: Samples.translated("Wednesday, 30 September")
        }

        Screen {
            phase: "awake"
            date: Samples.translated("Wednesday, 30 September")
        }

        Screen {
            phase: "awake"
            moment: "error"
            error: Samples.translated("Wrong password, try again")
        }

        Screen {
            phase: "awake"
            moment: "unknown"
            error: Samples.translated("Finger not recognised, try again")
        }

        Screen {
            file: ""
            cut: false
        }

        // The page's reflow: a screen the size of an app's window.
        Screen {
            implicitWidth: K.Tokens.size.app_width
            implicitHeight: K.Tokens.size.app_height
        }

        Screen {
            scheme: root.ownScheme
        }

        Screen {
            phase: "awake"
            scheme: root.ownScheme
        }

        Screen {
            phase: "picture"
        }

        Screen {
            phase: "picture"
            picturePush: 0
        }
    }
}
