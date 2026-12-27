import QtQuick
import Quickshell
import KubaOS.Components as K
import qs.services
import "../../services/audio.js" as Logic
import "panel.js" as Panel

// The Audio panel, a card under the mute pill: `AudioView` fed from `Audio`. It is as tall as its
// content, its body scrolling past the screen's room. While it shows the meter runs, and as it
// opens `Audio` reads the switches, the headset and the devices again (`metering`); opened by a key
// it lands on the output's slider, lit, and opened by the pointer it lights nothing.
K.Sheet {
    id: root

    // The tab picked, kept while the shell runs.
    property int tab: 0
    readonly property var chosen: Audio.chosen
    readonly property string mode: root.chosen?.kind === "bluetooth" && Audio.headset ? Audio.headsetMode : ""
    readonly property var playsTo: Panel.playsTo(root.chosen, Audio.ownOutput, Audio.outputs)
    readonly property var recordsFrom: Panel.recordsFrom(root.chosen, Audio.ownInput, Audio.inputs)
    readonly property bool inputOff: Panel.micInMusic(root.mode, root.chosen, Audio.ownInput)
    // The codecs of the mode the headset is in, or is on its way to: a codec picked meanwhile waits
    // for that mode, so the one it leaves offers none.
    readonly property var codecs: root.mode === "" ? [] : Audio.headsetCodecs?.[Audio.headsetMode] ?? []
    readonly property var playing: root.apps(Audio.outputApps, Audio.outputs, root.playsTo)
    readonly property var recording: root.apps(Audio.inputApps, Audio.inputs, root.recordsFrom)

    function iconOf(kind: string): string {
        return Logic.kindIcon(kind, true);
    }

    // Each stream as the view's app, kept by its stream: the device it plays to is its own only
    // when it is another listed device than its side's.
    function apps(streams: var, devices: var, side: var): var {
        return streams.map(stream => {
            const own = Panel.appDevice(Audio.deviceOf(stream)?.name ?? "", side, devices);
            const icon = Audio.appIcon(stream);
            return {
                key: stream.id,
                name: Audio.appName(stream),
                source: icon === "" ? "" : Quickshell.iconPath(icon, true),
                picker: Panel.appPicker(devices, side, own, root.iconOf),
                level: stream.audio?.volume ?? 0,
                muted: stream.audio?.muted ?? false,
                device: own
            };
        });
    }

    contentWidth: view.implicitWidth
    contentHeight: view.implicitHeight
    onOpened: {
        view.contentY = 0;
        view.land(Panels.keyed);
    }

    // Counted in while it shows, on each screen alike.
    onShownChanged: Audio.meter(root.shown)
    Component.onCompleted: {
        if (root.shown)
            Audio.meter(true);
    }
    Component.onDestruction: {
        if (root.shown)
            Audio.meter(false);
    }

    AudioView {
        id: view

        anchors.fill: parent
        tallest: root.room
        subtitle: Panel.subtitle({
            outputs: Audio.outputs.length > 0,
            outputMuted: Audio.muted,
            micMuted: Audio.inputMuted,
            recording: root.recording[0]?.name ?? "",
            playing: root.playing[0]?.name ?? "",
            device: root.chosen?.name ?? "",
            // A mic heard, the default's or the input's own: a default with no mic keeps the one
            // in use live.
            deviceMic: root.recordsFrom !== null,
            mode: root.mode,
            level: Audio.volume,
            moved: Panel.moved({
                chosen: root.chosen,
                ownOutput: Audio.ownOutput,
                ownInput: Audio.ownInput,
                playing: root.playing,
                recording: root.recording,
                playsTo: root.playsTo?.node ?? "",
                recordsFrom: root.recordsFrom?.node ?? ""
            }),
            balance: Audio.balance,
            noise: Audio.noiseSuppression
        })

        level: Audio.volume
        outputMuted: Audio.muted
        outputIcon: Audio.icon
        hasOutput: Audio.sink !== null
        inputLevel: Audio.inputVolume
        inputMuted: Audio.inputMuted
        micGone: Audio.source === null || root.inputOff
        metering: root.shown
        meterLevel: Audio.inputLevel

        defaultPicker: ({
                options: Audio.defaults.map(d => d.name),
                icons: Audio.defaults.map(d => root.iconOf(d.kind)),
                trailing: Audio.defaults.map(d => d.input ? "" : "mic_off"),
                picked: Audio.defaults.findIndex(d => d.key === root.chosen?.key),
                placeholder: qsTr("No output device"),
                disabled: Audio.defaults.length === 0
            })
        link: root.chosen ? (root.mode !== "" && Audio.headsetCodec !== "" ? qsTr("%1 · %2").arg(Logic.linkWords(root.chosen.kind)).arg(Logic.codecName(Audio.headsetCodec)) : Logic.linkWords(root.chosen.kind)) : ""
        mode: root.mode
        codecs: root.codecs.map(c => Logic.codecName(c))
        codecWords: root.codecs.map(c => Logic.codecWords(c))
        codec: Math.max(0, root.codecs.indexOf(Audio.headsetCodec))

        tab: root.tab
        inputOff: root.inputOff
        outputPicker: Panel.sidePicker(Audio.outputs, root.chosen?.output ?? null, Audio.ownOutput, qsTr("No output device"), root.iconOf)
        inputPicker: Panel.sidePicker(Audio.inputs, root.chosen?.input ?? null, Audio.ownInput, qsTr("No mic on %1").arg(root.chosen?.name ?? ""), root.iconOf)
        balance: Audio.balance
        playing: root.playing
        recording: root.recording
        noise: Audio.noiseSuppression
        echo: Audio.echoCancellation
        takeover: Audio.takeover

        onOutputMoved: v => Audio.setBoostedVolume(v)
        onOutputMuteToggled: Audio.toggleMute()
        onInputMoved: v => Audio.setInputVolume(v)
        onInputMuteToggled: Audio.toggleInputMute()
        onDefaultPicked: index => Audio.pickDefault(Audio.defaults[index]?.key ?? "")
        onModePicked: mode => Audio.setHeadsetMode(mode)
        onCodecPicked: index => Audio.setHeadsetCodec(root.codecs[index] ?? "")
        onTabPicked: index => root.tab = index
        onSidePicked: (input, index) => {
            const picks = (input ? view.inputPicker : view.outputPicker).picks;
            if (input)
                Audio.setOwnInput(picks[index] ?? "");
            else
                Audio.setOwnOutput(picks[index] ?? "");
        }
        onBalanceMoved: b => Audio.setBalance(b)
        onAppPicked: (input, app, index) => {
            const stream = (input ? Audio.inputApps : Audio.outputApps)[app];
            const node = (input ? root.recording : root.playing)[app]?.picker.picks[index] ?? "";
            if (node === "")
                Audio.followApp(stream);
            else
                Audio.moveApp(stream, Audio.node(node));
        }
        onAppMoved: (input, app, v) => Audio.setAppVolume((input ? Audio.inputApps : Audio.outputApps)[app], v)
        onAppMuteToggled: (input, app) => Audio.toggleAppMute((input ? Audio.inputApps : Audio.outputApps)[app])
        onSwitchToggled: (name, on) => Audio.setSwitch(name, on)
    }
}
