.pragma library

// The logic behind `Audio.qml` that needs no PipeWire: which nodes are apps, what each app is
// called and plays to, a device's level and balance from its channel volumes, and reading
// `dot-audio`'s answers about the headset and the devices. Nodes here are plain objects with a
// PwNode's fields.

// How far past full the master level goes, to boost a quiet source.
const boostMax = 1.5;

function clamp(v, max) {
    return Math.max(0, Math.min(max, v));
}

// KubaOS's own filters (home/files/*.conf), whose streams capture and play for the apps behind
// them.
const FILTERS = ["kubaos.noise-suppression", "kubaos.echo-cancellation"];

function isFilter(name) {
    return FILTERS.some(filter => name === filter || (name ?? "").startsWith(filter + "."));
}

// An app's stream, playing (`output`) or recording. Peak meters (Quickshell's own, pavucontrol's)
// are capture streams too, marked `stream.monitor`, and the filters' streams carry the apps' sound;
// neither is an app.
function isApp(node, output) {
    return node.isStream && node.audio !== null && node.isSink === output && node.properties?.["stream.monitor"] !== "true" && !isFilter(node.name);
}

function apps(nodes, output) {
    return nodes.filter(n => isApp(n, output));
}

// The name a person knows the app by. Not every client sets `application.name`; the binary's
// name is the next best.
function appName(props) {
    return props?.["application.name"] || props?.["application.process.binary"] || props?.["node.name"] || props?.["media.name"] || "";
}

// The names to look an app's desktop entry up by, best first: a Flatpak's or portal's app id,
// then the binary.
function entryKeys(props) {
    return [props?.["pipewire.access.portal.app_id"], props?.["application.id"], props?.["application.process.binary"], props?.["application.name"]].filter(Boolean);
}

// The device a stream plays to or records from: the far end of its link that is no stream. A
// playing stream is the source of its links, a recording one the target.
function deviceOf(stream, linkGroups) {
    for (const group of linkGroups) {
        if (stream.isSink && group.source === stream && !group.target?.isStream)
            return group.target;
        if (!stream.isSink && group.target === stream && !group.source?.isStream)
            return group.source;
    }
    return null;
}

// What `target.object` names a device by: its serial, which stays unique when two devices share
// a name, else its name.
function targetName(device) {
    return device.properties?.["object.serial"] || device.name;
}

// A device's level is its loudest channel, so moving the balance leaves the level where it was.
function level(volumes) {
    return volumes.length === 0 ? 0 : Math.max(...volumes);
}

// The channel volumes for level `v`, scaled together so the balance holds. Silent channels keep
// no balance of their own: they take `v` at the balance `kept` they had before going silent, by
// their `sides`; with none given, all of them take `v`.
function leveled(volumes, v, max, sides, kept) {
    const target = clamp(v, max);
    const current = level(volumes);
    if (current !== 0)
        return volumes.map(x => x * target / current);
    const even = volumes.map(() => target);
    return sides && kept ? balanced(sides, even, kept) : even;
}

// The level after `steps` notches of the wheel, 5% each: never up past full, but down from a
// boost a notch at a time, as the panel's slider may have set it.
function stepped(volume, steps) {
    return clamp(Math.min(volume + steps * 0.05, Math.max(1, volume)), boostMax);
}

// A channel's side, from its name as `PwAudioChannel.toString` gives it ("Front Left", "Rear
// Right Center", "Low Frequency Effects"): -1 left, 1 right, 0 neither.
function sideOf(channelName) {
    return /\bLeft\b/.test(channelName) ? -1 : /\bRight\b/.test(channelName) ? 1 : 0;
}

function sideLevel(sides, volumes, side) {
    const ofSide = volumes.filter((_, i) => sides[i] === side);
    return ofSide.length === 0 ? 0 : ofSide.reduce((a, b) => a + b, 0) / ofSide.length;
}

// Balance from -1 (left only) to 1 (right only), from each channel's side: -1 left, 1 right,
// 0 neither (centre, LFE, mono). The quieter side's share of the louder one, as pavucontrol has it.
function balance(sides, volumes) {
    const left = sideLevel(sides, volumes, -1);
    const right = sideLevel(sides, volumes, 1);
    const loud = Math.max(left, right);
    if (loud === 0 || !sides.includes(-1) || !sides.includes(1))
        return 0;
    return right >= left ? 1 - left / loud : right / loud - 1;
}

// The channel volumes at balance `b`, the level kept: the louder side and the middle at the
// level, the other side lowered.
function balanced(sides, volumes, b) {
    const m = level(volumes);
    const towards = clamp(Math.abs(b), 1);
    return sides.map(side => side === 0 || Math.sign(b) === side || b === 0 ? m : m * (1 - towards));
}

// `dot-audio headset status --json`: `{"device": "...", "mode": "calls" | "music" | null,
// "codec": "...", "codecs": {"calls": [...], "music": [...]}}`. A device with no mode, or output
// that isn't the JSON, is no headset.
function headsetStatus(text) {
    const none = {
        device: "",
        mode: "",
        codec: "",
        codecs: {
            calls: [],
            music: []
        }
    };
    try {
        const status = JSON.parse(text);
        const mode = status?.mode === "calls" || status?.mode === "music" ? status.mode : "";
        if (mode === "")
            return none;
        const list = side => (Array.isArray(status.codecs?.[side]) ? status.codecs[side].map(String) : []);
        return {
            device: String(status.device ?? ""),
            mode: mode,
            codec: String(status.codec ?? ""),
            codecs: {
                calls: list("calls"),
                music: list("music")
            }
        };
    } catch (e) {
        return none;
    }
}

// The codecs a Bluetooth headset may run, as people know them, by the name its profile gives it.
const CODEC_NAMES = {
    sbc: "SBC",
    sbc_xq: "SBC-XQ",
    aac: "AAC",
    aac_eld: "AAC-ELD",
    ldac: "LDAC",
    aptx: "aptX",
    aptx_hd: "aptX HD",
    aptx_ll: "aptX LL",
    aptx_ll_duplex: "aptX LL",
    faststream: "FastStream",
    faststream_duplex: "FastStream",
    opus_05: "Opus",
    opus_05_duplex: "Opus",
    lc3: "LC3",
    lc3_swb: "LC3-SWB",
    msbc: "mSBC",
    cvsd: "CVSD"
};

// What each common codec is good for, under its name in the open Codec list; the others have none.
const CODEC_WORDS = {
    ldac: "The best sound; drops out sooner far from the PC",
    aac: "Very good sound, steady",
    sbc: "Plain sound; every headset has it",
    msbc: "Clearer voice on calls",
    cvsd: "Basic voice; every headset has it"
};

function codecName(codec) {
    return CODEC_NAMES[codec] ?? String(codec ?? "").toUpperCase();
}

function codecWords(codec) {
    return CODEC_WORDS[codec] ?? "";
}

// How a device connects, as `dot-audio devices` names it, and its symbol.
const KIND_ICONS = {
    bluetooth: "bluetooth",
    usb: "usb",
    jack: "headphones",
    hdmi: "device_tv",
    builtin: "device_laptop"
};

function kindIcon(kind, isSink) {
    return KIND_ICONS[kind] ?? (isSink ? "speaker" : "mic");
}

// The link as a device's tooltip names it.
function linkWords(kind) {
    return ({
            bluetooth: "Bluetooth",
            usb: "USB",
            jack: "Headphone jack",
            hdmi: "HDMI",
            builtin: "Built-in"
        })[kind] ?? "";
}

// Whether `text` is an answer at all: a JSON object, which a failed run never prints.
function readable(text) {
    try {
        const value = JSON.parse(text);
        return value !== null && typeof value === "object";
    } catch (e) {
        return false;
    }
}

// `dot-audio devices --json`: every output and input, and the defaults to pick from. Output that
// isn't the JSON lists nothing.
function devicesStatus(text) {
    const none = {
        outputs: [],
        inputs: [],
        defaults: []
    };
    try {
        const status = JSON.parse(text);
        return {
            outputs: Array.isArray(status?.outputs) ? status.outputs : [],
            inputs: Array.isArray(status?.inputs) ? status.inputs : [],
            // The built-in speakers and mic, one default, are the built-in set.
            defaults: Array.isArray(status?.defaults) ? status.defaults.map(d => d.set === true ? Object.assign({}, d, {
                    name: qsTr("Built-in")
                }) : d) : []
        };
    } catch (e) {
        return none;
    }
}

// The default chosen: the one the state names while it is there, else the one whose output is
// PipeWire's default output, else the first. An output playing on its own device says nothing of
// the Default, so then it is the machine's own set, else a default whose output is not that device.
function chosen(state, defaults, sinkNode) {
    const saved = defaults.find(d => d.key === state.default);
    if (saved)
        return saved;
    if (state.output && state.output === sinkNode)
        return defaults.find(d => d.set) ?? defaults.find(d => d.output?.node !== sinkNode) ?? defaults[0] ?? null;
    return defaults.find(d => d.output?.node === sinkNode) ?? defaults[0] ?? null;
}

// The headset switches waiting while `running` runs, once `next` is asked for, each
// `{ kind, command }`: a mode takes the place of all that waits, as a codec of the mode it leaves
// is gone, and is dropped when it is the one running; a codec takes the place of a codec waiting,
// after the mode it waits for.
function waiting(queue, next, running) {
    if (next.kind === "mode")
        return next.command.join(" ") === (running ?? []).join(" ") ? [] : [next];
    return [...queue.filter(w => w.kind === "mode"), next];
}

// The state after `choice` is picked as the default: both sides follow it. A default with no mic
// keeps the mic that is in use, `sourceNode`, as the input's own, so the panel never says no mic
// is heard while an app hears one.
function pickedDefault(choice, sourceNode) {
    return {
        default: choice?.key ?? "",
        output: "",
        input: choice && !choice.input && sourceNode ? sourceNode : ""
    };
}

// The state once PipeWire's default output is `sinkNode`, whoever set it: nothing changes while it
// is the one the state expects; a default's own output makes that default the chosen one, and any
// other is the output's own device. While the output's own device is away, its node not among the
// outputs there are, `liveSinks` (a screen asleep), PipeWire's fallback to the Default's own output
// changes nothing either, so the device is the output's own again as it comes back. The Default is
// the saved one, else the machine's own set, and not `chosen`, which with the saved one away is
// whatever plays. A device that stays with its port unplugged is not away.
function followSink(state, defaults, sinkNode, liveSinks) {
    const choice = chosen(state, defaults, sinkNode);
    const expected = state.output || choice?.output?.node || "";
    if (!sinkNode || sinkNode === expected)
        return state;
    const base = defaults.find(d => d.key === state.default) ?? defaults.find(d => d.set);
    if (state.output && liveSinks && !liveSinks.includes(state.output) && sinkNode === base?.output?.node)
        return state;
    const named = defaults.find(d => d.output?.node === sinkNode);
    if (named)
        return Object.assign({}, state, {
            default: named.key,
            output: ""
        });
    return Object.assign({}, state, {
        default: choice?.key ?? "",
        output: sinkNode
    });
}

// The state once PipeWire's default input is `sourceNode`: the default's own mic follows it, any
// other is the input's own device.
function followSource(state, defaults, sinkNode, sourceNode) {
    const choice = chosen(state, defaults, sinkNode);
    const own = choice?.input?.node ?? "";
    if (!sourceNode || sourceNode === (state.input || own))
        return state;
    return Object.assign({}, state, {
        input: sourceNode === own ? "" : sourceNode
    });
}
