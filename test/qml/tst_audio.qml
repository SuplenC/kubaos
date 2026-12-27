import QtQuick
import QtTest
import "../../config/quickshell/services/audio.js" as Audio

// The audio service's logic: which streams are apps and where each plays, the output's level
// with its boost, its balance, and the headset's status.
TestCase {
    id: suite

    name: "Audio"

    readonly property var speakers: ({
            name: "alsa_output.speakers",
            isSink: true,
            isStream: false,
            audio: {},
            properties: {
                "object.serial": "41"
            }
        })
    readonly property var microphone: ({
            name: "alsa_input.mic",
            isSink: false,
            isStream: false,
            audio: {},
            properties: {}
        })

    function stream(isSink, props) {
        return {
            isSink: isSink,
            isStream: true,
            audio: {},
            properties: props
        };
    }

    function test_apps_are_streams_split_by_playing_or_recording() {
        const firefox = stream(true, {
            "application.name": "Firefox"
        });
        const discord = stream(false, {
            "application.name": "Discord"
        });

        const nodes = [suite.speakers, suite.microphone, firefox, discord];

        compare(Audio.apps(nodes, true), [firefox]);
        compare(Audio.apps(nodes, false), [discord]);
    }

    function test_peak_meters_and_video_streams_are_no_app() {
        const meter = stream(false, {
            "application.name": "Quickshell Peak Detect",
            "stream.monitor": "true"
        });
        const video = stream(false, {});
        video.audio = null;

        compare(Audio.apps([meter, video], false), []);
    }

    // Noise suppression and echo cancellation capture and play for the apps behind them.
    function test_kubaoss_own_filters_are_no_app() {
        const named = (isSink, name) => Object.assign(stream(isSink, {}), {
                name: name
            });
        const capture = named(false, "kubaos.noise-suppression.capture");
        const echoCapture = named(false, "kubaos.echo-cancellation.capture");
        const echoPlayback = named(true, "kubaos.echo-cancellation.playback");
        const discord = named(false, "Discord");

        compare(Audio.apps([capture, echoCapture, discord], false), [discord]);
        compare(Audio.apps([echoPlayback], true), []);
    }

    function test_an_app_is_named_by_its_application_name_then_its_binary() {
        compare(Audio.appName({
            "application.name": "Firefox",
            "application.process.binary": "firefox-bin"
        }), "Firefox");
        compare(Audio.appName({
            "application.process.binary": "mpv",
            "node.name": "mpv.1"
        }), "mpv");
        compare(Audio.appName(undefined), "");
    }

    function test_desktop_entries_are_looked_up_by_app_id_first() {
        compare(Audio.entryKeys({
            "application.name": "Firefox",
            "application.process.binary": "firefox",
            "pipewire.access.portal.app_id": "org.mozilla.firefox"
        }), ["org.mozilla.firefox", "firefox", "Firefox"]);
    }

    function test_a_playing_stream_plays_to_the_device_it_links_to() {
        const firefox = stream(true, {});
        const meter = stream(false, {});
        const groups = [
            {
                source: firefox,
                target: meter
            },
            {
                source: firefox,
                target: suite.speakers
            }
        ];

        compare(Audio.deviceOf(firefox, groups), suite.speakers);
    }

    function test_a_recording_stream_records_from_the_device_linked_to_it() {
        const discord = stream(false, {});
        const groups = [
            {
                source: suite.microphone,
                target: discord
            }
        ];

        compare(Audio.deviceOf(discord, groups), suite.microphone);
    }

    function test_an_unlinked_stream_has_no_device() {
        compare(Audio.deviceOf(stream(true, {}), []), null);
    }

    function test_a_device_is_targeted_by_its_serial_else_its_name() {
        compare(Audio.targetName(suite.speakers), "41");
        compare(Audio.targetName(suite.microphone), "alsa_input.mic");
    }

    function test_the_level_is_the_loudest_channel() {
        compare(Audio.level([0.3, 0.6]), 0.6);
        compare(Audio.level([]), 0);
    }

    function test_the_level_boosts_to_150_percent_and_no_further() {
        compare(Audio.leveled([0.5, 0.5], 1.4, Audio.boostMax), [1.4, 1.4]);
        compare(Audio.leveled([0.5, 0.5], 2, Audio.boostMax), [1.5, 1.5]);
        compare(Audio.leveled([0.5, 0.5], -1, Audio.boostMax), [0, 0]);
    }

    function test_a_new_level_keeps_the_balance() {
        const volumes = Audio.leveled([0.4, 0.8], 1, Audio.boostMax);

        fuzzyCompare(volumes[0], 0.5, 1e-6);
        fuzzyCompare(volumes[1], 1, 1e-6);
    }

    function test_silent_channels_all_take_the_new_level() {
        compare(Audio.leveled([0, 0], 0.7, Audio.boostMax), [0.7, 0.7]);
    }

    function test_silent_channels_take_the_new_level_at_the_balance_they_had() {
        const volumes = Audio.leveled([0, 0], 0.8, Audio.boostMax, [-1, 1], 0.5);

        fuzzyCompare(volumes[0], 0.4, 1e-6);
        fuzzyCompare(volumes[1], 0.8, 1e-6);
    }

    function test_channels_take_their_side_from_their_name() {
        compare(["Front Left", "Front Right", "Front Center", "Low Frequency Effects", "Rear Left Center", "Mono"].map(Audio.sideOf), [-1, 1, 0, 0, -1, 0]);
    }

    function test_equal_sides_are_centred() {
        compare(Audio.balance([-1, 1], [0.6, 0.6]), 0);
    }

    function test_a_quieter_left_leans_right_by_its_share_of_the_right() {
        fuzzyCompare(Audio.balance([-1, 1], [0.42, 0.6]), 0.3, 1e-6);
        fuzzyCompare(Audio.balance([-1, 1], [0.6, 0.51]), -0.15, 1e-6);
        compare(Audio.balance([-1, 1], [0, 0.6]), 1);
    }

    function test_a_mono_or_silent_output_is_centred() {
        compare(Audio.balance([0], [0.6]), 0);
        compare(Audio.balance([-1, 1], [0, 0]), 0);
    }

    function test_balancing_lowers_the_other_side_and_keeps_the_level() {
        const sides = [-1, 1, 0];

        const right = Audio.balanced(sides, [0.8, 0.8, 0.8], 0.25);
        const left = Audio.balanced(sides, [0.8, 0.8, 0.8], -1);

        fuzzyCompare(right[0], 0.6, 1e-6);
        compare(right.slice(1), [0.8, 0.8]);
        compare(left, [0.8, 0, 0.8]);
    }

    function test_balance_reads_back_what_was_set() {
        const sides = [-1, 1];

        for (const b of [-0.7, -0.2, 0, 0.35, 1])
            fuzzyCompare(Audio.balance(sides, Audio.balanced(sides, [0.5, 0.5], b)), b, 1e-6);
    }

    function test_balancing_a_centred_output_changes_nothing() {
        compare(Audio.balanced([-1, 1], [0.3, 0.9], 0), [0.9, 0.9]);
    }

    function test_the_headset_status_gives_its_device_mode_and_codecs() {
        compare(Audio.headsetStatus('{"device": "WH-1000XM4", "mode": "music", "codec": "ldac", "codecs": {"calls": ["msbc", "cvsd"], "music": ["ldac", "aac", "sbc"]}}'), {
            device: "WH-1000XM4",
            mode: "music",
            codec: "ldac",
            codecs: {
                calls: ["msbc", "cvsd"],
                music: ["ldac", "aac", "sbc"]
            }
        });
    }

    // Calls runs: Music waits, a codec after it, a second codec in the first's place, and Calls
    // again leaves nothing waiting.
    function test_a_switch_asked_for_while_one_runs_waits_in_its_place() {
        const calls = ["dot-audio", "headset", "calls"];
        const music = {
            kind: "mode",
            command: ["dot-audio", "headset", "music"]
        };
        const aac = {
            kind: "codec",
            command: ["dot-audio", "codec", "aac"]
        };
        const ldac = {
            kind: "codec",
            command: ["dot-audio", "codec", "ldac"]
        };
        let waiting = Audio.waiting([], music, calls);
        waiting = Audio.waiting(waiting, aac, calls);
        compare(waiting, [music, aac]);
        compare(Audio.waiting(waiting, ldac, calls), [music, ldac]);
        compare(Audio.waiting(waiting, {
            kind: "mode",
            command: calls
        }, calls), []);
    }

    function test_no_mode_or_no_answer_is_no_headset() {
        const none = {
            device: "",
            mode: "",
            codec: "",
            codecs: {
                calls: [],
                music: []
            }
        };

        compare(Audio.headsetStatus('{"device": "WH-1000XM4", "mode": null}'), none);
        compare(Audio.headsetStatus(""), none);
        compare(Audio.headsetStatus("dot-audio: not found"), none);
    }

    function test_a_codec_is_named_as_people_know_it_and_the_common_ones_say_what_they_are_for() {
        compare(Audio.codecName("ldac"), "LDAC");
        compare(Audio.codecName("msbc"), "mSBC");
        compare(Audio.codecName("aptx_hd"), "aptX HD");
        compare(Audio.codecName("newcodec"), "NEWCODEC");
        compare(Audio.codecWords("aac"), "Very good sound, steady");
        compare(Audio.codecWords("aptx_hd"), "");
    }

    function test_each_link_has_its_symbol_and_words() {
        compare(["bluetooth", "usb", "jack", "hdmi", "builtin"].map(kind => Audio.kindIcon(kind, true)), ["bluetooth", "usb", "headphones", "device_tv", "device_laptop"]);
        compare(Audio.kindIcon("", false), "mic");
        compare(Audio.linkWords("jack"), "Headphone jack");
    }

    // The defaults `dot-audio devices --json` gives on a laptop with a headset.
    readonly property var builtIn: ({
            key: "speakers",
            output: {
                node: "speakers"
            },
            input: {
                node: "mic"
            },
            set: true
        })
    readonly property var headset: ({
            key: "headset",
            output: {
                node: "headset"
            },
            input: {
                node: "headset-mic"
            }
        })
    readonly property var screen: ({
            key: "screen",
            output: {
                node: "screen"
            },
            input: null
        })
    readonly property var defaults: [suite.builtIn, suite.headset, suite.screen]

    function test_the_devices_status_lists_nothing_without_an_answer() {
        compare(Audio.devicesStatus("").defaults, []);
        compare(Audio.devicesStatus('{"outputs": [{"node": "a"}], "inputs": [], "defaults": []}').outputs, [{
                node: "a"
            }]);
    }

    function test_the_built_in_set_is_named_as_one() {
        const status = Audio.devicesStatus('{"outputs": [], "inputs": [], "defaults": [{"key": "a", "name": "Built-in Audio Analog Stereo", "set": true}, {"key": "b", "name": "LG ULTRAGEAR", "set": false}]}');

        compare(status.defaults.map(d => d.name), ["Built-in", "LG ULTRAGEAR"]);
    }

    function test_the_chosen_default_is_the_states_else_the_one_playing() {
        compare(Audio.chosen({
            default: "headset"
        }, suite.defaults, "speakers"), suite.headset);
        compare(Audio.chosen({
            default: "gone"
        }, suite.defaults, "screen"), suite.screen);
        compare(Audio.chosen({}, [], "screen"), null);
    }

    // The saved default away and the output on its own device, the screen: the screen is no
    // Default, so the Default shown is the machine's own set.
    function test_with_the_saved_default_away_an_own_output_is_not_the_default() {
        compare(Audio.chosen({
            default: "headset",
            output: "screen"
        }, [suite.builtIn, suite.screen], "screen"), suite.builtIn);
    }

    // The screen as the output's own device sleeps: PipeWire falls back to the speakers while it is
    // gone and comes back to it, and the screen stays the output's own all along.
    function test_an_own_output_that_goes_and_comes_back_stays_the_outputs_own() {
        const state = {
            default: "speakers",
            output: "screen",
            input: ""
        };
        const away = Audio.followSink(state, suite.defaults, "speakers", ["speakers", "headset"]);
        compare(away, state);
        compare(Audio.followSink(away, suite.defaults, "screen", ["speakers", "headset", "screen"]), state);
    }

    // With no built-in set listed, the own output listed first is still no Default: the Default
    // shown is the other.
    function test_with_no_set_an_own_output_listed_first_is_not_the_default() {
        const speakers = Object.assign({}, suite.builtIn, {
            set: false
        });
        compare(Audio.chosen({
            default: "headset",
            output: "screen"
        }, [suite.screen, speakers], "screen"), speakers);
    }

    // The screen as the output's own device is away, and a headset connects and becomes PipeWire's
    // default: that is no fallback, so it is followed.
    function test_a_headset_taking_over_while_the_own_output_is_away_is_followed() {
        const state = {
            default: "speakers",
            output: "screen",
            input: ""
        };
        compare(Audio.followSink(state, suite.defaults, "headset", ["speakers", "headset"]), {
            default: "headset",
            output: "",
            input: ""
        });
    }

    function test_picking_a_default_clears_both_sides_own_devices() {
        compare(Audio.pickedDefault(suite.headset, "mic"), {
            default: "headset",
            output: "",
            input: ""
        });
    }

    function test_a_default_with_no_mic_keeps_the_mic_in_use_as_the_inputs_own() {
        compare(Audio.pickedDefault(suite.screen, "mic").input, "mic");
        compare(Audio.pickedDefault(suite.screen, "").input, "");
    }

    function test_another_output_is_the_outputs_own_and_a_defaults_output_makes_it_the_default() {
        const state = Audio.pickedDefault(suite.builtIn, "mic");

        compare(Audio.followSink(state, suite.defaults, "speakers"), state);
        compare(Audio.followSink(state, suite.defaults, "usb-dac"), {
            default: "speakers",
            output: "usb-dac",
            input: ""
        });
        compare(Audio.followSink(state, suite.defaults, "headset"), {
            default: "headset",
            output: "",
            input: ""
        });
    }

    function test_another_mic_is_the_inputs_own_and_the_defaults_own_mic_follows_it_again() {
        const state = Audio.pickedDefault(suite.builtIn, "mic");
        const moved = Audio.followSource(state, suite.defaults, "speakers", "headset-mic");

        compare(moved.input, "headset-mic");
        compare(Audio.followSource(moved, suite.defaults, "speakers", "mic").input, "");
        compare(Audio.followSource(state, suite.defaults, "speakers", "mic"), state);
    }
}
