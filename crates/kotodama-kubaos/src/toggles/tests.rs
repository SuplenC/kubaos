use std::collections::BTreeMap;

use super::*;
use crate::fake::FakeBus;
use crate::fake::FakeRunner;
use crate::fake::key;

const ADAPTER: Property = Property {
    service: "org.bluez",
    path: "/org/bluez/hci0",
    interface: "org.bluez.Adapter1",
    name: "Powered",
};

fn none() -> BTreeMap<String, String> {
    BTreeMap::new()
}

fn percent_of(value: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(PERCENT.to_owned(), value.to_owned())])
}

fn wifi_bus(on: bool) -> FakeBus {
    let mut bus = FakeBus::default();
    bus.booleans.insert(key(&WIFI), on);
    bus
}

fn bluetooth_bus(on: bool) -> FakeBus {
    let mut bus = FakeBus::default();
    bus.children
        .insert("org.bluez /org/bluez".into(), vec!["hci0".into(), "hci1".into()]);
    bus.booleans.insert(key(&ADAPTER), on);
    bus
}

#[test]
fn every_toggle_is_an_item_of_its_own_id() {
    let ids: std::collections::BTreeSet<String> = Toggle::ALL.into_iter().map(|toggle| toggle.item().id).collect();

    assert_eq!(ids.len(), Toggle::ALL.len(), "each toggle's id is its own");
    for toggle in Toggle::ALL {
        let item = toggle.item();
        assert_eq!(Toggle::from_id(&item.id), Some(toggle));
        assert_eq!(item.kind.name(), KIND);
        assert_ne!(item.actions, [] as [kotodama_protocol::Action; 0]);
    }
}

#[test]
fn toggling_wifi_turns_it_off_when_on() {
    let mut bus = wifi_bus(true);

    let ran = Toggle::Wifi.run(TOGGLE, &none(), &mut bus, &FakeRunner::default());

    assert_eq!(ran, Ok(Ran::Close));
    assert!(!bus.booleans[&key(&WIFI)]);
}

#[test]
fn toggling_wifi_turns_it_on_when_off() {
    let mut bus = wifi_bus(false);

    Toggle::Wifi
        .run(TOGGLE, &none(), &mut bus, &FakeRunner::default())
        .unwrap();

    assert!(bus.booleans[&key(&WIFI)]);
}

#[test]
fn wifi_on_and_off_set_it_whatever_it_was() {
    let mut bus = FakeBus::default();

    Toggle::Wifi.run(ON, &none(), &mut bus, &FakeRunner::default()).unwrap();
    assert!(bus.booleans[&key(&WIFI)]);
    Toggle::Wifi
        .run(OFF, &none(), &mut bus, &FakeRunner::default())
        .unwrap();
    assert!(!bus.booleans[&key(&WIFI)]);
}

#[test]
fn wifi_without_networkmanager_says_so() {
    let mut bus = FakeBus {
        down: true,
        ..FakeBus::default()
    };

    let err = Toggle::Wifi
        .run(TOGGLE, &none(), &mut bus, &FakeRunner::default())
        .unwrap_err();

    assert!(err.starts_with("Couldn't tell whether Wi-Fi is on"), "{err}");
}

#[test]
fn toggling_bluetooth_powers_the_first_adapter() {
    let mut bus = bluetooth_bus(false);

    let ran = Toggle::Bluetooth.run(TOGGLE, &none(), &mut bus, &FakeRunner::default());

    assert_eq!(ran, Ok(Ran::Close));
    assert!(bus.booleans[&key(&ADAPTER)]);
}

#[test]
fn bluetooth_without_an_adapter_says_so() {
    let mut bus = FakeBus::default();

    let err = Toggle::Bluetooth
        .run(ON, &none(), &mut bus, &FakeRunner::default())
        .unwrap_err();

    assert_eq!(err, "There's no Bluetooth adapter, so there's nothing to turn on");
}

#[test]
fn mute_toggles_the_default_sink() {
    let runner = FakeRunner::default();

    Toggle::Mute
        .run(RUN, &none(), &mut FakeBus::default(), &runner)
        .unwrap();

    assert_eq!(runner.ran(), ["wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"]);
}

#[test]
fn mute_and_unmute_set_each_side_whatever_it_was() {
    let runner = FakeRunner::default();

    for (toggle, action) in [
        (Toggle::Mute, MUTE),
        (Toggle::Mute, UNMUTE),
        (Toggle::MuteMicrophone, MUTE),
        (Toggle::MuteMicrophone, UNMUTE),
    ] {
        let ran = toggle.run(action, &none(), &mut FakeBus::default(), &runner);
        assert_eq!(ran, Ok(Ran::Close), "{action}");
    }

    assert_eq!(
        runner.ran(),
        [
            "wpctl set-mute @DEFAULT_AUDIO_SINK@ 1",
            "wpctl set-mute @DEFAULT_AUDIO_SINK@ 0",
            "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ 1",
            "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ 0"
        ]
    );
}

#[test]
fn mute_has_no_other_action() {
    let runner = FakeRunner::default();

    let err = Toggle::MuteMicrophone
        .run(CALLS, &none(), &mut FakeBus::default(), &runner)
        .unwrap_err();

    assert_eq!(err, "Mute microphone has no Action `calls`");
    assert_eq!(runner.ran(), [] as [String; 0]);
}

#[test]
fn volume_steps_keep_the_menu_open_for_another() {
    let runner = FakeRunner::default();

    let ran = Toggle::VolumeUp.run(RUN, &none(), &mut FakeBus::default(), &runner);

    assert_eq!(ran, Ok(Ran::KeepOpen));
    assert_eq!(runner.ran(), ["wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+"]);
}

#[test]
fn volume_takes_a_percentage_with_or_without_its_sign() {
    let runner = FakeRunner::default();

    Toggle::Volume
        .run(RUN, &percent_of("40"), &mut FakeBus::default(), &runner)
        .unwrap();
    Toggle::Volume
        .run(RUN, &percent_of(" 75 % "), &mut FakeBus::default(), &runner)
        .unwrap();

    assert_eq!(
        runner.ran(),
        [
            "wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 40%",
            "wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 75%"
        ]
    );
}

#[test]
fn a_volume_out_of_range_runs_nothing() {
    let runner = FakeRunner::default();

    let err = Toggle::Volume
        .run(RUN, &percent_of("140"), &mut FakeBus::default(), &runner)
        .unwrap_err();

    assert_eq!(err, "Type a percentage from 0 to 100, not `140`");
    assert_eq!(runner.ran(), [] as [std::string::String; 0]);
}

#[test]
fn brightness_never_goes_to_zero() {
    let runner = FakeRunner::default();

    let err = Toggle::Brightness
        .run(RUN, &percent_of("0"), &mut FakeBus::default(), &runner)
        .unwrap_err();
    Toggle::Brightness
        .run(RUN, &percent_of("70"), &mut FakeBus::default(), &runner)
        .unwrap();

    assert!(err.contains("from 1 to 100"), "{err}");
    assert_eq!(runner.ran(), ["brightnessctl -e4 -n2 set 70%"]);
}

#[test]
fn a_failing_program_says_what_it_said() {
    let runner = FakeRunner {
        failing: Some("Could not connect to PipeWire".into()),
        ..FakeRunner::default()
    };

    let err = Toggle::Mute
        .run(RUN, &none(), &mut FakeBus::default(), &runner)
        .unwrap_err();

    assert_eq!(err, "wpctl failed: Could not connect to PipeWire");
}

#[test]
fn audio_output_lists_the_sinks_in_use_first() {
    let runner = FakeRunner {
        outputs: BTreeMap::from([(
            "wpctl status".to_owned(),
            "Audio\n ├─ Sinks:\n │      52. HDMI   [vol: 1.00]\n │  *   53. Speakers   [vol: 0.40]\n".to_owned(),
        )]),
        ..FakeRunner::default()
    };

    let ran = Toggle::AudioOutput
        .run(RUN, &none(), &mut FakeBus::default(), &runner)
        .unwrap();

    let Ran::Push(View {
        id,
        content: ViewContent::List { items, .. },
        ..
    }) = ran
    else {
        panic!("expected a list View, got {ran:?}");
    };
    assert_eq!(id, "audio-output");
    let rows: Vec<(&str, &str, Option<&str>)> = items
        .iter()
        .map(|item| (item.id.as_str(), item.title.as_str(), item.subtitle.as_deref()))
        .collect();
    assert_eq!(
        rows,
        [
            ("audio-output:53", "Speakers", Some("In use")),
            ("audio-output:52", "HDMI", None)
        ]
    );
    assert!(items.iter().all(|item| item.kind.name() == DEVICE_KIND));
}

#[test]
fn no_audio_devices_is_said_rather_than_an_empty_list() {
    let err = Toggle::AudioInput
        .run(RUN, &none(), &mut FakeBus::default(), &FakeRunner::default())
        .unwrap_err();

    assert_eq!(err, "PipeWire lists no audio devices. Hello? Anyone?");
}

#[test]
fn using_a_device_makes_it_the_default_and_closes_its_list() {
    let runner = FakeRunner::default();

    let ran = use_device("audio-input:54", &runner);

    assert_eq!(ran, Ok(Ran::Pop("audio-input".into())));
    assert_eq!(runner.ran(), ["wpctl set-default 54"]);
}

#[test]
fn a_device_id_that_is_no_device_runs_nothing() {
    let runner = FakeRunner::default();

    assert!(use_device("audio-input:@DEFAULT@", &runner).is_err());
    assert!(use_device("wifi:1", &runner).is_err());
    assert!(use_device("54", &runner).is_err());
    assert_eq!(runner.ran(), [] as [std::string::String; 0]);
}

#[test]
fn headset_mode_puts_the_headset_in_the_mode_picked() {
    let runner = FakeRunner::default();

    for action in [CALLS, MUSIC, TOGGLE] {
        let ran = Toggle::HeadsetMode.run(action, &none(), &mut FakeBus::default(), &runner);
        assert_eq!(ran, Ok(Ran::Close), "{action}");
    }

    assert_eq!(
        runner.ran(),
        [
            "dot-audio headset calls",
            "dot-audio headset music",
            "dot-audio headset toggle"
        ]
    );
}

#[test]
fn headset_mode_without_a_headset_says_what_dot_audio_said() {
    let runner = FakeRunner {
        failing: Some("dot-audio: the default output isn't a Bluetooth headset".to_owned()),
        ..FakeRunner::default()
    };

    let err = Toggle::HeadsetMode
        .run(CALLS, &none(), &mut FakeBus::default(), &runner)
        .unwrap_err();

    assert!(err.contains("isn't a Bluetooth headset"), "{err}");
}

#[test]
fn headset_mode_has_no_other_action() {
    let runner = FakeRunner::default();

    let err = Toggle::HeadsetMode
        .run(RUN, &none(), &mut FakeBus::default(), &runner)
        .unwrap_err();

    assert_eq!(err, "Headset mode has no Action `run`");
    assert_eq!(runner.ran(), [] as [String; 0]);
}

/// What `dot-audio devices --json` says of a laptop with a headset and a screen, and `wpctl status`
/// with the headset playing.
fn machine() -> FakeRunner {
    FakeRunner {
        outputs: BTreeMap::from([
            (
                "dot-audio devices --json".to_owned(),
                r#"{"outputs": [], "inputs": [], "defaults": [
                    {"key": "speakers", "name": "Built-in Audio Analog Stereo", "kind": "builtin", "set": true,
                     "output": {"id": 31, "name": "Built-in Audio Analog Stereo"}, "input": {"id": 34, "name": "Built-in mic"}},
                    {"key": "screen", "name": "LG ULTRAGEAR", "kind": "hdmi", "set": false,
                     "output": {"id": 33, "name": "LG ULTRAGEAR"}, "input": null},
                    {"key": "phones", "name": "WH-1000XM4", "kind": "bluetooth", "set": false,
                     "output": {"id": 41, "name": "WH-1000XM4"}, "input": {"id": 42, "name": "WH-1000XM4"}}
                ]}"#
                .to_owned(),
            ),
            (
                "wpctl status".to_owned(),
                "Audio\n ├─ Sinks:\n │      31. Built-in Audio Analog Stereo   [vol: 0.40]\n │  *   41. WH-1000XM4   [vol: 0.60]\n".to_owned(),
            ),
        ]),
        ..FakeRunner::default()
    }
}

/// The rows of a list View: each Item's id, title and subtitle.
fn rows(ran: Ran) -> Vec<(String, String, Option<String>)> {
    let Ran::Push(View {
        content: ViewContent::List { items, .. },
        ..
    }) = ran
    else {
        panic!("expected a list View, got {ran:?}");
    };
    items
        .into_iter()
        .map(|item| (item.id, item.title, item.subtitle))
        .collect()
}

#[test]
fn audio_device_lists_the_defaults_the_one_playing_first_the_built_in_set_as_one() {
    let ran = Toggle::AudioDevice
        .run(RUN, &none(), &mut FakeBus::default(), &machine())
        .unwrap();

    assert_eq!(
        rows(ran),
        [
            (
                "audio-device:phones".to_owned(),
                "WH-1000XM4".to_owned(),
                Some("In use".to_owned())
            ),
            (
                "audio-device:speakers".to_owned(),
                "Built-in".to_owned(),
                Some("The speakers and the built-in mic".to_owned())
            ),
            (
                "audio-device:screen".to_owned(),
                "LG ULTRAGEAR".to_owned(),
                Some("No mic: the mic stays as it is".to_owned())
            ),
        ]
    );
}

#[test]
fn audio_device_marks_the_shells_default_in_use_not_the_one_playing() {
    let mut runner = machine();
    runner
        .outputs
        .insert("qs ipc call audio chosen".to_owned(), "speakers\n".to_owned());

    let ran = Toggle::AudioDevice
        .run(RUN, &none(), &mut FakeBus::default(), &runner)
        .unwrap();

    let rows = rows(ran);
    assert_eq!(rows[0].0, "audio-device:speakers");
    assert_eq!(rows[0].2, Some("In use".to_owned()));
    assert!(!runner.ran().contains(&"wpctl status".to_owned()));
}

#[test]
fn a_shell_that_answers_late_leaves_the_one_playing_in_use() {
    let mut runner = machine();
    runner
        .outputs
        .insert("qs ipc call audio chosen".to_owned(), "speakers\n".to_owned());
    runner.late = vec!["qs ipc call audio chosen".to_owned()];

    let ran = Toggle::AudioDevice
        .run(RUN, &none(), &mut FakeBus::default(), &runner)
        .unwrap();

    let rows = rows(ran);
    assert_eq!(rows[0].0, "audio-device:phones");
    assert_eq!(rows[0].2, Some("In use".to_owned()));
}

#[test]
fn using_a_default_picks_it_through_the_shell() {
    let runner = FakeRunner {
        outputs: BTreeMap::from([(
            "qs ipc call audio device bluez_output.AC_80_0A.1".to_owned(),
            "bluez_output.AC_80_0A.1\n".to_owned(),
        )]),
        ..FakeRunner::default()
    };

    let ran = use_device("audio-device:bluez_output.AC_80_0A.1", &runner);

    assert_eq!(ran, Ok(Ran::Pop("audio-device".into())));
    assert_eq!(runner.ran(), ["qs ipc call audio device bluez_output.AC_80_0A.1"]);
}

#[test]
fn a_default_the_shell_does_not_know_yet_is_set_through_dot_audio() {
    let runner = FakeRunner::default();

    let ran = use_device("audio-device:bluez_output.AC_80_0A.1", &runner);

    assert_eq!(ran, Ok(Ran::Pop("audio-device".into())));
    assert_eq!(
        runner.ran(),
        [
            "qs ipc call audio device bluez_output.AC_80_0A.1",
            "dot-audio device bluez_output.AC_80_0A.1"
        ]
    );
}

#[test]
fn a_shell_that_answers_late_leaves_the_default_to_dot_audio() {
    let runner = FakeRunner {
        late: vec!["qs ipc call audio device bluez_output.AC_80_0A.1".to_owned()],
        ..FakeRunner::default()
    };

    let ran = use_device("audio-device:bluez_output.AC_80_0A.1", &runner);

    assert_eq!(ran, Ok(Ran::Pop("audio-device".into())));
    assert_eq!(
        runner.ran(),
        [
            "qs ipc call audio device bluez_output.AC_80_0A.1",
            "dot-audio device bluez_output.AC_80_0A.1"
        ]
    );
}

#[test]
fn with_no_shell_using_a_default_sets_both_sides_through_dot_audio() {
    let runner = FakeRunner {
        refusing: vec!["qs ipc call audio device bluez_output.AC_80_0A.1".to_owned()],
        ..FakeRunner::default()
    };

    let ran = use_device("audio-device:bluez_output.AC_80_0A.1", &runner);

    assert_eq!(ran, Ok(Ran::Pop("audio-device".into())));
    assert_eq!(
        runner.ran(),
        [
            "qs ipc call audio device bluez_output.AC_80_0A.1",
            "dot-audio device bluez_output.AC_80_0A.1"
        ]
    );
}

#[test]
fn bluetooth_codec_lists_the_modes_codecs_best_first_the_one_running_in_use() {
    let runner = FakeRunner {
        outputs: BTreeMap::from([(
            "dot-audio headset status --json".to_owned(),
            r#"{"device": "WH-1000XM4", "mode": "music", "codec": "aac", "codecs": {"calls": ["msbc", "cvsd"], "music": ["ldac", "aac", "sbc"]}}"#.to_owned(),
        )]),
        ..FakeRunner::default()
    };

    let ran = Toggle::HeadsetCodec
        .run(RUN, &none(), &mut FakeBus::default(), &runner)
        .unwrap();

    assert_eq!(
        rows(ran),
        [
            (
                "headset-codec:aac".to_owned(),
                "AAC".to_owned(),
                Some("In use".to_owned())
            ),
            (
                "headset-codec:ldac".to_owned(),
                "LDAC".to_owned(),
                Some("The best sound; drops out sooner far from the PC".to_owned())
            ),
            (
                "headset-codec:sbc".to_owned(),
                "SBC".to_owned(),
                Some("Plain sound; every headset has it".to_owned())
            ),
        ]
    );
}

#[test]
fn bluetooth_codec_without_a_headset_says_so() {
    let runner = FakeRunner {
        outputs: BTreeMap::from([(
            "dot-audio headset status --json".to_owned(),
            r#"{"device": null, "mode": null, "codec": null, "codecs": {"calls": [], "music": []}}"#.to_owned(),
        )]),
        ..FakeRunner::default()
    };

    let err = Toggle::HeadsetCodec
        .run(RUN, &none(), &mut FakeBus::default(), &runner)
        .unwrap_err();

    assert_eq!(err, "The default output isn't a Bluetooth headset");
}

#[test]
fn using_a_codec_switches_it_through_dot_audio() {
    let runner = FakeRunner::default();

    let ran = use_device("headset-codec:ldac", &runner);

    assert_eq!(ran, Ok(Ran::Pop("headset-codec".into())));
    assert_eq!(runner.ran(), ["dot-audio codec ldac"]);
}
