//! The system toggles: Wi-Fi and Bluetooth over D-Bus (NetworkManager and
//! BlueZ), audio through `wpctl` and `dot-audio` and brightness through `brightnessctl`. Each
//! talks to the service or program itself, so it works with Quickshell down; the shell sees the
//! change as it would any other. The audio default alone goes through the shell first, which keeps
//! the Audio panel's one default over PipeWire's two, and falls back to `dot-audio` when the shell
//! doesn't answer within [`SHELL_LIMIT`].
//!
//! # Owns
//!
//! - The toggles' Items, and what each of their Actions does.
//! - The audio device list Views and picking a device in one: an output or an input, the default
//!   device (`dot-audio devices`), or the headset's codec.
//!
//! # Not here
//!
//! - Calling D-Bus: [`crate::bus`]. Running programs: [`crate::run`].
//! - Power and session (power off, reboot, suspend, lock, log out): Kotodama's Bundled `system`
//!   Extension. The power stops: actions of the registry (`config/kotodama/kubaos.toml`) and
//!   [`crate::power`].

use std::collections::BTreeMap;
use std::time::Duration;

use kotodama_extension::Chain;
use kotodama_protocol::Action;
use kotodama_protocol::Argument;
use kotodama_protocol::Item;
use kotodama_protocol::ItemKind;
use kotodama_protocol::Job;
use kotodama_protocol::NamespacedKind;
use kotodama_protocol::View;
use kotodama_protocol::ViewContent;

use crate::audio;
use crate::audio::Direction;
use crate::bus::Bus;
use crate::bus::Property;
use crate::run::Runner;

/// How long the shell has to answer `qs ipc call audio`. A running shell answers in a few tens of
/// milliseconds; one that is stuck, or still starting, must not hold up the Command menu, which
/// waits on the answer to open the list or pick from it. Past it, there is no shell.
const SHELL_LIMIT: Duration = Duration::from_millis(500);

/// The Item kind of every toggle.
pub const KIND: &str = "kubaos.toggle";
/// The Item kind of an audio device in its list View.
pub const DEVICE_KIND: &str = "kubaos.audio-device";

/// The primary Action of Wi-Fi and Bluetooth: on if off, off if on.
pub const TOGGLE: &str = "toggle";
pub const ON: &str = "on";
pub const OFF: &str = "off";
/// The Actions of Headset mode: Calls (HFP, the mic works) and Music (A2DP, no mic).
pub const CALLS: &str = "calls";
pub const MUSIC: &str = "music";
/// The one Action of the other toggles.
pub const RUN: &str = "run";
/// The one Action of an audio device: make it the default.
pub const USE: &str = "use";
/// The Actions of Mute audio and Mute microphone besides their toggle.
pub const MUTE: &str = "mute";
pub const UNMUTE: &str = "unmute";

/// The Argument of Volume and Brightness.
const PERCENT: &str = "percent";

/// The step of Volume up and down, and Brightness up and down, as the media
/// keys take (`config/hypr/keybinds.lua`).
const STEP: &str = "5%";

const WIFI: Property = Property {
    service: "org.freedesktop.NetworkManager",
    path: "/org/freedesktop/NetworkManager",
    interface: "org.freedesktop.NetworkManager",
    name: "WirelessEnabled",
};

const BLUEZ: &str = "org.bluez";
const BLUEZ_ROOT: &str = "/org/bluez";

/// One system toggle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    Wifi,
    Bluetooth,
    Mute,
    MuteMicrophone,
    VolumeUp,
    VolumeDown,
    Volume,
    AudioOutput,
    AudioInput,
    AudioDevice,
    HeadsetMode,
    HeadsetCodec,
    BrightnessUp,
    BrightnessDown,
    Brightness,
}

/// What running a toggle came to.
#[derive(Clone, Debug, PartialEq)]
pub enum Ran {
    /// Done; the menu closes.
    Close,
    /// Done; the menu stays open, for another step.
    KeepOpen,
    /// Show this View.
    Push(View),
    /// Done from inside the View with this id, which closes with the menu.
    Pop(String),
    /// Started this Job, which goes on in the background; the menu closes.
    Job(Job),
}

impl Toggle {
    /// Every one, in the order the Items are sent.
    pub const ALL: [Toggle; 15] = [
        Toggle::Wifi,
        Toggle::Bluetooth,
        Toggle::Mute,
        Toggle::MuteMicrophone,
        Toggle::VolumeUp,
        Toggle::VolumeDown,
        Toggle::Volume,
        Toggle::AudioOutput,
        Toggle::AudioInput,
        Toggle::AudioDevice,
        Toggle::HeadsetMode,
        Toggle::HeadsetCodec,
        Toggle::BrightnessUp,
        Toggle::BrightnessDown,
        Toggle::Brightness,
    ];

    /// Its Item's id, which `hide` names it by.
    pub fn id(self) -> &'static str {
        match self {
            Toggle::Wifi => "wifi",
            Toggle::Bluetooth => "bluetooth",
            Toggle::Mute => "mute",
            Toggle::MuteMicrophone => "mute-microphone",
            Toggle::VolumeUp => "volume-up",
            Toggle::VolumeDown => "volume-down",
            Toggle::Volume => "volume",
            Toggle::AudioOutput => "audio-output",
            Toggle::AudioInput => "audio-input",
            Toggle::AudioDevice => "audio-device",
            Toggle::HeadsetMode => "headset-mode",
            Toggle::HeadsetCodec => "headset-codec",
            Toggle::BrightnessUp => "brightness-up",
            Toggle::BrightnessDown => "brightness-down",
            Toggle::Brightness => "brightness",
        }
    }

    /// The one whose Item has the id `id`.
    pub fn from_id(id: &str) -> Option<Toggle> {
        Toggle::ALL.into_iter().find(|toggle| toggle.id() == id)
    }

    fn title(self) -> &'static str {
        match self {
            Toggle::Wifi => "Wi-Fi",
            Toggle::Bluetooth => "Bluetooth",
            Toggle::Mute => "Mute audio",
            Toggle::MuteMicrophone => "Mute microphone",
            Toggle::VolumeUp => "Volume up",
            Toggle::VolumeDown => "Volume down",
            Toggle::Volume => "Set volume",
            Toggle::AudioOutput => "Audio output",
            Toggle::AudioInput => "Audio input",
            Toggle::AudioDevice => "Audio device",
            Toggle::HeadsetMode => "Headset mode",
            Toggle::HeadsetCodec => "Bluetooth codec",
            Toggle::BrightnessUp => "Brightness up",
            Toggle::BrightnessDown => "Brightness down",
            Toggle::Brightness => "Set brightness",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Toggle::Wifi => "Turn Wi-Fi on or off",
            Toggle::Bluetooth => "Turn Bluetooth on or off",
            Toggle::Mute => "Mute or unmute the speakers",
            Toggle::MuteMicrophone => "Mute or unmute the microphone",
            Toggle::VolumeUp => "Raise the volume by 5%",
            Toggle::VolumeDown => "Lower the volume by 5%",
            Toggle::Volume => "Set the volume, from 0 to 100%",
            Toggle::AudioOutput => "Choose the speakers or headphones",
            Toggle::AudioInput => "Choose the microphone",
            Toggle::AudioDevice => "Choose the default device: what plays, and its mic with it",
            Toggle::HeadsetMode => "Calls: the Bluetooth headset's mic works. Music: fuller sound, no mic",
            Toggle::HeadsetCodec => "Choose how the Bluetooth headset's sound is sent in its mode",
            Toggle::BrightnessUp => "Raise the screen's brightness by 5%",
            Toggle::BrightnessDown => "Lower the screen's brightness by 5%",
            Toggle::Brightness => "Set the screen's brightness, from 1 to 100%",
        }
    }

    /// The freedesktop icon names icon themes ship for these.
    fn icon(self) -> &'static str {
        match self {
            Toggle::Wifi => "network-wireless",
            Toggle::Bluetooth => "bluetooth",
            Toggle::Mute | Toggle::VolumeUp | Toggle::VolumeDown | Toggle::Volume => "audio-volume-high",
            Toggle::MuteMicrophone | Toggle::AudioInput => "audio-input-microphone",
            Toggle::AudioOutput => "audio-speakers",
            Toggle::AudioDevice => "audio-card",
            Toggle::HeadsetMode | Toggle::HeadsetCodec => "audio-headset",
            Toggle::BrightnessUp | Toggle::BrightnessDown | Toggle::Brightness => "display-brightness",
        }
    }

    /// The other words people type for it.
    fn keywords(self) -> &'static [&'static str] {
        match self {
            Toggle::Wifi => &["wifi", "wireless", "wlan", "network", "wifi on", "wifi off", "airplane"],
            Toggle::Bluetooth => &["bt", "bluetooth on", "bluetooth off"],
            Toggle::Mute => &["sound", "audio", "unmute", "speakers", "silence"],
            Toggle::MuteMicrophone => &["mic", "microphone", "unmute"],
            Toggle::VolumeUp => &["louder", "sound", "audio"],
            Toggle::VolumeDown => &["quieter", "softer", "sound", "audio"],
            Toggle::Volume => &["sound", "audio"],
            Toggle::AudioOutput => &["speakers", "headphones", "sink", "sound output", "hdmi"],
            Toggle::AudioInput => &["microphone", "mic", "source"],
            Toggle::AudioDevice => &[
                "default",
                "speakers",
                "headphones",
                "headset",
                "output",
                "input",
                "sound",
            ],
            Toggle::HeadsetMode => &[
                "bluetooth",
                "headphones",
                "calls",
                "music",
                "microphone",
                "mic",
                "hfp",
                "a2dp",
                "profile",
            ],
            Toggle::HeadsetCodec => &["bluetooth", "headphones", "ldac", "aac", "sbc", "msbc", "quality"],
            Toggle::BrightnessUp => &["brighter", "screen", "backlight"],
            Toggle::BrightnessDown => &["darker", "dim", "screen", "backlight"],
            Toggle::Brightness => &["screen", "backlight", "dim"],
        }
    }

    /// The word typed before its Argument, for the two that take one:
    /// `volume 40`, `brightness 70`.
    fn name(self) -> Option<&'static str> {
        match self {
            Toggle::Volume => Some("volume"),
            Toggle::Brightness => Some("brightness"),
            _ => None,
        }
    }

    fn actions(self) -> Vec<Action> {
        match self {
            Toggle::Wifi | Toggle::Bluetooth => vec![
                Action::new(TOGGLE, format!("Turn {} on or off", self.title())),
                Action::new(ON, "Turn on"),
                Action::new(OFF, "Turn off"),
            ],
            Toggle::Mute | Toggle::MuteMicrophone => vec![
                Action::new(RUN, self.title()),
                Action::new(MUTE, "Mute"),
                Action::new(UNMUTE, "Unmute"),
            ],
            Toggle::HeadsetMode => vec![
                Action::new(TOGGLE, "Switch between Calls and Music"),
                Action::new(CALLS, "Calls"),
                Action::new(MUSIC, "Music"),
            ],
            Toggle::Volume | Toggle::Brightness => {
                vec![Action::new(RUN, self.title()).arguments(vec![Argument::new(PERCENT).placeholder("50")])]
            }
            _ => vec![Action::new(RUN, self.title())],
        }
    }

    /// Its Item.
    pub fn item(self) -> Item {
        Item {
            id: self.id().to_owned(),
            kind: kind(KIND),
            identity: None,
            title: self.title().to_owned(),
            subtitle: Some(self.subtitle().to_owned()),
            icon: Some(self.icon().to_owned()),
            names: self.name().into_iter().map(str::to_owned).collect(),
            keywords: self.keywords().iter().map(|&keyword| keyword.to_owned()).collect(),
            hidden: false,
            app_only: false,
            weak_keywords: Vec::new(),
            yields: false,
            actions: self.actions(),
        }
    }

    /// Runs `action` with `arguments`; the error is what the user reads.
    ///
    /// # Errors
    ///
    /// When the service or program fails, or an Argument is out of range.
    pub fn run(
        self,
        action: &str,
        arguments: &BTreeMap<String, String>,
        bus: &mut impl Bus,
        runner: &impl Runner,
    ) -> Result<Ran, String> {
        match self {
            Toggle::Wifi => switch(bus, &WIFI, action, "Wi-Fi"),
            Toggle::Bluetooth => {
                let adapter = adapter(bus)?;
                let powered = Property {
                    service: BLUEZ,
                    path: &adapter,
                    interface: "org.bluez.Adapter1",
                    name: "Powered",
                };
                switch(bus, &powered, action, "Bluetooth")
            }
            Toggle::Mute => mute(runner, "@DEFAULT_AUDIO_SINK@", action, self.title()),
            Toggle::MuteMicrophone => mute(runner, "@DEFAULT_AUDIO_SOURCE@", action, self.title()),
            Toggle::VolumeUp => set_volume(runner, &format!("{STEP}+"), Ran::KeepOpen),
            Toggle::VolumeDown => set_volume(runner, &format!("{STEP}-"), Ran::KeepOpen),
            Toggle::Volume => set_volume(runner, &format!("{}%", percent(arguments, 0)?), Ran::Close),
            Toggle::AudioOutput => device_list(runner, Direction::Output),
            Toggle::AudioInput => device_list(runner, Direction::Input),
            Toggle::AudioDevice => default_list(runner),
            Toggle::HeadsetMode => headset(runner, action),
            Toggle::HeadsetCodec => codec_list(runner),
            Toggle::BrightnessUp => brightnessctl(runner, &format!("{STEP}+"), Ran::KeepOpen),
            Toggle::BrightnessDown => brightnessctl(runner, &format!("{STEP}-"), Ran::KeepOpen),
            Toggle::Brightness => brightnessctl(runner, &format!("{}%", percent(arguments, 1)?), Ran::Close),
        }
    }
}

/// Every toggle's id, which no action of the registry may take.
pub fn ids() -> Vec<&'static str> {
    Toggle::ALL.into_iter().map(Toggle::id).collect()
}

/// Makes the device whose Item is `id` the default, or the headset's codec, and closes its list
/// View.
///
/// # Errors
///
/// When `id` is no device's Item, or `wpctl` or `dot-audio` fails.
pub fn use_device(id: &str, runner: &impl Runner) -> Result<Ran, String> {
    let not_a_device = || format!("`{id}` isn't an audio device");
    let (view, object) = id.split_once(':').ok_or_else(not_a_device)?;
    if view == Toggle::AudioDevice.id() && !object.is_empty() {
        // Through the shell, which keeps the Audio panel's one default over PipeWire's two and
        // answers the key it picked; with no shell to answer, or one whose device list doesn't
        // hold the key yet, PipeWire's defaults alone.
        let argv = ["qs", "ipc", "call", "audio", "device", object].map(str::to_owned);
        let picked = runner.output_within(&argv, SHELL_LIMIT);
        if picked.is_ok_and(|answer| answer.trim() == object) {
            return Ok(Ran::Pop(view.to_owned()));
        }
        return run_program(runner, &["dot-audio", "device", object], Ran::Pop(view.to_owned()));
    }
    if view == Toggle::HeadsetCodec.id() && !object.is_empty() {
        let done = Ran::Pop(view.to_owned());
        return run_program(runner, &["dot-audio", "codec", object], done);
    }
    let list = [Toggle::AudioOutput, Toggle::AudioInput]
        .into_iter()
        .find(|list| list.id() == view)
        .ok_or_else(not_a_device)?;
    let object: u32 = object.parse().map_err(|_| not_a_device())?;
    wpctl(
        runner,
        &["set-default", &object.to_string()],
        Ran::Pop(list.id().to_owned()),
    )
}

fn kind(name: &str) -> ItemKind {
    ItemKind::Namespaced(NamespacedKind::new(name).expect("the Extension's kinds are valid"))
}

/// Sets the boolean `property` as `action` asks: on, off, or the other way
/// from now.
fn switch(bus: &mut impl Bus, property: &Property, action: &str, what: &str) -> Result<Ran, String> {
    let on = match action {
        ON => true,
        OFF => false,
        TOGGLE => !bus
            .get_bool(property)
            .map_err(|err| format!("Couldn't tell whether {what} is on: {}", Chain(&err)))?,
        _ => return Err(format!("{what} has no Action `{action}`")),
    };
    bus.set_bool(property, on).map_err(|err| {
        let state = if on { "on" } else { "off" };
        format!("Couldn't turn {what} {state}: {}", Chain(&err))
    })?;
    Ok(Ran::Close)
}

/// The object path of the first Bluetooth adapter.
fn adapter(bus: &mut impl Bus) -> Result<String, String> {
    let children = bus
        .children(BLUEZ, BLUEZ_ROOT)
        .map_err(|err| format!("Couldn't find the Bluetooth adapter: {}", Chain(&err)))?;
    children
        .into_iter()
        .find(|child| child.starts_with("hci"))
        .map(|adapter| format!("{BLUEZ_ROOT}/{adapter}"))
        .ok_or_else(|| "There's no Bluetooth adapter, so there's nothing to turn on".to_owned())
}

/// The `percent` Argument, from `min` to 100, written with or without `%`.
fn percent(arguments: &BTreeMap<String, String>, min: u32) -> Result<u32, String> {
    let typed = arguments.get(PERCENT).map_or("", |typed| typed.trim());
    typed
        .trim_end_matches('%')
        .trim_end()
        .parse()
        .ok()
        .filter(|percent| (min..=100).contains(percent))
        .ok_or_else(|| format!("Type a percentage from {min} to 100, not `{typed}`"))
}

fn run_program(runner: &impl Runner, argv: &[&str], done: Ran) -> Result<Ran, String> {
    let argv: Vec<String> = argv.iter().map(|&word| word.to_owned()).collect();
    runner.output(&argv).map_err(|err| Chain(&err).to_string())?;
    Ok(done)
}

fn wpctl(runner: &impl Runner, words: &[&str], done: Ran) -> Result<Ran, String> {
    let argv: Vec<&str> = std::iter::once("wpctl").chain(words.iter().copied()).collect();
    run_program(runner, &argv, done)
}

/// Mutes or unmutes `target`, or turns it the other way, as `action` asks.
fn mute(runner: &impl Runner, target: &str, action: &str, what: &str) -> Result<Ran, String> {
    let to = match action {
        RUN => "toggle",
        MUTE => "1",
        UNMUTE => "0",
        _ => return Err(format!("{what} has no Action `{action}`")),
    };
    wpctl(runner, &["set-mute", target, to], Ran::Close)
}

/// Sets the default sink's volume to `volume`, as `wpctl` writes it (`40%`,
/// `5%+`), at most 100%.
fn set_volume(runner: &impl Runner, volume: &str, done: Ran) -> Result<Ran, String> {
    wpctl(runner, &["set-volume", "-l", "1", "@DEFAULT_AUDIO_SINK@", volume], done)
}

/// Puts the Bluetooth headset in the mode `action` names, or the other one for `toggle`, through
/// `dot-audio`, which finds the headset and says when there is none.
fn headset(runner: &impl Runner, action: &str) -> Result<Ran, String> {
    match action {
        TOGGLE | CALLS | MUSIC => run_program(runner, &["dot-audio", "headset", action], Ran::Close),
        _ => Err(format!("Headset mode has no Action `{action}`")),
    }
}

/// Sets the backlight to `value`, as `brightnessctl` writes it. `-n2` keeps
/// it from going fully dark, and `-e4` makes the steps even to the eye, as
/// the brightness keys do.
fn brightnessctl(runner: &impl Runner, value: &str, done: Ran) -> Result<Ran, String> {
    run_program(runner, &["brightnessctl", "-e4", "-n2", "set", value], done)
}

/// The list View of the audio devices of `direction`, the default first.
fn device_list(runner: &impl Runner, direction: Direction) -> Result<Ran, String> {
    let status = runner
        .output(&["wpctl".to_owned(), "status".to_owned()])
        .map_err(|err| Chain(&err).to_string())?;
    let mut devices = audio::devices(&status, direction);
    if devices.is_empty() {
        return Err("PipeWire lists no audio devices. Hello? Anyone?".to_owned());
    }
    devices.sort_by_key(|device| !device.default);
    let list = match direction {
        Direction::Output => Toggle::AudioOutput,
        Direction::Input => Toggle::AudioInput,
    };
    let items = devices
        .into_iter()
        .map(|device| Item {
            id: format!("{}:{}", list.id(), device.id),
            kind: kind(DEVICE_KIND),
            identity: None,
            title: device.name,
            subtitle: device.default.then(|| "In use".to_owned()),
            icon: Some(list.icon().to_owned()),
            names: Vec::new(),
            keywords: Vec::new(),
            hidden: false,
            app_only: false,
            weak_keywords: Vec::new(),
            yields: false,
            actions: vec![Action::new(USE, "Use")],
        })
        .collect();
    Ok(Ran::Push(View {
        id: list.id().to_owned(),
        title: list.title().to_owned(),
        content: ViewContent::List {
            items,
            filters_itself: false,
        },
    }))
}

/// One choice of a list View: its id after the View's, its words, and whether it is in use, which
/// takes its subtitle's place.
struct Choice {
    id: String,
    title: String,
    subtitle: Option<String>,
    in_use: bool,
}

/// The list View of `list`'s `choices`, the one in use first.
fn choice_list(list: Toggle, mut choices: Vec<Choice>) -> Ran {
    choices.sort_by_key(|choice| !choice.in_use);
    let items = choices
        .into_iter()
        .map(|choice| Item {
            id: format!("{}:{}", list.id(), choice.id),
            kind: kind(DEVICE_KIND),
            identity: None,
            title: choice.title,
            subtitle: if choice.in_use {
                Some("In use".to_owned())
            } else {
                choice.subtitle
            },
            icon: Some(list.icon().to_owned()),
            names: Vec::new(),
            keywords: Vec::new(),
            hidden: false,
            app_only: false,
            weak_keywords: Vec::new(),
            yields: false,
            actions: vec![Action::new(USE, "Use")],
        })
        .collect();
    Ran::Push(View {
        id: list.id().to_owned(),
        title: list.title().to_owned(),
        content: ViewContent::List {
            items,
            filters_itself: false,
        },
    })
}

/// The output of `argv` read as JSON.
fn json(runner: &impl Runner, argv: &[&str]) -> Result<serde_json::Value, String> {
    let argv: Vec<String> = argv.iter().map(|&word| word.to_owned()).collect();
    let text = runner.output(&argv).map_err(|err| Chain(&err).to_string())?;
    serde_json::from_str(&text).map_err(|err| format!("{} answered what isn't JSON: {err}", argv.join(" ")))
}

/// The defaults `dot-audio devices` lists, each an output and the mic it brings, the shell's one
/// default in use, or with no shell to say, the one playing. The built-in speakers and mic are one
/// default, the built-in set.
fn default_list(runner: &impl Runner) -> Result<Ran, String> {
    let status = json(runner, &["dot-audio", "devices", "--json"])?;
    let chosen = runner
        .output_within(
            &["qs", "ipc", "call", "audio", "chosen"].map(str::to_owned),
            SHELL_LIMIT,
        )
        .map(|key| key.trim().to_owned())
        .ok()
        .filter(|key| !key.is_empty());
    // PipeWire's default output is asked for only with no shell to name its default.
    let playing = chosen
        .is_none()
        .then(|| runner.output(&["wpctl".to_owned(), "status".to_owned()]).ok())
        .flatten()
        .map(|status| audio::devices(&status, Direction::Output))
        .unwrap_or_default()
        .into_iter()
        .find(|device| device.default)
        .map(|device| device.id);
    let choices: Vec<Choice> = status["defaults"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|default| {
            let key = default["key"].as_str()?;
            let set = default["set"].as_bool().unwrap_or(false);
            let name = if set { "Built-in" } else { default["name"].as_str()? };
            let mic = default["input"]["name"].as_str();
            Some(Choice {
                id: key.to_owned(),
                title: name.to_owned(),
                subtitle: Some(match mic {
                    Some(_) if set => "The speakers and the built-in mic".to_owned(),
                    Some(_) => "Plays and hears".to_owned(),
                    None => "No mic: the mic stays as it is".to_owned(),
                }),
                in_use: match &chosen {
                    Some(chosen) => key == chosen,
                    None => playing.is_some() && default["output"]["id"].as_u64() == playing.map(u64::from),
                },
            })
        })
        .collect();
    if choices.is_empty() {
        return Err("PipeWire lists no audio devices. Hello? Anyone?".to_owned());
    }
    Ok(choice_list(Toggle::AudioDevice, choices))
}

/// The codecs the default Bluetooth headset has in its mode, best first, the one it runs in use.
fn codec_list(runner: &impl Runner) -> Result<Ran, String> {
    let status = json(runner, &["dot-audio", "headset", "status", "--json"])?;
    let mode = status["mode"].as_str().unwrap_or_default();
    if mode.is_empty() {
        return Err("The default output isn't a Bluetooth headset".to_owned());
    }
    let running = status["codec"].as_str().unwrap_or_default();
    let choices: Vec<Choice> = status["codecs"][mode]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|codec| codec.as_str())
        .map(|codec| Choice {
            id: codec.to_owned(),
            title: codec_name(codec),
            subtitle: codec_words(codec).map(str::to_owned),
            in_use: codec == running,
        })
        .collect();
    if choices.is_empty() {
        return Err(format!("The headset offers no codec to pick in {mode} mode"));
    }
    Ok(choice_list(Toggle::HeadsetCodec, choices))
}

/// A codec as people know it, by the name its profile gives it, as the Audio panel names it.
fn codec_name(codec: &str) -> String {
    let known = match codec {
        "sbc" => "SBC",
        "sbc_xq" => "SBC-XQ",
        "aac" => "AAC",
        "aac_eld" => "AAC-ELD",
        "ldac" => "LDAC",
        "aptx" => "aptX",
        "aptx_hd" => "aptX HD",
        "aptx_ll" | "aptx_ll_duplex" => "aptX LL",
        "faststream" | "faststream_duplex" => "FastStream",
        "opus_05" | "opus_05_duplex" => "Opus",
        "lc3" => "LC3",
        "lc3_swb" => "LC3-SWB",
        "msbc" => "mSBC",
        "cvsd" => "CVSD",
        other => return other.to_uppercase(),
    };
    known.to_owned()
}

/// What a common codec is good for, as the Audio panel's Codec list says it.
fn codec_words(codec: &str) -> Option<&'static str> {
    match codec {
        "ldac" => Some("The best sound; drops out sooner far from the PC"),
        "aac" => Some("Very good sound, steady"),
        "sbc" => Some("Plain sound; every headset has it"),
        "msbc" => Some("Clearer voice on calls"),
        "cvsd" => Some("Basic voice; every headset has it"),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
