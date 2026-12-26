import QtQuick
import KubaOS.Components as K

// The "Shell only" page's depth pictures: the DepthPicture page's samples
// (`design/mockups/src/pages/molecules/depth-picture.ts`).
K.Section {
    id: root

    title: "DepthPicture"
    description: "A wallpaper with its depth: pushed in, half way, and at 1:1, where it is the desktop's picture exactly; a spire, with its depth and with it turned off; a picture with no cut-out, which is flat; and one not arrived, which is the surface behind it."

    component Wallpaper: K.DepthPicture {
        id: wallpaper

        // Its file among the Lock mockup's wallpapers, or none.
        property string file: "shinjuku-purple-hour"
        // Whether it ships a cut-out and a plate.
        property bool cut: true
        readonly property string path: `../../../design/mockups/src/assets/lock/${wallpaper.file}`

        implicitWidth: 2 * K.Tokens.size.thumbnail_width
        implicitHeight: 2 * K.Tokens.size.thumbnail_height
        picture: wallpaper.file !== "" ? Qt.resolvedUrl(`${wallpaper.path}.jpg`) : ""
        cutout: wallpaper.cut ? Qt.resolvedUrl(`${wallpaper.path}-cutout.webp`) : ""
        plate: wallpaper.cut ? Qt.resolvedUrl(`${wallpaper.path}-plate.webp`) : ""
        push: 1
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Wallpaper {
        }

        Wallpaper {
            push: 0.5
        }

        Wallpaper {
            push: 0
        }

        Wallpaper {
            depth: false
        }

        Wallpaper {
            file: "tokyo-tower-blue-hour"
        }

        Wallpaper {
            file: "tokyo-tower-blue-hour"
            depth: false
        }

        Wallpaper {
            file: "shibuya-rainy-corner"
            cut: false
        }

        Wallpaper {
            file: ""
            cut: false
        }
    }
}
