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
    property var screenOut: null

    readonly property var builtIn: ({
            key: "speakers",
            name: "Built-in speakers",
            kind: "builtin",
            set: true,
            output: suite.listed("speakers", "builtin"),
            input: suite.listed("mic", "builtin")
        })
    readonly property var screen: ({
            key: "screen",
            name: "LG ULTRAGEAR",
            kind: "hdmi",
            set: false,
            output: suite.listed("screen", "hdmi"),
            input: null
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
        Commands.held = [];
        ShellState.audioDefault = "";
        ShellState.audioOutput = "";
        ShellState.audioInput = "";
        suite.speakers = suite.node("speakers", true, 0.5);
        suite.mic = suite.node("mic", false, 0.8);
        suite.phones = suite.node("phones", true, 0.5);
        suite.phonesMic = suite.node("phones-mic", false, 0.8);
        suite.screenOut = suite.node("screen", true, 0.5);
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

    // A read whose `pw-dump` was taken before the headset came ends after it became the default:
    // it is followed by the read kept for after, which holds it.
    function test_a_read_from_before_the_headset_came_leaves_it_to_the_next_read() {
        suite.start([suite.builtIn]);
        Commands.held = ["dot-audio devices --json"];
        suite.service.refreshDevices();
        wait(0);

        Commands.given = Object.assign({}, Commands.given, {
            "dot-audio devices --json": suite.devices([suite.builtIn, suite.headset])
        });
        Pipewire.nodes.values = [suite.speakers, suite.mic, suite.phones, suite.phonesMic];
        Pipewire.defaultAudioSink = suite.phones;
        Pipewire.defaultAudioSource = suite.phonesMic;
        Commands.held = [];
        Commands.release("dot-audio devices --json");
        tryVerify(() => suite.service.defaults.length === 2);
        wait(0);

        compare(suite.service.chosen.key, "phones");
        compare(suite.service.ownOutput, "");
        compare(suite.service.ownInput, "");
    }

    // A failed `pw-dump` answers nothing, which changes nothing saved or listed.
    function test_an_empty_read_changes_nothing() {
        suite.start([suite.builtIn, suite.headset]);
        ShellState.audioDefault = "speakers";
        Commands.given = Object.assign({}, Commands.given, {
            "dot-audio devices --json": ""
        });

        suite.service.refreshDevices();
        tryVerify(() => suite.asked("dot-audio devices --json") === 1);
        wait(0);

        compare(ShellState.audioDefault, "speakers");
        compare(ShellState.audioOutput, "");
        compare(ShellState.audioInput, "");
        compare(suite.service.defaults.length, 2);
    }

    // With nothing saved the Default follows the output, until a side is given its own device:
    // that is kept over the Default as it was then.
    function test_an_own_output_with_nothing_saved_keeps_the_default() {
        suite.start([suite.builtIn, suite.screen]);
        Pipewire.nodes.values = [suite.speakers, suite.mic, suite.screenOut];
        wait(0);

        suite.service.setOwnOutput("screen");
        compare(Pipewire.preferredDefaultAudioSink, suite.screenOut);
        Pipewire.defaultAudioSink = suite.screenOut;
        wait(0);

        compare(suite.service.chosen.key, "speakers");
        compare(suite.service.ownOutput, "screen");
        compare(suite.service.ownInput, "");
    }

    // A machine with no mic: WirePlumber names the speakers as the default source, through their
    // monitor. That is no mic, so the mic's mute and level leave the speakers alone and nothing is
    // kept as the input's own.
    function test_speakers_named_as_the_default_source_are_no_mic() {
        suite.start([Object.assign({}, suite.builtIn, {
                input: null
            })]);
        Pipewire.nodes.values = [suite.speakers];
        Pipewire.defaultAudioSource = suite.speakers;
        wait(0);

        compare(suite.service.source, null);
        suite.service.toggleInputMute();
        suite.service.setInputVolume(0.1);
        verify(!suite.speakers.audio.muted);
        compare(suite.speakers.audio.volume, 0.5);
        compare(suite.service.ownInput, "");
        compare(ShellState.audioInput, "");
    }

    // A duplex device, an output and a mic in one node, named as the default source is a mic.
    function test_a_duplex_default_source_is_a_mic() {
        suite.start([suite.builtIn]);
        const duplex = suite.node("duplex", true, 0.6);
        duplex.type = PwNodeType.Audio | PwNodeType.Sink | PwNodeType.Source;
        Pipewire.nodes.values = [suite.speakers, suite.mic, duplex];
        Pipewire.defaultAudioSource = duplex;
        wait(0);

        compare(suite.service.source, duplex);
        verify(suite.service.sources.includes(duplex));
        suite.service.toggleInputMute();
        verify(duplex.audio.muted);
    }

    // The screen as the output's own device sleeps: its node goes and PipeWire falls back to the
    // speakers, then it wakes and PipeWire comes back to it. It stays the output's own, and the
    // laptop stays the Default.
    function test_an_own_output_that_sleeps_and_wakes_stays_the_outputs_own() {
        suite.start([suite.builtIn, suite.screen]);
        Pipewire.nodes.values = [suite.speakers, suite.mic, suite.screenOut];
        wait(0);
        suite.service.setOwnOutput("screen");
        Pipewire.defaultAudioSink = suite.screenOut;
        wait(0);

        Pipewire.nodes.values = [suite.speakers, suite.mic];
        Pipewire.defaultAudioSink = suite.speakers;
        wait(0);
        compare(suite.service.ownOutput, "screen");
        compare(suite.service.chosen.key, "speakers");

        Pipewire.nodes.values = [suite.speakers, suite.mic, suite.screenOut];
        Pipewire.defaultAudioSink = suite.screenOut;
        wait(0);
        compare(suite.service.ownOutput, "screen");
        compare(suite.service.chosen.key, "speakers");
        compare(suite.service.ownInput, "");
    }

    // The saved default is a headset that is away and the output plays on its own device, the
    // screen: the Default shown is the laptop's set, not the screen.
    function test_with_the_saved_default_away_an_own_output_leaves_the_laptop_the_default() {
        suite.start([suite.builtIn, suite.screen]);
        ShellState.audioDefault = "phones";
        ShellState.audioOutput = "screen";
        Pipewire.nodes.values = [suite.speakers, suite.mic, suite.screenOut];
        Pipewire.defaultAudioSink = suite.screenOut;
        wait(0);

        compare(suite.service.chosen.key, "speakers");
    }

    // The saved default is a headset not here, so the Default shown is the laptop's, PipeWire's
    // output: an own output moves that output, and the Default stays the laptop's all the same.
    function test_an_own_output_while_the_saved_default_is_away_keeps_the_default_shown() {
        suite.start([suite.builtIn, suite.screen]);
        ShellState.audioDefault = "phones";
        Pipewire.nodes.values = [suite.speakers, suite.mic, suite.screenOut];
        wait(0);
        compare(suite.service.chosen.key, "speakers");

        suite.service.setOwnOutput("screen");
        Pipewire.defaultAudioSink = suite.screenOut;
        wait(0);

        compare(suite.service.chosen.key, "speakers");
        compare(suite.service.ownOutput, "screen");
        compare(suite.service.ownInput, "");
    }

    // Asked for Calls, then Music again before the switch has ended: the mode last asked for is
    // what runs last, and what the panel shows meanwhile.
    function test_a_change_of_mind_during_a_switch_runs_after_it() {
        suite.start([suite.builtIn], suite.headsetStatus("music"));
        Commands.held = ["dot-audio headset calls"];

        suite.service.setHeadsetMode("calls");
        wait(0);
        compare(suite.service.headsetMode, "calls");
        suite.service.setHeadsetMode("music");
        compare(suite.service.headsetMode, "music");
        Commands.held = [];
        Commands.release("dot-audio headset calls");
        wait(0);

        const switches = Commands.asked.filter(line => line.startsWith("dot-audio headset ") && !line.endsWith("--json"));
        compare(switches, ["dot-audio headset calls", "dot-audio headset music"]);
    }

    function test_a_change_of_mind_on_the_codec_runs_after_it() {
        suite.start([suite.builtIn], suite.headsetStatus("music"));
        Commands.held = ["dot-audio codec aac"];

        suite.service.setHeadsetCodec("aac");
        wait(0);
        compare(suite.service.headsetCodec, "aac");
        suite.service.setHeadsetCodec("ldac");
        Commands.held = [];
        Commands.release("dot-audio codec aac");
        wait(0);

        compare(Commands.asked.filter(line => line.startsWith("dot-audio codec")), ["dot-audio codec aac", "dot-audio codec ldac"]);
    }

    // Music asked for while Calls runs, then a codec: the codec waits for Music, which still runs.
    function test_a_codec_picked_while_a_mode_waits_runs_after_it() {
        suite.start([suite.builtIn], suite.headsetStatus("music"));
        Commands.held = ["dot-audio headset calls"];

        suite.service.setHeadsetMode("calls");
        wait(0);
        suite.service.setHeadsetMode("music");
        suite.service.setHeadsetCodec("aac");
        Commands.held = [];
        Commands.release("dot-audio headset calls");
        tryVerify(() => suite.asked("dot-audio codec aac") === 1);

        const switches = Commands.asked.filter(line => !line.includes("status") && !line.includes("devices"));
        compare(switches, ["dot-audio headset calls", "dot-audio headset music", "dot-audio codec aac"]);
    }

    // A switch that fails leaves the mode as it is read, once the switch has settled.
    function test_the_mode_asked_for_gives_way_to_the_one_read_once_settled() {
        suite.start([suite.builtIn], suite.headsetStatus("music"));

        suite.service.setHeadsetMode("calls");
        compare(suite.service.headsetMode, "calls");

        tryCompare(suite.service, "headsetMode", "music", 3000);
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

    // Takeover held on (WirePlumber not yet knowing the setting), noise and echo turned meanwhile:
    // all three run, in order, and the switches are read only once the last has ended.
    function test_switches_turned_while_one_runs_each_run_after_it() {
        suite.start([suite.builtIn]);
        Commands.held = ["dot-audio takeover on"];

        suite.service.setSwitch("takeover", true);
        wait(0);
        suite.service.setSwitch("noise", true);
        suite.service.setSwitch("echo", true);
        wait(0);
        compare(suite.asked("dot-audio status --json"), 0);
        Commands.held = [];
        Commands.release("dot-audio takeover on");
        tryVerify(() => suite.asked("dot-audio status --json") === 1);

        const turns = Commands.asked.filter(line => /^dot-audio (noise|echo|takeover) /.test(line));
        compare(turns, ["dot-audio takeover on", "dot-audio noise on", "dot-audio echo on"]);
        verify(Commands.asked.indexOf("dot-audio status --json") > Commands.asked.indexOf("dot-audio echo on"));
    }

    // The panel opening while a switch waits reads nothing, so the waiting row keeps its turn.
    function test_the_panel_opening_while_a_switch_waits_reads_no_switch() {
        suite.start([suite.builtIn]);
        Commands.given = Object.assign({}, Commands.given, {
            "dot-audio status --json": '{"noise": false, "echo": false, "takeover": false}'
        });
        Commands.held = ["dot-audio takeover on"];
        suite.service.switches = {
            noise: true,
            echo: false,
            takeover: true
        };

        suite.service.setSwitch("takeover", true);
        wait(0);
        suite.service.setSwitch("noise", true);
        suite.service.meter(true);
        wait(0);

        compare(suite.asked("dot-audio status --json"), 0);
        verify(suite.service.switches.noise);
        Commands.held = [];
        Commands.release("dot-audio takeover on");
        tryVerify(() => suite.asked("dot-audio status --json") === 1);
    }

    function test_a_switch_is_read_again_a_moment_after_it_ends() {
        suite.start([suite.builtIn], suite.headsetStatus("music"));

        suite.service.setHeadsetMode("calls");

        tryVerify(() => suite.asked("dot-audio headset status --json") >= 2, 3000);
    }

    function test_the_panel_showing_reads_the_switches_the_headset_and_the_devices() {
        suite.start([suite.builtIn]);

        suite.service.meter(true);
        wait(0);

        compare(suite.asked("dot-audio status --json"), 1);
        compare(suite.asked("dot-audio headset status --json"), 1);
        compare(suite.asked("dot-audio devices --json"), 1);
    }

    function test_the_headset_commands_name_the_chosen_headset() {
        suite.start([suite.builtIn, suite.headset]);
        Commands.given = Object.assign({}, Commands.given, {
            "dot-audio headset status --json phones": suite.headsetStatus("calls")
        });

        suite.service.pickDefault("phones");
        tryVerify(() => suite.service.headset);
        const reads = Commands.asked.filter(line => line.startsWith("dot-audio headset status"));
        verify(reads.length > 0);
        compare(reads.filter(line => !line.endsWith(" phones")), []);
        suite.service.setHeadsetMode("music");
        suite.service.setHeadsetCodec("aac");
        tryVerify(() => suite.asked("dot-audio codec aac phones") === 1);
        compare(suite.asked("dot-audio headset music phones"), 1);
    }

    // The Command menu's pick answers whether the shell knew the key, so it can pick an unknown
    // one through `dot-audio` instead.
    function test_picking_a_default_says_whether_it_is_listed() {
        suite.start([suite.builtIn, suite.headset]);

        verify(suite.service.pickDefault("phones"));
        verify(!suite.service.pickDefault("usb-dac"));
        compare(ShellState.audioDefault, "phones");
    }

    function test_a_level_dragged_to_zero_and_back_keeps_its_balance() {
        suite.start([suite.builtIn]);

        suite.service.setBalance(0.5);
        suite.service.setVolume(0);
        suite.service.setVolume(0.6);

        fuzzyCompare(suite.service.balance, 0.5, 1e-6);
        fuzzyCompare(suite.service.volume, 0.6, 1e-6);
    }

    // A balance kept on the speakers stays with them: a new output that is silent takes its level
    // evenly.
    function test_a_kept_balance_stays_with_the_output_it_was_set_on() {
        suite.start([suite.builtIn, suite.screen]);
        suite.service.setBalance(0.5);
        const quiet = suite.node("screen", true, 0);
        Pipewire.nodes.values = [suite.speakers, suite.mic, quiet];

        Pipewire.defaultAudioSink = quiet;
        wait(0);
        suite.service.setVolume(0.6);

        fuzzyCompare(suite.service.balance, 0, 1e-6);
        fuzzyCompare(suite.service.volume, 0.6, 1e-6);
    }

    function test_a_device_is_named_and_drawn_by_its_listed_kind() {
        suite.start([suite.builtIn, suite.screen]);

        compare(suite.service.connectionName(suite.screenOut), "HDMI");
        compare(suite.service.connectionIcon(suite.screenOut), "device_tv");
        compare(suite.service.connectionName(suite.speakers), "Built-in");
        compare(suite.service.connectionIcon(suite.mic), "device_laptop");
        // Not listed yet: no link to name, the plain output's icon.
        compare(suite.service.connectionName(suite.phones), "");
        compare(suite.service.connectionIcon(suite.phones), "speaker");
    }

    function test_one_screens_panel_closing_leaves_the_others_meter_on() {
        suite.start([suite.builtIn]);

        suite.service.meter(true);
        suite.service.meter(true);
        suite.service.meter(false);
        verify(suite.service.metering);

        suite.service.meter(false);
        verify(!suite.service.metering);
        suite.service.meter(false);
        compare(suite.service.meters, 0);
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
