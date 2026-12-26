pragma Singleton
import QtQuick
import "audio.js" as Logic

// Stand-in for Audio: the mockups' laptop. Its built-in speakers at 62% and its built-in mic at 80%,
// a Bluetooth headset (WH-1000XM4), a USB headset, the headphone jack and a screen over HDMI. The
// default is the built-in set until a scene picks another (`pickDefault`), a Bluetooth headset's mode
// Calls until it sets Music. Spotify and Firefox play, Firefox moved to the speakers; nothing records
// until a scene adds Discord. The devices are objects, as PipeWire's nodes are, so a row's device is
// the default one by identity. The apps' icons are the mockups' (`@ICONS@`, filled in as a tree is
// staged). Nothing here reaches PipeWire.
QtObject {
    id: root

    component Device: QtObject {
        property string description
        property string name
        property string kind
        property bool isSink
    }

    component Level: QtObject {
        property real volume
        property bool muted
    }

    component Stream: QtObject {
        property string appName
        property string appIcon
        property bool isSink
        property var device
        property Level audio
    }

    readonly property Device speakers: Device {
        description: "Built-in speakers"
        name: "alsa_output.pci-0000_00_1f.3.analog-stereo"
        kind: "builtin"
        isSink: true
    }
    readonly property Device headphones: Device {
        description: "WH-1000XM4"
        name: "bluez_output.38_18_4C_00_00_01.1"
        kind: "bluetooth"
        isSink: true
    }
    readonly property Device usbOut: Device {
        description: "Arctis Nova Pro Wireless"
        name: "alsa_output.usb-SteelSeries_Arctis_Nova_Pro_Wireless-00.analog-stereo"
        kind: "usb"
        isSink: true
    }
    readonly property Device jack: Device {
        description: "Headphones"
        name: "alsa_output.pci-0000_00_1f.3.analog-stereo.headphones"
        kind: "jack"
        isSink: true
    }
    readonly property Device screen: Device {
        description: "LG ULTRAGEAR"
        name: "alsa_output.pci-0000_00_1f.3.hdmi-stereo"
        kind: "hdmi"
        isSink: true
    }
    readonly property Device microphone: Device {
        description: "Built-in microphone"
        name: "alsa_input.pci-0000_00_1f.3.analog-stereo"
        kind: "builtin"
        isSink: false
    }
    readonly property Device headsetMic: Device {
        description: "WH-1000XM4"
        name: "bluez_input.38_18_4C_00_00_01.0"
        kind: "bluetooth"
        isSink: false
    }
    readonly property Device usbIn: Device {
        description: "Arctis Nova Pro Wireless"
        name: "alsa_input.usb-SteelSeries_Arctis_Nova_Pro_Wireless-00.mono-fallback"
        kind: "usb"
        isSink: false
    }

    readonly property Stream spotify: Stream {
        appName: "Spotify"
        appIcon: "@ICONS@/spotify.svg"
        isSink: true
        device: root.sink
        audio: Level {
            volume: 0.7
        }
    }
    readonly property Stream firefox: Stream {
        appName: "Firefox"
        appIcon: "@ICONS@/firefox.svg"
        isSink: true
        device: root.speakers
        audio: Level {
            volume: 0.45
        }
    }
    readonly property Stream discord: Stream {
        appName: "Discord"
        appIcon: "@ICONS@/discord.svg"
        isSink: false
        device: root.source
        audio: Level {
            volume: 0.6
        }
    }

    // The machine's devices; a scene may take some away.
    property var sinks: [root.speakers, root.headphones, root.usbOut, root.jack, root.screen]
    property var sources: [root.microphone, root.headsetMic, root.usbIn]
    readonly property var outputs: root.sinks.map(root.listed)
    readonly property var inputs: root.sources.map(root.listed)
    // The built-in speakers pair with the built-in mic; a headset is one with its own mic; the jack
    // and the screen stand alone.
    readonly property var defaults: root.sinks.map(sink => {
        const twin = sink.kind === "builtin" ? root.sources.find(s => s.kind === "builtin") : sink.kind === "bluetooth" || sink.kind === "usb" ? root.sources.find(s => s.kind === sink.kind) : null;
        return {
            key: sink.name,
            name: sink.kind === "builtin" && twin ? "Built-in" : sink.description,
            kind: sink.kind,
            set: sink.kind === "builtin" && twin !== null && twin !== undefined,
            output: root.listed(sink),
            input: twin ? root.listed(twin) : null
        };
    })
    property string defaultKey: root.speakers.name
    property string ownOutput: ""
    property string ownInput: ""
    readonly property var chosen: Logic.chosen({
            default: root.defaultKey
        }, root.defaults, "")
    readonly property var sink: root.node(root.ownOutput || (root.chosen?.output?.node ?? ""))
    readonly property var source: root.node(root.ownInput || (root.chosen?.input?.node ?? "")) ?? (root.chosen ? null : root.sources[0] ?? null)
    readonly property bool ready: true
    property real volume: 0.62
    property bool muted: false
    readonly property real boostMax: 1.5
    property real balance: 0
    property real inputVolume: 0.8
    property bool inputMuted: false
    readonly property string inputIcon: inputMuted || inputVolume <= 0 ? "mic_off" : "mic"
    readonly property string icon: muted || volume <= 0 ? "volume_off" : volume < 0.34 ? "volume_mute" : volume < 0.67 ? "volume_down" : "volume_up"

    property var outputApps: [root.spotify, root.firefox]
    property var inputApps: []
    readonly property bool micInUse: root.inputApps.length > 0

    readonly property bool headset: root.sink?.kind === "bluetooth"
    readonly property string headsetDevice: root.headset ? root.sink.description : ""
    property string headsetMode: "calls"
    // Nothing is under way here: the mode asked for is the one read.
    readonly property string headsetModeRead: root.headsetMode
    readonly property var headsetCodecs: ({
            calls: ["msbc", "cvsd"],
            music: ["ldac", "aac", "sbc"]
        })
    property string headsetCodec: root.headsetMode === "music" ? "ldac" : "msbc"

    property bool noiseSuppression: true
    property bool echoCancellation: false
    property bool takeover: true
    property int meters: 0
    readonly property bool metering: root.meters > 0
    property real inputLevel: 0.46

    function meter(on: bool): void {
        root.meters = Math.max(0, root.meters + (on ? 1 : -1));
    }

    function listed(node: var): var {
        return {
            id: 0,
            node: node.name,
            name: node.description,
            kind: node.kind
        };
    }

    function node(name: string): var {
        return [...root.sinks, ...root.sources].find(n => n.name === name) ?? null;
    }

    function device(name: string): var {
        return [...root.outputs, ...root.inputs].find(d => d.node === name) ?? null;
    }

    // As the real one: a default with no mic keeps the mic in use live, as the input's own.
    function pickDefault(key: string): void {
        const choice = root.defaults.find(d => d.key === key);
        if (!choice)
            return;
        const state = Logic.pickedDefault(choice, root.source?.name ?? "");
        root.defaultKey = state.default;
        root.ownOutput = state.output;
        root.ownInput = state.input;
    }

    function setOwnOutput(name: string): void {
        root.ownOutput = name;
    }

    function setOwnInput(name: string): void {
        root.ownInput = name;
    }

    function setSwitch(name: string, on: bool): void {
        if (name === "noise")
            root.noiseSuppression = on;
        else if (name === "echo")
            root.echoCancellation = on;
        else if (name === "takeover")
            root.takeover = on;
    }

    function refreshSwitches(): void {
    }

    function refreshDevices(): void {
    }

    function setHeadsetCodec(codec: string): void {
        if (root.headset && codec !== "")
            root.headsetCodec = codec;
    }

    function setVolume(v: real): void {
        root.muted = false;
        root.volume = Logic.clamp(v, 1);
    }

    function stepVolume(steps: int): void {
        if (steps !== 0)
            root.setBoostedVolume(Logic.stepped(root.volume, steps));
    }

    function setBoostedVolume(v: real): void {
        root.muted = false;
        root.volume = Logic.clamp(v, root.boostMax);
    }

    function toggleMute(): void {
        root.muted = !root.muted;
    }

    function setBalance(b: real): void {
        root.balance = Math.max(-1, Math.min(1, b));
    }

    function setInputVolume(v: real): void {
        root.inputMuted = false;
        root.inputVolume = Logic.clamp(v, 1);
    }

    function toggleInputMute(): void {
        root.inputMuted = !root.inputMuted;
    }

    function setDefault(node: var): void {
    }

    function setDefaultSource(node: var): void {
    }

    function label(node: var): string {
        return node?.description || node?.name || "Unknown device";
    }

    function kindOf(node: var): string {
        return root.device(node?.name ?? "")?.kind ?? "";
    }

    function connectionName(node: var): string {
        return Logic.linkWords(root.kindOf(node));
    }

    function connectionIcon(node: var): string {
        return Logic.kindIcon(root.kindOf(node), node?.isSink ?? false);
    }

    function appName(stream: var): string {
        return stream.appName;
    }

    function appIcon(stream: var): string {
        return stream.appIcon;
    }

    function deviceOf(stream: var): var {
        return stream.device;
    }

    function setAppVolume(stream: var, v: real): void {
        stream.audio.muted = false;
        stream.audio.volume = Logic.clamp(v, 1);
    }

    function setAppMuted(stream: var, muted: bool): void {
        stream.audio.muted = muted;
    }

    function toggleAppMute(stream: var): void {
        stream.audio.muted = !stream.audio.muted;
    }

    function moveApp(stream: var, device: var): void {
        stream.device = device;
    }

    function followApp(stream: var): void {
        stream.device = stream.isSink ? root.sink : root.source;
    }

    // A new mode takes its own codec, its best.
    function setHeadsetMode(mode: string): void {
        if (!root.headset || (mode !== "calls" && mode !== "music") || mode === root.headsetMode)
            return;
        root.headsetMode = mode;
        root.headsetCodec = root.headsetCodecs[mode][0];
    }

    function refreshHeadset(): void {
    }
}
