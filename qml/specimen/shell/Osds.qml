pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// The "Shell only" page's OSD: the samples of its mockup page (`design/mockups/src/pages/shell/
// osd.ts`), each its card at rest `size.gap` above the bottom of a desktop as tall as an app's
// least height, as `config/quickshell/modules/osd/Osd.qml` lays it out.
K.Section {
    id: root

    readonly property var levels: [
        {
            kind: "volume",
            value: 0.62
        },
        {
            kind: "brightness",
            value: 0.8
        },
        {
            kind: "volume",
            value: 0.62,
            muted: true
        },
        {
            kind: "volume",
            value: 0
        },
        {
            kind: "brightness",
            value: 0
        },
        {
            kind: "volume",
            value: 0.07
        },
        {
            kind: "volume",
            value: 1
        },
        {
            kind: "volume",
            value: 0.67
        }
    ]

    title: "OSD"
    description: "The volume and the brightness as their keys change them: the symbol by the level, the bar and the level. At rest, muted, at nothing, one digit and the widest number."

    // The symbol for a level, as the shell's services pick it.
    function symbolOf(level: var): string {
        const value = level.muted ? 0 : level.value;
        if (level.kind === "brightness")
            return value < 0.34 ? "brightness_low" : value < 0.67 ? "brightness_medium" : "brightness_high";
        return level.muted || value <= 0 ? "volume_off" : value < 0.34 ? "volume_mute" : value < 0.67 ? "volume_down" : "volume_up";
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: root.levels

            delegate: K.Desk {
                id: screen

                required property var modelData
                readonly property real shown: screen.modelData.muted ? 0 : screen.modelData.value

                implicitWidth: K.Tokens.size.panel + K.Tokens.space.s64 + K.Tokens.space.s8
                implicitHeight: K.Tokens.size.app_min_height

                Rectangle {
                    parent: screen.glass
                    z: -1
                    anchors.fill: parent
                    color: K.Tokens.color.surface_container_highest
                }

                bar: K.Glass {
                    width: screen.width
                    height: K.Tokens.size.bar
                    radius: 0
                    flush: true
                }

                K.Sheet {
                    desk: screen
                    edge: "bottom"
                    // Shown at rest, without the motion that brings it.
                    shown: true
                    progress: 1
                    takesFocus: false
                    animateSize: false
                    contentWidth: K.Tokens.size.rail
                    contentHeight: strip.implicitHeight

                    K.Row {
                        id: strip

                        width: parent.width
                        fill: true
                        gap: K.Tokens.space.s12
                        align: "centre"
                        leftPadding: K.Tokens.space.s16
                        rightPadding: K.Tokens.space.s16
                        topPadding: K.Tokens.space.s16
                        bottomPadding: K.Tokens.space.s16

                        K.Icon {
                            name: root.symbolOf(screen.modelData)
                            size: K.Tokens.icon.s24
                            color: K.Tokens.color.primary
                        }

                        K.ProgressBar {
                            value: screen.shown
                        }

                        // As wide as "100", the level at its end, so the bar keeps one length.
                        Item {
                            readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1

                            implicitWidth: K.Look.snapUp(widest.implicitWidth, dpr)
                            implicitHeight: room.implicitHeight

                            K.Text {
                                id: widest

                                visible: false
                                text: "100"
                                style: K.Tokens.type.body_strong
                            }

                            K.Row {
                                id: room

                                width: parent.width

                                K.Fill {
                                }

                                K.Text {
                                    text: `${Math.round(screen.shown * 100)}`
                                    style: K.Tokens.type.body_strong
                                    color: K.Tokens.color.on_surface
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
