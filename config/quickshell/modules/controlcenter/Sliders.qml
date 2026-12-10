import QtQuick
import KubaOS.Components as K
import qs.components
import qs.services

// Volume, the microphone's level, screen brightness and the power stops, compact pills the panel's
// width. Volume's and the microphone's icons mute and unmute, keeping the level to come back to;
// the power slider's icon steps from high to low and back.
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
        visible: Audio.source !== null
        size: "Compact"
        icon: Audio.inputIcon
        value: Audio.inputVolume
        toggled: Audio.inputMuted
        toggledIcon: "mic_off"
        toggledWords: qsTr("Muted")
        toggleLabel: qsTr("Mute microphone")
        toggledLabel: qsTr("Unmute microphone")
        Accessible.name: "Microphone"
        onMoved: v => Audio.setInputVolume(v)
        onIconActivated: Audio.toggleInputMute()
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
