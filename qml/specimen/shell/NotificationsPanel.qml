import QtQuick
import KubaOS.Components as K
import "notes.js" as Notes

// The notifications panel as the mockups draw it (`design/mockups/src/pages/shell/notification-parts.ts`):
// its card under the bell, the header with Do not disturb and Clear all, New then Earlier, one
// app's in a group, the keys floating in its bottom right corner. The shell's own
// (`config/quickshell/modules/notifications/NotificationPanel.qml`) is laid out the same way.
Corner {
    id: notifications

    itemEnd: K.Tokens.space.s64 + K.Tokens.space.s32 + K.Tokens.space.s8
    itemWidth: K.Tokens.space.s24
    // `rest`, or the body nothing at all, still loading or broken.
    property string shows: "rest"
    // New then Earlier, each its groups of notifications.
    property var sections: [
        {
            label: "New",
            groups: [Notes.slack, [Notes.build]]
        },
        {
            label: "Earlier",
            groups: [Notes.signal, Notes.kubaos]
        }
    ]
    // The groups opened, the one the keyboard is on and the one previewed, by their places down
    // the list.
    property var opened: []
    property int selected: -1
    // The group whose newest card shows its whole text, by its place down the list.
    property int unfolded: -1
    property int fanned: -1
    property string title: "Notifications"
    property string subtitle: "5 new"
    property bool dnd: false
    // How far down it is scrolled, as a share of the way.
    property real down: 0
    // Whether the keyboard is on Do not disturb, and how brightly its light burns.
    property bool lit: false
    property real signs: K.Look.signs
    // The keys' card shown.
    property bool keys: false
    readonly property var rows: {
        const out = [];
        let place = 0;
        for (const section of notifications.sections) {
            if (section.groups.length === 0)
                continue;
            out.push({
                label: section.label,
                first: out.length === 0
            });
            for (const items of section.groups)
                out.push({
                    items: items,
                    place: place++
                });
        }
        return out;
    }
    // The previewed group's row, which every other row sits back behind.
    readonly property Item liftedRow: {
        const at = notifications.rows.findIndex(row => row.place === notifications.fanned);
        return at >= 0 && at < rowItems.count ? rowItems.itemAt(at) : null;
    }

    contentWidth: notificationsPage.implicitWidth
    contentHeight: notificationsPage.implicitHeight

    panel: [
        K.PanelPage {
            id: notificationsPage

            anchors.fill: parent
            title: notifications.title
            subtitle: notifications.subtitle
            tallest: notifications.tallest
            least: notifications.tallest
            contentY: K.Look.snap(notifications.down * notificationsPage.travel, notifications.dpr)
            actions: [
                Item {
                    implicitWidth: dndButton.implicitWidth
                    implicitHeight: dndButton.implicitHeight

                    Action {
                        id: dndButton

                        icon: "dark_mode"
                        label: notifications.dnd ? "Do not disturb is on" : "Do not disturb"
                        kind: notifications.dnd ? "Filled" : "Text"
                        explained: true
                        focused: notifications.lit
                        signs: notifications.signs
                    }

                    K.Tooltip {
                        title: dndButton.label
                        body: notifications.dnd ? "Until you turn it off" : "Turns on by itself while you share your screen or a window is fullscreen"
                        held: "end"
                        within: notificationsPage
                        shown: notifications.lit
                    }
                },
                // With nothing to clear, Clear all goes.
                Action {
                    visible: !(notifications.shows === "empty" || (notifications.shows === "rest" && notifications.rows.length === 0))
                    icon: "clear_all"
                    label: "Clear all"
                }
            ]

            // The panel's own list, which says nothing of itself, as the shell's is.
            Column {
                id: sections

                width: parent.width
                visible: notifications.shows === "rest" && notifications.rows.length > 0
                spacing: K.Tokens.space.s8

                Repeater {
                    id: rowItems

                    model: notifications.rows

                    delegate: Loader {
                        id: entry

                        required property var modelData
                        readonly property Item lifted: notifications.liftedRow
                        readonly property bool covered: entry.lifted !== null && entry.y < entry.lifted.y + entry.lifted.item.extent && entry.y + entry.height > entry.lifted.y

                        width: sections.width
                        z: entry === entry.lifted ? 1 : 0
                        // Every other row sits back behind a group's preview, and goes where the
                        // preview covers it.
                        opacity: !entry.lifted || entry === entry.lifted ? 1 : 1 - (entry.covered ? 1 : K.Tokens.opacity.recede) * entry.lifted.item.recede
                        sourceComponent: entry.modelData.label ? label : group

                        Component {
                            id: label

                            Item {
                                implicitHeight: words.implicitHeight + (entry.modelData.first ? 0 : K.Tokens.space.s8)

                                K.Text {
                                    id: words

                                    y: parent.implicitHeight - height
                                    text: entry.modelData.label
                                    style: K.Tokens.type.label
                                    color: K.Tokens.color.on_surface_variant
                                }
                            }
                        }

                        Component {
                            id: group

                            NoteGroup {
                                items: entry.modelData.items
                                open: notifications.opened.includes(entry.modelData.place)
                                unfoldedNewest: notifications.unfolded === entry.modelData.place
                                selected: notifications.selected === entry.modelData.place
                                armed: notifications.fanned === entry.modelData.place
                            }
                        }
                    }
                }
            }

            // Nothing at all: one quiet line in the middle of the body's room.
            Item {
                width: parent.width
                height: notifications.tallest - K.Tokens.size.control_sm * 4
                visible: notifications.shows === "empty" || (notifications.shows === "rest" && notifications.rows.length === 0)

                K.Text {
                    x: K.Look.centre(parent.width - width, notifications.dpr)
                    y: K.Look.centre(parent.height - height, notifications.dpr)
                    text: "Nothing new."
                    style: K.Tokens.type.body
                    color: K.Tokens.color.on_surface_variant
                }
            }

            PanelLoading {
                width: parent.width
                visible: notifications.shows === "loading"
                tile: true
                standsFor: [
                    {
                        title: "Screenshot saved",
                        subtitle: "Pictures · now",
                        icon: "screenshot_region"
                    },
                    {
                        title: "kubaos-0.4.iso downloaded",
                        subtitle: "Firefox · 2 min",
                        icon: "download"
                    },
                    {
                        title: "Battery at 20%",
                        subtitle: "Plug in soon · 5 min",
                        icon: "battery_1_bar"
                    },
                    {
                        title: "Updates installed",
                        subtitle: "Restart to finish · 12 min",
                        icon: "system_update_alt"
                    }
                ]
            }

            K.ErrorBlock {
                width: parent.width
                visible: notifications.shows === "error"
                message: "The notification daemon stopped answering."
                hint: "Restart the shell with Super+Shift+R."
            }
        },
        // The keys, floating in its bottom right corner, their card above them held to their end.
        Item {
            parent: notificationsPage
            z: 2
            x: notificationsPage.width - K.Tokens.space.s16 - width
            y: notificationsPage.height - K.Tokens.space.s16 - height
            implicitWidth: keysButton.implicitWidth
            implicitHeight: keysButton.implicitHeight

            K.IconButton {
                id: keysButton

                icon: "keyboard"
                label: "Keys"
                kind: "Tonal"
                size: "Sm"
                explained: true
                activeFocusOnTab: false
            }

            K.Tooltip {
                title: "Keys"
                held: "end"
                within: notificationsPage
                shown: notifications.keys

                KeysCard {}
            }
        }
    ]

    component Action: K.IconButton {
        kind: "Text"
        size: "Sm"
        activeFocusOnTab: false
    }
}
