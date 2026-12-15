import QtQuick
import KubaOS.Components as K

// A notification group of the mockups' notes (`notes.js`), each card fed from its note: the "Shell
// only" page's panels and peek.
K.NotificationGroup {
    id: group

    // Its newest card's text unfolded to the whole of it.
    property bool unfoldedNewest: false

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
        unfolded: group.unfoldedNewest && index === 0
    }
}
