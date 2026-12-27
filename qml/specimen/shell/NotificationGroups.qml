import QtQuick
import KubaOS.Components as K
import "notes.js" as Notes

// The "Shell only" page's notification groups: at rest, then previewed, then opened.
K.Section {
    title: "NotificationGroup"
    description: "One app's notifications as one thing: one alone, a pair and four at rest, with the keyboard on one; the previews a resting pointer spreads, over what is under them; and opened."

    K.Flow {
        gap: K.Tokens.space.s24

        Group {
            items: [Notes.build]
        }

        Group {
            items: Notes.signal
        }

        Group {
            items: Notes.slack
        }

        Group {
            items: Notes.kubaos
        }

        Group {
            items: Notes.slack
            selected: true
        }

        Held {
            items: Notes.slack
        }

        Held {
            items: Notes.kubaos
        }

        Group {
            items: Notes.slack
            open: true
        }

        Group {
            items: Notes.kubaos
            open: true
        }
    }

    component Group: K.NotificationGroup {
        id: group

        implicitWidth: K.Tokens.size.panel - K.Tokens.space.s8 * 2

        delegate: K.NotificationCard {
            required property int index
            readonly property var note: group.items[index] ?? ({})

            appName: note.app ?? ""
            photo: note.photo ?? ""
            when: note.when ?? ""
            count: (group.standing[index] ?? []).length
            unread: note.unread ?? false
            summary: note.summary ?? ""
            body: note.body ?? ""
            mainAction: note.main ?? ""
            otherActions: note.others ?? []
        }
    }

    // A group previewed, with room under it for the cards that float past its end.
    component Held: Item {
        property alias items: held.items

        implicitWidth: held.implicitWidth
        implicitHeight: held.extent

        Group {
            id: held

            width: implicitWidth
            height: implicitHeight
            armed: true
        }
    }
}
