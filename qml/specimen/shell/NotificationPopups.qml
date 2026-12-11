import QtQuick
import KubaOS.Components as K
import "notes.js" as Notes

// The "Shell only" page's notification popups.
K.Section {
    title: "NotificationPopup"
    description: "A new notification, two lines and quiet: one, and several from one app; at rest, under the pointer, with the keyboard on it and with the signs off, and opened into its card; then its words short, long and translated, with no app's name, and past 99."

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: [Notes.build, Notes.three]

            delegate: K.Flow {
                id: states

                required property var modelData

                gap: K.Tokens.space.s24

                Popup {
                    note: states.modelData
                }

                Popup {
                    note: states.modelData
                    preview: "hovered"
                }

                Popup {
                    note: states.modelData
                    selected: true
                }

                Popup {
                    note: states.modelData
                    selected: true
                    signs: 0
                }

                Popup {
                    note: states.modelData
                    open: true
                }
            }
        }

        Repeater {
            model: [...Notes.lengths(Notes.build, "summary", "Done", "Build finished for kubaos-ui, kubaos-specimen and every crate under the workspace"), ...Notes.lengths(Notes.build, "body", "Ok.", "kubaos-ui and kubaos-specimen built in 41 s; 312 tests passed, none skipped. The specimen's shots changed."), Notes.changed(Notes.battery, {
                    app: ""
                }), Notes.changed(Notes.marco, {
                    count: 140
                })]

            delegate: Popup {
                required property var modelData

                note: modelData
                remaining: 1
            }
        }
    }

    component Popup: K.NotificationPopup {
        property var note: ({})

        implicitWidth: K.Tokens.size.panel - K.Tokens.space.s8 * 2
        // How much of its time a sample has left.
        remaining: 0.6
        appName: note.app ?? ""
        photo: note.photo ?? ""
        when: note.when ?? ""
        count: note.count ?? 1
        unread: note.unread ?? false
        summary: note.summary ?? ""
        body: note.body ?? ""
        mainAction: note.main ?? ""
        otherActions: note.others ?? []
    }
}
