import QtQuick
import KubaOS.Components as K
import qs.components
import qs.services

// Volume, screen brightness and the power stops, compact pills the panel's width. Volume's icon
// mutes and unmutes, keeping the level to come back to; the power slider's icon steps from high to
// low and back. The mic's level is the Audio panel's.
K.Stack {
    id: root

    fill: true
    gap: K.Tokens.space.s8

    K.Slider {
        size: "Compact"
        icon: Audio.icon
        value: Audio.volume
        toggled: Audio.muted
        toggledIcon: "volume_off"
        toggledWords: qsTr("Muted")
        toggleLabel: qsTr("Mute")
        toggledLabel: qsTr("Unmute")
        Accessible.name: "Volume"
        onMoved: v => Audio.setVolume(v)
        onIconActivated: Audio.toggleMute()
    }

    K.Slider {
        visible: Brightness.available
        size: "Compact"
        icon: Brightness.icon
        value: Brightness.value
        Accessible.name: "Brightness"
        onMoved: v => Brightness.set(v)
    }

    PowerSlider {
        size: "Compact"
    }
}
