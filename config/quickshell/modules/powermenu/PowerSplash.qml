import QtQuick
import Qt.labs.folderlistmodel
import KubaOS.Components as K

// The black and the boot splash's sign over everything once Restart or Shut down is held to the
// end (`PowerRoom`'s numbers): the sign comes up lit as the room goes dark, then goes out a group
// of tubes at a time, OS first and ク last, and the screen stays black. The sign is the splash's
// own pictures (`system/files/plymouth/kubaos/`, installed as the Plymouth theme, made by
// `branding/neon.py`): the dead glass and a layer of tubes per group, drawn at the size the splash
// draws them, in device pixels at 1, or at 2 on a screen `boot.plymouth_2x_from` device pixels
// tall or taller that the 2x sign fits across, in the exact centre of the screen, a tie toward the
// start, as `kubaos.script` lays it out, so the sign never moves between the shell and the splash.
// Qt's own swap of a picture for its `@2x` file is off for the shell (`shell.qml`), so the 1x
// pictures stay 1x on a scaled screen. Where the theme isn't installed (a machine its migration
// hasn't reached yet), the dark comes with no sign, and nothing is asked of files that aren't there.
Item {
    id: root

    // The room's numbers: `splash`, `black`, `sign`, `glass` and each group's.
    required property var numbers
    // Where the splash's pictures are: the installed Plymouth theme.
    property string folder: "/usr/share/plymouth/themes/kubaos"

    // Whether the theme's sign is in `folder`.
    readonly property bool present: theme.status === FolderListModel.Ready && theme.count > 0
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property bool tall: root.height * root.dpr >= K.Tokens.boot.plymouth_2x_from
    // A portrait screen tall enough may still be narrower than the 2x sign: it stays at 1.
    readonly property string suffix: root.tall && wide.status === Image.Ready && wide.sourceSize.width <= root.width * root.dpr ? "@2x" : ""
    // The sign's size in logical pixels: its pictures' own, in device pixels.
    readonly property real signWidth: glass.sourceSize.width / root.dpr
    readonly property real signHeight: glass.sourceSize.height / root.dpr

    FolderListModel {
        id: theme

        folder: `file://${root.folder}`
        nameFilters: ["sign-base.png"]
        showDirs: false
    }

    visible: root.numbers.splash > 0
    opacity: root.numbers.splash

    // The 2x sign's size, read on a screen tall enough for it.
    Image {
        id: wide

        visible: false
        source: root.tall && root.present ? `file://${root.folder}/sign-base@2x.png` : ""
    }

    Rectangle {
        anchors.fill: parent
        color: K.Tokens.color.scrim
        opacity: root.numbers.black
    }

    // On whole device pixels, a tie toward the start as the splash's `Math.Int` puts it.
    Item {
        x: Math.floor((root.width - root.signWidth) / 2 * root.dpr) / root.dpr
        y: Math.floor((root.height - root.signHeight) / 2 * root.dpr) / root.dpr
        width: root.signWidth
        height: root.signHeight
        opacity: root.numbers.sign

        Image {
            id: glass

            anchors.fill: parent
            source: root.present ? `file://${root.folder}/sign-base${root.suffix}.png` : ""
            opacity: root.numbers.glass
            smooth: false
        }

        Repeater {
            model: ["ku", "ba", "dakuten", "kuba", "os"]

            delegate: Image {
                required property string modelData

                anchors.fill: parent
                source: root.present ? `file://${root.folder}/sign-${modelData}${root.suffix}.png` : ""
                opacity: root.numbers[modelData] ?? 1
                smooth: false
            }
        }
    }
}
