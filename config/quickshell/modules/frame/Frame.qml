import QtQuick
import Quickshell
import Quickshell.Wayland
import KubaOS.Components as K
import qs.services
import qs.settings
import qs.modules.audio
import qs.modules.bar
import qs.modules.clock
import qs.modules.controlcenter
import qs.modules.counters
import qs.modules.notifications
import qs.modules.osd
import qs.modules.overview
import qs.modules.powermenu
import qs.modules.sysmon
import qs.modules.timekeeping
import qs.modules.wallpaper

// One monitor's desktop: the bar along its top and every panel, a card of glass floating under the
// bar item that opened it. Nothing is drawn round the screen. It is one transparent full-screen
// layer, whose glass Hyprland blurs the desktop under; the input mask lets clicks through to the
// windows except on the bar, the popups and an open panel.
//
// The bar's exclusive zone comes from an empty window (Exclusions.qml), so this window never moves
// and no window does when the bar slides away.
Scope {
    id: scope

    required property ShellScreen screen

    Exclusions {
        screen: scope.screen
        foot: bar.foot
    }

    // The pointer's way to the bar over a full-screen window. It goes while the bar shows, which
    // then has the edge itself.
    LazyLoader {
        active: root.fullscreen && !root.modal && !root.peeking

        TopEdge {
            screen: scope.screen
            onTouched: root.peek()
        }
    }

    PanelWindow {
        id: root

        readonly property bool fullscreen: Hypr.fullscreenOn(screen)
        readonly property bool focused: Panels.screen === screen
        // The open panel on this screen ("" if none). All of them are modal.
        readonly property string panel: focused ? Panels.current : ""
        readonly property bool modal: panel !== ""
        // What the bar slides away for: the desktop is what these show, and the Overview, on every
        // screen at once.
        readonly property list<string> barless: ["wallpaper"]
        // The Overview drawn on this screen, opening, open or closing.
        readonly property bool overview: Overview.drawn
        // Over a full-screen window the bar shows while the pointer is on it, having touched the
        // screen's top edge.
        property bool peeking: false
        readonly property bool barShown: !root.barless.includes(root.panel) && !Overview.open && (!root.fullscreen || root.modal || root.peeking)
        // 1 = the bar shown, 0 = slid up off the screen's top.
        property real reveal: root.barShown ? 1 : 0
        // Whether this window lies over a full-screen one: from when a panel or the bar is asked
        // for over it until both have gone.
        property bool raised: false
        readonly property var panels: [controlCenter, notificationPanel, audioPanel, clockPopup, sysmonPanel, powerMenu, wallpaperPicker, countersSheet, timeKeepingSheet]

        // The bar over a full-screen window, for as long as the pointer stays on it.
        function peek(): void {
            root.peeking = true;
            barLeave.restart();
        }

        screen: scope.screen
        color: "transparent"
        exclusionMode: ExclusionMode.Ignore
        anchors {
            top: true
            bottom: true
            left: true
            right: true
        }
        WlrLayershell.namespace: "qs-frame"
        WlrLayershell.layer: root.fullscreen && (root.raised || root.modal || root.overview) ? WlrLayer.Overlay : WlrLayer.Top
        // The panel holds the keyboard only while the pointer is on its
        // screen: an exclusive layer keeps Hyprland from focusing anything
        // else, so holding it everywhere left the other screens dead. One
        // that opened by itself (a timer that rang) leaves it with the
        // window in use until it is pressed.
        // The Overview holds it the same way, on the screen it is used from.
        WlrLayershell.keyboardFocus: (modal && !Panels.quiet || Overview.open) && Hypr.focusedScreen === screen ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

        onModalChanged: {
            if (root.modal)
                root.raised = true;
        }
        onPeekingChanged: {
            if (root.peeking)
                root.raised = true;
        }
        onRevealChanged: {
            if (root.reveal === 0 && !root.modal)
                root.raised = false;
        }
        onFullscreenChanged: {
            root.peeking = false;
            if (!root.fullscreen)
                root.raised = false;
        }

        // Clicks reach the bar's pieces of glass and the notification popups; with a panel open,
        // the whole screen (a click outside closes it), and with the Overview drawn.
        mask: Region {
            width: root.modal || root.overview ? root.width : 0
            height: root.modal || root.overview ? root.height : 0

            Region {
                intersection: Intersection.Combine
                x: 0
                y: 0
                // Over a full-screen window the pointer comes to the bar from the screen's very
                // edge, over the gap above a strip.
                width: root.peeking ? root.width : 0
                height: root.peeking ? bar.foot : 0
            }

            PieceRegion {
                piece: bar.pieces[0] ?? null
            }

            PieceRegion {
                piece: bar.pieces[1] ?? null
            }

            PieceRegion {
                piece: bar.pieces[2] ?? null
            }

            PieceRegion {
                piece: bar.pieces[3] ?? null
            }

            Region {
                intersection: Intersection.Combine
                item: toasts.visible ? toasts : null
            }

            Region {
                intersection: Intersection.Combine
                item: peek.active ? peek : null
            }
        }

        // The bar comes back as a panel arrives and goes as one leaves; over a full-screen window,
        // where the pointer waits for it, over `medium` both ways. HAZARD: pick the timing from
        // where it is going, not from `barShown`: the animation starts before bindings on it
        // update.
        Behavior on reveal {
            id: revealing

            NumberAnimation {
                duration: K.Motion.reduced ? K.Tokens.duration.short : revealing.targetValue > 0 && !root.peeking ? K.Tokens.duration.long : K.Tokens.duration.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: revealing.targetValue > 0 ? K.Tokens.easing.emphasized_decel : K.Tokens.easing.emphasized_accel
            }
        }

        // The Overview's part on this screen, under the bar, which slides away over it as it opens
        // and back as it closes.
        Loader {
            anchors.fill: parent
            active: root.overview

            sourceComponent: OverviewSurface {
                screenName: root.screen?.name ?? ""
            }
        }

        MouseArea {
            anchors.fill: parent
            enabled: root.modal
            onClicked: Panels.close()
        }

        // The peek shows while the pointer rests on the bell or on the peek, and a moment after it
        // leaves either, so it can cross the bar's edge from one to the other.
        readonly property bool peekWanted: bar.bellPeeking || peek.hovered

        onPeekWantedChanged: {
            if (!root.peekWanted)
                peekLeave.restart();
        }

        Timer {
            id: peekLeave

            interval: K.Tokens.duration.short
        }

        // The bar goes once the pointer has been off it this long: it comes under the pointer only
        // as it slides in.
        Timer {
            id: barLeave

            interval: K.Tokens.duration.medium
            onTriggered: root.peeking = onBar.hovered
        }

        // The power menu's desktop: the stills of this screen's windows and the lights over them,
        // under the bar and the menu's card, while the menu is open and until its move ends.
        PowerRoom {
            id: powerRoom

            anchors.fill: parent
            screen: root.screen
        }

        K.Desk {
            id: desk

            anchors.fill: parent
            barFoot: bar.foot
            // Far enough that its shadow is off the screen too. The power menu's room slides it
            // up for Lock's look and as the room goes down.
            barLift: (1 - root.reveal * (powerRoom.active ? powerRoom.n.barred : 1)) * (bar.foot + K.Tokens.shadow.glass.y + K.Tokens.shadow.glass.blur)

            bar: Bar {
                id: bar

                width: root.width
                height: bar.foot
                screen: root.screen
                window: root
                layout: Settings.barLayout
                opacity: powerRoom.active ? powerRoom.n.bar : 1
                seen: root.reveal > 0

                HoverHandler {
                    id: onBar

                    onHoveredChanged: {
                        if (root.peeking)
                            barLeave.restart();
                    }
                }
            }

            PanelKeys {
                anchors.fill: parent

                // With no popup to show, the bell's peek stands where they would, while the bar
                // asks for it and no panel is open.
                Peek {
                    id: peek

                    desk: desk
                    under: bar.bell
                    shown: Hypr.focusedScreen === root.screen && !toasts.hasPopups && !root.modal && peek.has && (root.peekWanted || peekLeave.running)
                }

                Osd {
                    id: osd

                    desk: desk
                    screen: root.screen
                }

                // The three panels under the bar's end are twins: switching between them keeps the
                // card, which moves under the new one's item, and swaps the content, each coming
                // from the side of its item in the bar, where the system monitor's pill, the bell
                // and the status pill sit in that order.
                SysmonPanel {
                    id: sysmonPanel

                    desk: desk
                    under: bar.sysmon
                    shown: root.panel === "sysmon"
                    twins: [notificationPanel, controlCenter]
                    side: 0
                }

                NotificationPanel {
                    id: notificationPanel

                    desk: desk
                    under: bar.bell
                    shown: root.panel === "notifications"
                    twins: [sysmonPanel, controlCenter]
                    side: 1
                }

                ControlCenter {
                    id: controlCenter

                    desk: desk
                    under: bar.status
                    shown: root.panel === "controlcenter"
                    twins: [sysmonPanel, notificationPanel]
                    side: 2
                }

                AudioPanel {
                    id: audioPanel

                    desk: desk
                    under: bar.mute
                    shown: root.panel === "audio"
                }

                ClockPopup {
                    id: clockPopup

                    desk: desk
                    under: bar.clock
                    lit: bar.clock.openHalf
                    shown: root.panel === "clock"
                }

                PowerMenu {
                    id: powerMenu

                    desk: desk
                    room: powerRoom
                    // Over the Overview, once it has closed: never both drawn.
                    shown: root.focused && Overview.powerMenuShown
                }

                WallpaperPicker {
                    id: wallpaperPicker

                    screen: scope.screen
                    desk: desk
                    shown: root.panel === "wallpaper"
                }

                CountersSheet {
                    id: countersSheet

                    desk: desk
                    under: bar.counters
                    shown: root.panel === "counters"
                }

                TimeKeepingSheet {
                    id: timeKeepingSheet

                    desk: desk
                    under: bar.timeKeeping
                    shown: root.panel === "timekeeping"
                }

                // Over the panels, so a popup dropping into the Notifications card is drawn on it.
                Toasts {
                    id: toasts

                    desk: desk
                    bell: bar.bell
                    here: Hypr.focusedScreen === root.screen
                    cards: root.panels.filter(d => d !== notificationPanel)
                }

                // `c_notifications`'s probe (test/lib/e2e.sh), with KUBAOS_TOAST_PROBE=1 only.
                LazyLoader {
                    active: Quickshell.env("KUBAOS_TOAST_PROBE") === "1"

                    ToastProbe {
                        panels: root.panels
                        stacks: ({
                                popups: toasts
                            })
                    }
                }
            }
        }

        // At Lock's look the bar's time hands over to the clock flying out of it.
        Binding {
            target: bar.clock
            property: "timeShown"
            value: powerRoom.n.barTime
            when: powerRoom.active
        }

        Binding {
            target: bar.clock
            property: "aroundShown"
            value: powerRoom.n.around
            when: powerRoom.active
        }

        // Over everything, the bar included: the black and the boot splash's sign.
        PowerSplash {
            anchors.fill: parent
            numbers: powerRoom.n
            visible: powerRoom.active && powerRoom.n.splash > 0
        }
    }

    // One of the bar's pieces of glass, while the bar is there.
    component PieceRegion: Region {
        property Item piece: null

        intersection: Intersection.Combine
        x: piece?.x ?? 0
        y: piece?.y ?? 0
        width: piece && root.barShown ? piece.width : 0
        height: piece && root.barShown ? piece.height : 0
    }
}
