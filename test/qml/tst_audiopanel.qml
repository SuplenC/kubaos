import QtQuick
import QtTest
import "../../config/quickshell/modules/audio/panel.js" as Panel

// The Audio panel's logic: the subtitle's cases in their order, balance in words, what each
// device picker lists and has picked, Input off in Music mode, and when a side or an app is moved.
TestCase {
    id: suite

    name: "AudioPanel"

    readonly property var speakers: ({
            node: "speakers",
            name: "Built-in speakers",
            kind: "builtin"
        })
    readonly property var mic: ({
            node: "mic",
            name: "Built-in microphone",
            kind: "builtin"
        })
    readonly property var phones: ({
            node: "phones",
            name: "WH-1000XM4",
            kind: "bluetooth"
        })
    readonly property var phonesMic: ({
            node: "phones-mic",
            name: "WH-1000XM4",
            kind: "bluetooth"
        })
    readonly property var screen: ({
            node: "screen",
            name: "LG ULTRAGEAR",
            kind: "hdmi"
        })
    readonly property var builtIn: ({
            key: "speakers",
            name: "Built-in",
            kind: "builtin",
            output: suite.speakers,
            input: suite.mic
        })
    readonly property var headset: ({
            key: "phones",
            name: "WH-1000XM4",
            kind: "bluetooth",
            output: suite.phones,
            input: suite.phonesMic
        })

    function iconOf(kind) {
        return kind === "" ? "" : `icon-${kind}`;
    }

    // The panel at rest: Spotify playing, noise suppression on, nothing else to say.
    function heard(more) {
        return Object.assign({
            outputs: true,
            outputMuted: false,
            micMuted: false,
            recording: "",
            playing: "Spotify",
            device: "Built-in",
            deviceMic: true,
            mode: "",
            level: 0.62,
            moved: false,
            balance: 0,
            noise: true
        }, more);
    }

    function test_each_case_says_its_line() {
        const cases = [[{
                    outputs: false
                }, "Nowhere to send the noise"], [{
                    outputMuted: true,
                    micMuted: true
                }, "Full monk mode"], [{
                    outputMuted: true
                }, "Shh, the speakers are napping"], [{
                    micMuted: true,
                    recording: "Discord"
                }, "Discord sees lips, hears nothing"], [{
                    recording: "Discord"
                }, "Discord is all ears"], [{
                    micMuted: true
                }, "Your secrets are safe"], [{
                    deviceMic: false,
                    device: "LG ULTRAGEAR"
                }, "LG ULTRAGEAR can't hear a thing"], [{
                    mode: "music"
                }, "All ears, no mouth"], [{
                    mode: "calls"
                }, "Ring ring, ready to talk"], [{
                    level: 1.25
                }, "Neighbours have been notified"], [{
                    level: 0
                }, "Technically on"], [{
                    moved: true
                }, "One ear here, one mouth there"], [{
                    balance: -0.3
                }, "Leaning left a little"], [{
                    balance: 0.3
                }, "Leaning right a little"], [{}, "Spotify has the floor"], [{
                    playing: ""
                }, "The dog is now on mute"], [{
                    playing: "",
                    noise: false
                }, "Loud and clear"]];
        for (const [state, line] of cases)
            compare(Panel.subtitle(suite.heard(state)), line, JSON.stringify(state));
    }

    // The first case that holds wins: a muted output says so over an app recording.
    function test_the_first_case_that_holds_wins() {
        compare(Panel.subtitle(suite.heard({
            outputMuted: true,
            recording: "Discord",
            mode: "calls"
        })), "Shh, the speakers are napping");
        compare(Panel.subtitle(suite.heard({
            mode: "calls",
            level: 1.25
        })), "Ring ring, ready to talk");
    }

    // A balance under half a percent is the centre, as its words round it.
    function test_balance_in_words() {
        compare(Panel.sideOf(0), "Centre");
        compare(Panel.sideOf(0.004), "Centre");
        compare(Panel.sideOf(-0.3), "Left 30%");
        compare(Panel.sideOf(1), "Right 100%");
        compare(Panel.subtitle(suite.heard({
            balance: 0.004
        })), "Spotify has the floor");
    }

    function test_the_knob_maps_balance_to_its_track_and_back() {
        compare(Panel.knobOf(-1), 0);
        compare(Panel.knobOf(0), 0.5);
        compare(Panel.balanceOf(0.75), 0.5);
        compare(Panel.balanceOf(2), 1);
    }

    function test_a_side_follows_the_default_first_then_lists_the_others() {
        const picker = Panel.sidePicker([suite.speakers, suite.phones, suite.screen], suite.speakers, "", "", suite.iconOf);

        compare(picker.options, ["Default · Built-in speakers", "WH-1000XM4", "LG ULTRAGEAR"]);
        compare(picker.icons, ["icon-builtin", "icon-bluetooth", "icon-hdmi"]);
        compare(picker.picks, ["", "phones", "screen"]);
        compare(picker.picked, 0);
        compare(Panel.sidePicker([suite.speakers, suite.phones, suite.screen], suite.speakers, "screen", "", suite.iconOf).picked, 2);
    }

    // A default with no mic leaves Input with its devices alone, unpicked, saying so; with none at
    // all the picker is off.
    function test_a_side_with_nothing_to_follow_says_so() {
        const picker = Panel.sidePicker([suite.mic], null, "", "No mic on LG ULTRAGEAR", suite.iconOf);

        compare(picker.options, ["Built-in microphone"]);
        compare(picker.picked, -1);
        compare(picker.placeholder, "No mic on LG ULTRAGEAR");
        verify(!picker.disabled);
        verify(Panel.sidePicker([], null, "", "No mic on Built-in speakers", suite.iconOf).disabled);
    }

    function test_an_app_follows_its_side_until_moved() {
        const picker = Panel.appPicker([suite.speakers, suite.phones], suite.phones, "", suite.iconOf);

        compare(picker.options, ["Default", "Built-in speakers", "WH-1000XM4"]);
        compare(picker.icons[0], "icon-bluetooth");
        compare(picker.picked, 0);
        compare(Panel.appPicker([suite.speakers, suite.phones], suite.phones, "speakers", suite.iconOf).picked, 1);
    }

    // An app linked to a node that is no listed device (a filter in front of the default) follows.
    function test_an_app_off_its_side_only_on_another_listed_device() {
        const devices = [suite.speakers, suite.phones];

        compare(Panel.appDevice("speakers", suite.speakers, devices), "");
        compare(Panel.appDevice("phones", suite.speakers, devices), "phones");
        compare(Panel.appDevice("kubaos.echo-cancellation.sink", suite.speakers, devices), "");
        compare(Panel.appDevice("", suite.speakers, devices), "");
    }

    function test_each_side_plays_to_its_own_device_over_the_defaults() {
        compare(Panel.playsTo(suite.builtIn, "", [suite.speakers, suite.phones]), suite.speakers);
        compare(Panel.playsTo(suite.builtIn, "phones", [suite.speakers, suite.phones]), suite.phones);
        compare(Panel.recordsFrom(suite.headset, "", [suite.mic, suite.phonesMic]), suite.phonesMic);
        compare(Panel.recordsFrom(null, "", [suite.mic]), null);
    }

    // Input is off in Music mode only while the mic is the headset's own.
    function test_input_is_off_while_the_headsets_own_mic_has_none() {
        verify(Panel.micInMusic("music", suite.headset, ""));
        verify(Panel.micInMusic("music", suite.headset, "phones-mic"));
        verify(!Panel.micInMusic("music", suite.headset, "mic"));
        verify(!Panel.micInMusic("calls", suite.headset, ""));
    }

    function test_a_side_or_an_app_off_its_sides_device_is_moved() {
        const rest = {
            chosen: suite.builtIn,
            ownOutput: "",
            ownInput: "",
            playing: [{
                    device: ""
                }],
            recording: [],
            playsTo: "speakers",
            recordsFrom: "mic"
        };

        verify(!Panel.moved(rest));
        verify(!Panel.moved(Object.assign({}, rest, {
            ownOutput: "speakers"
        })));
        verify(Panel.moved(Object.assign({}, rest, {
            ownOutput: "phones"
        })));
        verify(Panel.moved(Object.assign({}, rest, {
            ownInput: "phones-mic"
        })));
        verify(Panel.moved(Object.assign({}, rest, {
            playing: [{
                    device: "phones"
                }]
        })));
    }
}
