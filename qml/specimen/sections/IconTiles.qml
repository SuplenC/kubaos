import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Icon tiles and badges" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/icon_tiles.rs` draws with `kubaos-ui`, box for box.
K.Section {
    title: "Icon tiles and badges"
    description: "Every row's icon on one tile, a symbol until a picture loads, so rows read the same size: small, regular and large, an app's icon, a photo, a critical one. Then badges, a count or a dot over an icon's corner, the accent's for something unread. Then the initial of an app that names no symbol, at each size. Last, app icons on every size: plates, which fill the tile whatever margin their file leaves, and shapes, which sit inside it; and the rows of one list, each tile one size."

    K.Stack {
        gap: K.Tokens.space.s16

        K.Row {
            gap: K.Tokens.space.s24
            align: "centre"

            K.IconTile {
                icon: "terminal"
                size: "Sm"
            }

            K.IconTile {
                icon: "terminal"
            }

            K.IconTile {
                icon: "terminal"
                size: "Lg"
            }

            K.IconTile {
                photo: Samples.picture(K.Tokens.color.primary, K.Tokens.color.cold)
            }

            K.IconTile {
                icon: "warning"
                danger: true
            }

            K.Badge {
                count: 3
            }

            K.Badge {
                count: 128
            }

            K.Badge {
            }

            K.Badge {
                accent: true
            }

            Badged {
                icon: "notifications"
                count: 3
            }

            Badged {
                icon: "system_update_alt"
            }
        }

        // The initial of an app that names no symbol, at each size: a round capital, a square
        // one, a lowercase one and an ideograph, as the mockup's IconTile page names them.
        K.Row {
            gap: K.Tokens.space.s24
            align: "centre"

            Repeater {
                model: {
                    const tiles = [];
                    for (const size of ["Sm", "Md", "Lg"]) {
                        for (const name of ["Blender", "LM Studio", "k9s", "日本語入力"])
                            tiles.push({
                                size,
                                name
                            });
                    }
                    return tiles;
                }

                K.IconTile {
                    required property var modelData

                    icon: ""
                    name: modelData.name
                    size: modelData.size
                }
            }
        }

        // KubaOS's own icon, then one of each kind a theme ships, the mockups' `site/app-icons.ts`:
        // a plate in a wide margin, a disc, a glyph and a wide logo.
        K.Row {
            gap: K.Tokens.space.s48
            align: "centre"

            Repeater {
                model: ["branding/png/kubaos-icon-128.png", ...["plate", "disc", "star", "wide"].map(name => `design/mockups/src/assets/icon-tile/${name}.svg`)]

                K.Row {
                    id: sized

                    required property string modelData

                    gap: K.Tokens.space.s16
                    align: "centre"

                    Repeater {
                        model: ["Sm", "Md", "Lg"]

                        K.IconTile {
                            required property string modelData

                            icon: "terminal"
                            size: modelData
                            source: Qt.resolvedUrl(`../../../${sized.modelData}`)
                        }
                    }
                }
            }
        }

        K.Row {
            gap: K.Tokens.space.s48

            K.Stack {
                gap: K.Tokens.space.s12

                Beside {
                    title: "KubaOS"
                    under: "Updates are ready"

                    K.IconTile {
                        icon: "terminal"
                        source: Qt.resolvedUrl("../../../branding/png/kubaos-icon-128.png")
                    }
                }

                Beside {
                    title: "Aiko"
                    under: "Sent a photo"

                    K.IconTile {
                        photo: Samples.picture(K.Tokens.color.primary, K.Tokens.color.cold)
                    }
                }

                Beside {
                    title: "Shinjuku-5G"
                    under: "Connected · 5 GHz"

                    K.IconTile {
                        icon: "wifi"
                        accent: true
                    }
                }

                Beside {
                    title: "English (US)"
                    under: "A layout"

                    K.IconTile {
                        icon: "keyboard"
                    }
                }

                Beside {
                    title: "Battery"
                    under: "5% left: plug in now"

                    K.IconTile {
                        icon: "warning"
                        danger: true
                    }
                }
            }

            K.Row {
                gap: K.Tokens.space.s16
                align: "centre"

                Repeater {
                    model: ["Sm", "Md", "Lg"]

                    K.IconTile {
                        required property string modelData

                        icon: "wifi"
                        size: modelData
                    }
                }
            }

            // An app that names no symbol, its icon in its initial's place.
            K.Row {
                gap: K.Tokens.space.s16
                align: "centre"

                Repeater {
                    model: ["Sm", "Md", "Lg"]

                    K.IconTile {
                        required property string modelData

                        icon: ""
                        name: "KubaOS"
                        size: modelData
                        source: Qt.resolvedUrl("../../../branding/png/kubaos-icon-128.png")
                    }
                }
            }

            K.IconTile {
            }
        }
    }

    // A tile beside its words, as the row it sits in lays it out.
    component Beside: K.Row {
        id: beside

        required property string title
        required property string under
        default property alias tile: holder.data

        gap: K.Tokens.space.s12
        align: "centre"

        Item {
            id: holder

            implicitWidth: childrenRect.width
            implicitHeight: childrenRect.height
        }

        K.Stack {
            K.Text {
                text: beside.title
                style: K.Tokens.type.body_strong
            }

            K.Text {
                text: beside.under
                style: K.Tokens.type.small
                color: K.Tokens.color.on_surface_variant
            }
        }
    }

    // A 24 symbol in a small control's box, a badge over its top right corner, as the iced page
    // stacks them.
    component Badged: Item {
        id: badged

        property string icon
        property int count: 0
        readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

        implicitWidth: K.Tokens.size.control_sm
        implicitHeight: K.Tokens.size.control_sm

        K.Icon {
            x: K.Look.snap((badged.width - width) / 2, badged.dpr)
            y: K.Look.snap((badged.height - height) / 2, badged.dpr)
            name: badged.icon
            size: K.Tokens.icon.s24
            color: K.Tokens.color.on_surface_variant
        }

        K.Badge {
            x: badged.width - width
            count: badged.count
        }
    }
}
