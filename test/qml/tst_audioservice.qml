import QtQuick
import QtTest
import Quickshell.Io
import Quickshell.Services.Pipewire
import AudioService

// The audio service itself, `Audio.qml`, on stand-ins for PipeWire, for `dot-audio` and for
// ShellState: which default and own devices it keeps as PipeWire's defaults move and devices come,
// when it reads the headset and the devices again, and what the wheel does to a boosted output.
TestCase {
    id: suite

    name: "AudioService"

    property var service: null
    property var speakers: null
    property var mic: null
    property var phones: null
    property var phonesMic: null

    readonly property var builtIn: ({
            key: "speakers",
            name: "Built-in speakers",
            kind: "builtin",
            set: true,
            output: suite.listed("speakers", "builtin"),
            input: suite.listed("mic", "builtin")
        })
    readonly property var headset: ({
            key: "phones",
            name: "WH-1000XM4",
            kind: "bluetooth",
            set: false,
            output: suite.listed("phones", "bluetooth"),
            input: suite.listed("phones-mic", "bluetooth")
        })

    Component {
        id: nodeOf

        PwNode {}
    }

    Component {
        id: audioOf

        PwNodeAudio {}
    }

    Component {
        id: serviceOf

        Audio {}
    }

    function listed(node, kind) {
        return {
            id: 0,
            node: node,
            name: node,
            kind: kind
        };
    }

    function node(name, isSink, volume) {
        return nodeOf.createObject(suite, {
            name: name,
            isSink: isSink,
            audio: audioOf.createObject(suite, {
                volume: volume,
                volumes: [volume, volume],
                channels: ["Front Left", "Front Right"]
            })
        });
    }

    // `dot-audio devices --json`'s answer for these defaults.
    function devices(defaults) {
        return JSON.stringify({
            outputs: defaults.map(d => d.output),
            inputs: defaults.map(d => d.input).filter(Boolean),
            defaults: defaults
        });
    }

    function headsetStatus(mode) {
        return JSON.stringify({
            device: "WH-1000XM4",
            mode: mode,
            codec: mode === "music" ? "ldac" : "msbc",
            codecs: {
                calls: ["msbc", "cvsd"],
                music: ["ldac", "aac", "sbc"]
            }
        });
    }

    function asked(line) {
        return Commands.asked.filter(l => l === line).length;
    }

    // The laptop with its speakers and mic the defaults, and the given devices listed.
    function start(listedDefaults, headsetAnswer) {
        Commands.given = {
            "dot-audio devices --json": suite.devices(listedDefaults),
            "dot-audio headset status --json": headsetAnswer ?? ""
        };
        Commands.asked = [];
        ShellState.audioDefault = "";
        ShellState.audioOutput = "";
        ShellState.audioInput = "";
        suite.speakers = suite.node("speakers", true, 0.5);
        suite.mic = suite.node("mic", false, 0.8);
        suite.phones = suite.node("phones", true, 0.5);
        suite.phonesMic = suite.node("phones-mic", false, 0.8);
        Pipewire.nodes.values = [suite.speakers, suite.mic];
        Pipewire.linkGroups.values = [];
        Pipewire.defaultAudioSink = suite.speakers;
        Pipewire.defaultAudioSource = suite.mic;
        suite.service = createTemporaryObject(serviceOf, suite);
        tryVerify(() => suite.service.defaults.length === listedDefaults.length);
        wait(0);
        Commands.asked = [];
    }

    function cleanup() {
        Pipewire.defaultAudioSink = null;
        Pipewire.defaultAudioSource = null;
        Pipewire.nodes.values = [];
    }

    function test_a_headset_that_becomes_the_default_before_it_is_listed_is_the_default() {
        suite.start([suite.builtIn]);
        Commands.given = Object.assign({}, Commands.given, {
            "dot-audio devices --json": suite.devices([suite.builtIn, suite.headset])
        });

        // It connects, and WirePlumber makes it the default before the list holds it.
        Pipewire.nodes.values = [suite.speakers, suite.mic, suite.phones, suite.phonesMic];
        Pipewire.defaultAudioSink = suite.phones;
        Pipewire.defaultAudioSource = suite.phonesMic;
        tryVerify(() => suite.service.defaults.length === 2);
        wait(0);

        compare(suite.service.chosen.key, "phones");
        compare(suite.service.ownOutput, "");
        compare(suite.service.ownInput, "");
    }

    function test_an_output_moved_from_outside_keeps_the_mic_in_use_as_the_inputs_own() {
        suite.start([suite.builtIn, suite.headset]);
        Pipewire.nodes.values = [suite.speakers, suite.mic, suite.phones, suite.phonesMic];
        wait(0);

        // The Command menu's Audio output moves the output alone; the built-in mic is still heard.
        Pipewire.defaultAudioSink = suite.phones;
        wait(0);

        compare(suite.service.chosen.key, "phones");
        compare(suite.service.ownOutput, "");
        compare(suite.service.ownInput, "mic");
    }

    function test_a_mode_the_headset_is_in_runs_nothing() {
        suite.start([suite.builtIn], suite.headsetStatus("music"));

        suite.service.setHeadsetMode("music");
        wait(0);
        compare(suite.asked("dot-audio headset music"), 0);

        suite.service.setHeadsetMode("calls");
        wait(0);
        compare(suite.asked("dot-audio headset calls"), 1);
    }

    function test_the_headset_is_read_again_as_its_own_nodes_change() {
        suite.start([suite.builtIn], suite.headsetStatus("music"));

        // A profile switch renews the headset's nodes behind WirePlumber's loopbacks, which keep
        // their names, so the defaults stay the same nodes.
        Pipewire.nodes.values = [suite.speakers, suite.mic, nodeOf.createObject(suite, {
                id: 77,
                name: "bluez_output.AC_80_0A.1_internal",
                isSink: true
            })];
        wait(0);

        verify(suite.asked("dot-audio headset status --json") >= 1);
    }

    function test_a_switch_is_read_again_a_moment_after_it_ends() {
        suite.start([suite.builtIn], suite.headsetStatus("music"));

        suite.service.setHeadsetMode("calls");

        tryVerify(() => suite.asked("dot-audio headset status --json") >= 2, 3000);
    }

    function test_the_panel_showing_reads_the_switches_the_headset_and_the_devices() {
        suite.start([suite.builtIn]);

        suite.service.metering = true;
        wait(0);

        compare(suite.asked("dot-audio status --json"), 1);
        compare(suite.asked("dot-audio headset status --json"), 1);
        compare(suite.asked("dot-audio devices --json"), 1);
    }

    function test_the_wheel_steps_down_from_a_boost_and_never_up_past_full() {
        suite.start([suite.builtIn]);
        suite.speakers.audio.volumes = [1.3, 1.3];

        suite.service.stepVolume(1);
        compare(suite.service.volume, 1.3);

        suite.service.stepVolume(-1);
        fuzzyCompare(suite.service.volume, 1.25, 1e-9);

        suite.speakers.audio.volumes = [0.98, 0.98];
        suite.service.stepVolume(1);
        compare(suite.service.volume, 1);

        suite.service.stepVolume(0);
        compare(suite.service.volume, 1);
    }
}
