import QtQuick
import KubaOS.Components as K

// `ListDetail`'s pane: the selected row, in full, on a card 12 inside, as the list's well beside it
// is. A row the selection moved to crossfades in over the last, one typing brought swaps at once,
// and the same row changing in place just updates.
K.Card {
    id: root

    // Which of the two contents shows the entry now.
    property bool flipped: false
    readonly property K.ListDetailContent shown: root.flipped ? second : first
    // Whether the last flip crossfades. A fade still running when the next key comes would make
    // that frame wait on the screen's refresh.
    property bool fading: false

    // Shows `entry`, as `ListDetailContent` takes it, or null for no row, crossfading if `fade`.
    // Entries with the same `key` are one row.
    function show(entry: var, fade: bool): void {
        if ((entry?.key ?? "") === (root.shown.entry?.key ?? "")) {
            root.shown.entry = entry;
            return;
        }
        (root.flipped ? first : second).entry = entry;
        root.fading = fade;
        root.flipped = !root.flipped;
    }

    inset: K.Tokens.space.s12

    component Fade: NumberAnimation {
        duration: K.Tokens.duration.short
        easing.type: Easing.BezierSpline
        easing.bezierCurve: K.Tokens.easing.standard
    }

    K.Stack {
        fill: true
        gap: K.Tokens.space.s16

        // The card's room for content; both contents fill it and crossfade in place.
        Item {
            id: room

            readonly property bool fillWidth: true

            function relayout(): void {
                nothing.relayout();
            }

            implicitHeight: root.height - root.inset * 2

            K.ListDetailContent {
                id: first

                anchors.fill: parent
                opacity: root.flipped ? 0 : 1
                visible: opacity > 0 && entry !== null

                Behavior on opacity {
                    enabled: root.fading

                    Fade {}
                }
            }

            K.ListDetailContent {
                id: second

                anchors.fill: parent
                opacity: root.flipped ? 1 : 0
                visible: opacity > 0 && entry !== null

                Behavior on opacity {
                    enabled: root.fading

                    Fade {}
                }
            }

            // Laid out once, while the panel is built, and shown or hidden by its opacity, so
            // showing it never waits on a layout pass.
            K.Stack {
                id: nothing

                y: K.Look.centre(room.height - implicitHeight, root.dpr)
                width: room.width
                centred: true
                gap: K.Tokens.space.s16
                opacity: root.shown.entry === null ? 1 : 0

                K.Icon {
                    name: "manage_search"
                    size: K.Tokens.icon.s32
                    color: K.Tokens.color.on_surface_variant
                }

                K.Stack {
                    centred: true
                    fill: false
                    gap: K.Tokens.space.s4

                    K.CentredText {
                        text: "Nothing selected"
                        style: K.Tokens.type.subheading
                        color: K.Tokens.color.on_surface
                    }

                    K.CentredText {
                        text: "Pick a row and it shows up here."
                        style: K.Tokens.type.body
                        color: K.Tokens.color.on_surface_variant
                    }
                }

                Behavior on opacity {
                    enabled: root.fading

                    Fade {}
                }
            }
        }
    }
}
