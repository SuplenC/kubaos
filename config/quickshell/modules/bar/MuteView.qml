import QtQuick
import KubaOS.Components as K

// The mute pill, with no service behind it (`MutePill` feeds it): the output's symbol, then the
// mic's, each a circle that mutes its side, the wheel over it its level, and says where its side
// stands in a Hint under it. A side muted, or with no device, is crossed in `error`, and a press on
// one with no device opens the Audio panel instead; the mic carries the microphone's privacy dot
// while an app records from it, unless it is muted. A right press on the pill opens the Audio
// panel. In the narrowest bar the mic stands alone (`micOnly`), the output left to its keys and the
// OSD.
BarItem {
    id: root

    // The output's level, 0 to 1, which picks its symbol, and the mic's.
    property real level: 0
    property bool muted: false
    property bool missing: false
    property real inputLevel: 0
    property bool inputMuted: false
    property bool inputMissing: false
    property bool recording: false
    property bool micOnly: false
    // A sample's: one side's circle held hovered or pressed, or both (`both`), `{ side, state }`.
    property var pinned: ({})
    // Its circles' hints above them whatever the room.
    property bool hintAbove: false
    readonly property bool crossed: root.muted || root.missing
    readonly property bool inputCrossed: root.inputMuted || root.inputMissing

    // Its width at rest, with both circles or the mic's alone, which the bar's narrowing weighs.
    function extent(micOnly: bool): real {
        const circles = micOnly ? 1 : 2;
        return K.Look.snapUp(circles * K.Tokens.size.chip + (circles + 1) * K.Tokens.space.s4, root.dpr);
    }

    signal outputPressed
    signal inputPressed
    signal panelAsked
    signal outputScrolled(int steps)
    signal inputScrolled(int steps)

    // The pill whole, whichever circle the pointer is on or presses: the light lies under both.
    held: root.down || output.down || input.down
    pointed: (root.hovered || root.held || output.hovered || input.hovered) && root.shows ? root : null
    opens: true
    padding: K.Tokens.space.s4
    spacing: K.Tokens.space.s4
    onRightClicked: root.panelAsked()

    PillCircle {
        id: output

        visible: !root.micOnly
        preview: ["output", "both"].includes(root.pinned.side) ? root.pinned.state : ""
        wheels: true
        hintAbove: root.hintAbove
        label: root.missing ? qsTr("Open the Audio panel") : root.muted ? qsTr("Unmute the output") : qsTr("Mute the output")
        hint: root.missing ? qsTr("No output device") : root.muted ? qsTr("Volume muted") : qsTr("Volume %1%").arg(Math.round(root.level * 100))
        onPressed: root.missing ? root.panelAsked() : root.outputPressed()
        onScrolled: steps => root.outputScrolled(steps)

        K.Icon {
            x: K.Look.centre(parent.width - width, root.dpr)
            y: K.Look.centre(parent.height - height, root.dpr)
            name: root.crossed || root.level <= 0 ? "volume_off" : root.level < 0.34 ? "volume_mute" : root.level < 0.67 ? "volume_down" : "volume_up"
            size: K.Tokens.icon.s16
            color: root.crossed ? K.Tokens.color.error : K.Tokens.color.on_surface_variant
        }
    }

    PillCircle {
        id: input

        wheels: true
        hintAbove: root.hintAbove
        preview: ["input", "both"].includes(root.pinned.side) ? root.pinned.state : ""
        label: root.inputMissing ? qsTr("Open the Audio panel") : root.inputMuted ? qsTr("Unmute the mic") : qsTr("Mute the mic")
        hint: root.inputMissing ? qsTr("No mic") : root.inputMuted ? qsTr("Mic muted") : qsTr("Mic %1%").arg(Math.round(root.inputLevel * 100))
        onPressed: root.inputMissing ? root.panelAsked() : root.inputPressed()
        onScrolled: steps => root.inputScrolled(steps)

        K.BadgedIcon {
            x: K.Look.centre(parent.width - width, root.dpr)
            y: K.Look.centre(parent.height - height, root.dpr)
            name: root.inputCrossed ? "mic_off" : "mic"
            size: K.Tokens.icon.s16
            color: root.inputCrossed ? K.Tokens.color.error : K.Tokens.color.on_surface_variant
            badged: root.recording && !root.inputCrossed
            meaning: "microphone"
        }
    }
}
