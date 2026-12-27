import QtQuick
import KubaOS.Components as K

// The wallpaper picker's bar along the foot (`docs/design/components/wallpaper-picker.md`, "The
// bar"): glass, a pill, `space.s8` round small controls `space.s16` apart, in the `ButtonBar`'s
// order: the views as `Tabs`, Full screen (on the full screen Back to the wall, an `IconButton`
// with the same icon), then Cancel, Wake or Rest on the Lock view, and Apply last. On the full
// screen the picture's name between the previous and next buttons leads it. No key is shown: each
// control's tooltip gives its name and its key on one line.
//
// The full screen's own parts change with the picture's step, over its time and curve (`stepTime`,
// `stepCurve`): each eases its width from nothing to its own and back as its content fades, so the
// bar widens and its other controls slide along.
Item {
    id: root

    property bool full: false
    property string view: "picture"
    property bool awake: false
    property string name: ""
    property bool canBefore: false
    property bool canAfter: false
    // A picture stands in front of you to apply: an empty floor has none.
    property bool canApply: true
    // The room under it, which its glass blurs.
    property Item behind: null
    // What sees a key before the bar's own controls do: the gallery, whose keys come first.
    property Item keysFirst: null
    property real stepTime: 0
    property var stepCurve: K.Tokens.easing.emphasized_decel
    readonly property var views: ["picture", "desktop", "lock"]
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // As tall as the small controls, `space.s4` short at either end.
    readonly property real ruleHeight: K.Tokens.size.control_sm - 2 * K.Tokens.space.s4

    signal before
    signal after
    signal picked(string view)
    signal stepped(bool full)
    signal cancelled
    signal applied
    signal woken(bool awake)

    implicitWidth: line.width + 2 * K.Tokens.space.s8
    implicitHeight: line.height + 2 * K.Tokens.space.s8

    component Rule: Rectangle {
        implicitWidth: K.Look.hairline(root.dpr)
        implicitHeight: root.ruleHeight
        color: K.Tokens.color.outline_variant
    }

    // A full-screen part's cell: as wide as its content `shown` of the way, cut at its sides, its
    // content fading with it.
    component Cell: Item {
        id: cell

        property bool open: false
        default property alias content: inner.data
        property real shown: cell.open ? 1 : 0

        implicitWidth: inner.childrenRect.width * cell.shown
        implicitHeight: inner.childrenRect.height
        clip: cell.shown < 1

        Behavior on shown {
            NumberAnimation {
                duration: root.stepTime
                easing.type: Easing.BezierSpline
                easing.bezierCurve: root.stepCurve
            }
        }

        Item {
            id: inner

            opacity: cell.shown
            width: childrenRect.width
            height: childrenRect.height
        }
    }

    // The protagonists, made before the bar that places them.
    K.Button {
        id: applyButton

        text: "Apply"
        enabled: root.canApply
        onActivated: root.applied()

        K.Tooltip {
            title: applyButton.text
            combination: "↵"
            shown: applyButton.hovered || applyButton.focused
        }
    }

    K.Button {
        id: wakeButton

        text: root.awake ? "Rest" : "Wake"
        visible: root.view === "lock"
        onActivated: root.woken(!root.awake)

        K.Tooltip {
            title: wakeButton.text
            combination: "W"
            shown: wakeButton.hovered || wakeButton.focused
        }
    }

    K.Glass {
        anchors.fill: parent
        radius: height / 2
        behind: root.behind
    }

    K.Row {
        id: line

        x: K.Tokens.space.s8
        y: K.Tokens.space.s8
        align: "centre"

        // The full screen's lead: the picture's name between its neighbours, then a rule, the
        // bar's gap after it inside the cell, so shut it takes no gap.
        Cell {
            open: root.full

            K.Row {
                gap: K.Tokens.space.s16
                align: "centre"

                K.Row {
                    gap: K.Tokens.space.s12
                    align: "centre"

                    K.IconButton {
                        id: beforeButton

                        icon: "chevron_left"
                        label: "The picture before"
                        kind: "Text"
                        size: "Sm"
                        explained: true
                        enabled: root.canBefore
                        // Qt keeps a Tab stop on the control holding the keys: it goes once the
                        // gallery has them.
                        activeFocusOnTab: root.full || beforeButton.activeFocus
                        onActivated: root.before()

                        K.Tooltip {
                            title: beforeButton.label
                            combination: "←"
                            shown: beforeButton.hovered || beforeButton.focused
                        }
                    }

                    K.Text {
                        text: root.name
                        style: K.Tokens.type.body_strong
                        maximumLines: 1
                    }

                    K.IconButton {
                        id: afterButton

                        icon: "chevron_right"
                        label: "The picture after"
                        kind: "Text"
                        size: "Sm"
                        explained: true
                        enabled: root.canAfter
                        // Qt keeps a Tab stop on the control holding the keys: it goes once the
                        // gallery has them.
                        activeFocusOnTab: root.full || afterButton.activeFocus
                        onActivated: root.after()

                        K.Tooltip {
                            title: afterButton.label
                            combination: "→"
                            shown: afterButton.hovered || afterButton.focused
                        }
                    }
                }

                Rule {
                }

                K.Gap {
                    space: 0
                }
            }
        }

        K.Tabs {
            labels: ["Picture", "Desktop", "Lock"]
            keys: ["1", "2", "3"]
            hugs: true
            currentIndex: root.views.indexOf(root.view)
            Keys.forwardTo: root.keysFirst ? [root.keysFirst] : []
            onPicked: index => root.picked(root.views[index])
        }

        K.Gap {
            space: K.Tokens.space.s16
        }

        // The step's two buttons, the one the bar isn't in shut to nothing: the wall's in words,
        // the full screen's its icon alone.
        Cell {
            open: !root.full

            K.Button {
                id: fullButton

                text: "Full screen"
                kind: "Text"
                size: "Sm"
                icon: "desktop_windows"
                // Qt keeps a Tab stop on the control holding the keys: it goes once the gallery has
                // them.
                activeFocusOnTab: !root.full || fullButton.activeFocus
                onActivated: root.stepped(true)

                K.Tooltip {
                    title: fullButton.text
                    combination: "F"
                    shown: fullButton.hovered || fullButton.focused
                }
            }
        }

        Cell {
            open: root.full

            K.IconButton {
                id: wallButton

                icon: "desktop_windows"
                label: "Back to the wall"
                kind: "Text"
                size: "Sm"
                explained: true
                // Qt keeps a Tab stop on the control holding the keys: it goes once the gallery has
                // them.
                activeFocusOnTab: root.full || wallButton.activeFocus
                onActivated: root.stepped(false)

                K.Tooltip {
                    title: wallButton.label
                    combination: "F"
                    shown: wallButton.hovered || wallButton.focused
                }
            }
        }

        K.Gap {
            space: K.Tokens.space.s16
        }

        Rule {
        }

        K.Gap {
            space: K.Tokens.space.s16
        }

        // As wide as its buttons need: in a row of other things it would otherwise take it all.
        Item {
            implicitWidth: actions.natural
            implicitHeight: actions.implicitHeight

            K.ButtonBar {
                id: actions

                anchors.fill: parent
                size: "Sm"
                protagonistKinds: ["", "Text"]
                antagonists: [
                    K.Button {
                        id: cancelButton

                        text: "Cancel"
                        onActivated: root.cancelled()

                        K.Tooltip {
                            title: cancelButton.text
                            combination: "Esc"
                            shown: cancelButton.hovered || cancelButton.focused
                        }
                    }
                ]
                protagonists: root.view === "lock" ? [applyButton, wakeButton] : [applyButton]
            }
        }
    }
}
