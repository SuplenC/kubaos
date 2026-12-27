.pragma library
.import "../sections/samples.js" as Samples

// The Audio panel's samples as its mockup page draws them (`design/mockups/src/pages/shell/
// audio-parts.ts`, `audio-panel.ts`): the shots' laptop and its devices, the apps, and each
// sample's options turned into what `AudioView` takes, with the mockup's words.

const LINK_ICONS = {
    bluetooth: "bluetooth",
    usb: "usb",
    jack: "headphones",
    hdmi: "device_tv",
    builtin: "device_laptop"
};

const LINK_WORDS = {
    bluetooth: "Bluetooth",
    usb: "USB",
    jack: "Headphone jack",
    hdmi: "HDMI",
    builtin: "Built-in"
};

const CODEC_WORDS = {
    LDAC: "The best sound; drops out sooner far from the PC",
    AAC: "Very good sound, steady",
    SBC: "Plain sound; every headset has it",
    mSBC: "Clearer voice on calls",
    CVSD: "Basic voice; every headset has it"
};

const HEADSET = {
    name: "WH-1000XM4",
    link: "bluetooth",
    plays: true,
    records: true,
    codecs: {
        music: ["LDAC", "AAC", "SBC"],
        calls: ["mSBC", "CVSD"]
    }
};
const USB_HEADSET = {
    name: "Arctis Nova Pro Wireless",
    link: "usb",
    plays: true,
    records: true
};
const SPEAKERS = {
    name: "Built-in speakers",
    link: "builtin",
    plays: true,
    records: false
};
const BUILT_IN_MIC = {
    name: "Built-in microphone",
    link: "builtin",
    plays: false,
    records: true
};
const SCREEN = {
    name: "LG ULTRAGEAR",
    link: "hdmi",
    plays: true,
    records: false
};
const JACK = {
    name: "Headphones",
    link: "jack",
    plays: true,
    records: false
};
const LONG_DEVICE = {
    name: "Focusrite Scarlett 2i2 4th Gen USB Audio Interface Analog Stereo",
    link: "usb",
    plays: true,
    records: true
};

const DEVICES = [SPEAKERS, BUILT_IN_MIC, HEADSET, USB_HEADSET, JACK, SCREEN];
const NO_BUILT_IN_MIC = DEVICES.filter(each => each !== BUILT_IN_MIC);
const BUILT_IN_SET = "Built-in";
const FOLLOWS = "Default";
const LEVEL = 0.62;

const PLAYING = [
    {
        name: "Spotify",
        picture: "spotify",
        level: 0.7
    },
    {
        name: "Firefox",
        picture: "firefox",
        device: SPEAKERS,
        level: 0.45
    }
];
const RECORDING = [
    {
        name: "Discord",
        picture: "discord",
        level: 0.6
    }
];
const MANY = [...PLAYING,
    {
        name: "Discord",
        picture: "discord",
        device: HEADSET,
        level: 0.8
    },
    {
        name: "mpv",
        level: 1
    },
    {
        name: "Steam",
        picture: "steam",
        device: SCREEN,
        level: 0.35,
        muted: true
    },
    {
        name: "Chromium",
        picture: "chromium",
        level: 0.55
    }
];
const LONG_APP = {
    name: "Visual Studio Code — Insiders (Electron)",
    picture: "vscode-insiders",
    device: LONG_DEVICE,
    level: 0.5
};

const CALLS = {
    device: HEADSET,
    mode: "calls"
};
const MUSIC = {
    device: HEADSET,
    mode: "music"
};
const USB = {
    device: USB_HEADSET
};
const NO_MIC = {
    device: SCREEN,
    inputDevice: null
};
const NO_OUTPUT = {
    machine: [BUILT_IN_MIC],
    playing: []
};
const NO_INPUT = {
    machine: [SPEAKERS]
};
const INPUT = {
    tab: 1,
    recording: RECORDING
};

function alone(device) {
    return {
        name: device.name,
        link: device.link,
        output: device,
        input: device.records ? device : null
    };
}

function defaultChoices(machine) {
    const builtInMic = machine.find(each => each.link === "builtin" && each.records && !each.plays);
    return machine.filter(each => each.plays).map(each => each.link === "builtin" && !each.records && builtInMic ? {
            name: BUILT_IN_SET,
            link: each.link,
            output: each,
            input: builtInMic
        } : alone(each));
}

function devicesOf(options) {
    const machine = options.machine ?? DEVICES;
    const chosen = options.device ?? SPEAKERS;
    const choice = defaultChoices(machine).find(each => each.output === chosen) ?? alone(chosen);
    const outputs = machine.some(each => each.plays);
    return {
        machine,
        outputs,
        choice,
        default: chosen,
        defaultInput: outputs ? choice.input : (machine.find(each => each.records) ?? null),
        output: options.outputDevice ?? null,
        input: options.inputDevice ?? null,
        mode: chosen.link === "bluetooth" ? (options.mode ?? "calls") : null
    };
}

function offCentre(at) {
    return Math.round(Math.abs(at - 0.5) * 200) !== 0;
}

const SUBTITLES = [[h => !h.outputs, () => "Nowhere to send the noise"], [h => h.outputMuted && h.micMuted, () => "Full monk mode"], [h => h.outputMuted, () => "Shh, the speakers are napping"], [h => h.micMuted && h.recording !== undefined, h => `${h.recording.name} sees lips, hears nothing`], [h => h.recording !== undefined, h => `${h.recording.name} is all ears`], [h => h.micMuted, () => "Your secrets are safe"], [h => !h.deviceMic, h => `${h.device} can't hear a thing`], [h => h.mode === "music", () => "All ears, no mouth"], [h => h.mode === "calls", () => "Ring ring, ready to talk"], [h => h.level > 1, () => "Neighbours have been notified"], [h => h.level === 0, () => "Technically on"], [h => h.moved, () => "One ear here, one mouth there"], [h => offCentre(h.balance), h => `Leaning ${h.balance < 0.5 ? "left" : "right"} a little`], [h => h.playing !== undefined, h => `${h.playing.name} has the floor`], [h => h.noise, () => "The dog is now on mute"], [() => true, () => "Loud and clear"]];

function subtitleOf(options, devices) {
    const playing = options.playing ?? PLAYING;
    const recording = options.recording ?? [];
    const heard = {
        outputs: devices.outputs,
        outputMuted: options.outputMuted ?? false,
        micMuted: options.inputMuted ?? false,
        recording: recording[0],
        playing: playing[0],
        device: devices.choice.name,
        deviceMic: devices.defaultInput !== null,
        mode: devices.mode,
        level: options.output ?? LEVEL,
        moved: (devices.output !== null && devices.output !== devices.default) || (devices.input !== null && devices.input !== devices.defaultInput) || playing.some(app => app.device !== undefined && app.device !== (devices.output ?? devices.default)) || recording.some(app => app.device !== undefined && app.device !== (devices.input ?? devices.defaultInput)),
        balance: options.balance ?? 0.5,
        noise: options.noise ?? true
    };
    const [, line] = SUBTITLES.find(([holds]) => holds(heard));
    return line(heard);
}

function noMic(devices) {
    return (devices.input ?? devices.defaultInput) === null;
}

function micInMusic(devices) {
    return devices.mode === "music" && (devices.input === null || devices.input === devices.default);
}

function volumeIcon(level) {
    return level <= 0 ? "volume_off" : level < 0.34 ? "volume_mute" : level < 0.67 ? "volume_down" : "volume_up";
}

function linkOf(device, codec) {
    return codec ? `${LINK_WORDS[device.link]} · ${codec}` : LINK_WORDS[device.link];
}

function defaultPicker(devices) {
    if (!devices.outputs)
        return {
            options: [],
            icons: [],
            trailing: [],
            picked: -1,
            placeholder: "No output device",
            disabled: true
        };
    const choices = defaultChoices(devices.machine);
    const listed = choices.some(each => each.output === devices.default) ? choices : [devices.choice, ...choices];
    return {
        options: listed.map(each => each.name),
        icons: listed.map(each => LINK_ICONS[each.link]),
        trailing: listed.map(each => each.input ? "" : "mic_off"),
        picked: listed.findIndex(each => each.output === devices.default),
        placeholder: "",
        disabled: false
    };
}

function sidePicker(devices, input) {
    const fits = each => input ? each.records : each.plays;
    const chosen = input ? devices.input : devices.output;
    const following = input ? devices.defaultInput : devices.outputs ? devices.default : null;
    const others = devices.machine.filter(each => fits(each) && each !== following);
    const all = chosen && !others.includes(chosen) && chosen !== following ? [chosen, ...others] : others;
    if (!following)
        return {
            options: all.map(each => each.name),
            icons: all.map(each => LINK_ICONS[each.link]),
            picked: chosen ? all.indexOf(chosen) : -1,
            placeholder: input ? `No mic on ${devices.choice.name}` : "No output device",
            disabled: all.length === 0
        };
    return {
        options: [`${FOLLOWS} · ${following.name}`, ...all.map(each => each.name)],
        icons: [LINK_ICONS[following.link], ...all.map(each => LINK_ICONS[each.link])],
        picked: chosen && chosen !== following ? 1 + all.indexOf(chosen) : 0,
        placeholder: "",
        disabled: false
    };
}

function appPicker(app, side, following) {
    const all = app.device && !side.includes(app.device) ? [app.device, ...side] : side;
    return {
        options: [FOLLOWS, ...all.map(each => each.name)],
        icons: [LINK_ICONS[following.link], ...all.map(each => LINK_ICONS[each.link])],
        picked: app.device ? 1 + all.indexOf(app.device) : 0
    };
}

function apps(list, devices, input) {
    const side = devices.machine.filter(each => input ? each.records : each.plays);
    const following = (input ? (devices.input ?? devices.defaultInput) : devices.output) ?? devices.default;
    return list.map(app => ({
                name: app.name,
                picture: app.picture ?? "",
                picker: appPicker(app, side, following),
                level: app.level,
                muted: app.muted ?? false
            }));
}

// What `AudioView` takes for the mockup's `options`.
function view(options) {
    const devices = devicesOf(options);
    const level = options.output ?? LEVEL;
    const codecs = devices.mode ? (devices.default.codecs?.[devices.mode] ?? []) : [];
    const codec = devices.mode ? (options.codec ?? codecs[0]) : undefined;
    return {
        subtitle: subtitleOf(options, devices),
        level,
        outputMuted: options.outputMuted ?? false,
        outputIcon: volumeIcon(Math.min(1, level)),
        hasOutput: devices.outputs,
        inputLevel: options.input ?? 0.8,
        inputMuted: options.inputMuted ?? false,
        micGone: noMic(devices) || micInMusic(devices),
        meterLevel: options.meter?.level ?? 0.46,
        meterPeak: options.meter?.peak ?? 0.68,
        defaultPicker: defaultPicker(devices),
        link: linkOf(devices.default, codec),
        linkShown: options.tooltip ?? false,
        mode: devices.mode ?? "",
        modeTip: options.modeTip ?? "",
        codecs,
        codecWords: codecs.map(each => CODEC_WORDS[each] ?? ""),
        codec: Math.max(0, codecs.indexOf(codec ?? "")),
        defaultOpen: options.deviceOpen ?? false,
        codecOpen: options.codecOpen ?? false,
        tab: options.tab ?? 0,
        inputOff: micInMusic(devices),
        outputPicker: sidePicker(devices, false),
        inputPicker: sidePicker(devices, true),
        balance: (options.balance ?? 0.5) * 2 - 1,
        playing: apps(options.playing ?? PLAYING, devices, false),
        recording: apps(options.recording ?? [], devices, true),
        noise: options.noise ?? true,
        echo: options.echo ?? false,
        takeover: options.takeover ?? true,
        landed: options.landed ?? false,
        pointed: options.pointed ?? false,
        tabArriving: options.tabFrom !== undefined,
        appPicker: options.appPicker ?? "",
        short: options.short ?? false
    };
}

function with_(...parts) {
    return Object.assign({}, ...parts);
}

// Every sample the page draws, its states and sizes, its subtitles and its words, once each.
function samples() {
    const said = [NO_OUTPUT,
        {
            outputMuted: true,
            inputMuted: true
        },
        {
            outputMuted: true
        },
        {
            inputMuted: true,
            recording: RECORDING
        },
        {
            recording: RECORDING
        },
        {
            inputMuted: true
        }, NO_MIC, MUSIC, CALLS,
        {
            output: 1.25
        },
        {
            output: 0
        },
        {
            outputDevice: HEADSET
        },
        {
            playing: [with_(PLAYING[0], {
                    device: HEADSET
                }), PLAYING[1]]
        },
        {
            balance: 0.35
        },
        {
            balance: 0.65
        }, {},
        {
            playing: []
        },
        {
            playing: [],
            noise: false
        }];
    const variants = [{}, INPUT,
        {
            tab: 2
        },
        {
            deviceOpen: true
        },
        {
            machine: NO_BUILT_IN_MIC,
            deviceOpen: true
        },
        {
            machine: NO_BUILT_IN_MIC
        },
        {
            machine: NO_BUILT_IN_MIC,
            tab: 1
        }, MUSIC, with_(MUSIC, {
            tooltip: true
        }), CALLS, with_(CALLS, {
            modeTip: "calls"
        }), with_(MUSIC, {
            modeTip: "music"
        }), with_(MUSIC, {
            codecOpen: true
        }), with_(CALLS, INPUT), with_(MUSIC, {
            tab: 1
        }), with_(MUSIC, {
            inputDevice: BUILT_IN_MIC
        }, INPUT), with_(USB, INPUT), with_(NO_MIC, {
            tab: 1
        }), NO_OUTPUT, NO_INPUT, with_(NO_INPUT, {
            tab: 1
        }), with_(CALLS, {
            outputDevice: SPEAKERS
        }),
        {
            appPicker: "lit"
        },
        {
            appPicker: "open"
        },
        {
            outputMuted: true,
            inputMuted: true
        },
        {
            output: 1.25
        },
        {
            balance: 0.35
        }];
    // Qt's engine has no `flatMap`.
    // Lit: the keyboard landed, and that with every control pointed, as the page draws both.
    const states = [].concat(...[{}, CALLS].map(base => [base, with_(base, {
                landed: true
            }), with_(base, {
                landed: true,
                pointed: true
            }), with_(base, INPUT), with_(base, MUSIC),
            with_(base, {
                playing: []
            })]));
    // Each name short, long and long in the stand-in translation, as the page's words draw them.
    const words = ["mpv", LONG_APP.name, Samples.translated(LONG_APP.name)].map(name => ({
                playing: [with_(PLAYING[0], {
                        name
                    })]
            })).concat(["WH-1000XM4", LONG_DEVICE.name, Samples.translated(LONG_DEVICE.name)].map(name => {
        const device = with_(LONG_DEVICE, {
            name
        });
        return {
            device,
            playing: [with_(PLAYING[0], {
                    device
                })]
        };
    }));
    const counts = [{
            playing: [{
                    name: "mpv",
                    level: 0.7
                }, PLAYING[1]]
        },
        {
            tab: 1,
            recording: []
        },
        {
            playing: PLAYING.slice(0, 1)
        },
        {
            playing: MANY
        }, with_(CALLS, {
            playing: MANY,
            short: true
        }), with_(CALLS, INPUT, {
            tabFrom: 0
        }), with_(MUSIC, {
            modeFrom: "calls"
        }), with_(CALLS, {
            landed: true
        })];
    const seen = new Set();
    return [...said, ...variants, ...states, ...words, ...counts].map(view).filter(each => {
        const key = JSON.stringify(each);
        if (seen.has(key))
            return false;
        seen.add(key);
        return true;
    });
}
