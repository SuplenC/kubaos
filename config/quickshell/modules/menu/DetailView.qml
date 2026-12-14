import QtQuick
import KubaOS.Components as K

// A detail View: the Extension's Markdown, and its metadata under it as a `DescriptionList`. Long
// content scrolls, reaching into the room around it up to the panel's parts.
Item {
    id: view

    property string markdown: ""
    // Each `{label, value}`.
    property var metadata: []
    // The room between it and what the menu draws above and below it.
    property real room: 0

    // Cut at the parts around it, which the scroll's reach would pass.
    Item {
        x: -scroll.reachSides
        y: -view.room
        width: view.width + scroll.reachSides * 2
        height: view.height + view.room * 2
        clip: true

        K.Scroll {
            id: scroll

            x: scroll.reachSides
            y: view.room
            width: view.width
            height: view.height
            roomAbove: view.room
            roomBelow: view.room

            K.Stack {
                width: view.width
                fill: true
                gap: K.Tokens.space.s24

                // Markdown sets its own runs of bold, italics, headings and lists, and their line
                // spacing, which `K.Text` has no way to; the body style is its base.
                Text {
                    readonly property bool fillWidth: true

                    wrapMode: Text.Wrap
                    textFormat: Text.MarkdownText
                    text: view.markdown
                    color: K.Tokens.color.on_surface
                    linkColor: K.Tokens.color.primary
                    font.family: K.Tokens.type.body.family
                    font.weight: K.Tokens.type.body.weight
                    font.pixelSize: K.Tokens.type.body.size
                    // Drawn as `K.Text` draws, the metadata under it included, so the View sets in
                    // one kind of glyph.
                    font.hintingPreference: Font.PreferNoHinting
                    renderType: Text.NativeRendering
                }

                K.DescriptionList {
                    visible: view.metadata.length > 0
                    facts: view.metadata
                }
            }
        }
    }
}
