pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Pipewire
import "audio.js" as Logic

// Default PipeWire output and input: each one's level and mute, the output's boost and balance,
// the lists to pick the defaults from, the apps playing and recording, and a Bluetooth headset's
// mode and codec (`dot-audio headset`). Over PipeWire's two defaults it keeps the Audio panel's
// one: a default device that sets the output and its mic together, with each side's own device
// over it (`chosen`, `ownOutput`, `ownInput`, remembered in `ShellState`). Each device's link and
// the defaults to pick from are `dot-audio devices`', read again as devices come and go. While
// `metering` is on, `dot-audio level` reads the default input's peak into `inputLevel`.
Singleton {
    id: root

    readonly property PwNode sink: Pipewire.defaultAudioSink
    readonly property bool ready: sink?.ready ?? false
    // The output's level, from 0 to `boostMax`: its loudest channel, so balance leaves it be.
    readonly property real volume: Logic.level(root.sinkVolumes)
    readonly property bool muted: sink?.audio?.muted ?? false
    readonly property real boostMax: Logic.boostMax
    // From -1 (left only) to 1 (right only); 0 for a mono output.
    readonly property real balance: Logic.balance(root.sinkSides, root.sinkVolumes)
    readonly property var sinks: Pipewire.nodes.values.filter(n => n.isSink && !n.isStream && n.audio)
    readonly property PwNode source: Pipewire.defaultAudioSource
    readonly property var sources: Pipewire.nodes.values.filter(n => !n.isSink && !n.isStream && n.audio)
    readonly property real inputVolume: source?.audio?.volume ?? 0
    readonly property bool inputMuted: source?.audio?.muted ?? false
    readonly property string inputIcon: inputMuted || inputVolume <= 0 ? "mic_off" : "mic"
    readonly property string icon: muted || volume <= 0 ? "volume_off" : volume < 0.34 ? "volume_mute" : volume < 0.67 ? "volume_down" : "volume_up"

    // Apps playing and apps recording, as their PipeWire streams.
    readonly property var outputApps: Logic.apps(root.streams, true)
    readonly property var inputApps: Logic.apps(root.streams, false)
    readonly property bool micInUse: root.inputApps.length > 0

    // The default output's Bluetooth headset, when it is one: its name and "calls" or "music", the
    // mode asked for while a switch to it is under way (`asked`), else the one read.
    readonly property bool headset: root.headsetState.device !== ""
    readonly property string headsetDevice: root.headsetState.device
    readonly property string headsetMode: root.asked.mode || root.headsetState.mode
    // The mode as last read, whose codecs the headset has.
    readonly property string headsetModeRead: root.headsetState.mode

    // The headset's codec, the one asked for while a switch to it is under way, and every codec of
    // each mode, best first.
    readonly property string headsetCodec: root.asked.codec || root.headsetState.codec
    readonly property var headsetCodecs: root.headsetState.codecs

    // Every output and input `dot-audio devices` lists, each `{ id, node, name, kind }`, and the
    // defaults to pick from, each `{ key, name, kind, set, output, input }`.
    readonly property var outputs: root.deviceState.outputs
    readonly property var inputs: root.deviceState.inputs
    readonly property var defaults: root.deviceState.defaults
    // The default chosen, and each side's own device over it, a node name; "" while a side
    // follows the default.
    readonly property var chosen: Logic.chosen(root.defaultsState, root.defaults, root.sink?.name ?? "")
    readonly property string ownOutput: root.defaultsState.output
    readonly property string ownInput: root.defaultsState.input
    readonly property var defaultsState: ({
            default: ShellState.audioDefault,
            output: ShellState.audioOutput,
            input: ShellState.audioInput
        })

    // The three switches, as `dot-audio status` reads them.
    readonly property bool noiseSuppression: root.switches.noise === true
    readonly property bool echoCancellation: root.switches.echo === true
    readonly property bool takeover: root.switches.takeover === true

    // The default input's peak, 0 to 1, while `metering`.
    property bool metering: false
    property real inputLevel: 0

    readonly property var sinkVolumes: sink?.audio ? [...sink.audio.volumes] : []
    readonly property var sinkSides: sink?.audio ? [...sink.audio.channels].map(c => Logic.sideOf(PwAudioChannel.toString(c))) : []
    readonly property var streams: Pipewire.nodes.values.filter(n => n.isStream && n.audio)
    property var headsetState: Logic.headsetStatus("")
    // The mode and codec asked for, kept until the read after the switches settle: a second pick
    // while one runs is checked against the first, not the mode it leaves. A switch that failed
    // shows the mode read once it settles.
    property var asked: ({
            mode: "",
            codec: ""
        })
    property bool switching: false
    property var deviceState: Logic.devicesStatus("")
    property var switches: ({})
    // The nodes the device list was last read for, so a stream coming or going reads nothing.
    readonly property string deviceNodes: [...root.sinks, ...root.sources].map(n => n.name).join(" ")
    // A Bluetooth headset's own nodes. WirePlumber keeps one loopback output and input for a headset
    // across its profiles, so a new mode or codec changes no default; only the nodes behind them
    // come anew.
    readonly property string headsetNodes: Pipewire.nodes.values.filter(n => (n.name ?? "").startsWith("bluez_")).map(n => `${n.id} ${n.name}`).join(" ")

    // Sets the output's level, up to full, as the volume keys do.
    function setVolume(v: real): void {
        if (!sink?.audio)
            return;
        sink.audio.muted = false;
        sink.audio.volumes = Logic.leveled(root.sinkVolumes, v, 1);
    }

    // Sets the output's level, past full up to `boostMax`.
    function setBoostedVolume(v: real): void {
        if (!sink?.audio)
            return;
        sink.audio.muted = false;
        sink.audio.volumes = Logic.leveled(root.sinkVolumes, v, root.boostMax);
    }

    // Steps the output's level by the wheel's `steps` (`Logic.stepped`).
    function stepVolume(steps: int): void {
        if (steps !== 0)
            root.setBoostedVolume(Logic.stepped(root.volume, steps));
    }

    function toggleMute(): void {
        if (sink?.audio)
            sink.audio.muted = !sink.audio.muted;
    }

    function setBalance(b: real): void {
        if (sink?.audio)
            sink.audio.volumes = Logic.balanced(root.sinkSides, root.sinkVolumes, b);
    }

    function setInputVolume(v: real): void {
        if (!source?.audio)
            return;
        source.audio.muted = false;
        source.audio.volume = Logic.clamp(v, 1);
    }

    function toggleInputMute(): void {
        if (source?.audio)
            source.audio.muted = !source.audio.muted;
    }

    function setDefault(node: PwNode): void {
        Pipewire.preferredDefaultAudioSink = node;
    }

    function setDefaultSource(node: PwNode): void {
        Pipewire.preferredDefaultAudioSource = node;
    }

    // The output or input node named `name`, or null.
    function node(name: string): PwNode {
        return [...root.sinks, ...root.sources].find(n => n.name === name) ?? null;
    }

    // The listed device of the node named `name`, `{ id, node, name, kind }`, or null.
    function device(name: string): var {
        return [...root.outputs, ...root.inputs].find(d => d.node === name) ?? null;
    }

    // Makes the default `key` names the output's, and its mic the input's: both sides follow it.
    function pickDefault(key: string): void {
        const choice = root.defaults.find(d => d.key === key);
        if (!choice)
            return;
        root.keep(Logic.pickedDefault(choice, root.source?.name ?? ""));
        const output = root.node(choice.output.node);
        if (output)
            root.setDefault(output);
        const input = choice.input ? root.node(choice.input.node) : null;
        if (input)
            root.setDefaultSource(input);
    }

    // Gives the output a device of its own, or with "" back to the default's. With no default saved
    // (it follows PipeWire's), the one it is over is saved with it, so the Default stays itself.
    function setOwnOutput(name: string): void {
        const target = root.node(name || (root.chosen?.output?.node ?? ""));
        root.keep(Object.assign({}, root.defaultsState, {
            default: root.defaultsState.default || (root.chosen?.key ?? ""),
            output: name
        }));
        if (target)
            root.setDefault(target);
    }

    // Gives the mic a device of its own, or with "" back to the default's.
    function setOwnInput(name: string): void {
        const target = root.node(name || (root.chosen?.input?.node ?? ""));
        root.keep(Object.assign({}, root.defaultsState, {
            default: root.defaultsState.default || (root.chosen?.key ?? ""),
            input: name
        }));
        if (target)
            root.setDefaultSource(target);
    }

    function keep(state: var): void {
        ShellState.audioDefault = state.default;
        ShellState.audioOutput = state.output;
        ShellState.audioInput = state.input;
    }

    function refreshDevices(): void {
        devicesStatus.running = true;
    }

    // Turns a switch, "noise", "echo" or "takeover", on or off.
    function setSwitch(name: string, on: bool): void {
        if (!["noise", "echo", "takeover"].includes(name))
            return;
        root.switches = Object.assign({}, root.switches, {
            [name]: on
        });
        switchSet.command = ["dot-audio", name, on ? "on" : "off"];
        switchSet.running = true;
    }

    function refreshSwitches(): void {
        switchesStatus.running = true;
    }

    function setHeadsetCodec(codec: string): void {
        if (!root.headset || codec === "" || codec === root.headsetCodec)
            return;
        root.ask({
            codec: codec
        }, ["dot-audio", "codec", codec]);
    }

    // Runs a headset switch, keeping what it asks for; Quickshell runs one asked for while another
    // runs after it.
    function ask(what: var, command: var): void {
        root.asked = Object.assign({}, root.asked, what);
        root.switching = true;
        headsetSwitch.command = command;
        headsetSwitch.running = true;
    }

    function label(node: PwNode): string {
        return node?.description || node?.nickname || node?.name || "Unknown device";
    }

    // How the device is attached: "bluetooth", "usb", "hdmi", "builtin", or "" for a virtual one.
    // A Bluetooth headset's nodes are loopbacks WirePlumber makes, without the device's
    // `device.api`, so they are known by their `bluez_` names.
    function connection(node: PwNode): string {
        const props = node?.properties ?? {};
        const api = props["device.api"] ?? "";
        if (api === "bluez5" || (node?.name ?? "").startsWith("bluez_"))
            return "bluetooth";
        if (api === "")
            return "";
        if (props["device.bus"] === "usb")
            return "usb";
        if ((props["device.profile.name"] ?? "").includes("hdmi"))
            return "hdmi";
        return "builtin";
    }

    function connectionName(node: PwNode): string {
        switch (connection(node)) {
        case "bluetooth":
            return qsTr("Bluetooth");
        case "usb":
            return qsTr("USB");
        case "hdmi":
            return qsTr("HDMI");
        case "builtin":
            return qsTr("Built-in");
        }
        return "";
    }

    function connectionIcon(node: PwNode): string {
        switch (connection(node)) {
        case "bluetooth":
            return "bluetooth";
        case "usb":
            return "usb";
        case "hdmi":
            return "tv";
        }
        return node?.isSink ? "speaker" : "mic";
    }

    function appName(stream: PwNode): string {
        return Logic.appName(stream?.properties) || qsTr("Unknown app");
    }

    // An icon name for the theme: the one the app gives its stream, else its desktop entry's.
    // Reading the entries makes a binding over this look again once they are scanned, which
    // finishes seconds after the shell starts.
    function appIcon(stream: PwNode): string {
        const props = stream?.properties;
        if (DesktopEntries.applications.values.length === 0)
            return props?.["application.icon-name"] ?? "";
        if (props?.["application.icon-name"])
            return props["application.icon-name"];
        for (const key of Logic.entryKeys(props)) {
            const entry = DesktopEntries.heuristicLookup(key);
            if (entry?.icon)
                return entry.icon;
        }
        return "";
    }

    // The device an app plays to or records from; null while it isn't linked.
    function deviceOf(stream: PwNode): PwNode {
        return Logic.deviceOf(stream, Pipewire.linkGroups.values);
    }

    function setAppVolume(stream: PwNode, v: real): void {
        if (!stream?.audio)
            return;
        stream.audio.muted = false;
        stream.audio.volume = Logic.clamp(v, 1);
    }

    function setAppMuted(stream: PwNode, muted: bool): void {
        if (stream?.audio)
            stream.audio.muted = muted;
    }

    function toggleAppMute(stream: PwNode): void {
        if (stream?.audio)
            stream.audio.muted = !stream.audio.muted;
    }

    // Sends an app to another device. Quickshell has no write to PipeWire's metadata, so it goes
    // through `pw-metadata`; WirePlumber moves the stream and keeps it there.
    function moveApp(stream: PwNode, device: PwNode): void {
        if (stream && device)
            Quickshell.execDetached(["pw-metadata", String(stream.id), "target.object", Logic.targetName(device)]);
    }

    // Lets an app follow its side's device again: WirePlumber links it to the default.
    function followApp(stream: PwNode): void {
        if (stream)
            Quickshell.execDetached(["pw-metadata", "-d", String(stream.id), "target.object"]);
    }

    function setHeadsetMode(mode: string): void {
        if (!root.headset || (mode !== "calls" && mode !== "music") || mode === root.headsetMode)
            return;
        // A new mode takes its own codec: the one asked for in the other mode is gone.
        root.ask({
            mode: mode,
            codec: ""
        }, root.headsetCommand([mode]));
    }

    function refreshHeadset(): void {
        headsetStatus.running = true;
    }

    // `dot-audio headset` with its arguments: `calls`, `music`, or `status --json`.
    function headsetCommand(args: var): var {
        return ["dot-audio", "headset", ...args];
    }

    // A new default may be a headset's, so the headset is read again. Whoever set it (the Command
    // menu, a headset taking over), the panel's default follows, once the device list holds the node:
    // a device that has only just come is followed when its list is read. A new output is checked
    // against the mic in use too, as moving the output alone leaves that mic heard.
    onSinkChanged: {
        root.refreshHeadset();
        if (root.sink && root.device(root.sink.name)) {
            root.keep(Logic.followSink(root.defaultsState, root.defaults, root.sink.name));
            if (root.source)
                root.keep(Logic.followSource(root.defaultsState, root.defaults, root.sink.name, root.source.name));
        }
    }
    onSourceChanged: {
        root.refreshHeadset();
        if (root.source && root.device(root.source.name))
            root.keep(Logic.followSource(root.defaultsState, root.defaults, root.sink?.name ?? "", root.source.name));
    }
    onDeviceNodesChanged: root.refreshDevices()
    onHeadsetNodesChanged: root.refreshHeadset()
    // While the panel shows: what it says is read again as it opens.
    onMeteringChanged: {
        if (root.metering) {
            root.refreshSwitches();
            root.refreshHeadset();
            root.refreshDevices();
        }
    }

    // Nodes only report volume, mute and properties while bound.
    PwObjectTracker {
        objects: [...root.sinks, ...root.sources, ...root.streams]
    }

    Process {
        id: headsetStatus

        command: root.headsetCommand(["status", "--json"])
        running: true
        stdout: StdioCollector {
            onStreamFinished: {
                root.headsetState = Logic.headsetStatus(text);
                if (!root.switching)
                    root.asked = {
                        mode: "",
                        codec: ""
                    };
            }
        }
    }

    // A switch is read as it ends, and once more a moment later, as a headset may settle its
    // profile after `wpctl` returns.
    Process {
        id: headsetSwitch

        onExited: {
            root.refreshHeadset();
            settled.restart();
        }
    }

    Timer {
        id: settled

        interval: 1000
        onTriggered: {
            root.switching = headsetSwitch.running;
            root.refreshHeadset();
        }
    }

    Process {
        id: devicesStatus

        command: ["dot-audio", "devices", "--json"]
        running: true
        stdout: StdioCollector {
            // A read that failed (nothing, or no JSON) changes nothing. One whose `pw-dump` was
            // taken before a device came follows only what it holds; the read kept for after
            // follows the rest.
            onStreamFinished: {
                if (!Logic.readable(text))
                    return;
                root.deviceState = Logic.devicesStatus(text);
                if (root.sink && root.device(root.sink.name))
                    root.keep(Logic.followSink(root.defaultsState, root.defaults, root.sink.name));
                if (root.source && root.device(root.source.name))
                    root.keep(Logic.followSource(root.defaultsState, root.defaults, root.sink?.name ?? "", root.source.name));
            }
        }
    }

    Process {
        id: switchesStatus

        command: ["dot-audio", "status", "--json"]
        running: true
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.switches = JSON.parse(text);
                } catch (e) {
                    root.switches = {};
                }
            }
        }
    }

    Process {
        id: switchSet

        onExited: root.refreshSwitches()
    }

    // The peak as it comes, about 20 lines a second; gone with nothing to meter.
    Process {
        command: ["dot-audio", "level"]
        running: root.metering && root.source !== null
        onRunningChanged: {
            if (!running)
                root.inputLevel = 0;
        }
        stdout: SplitParser {
            onRead: line => root.inputLevel = Math.max(0, Math.min(1, Number(line) || 0))
        }
    }
}
