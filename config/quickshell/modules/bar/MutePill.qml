import QtQuick
import qs.services

// The mute pill on the bar's right, fed from `Audio` (`MuteView`): a press mutes a side, the wheel
// over a circle steps its level by 5% (the output never up past full, but down from a boost), and a
// right press, or a press on a side with no device, opens or closes the Audio panel. A side is
// missing until PipeWire names its default.
MuteView {
    level: Audio.volume
    muted: Audio.muted
    missing: Audio.sink === null
    inputLevel: Audio.inputVolume
    inputMuted: Audio.inputMuted
    inputMissing: Audio.source === null
    recording: Audio.micInUse
    onOutputPressed: Audio.toggleMute()
    onInputPressed: Audio.toggleInputMute()
    onPanelAsked: Panels.toggle("audio")
    onOutputScrolled: steps => Audio.stepVolume(steps)
    onInputScrolled: steps => Audio.setInputVolume(Audio.inputVolume + steps * 0.05)
}
