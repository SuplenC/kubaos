import QtQuick
import KubaOS.Components as K
import "notes.js" as Notes

// The "Shell only" page's notification cards, each in a room as wide as the popup stack holds one.
K.Section {
    title: "NotificationCard"
    description: "One notification: who sent it and when, its words, its actions. Unread and read, a stack's newest, a critical one, a popup with its time left; lit by the keyboard, with the signs off, pressed and unfolded; then its words and its sender's name short, long and translated."

    K.Flow {
        gap: K.Tokens.space.s24

        Card {
            note: Notes.ola
        }

        Card {
            note: Notes.build
        }

        Card {
            note: Notes.kubaOne
        }

        Card {
            note: Notes.ola
            count: 4
            opens: true
            selected: true
        }

        Card {
            note: Notes.critical
        }

        Card {
            note: Notes.build
            popup: true
            remaining: 0.6
        }

        Card {
            note: Notes.ola
            popup: true
            remaining: 0.5
        }

        Card {
            note: Notes.build
            selected: true
        }

        Card {
            note: Notes.build
            selected: true
            signs: 0
        }

        Card {
            note: Notes.build
            preview: "pressed"
        }

        Card {
            note: Notes.build
            unfolded: true
        }

        // As it starts to unfold: its whole text laid out, and cut where it was folded.
        Card {
            note: Notes.build
            // The least that lays the whole text out, under a device pixel.
            unfolding: 1e-6
        }

        Card {
            note: Notes.critical
            selected: true
        }

        Card {
            note: Notes.critical
            selected: true
            signs: 0
        }

        Card {
            note: Notes.battery
        }

        Card {
            note: Notes.changed(Notes.ola, {
                app: ""
            })
        }

        Repeater {
            model: Notes.lengths(Notes.build, "summary", "Done", "Build finished for kubaos-ui, kubaos-specimen and every crate under the workspace")

            delegate: Card {
                required property var modelData

                note: modelData
            }
        }

        Repeater {
            model: Notes.lengths(Notes.build, "body", "Ok.", "kubaos-ui and kubaos-specimen built in 41 s; 312 tests passed, none skipped. The specimen's shots changed for the components page, the motion page and the colour page.")

            delegate: Card {
                required property var modelData

                note: modelData
            }
        }

        Repeater {
            model: Notes.lengths(Notes.ola, "app", "Qt", "Thunderbird Daily Nightly Developer Edition")

            delegate: Card {
                required property var modelData

                note: modelData
                count: 12
            }
        }
    }

    component Card: K.NotificationCard {
        property var note: ({})

        implicitWidth: K.Tokens.size.panel - K.Tokens.space.s8 * 2
        appName: note.app ?? ""
        photo: note.photo ?? ""
        when: note.when ?? ""
        unread: note.unread ?? false
        critical: note.critical ?? false
        summary: note.summary ?? ""
        body: note.body ?? ""
        mainAction: note.main ?? ""
        otherActions: note.others ?? []
    }
}
