.pragma library

// The Audio panel's logic that needs no PipeWire: its subtitle from the panel's state, balance in
// words, and what each device picker lists and has picked. A device is `dot-audio devices`'
// `{ node, name, kind }`, a default `{ key, name, kind, output, input }`.

// The panel's subtitle, by its state: the first case that holds wins, so the order is the rule.
// The last always holds, so the line is never empty. `heard` is `{ outputs, outputMuted,
// micMuted, recording, playing, device, deviceMic, mode, level, moved, balance, noise }`:
// `deviceMic` whether a mic is heard, the default's or the input's own, `recording` and
// `playing` the first app's name or "", `level` the output's 0 to 1.5,
// `balance` -1 (left) to 1 (right).
const SUBTITLES = [
    {
        holds: h => !h.outputs,
        line: () => qsTr("Nowhere to send the noise")
    },
    {
        holds: h => h.outputMuted && h.micMuted,
        line: () => qsTr("Full monk mode")
    },
    {
        holds: h => h.outputMuted,
        line: () => qsTr("Shh, the speakers are napping")
    },
    {
        holds: h => h.micMuted && h.recording !== "",
        line: h => qsTr("%1 sees lips, hears nothing").arg(h.recording)
    },
    {
        holds: h => h.recording !== "",
        line: h => qsTr("%1 is all ears").arg(h.recording)
    },
    {
        holds: h => h.micMuted,
        line: () => qsTr("Your secrets are safe")
    },
    {
        holds: h => !h.deviceMic,
        line: h => qsTr("%1 can't hear a thing").arg(h.device)
    },
    {
        holds: h => h.mode === "music",
        line: () => qsTr("All ears, no mouth")
    },
    {
        holds: h => h.mode === "calls",
        line: () => qsTr("Ring ring, ready to talk")
    },
    {
        holds: h => h.level > 1,
        line: () => qsTr("Neighbours have been notified")
    },
    {
        holds: h => h.level === 0,
        line: () => qsTr("Technically on")
    },
    {
        holds: h => h.moved,
        line: () => qsTr("One ear here, one mouth there")
    },
    {
        holds: h => offCentre(h.balance),
        line: h => h.balance < 0 ? qsTr("Leaning left a little") : qsTr("Leaning right a little")
    },
    {
        holds: h => h.playing !== "",
        line: h => qsTr("%1 has the floor").arg(h.playing)
    },
    {
        holds: h => h.noise,
        line: () => qsTr("The dog is now on mute")
    },
    {
        holds: () => true,
        line: () => qsTr("Loud and clear")
    }
];

function subtitle(heard) {
    return SUBTITLES.find(each => each.holds(heard)).line(heard);
}

// How far off centre `balance` is, in whole percent, as its words say it.
function far(balance) {
    return Math.round(Math.abs(balance) * 100);
}

function offCentre(balance) {
    return far(balance) !== 0;
}

// Balance as its words: the side and how far toward it, or Centre in the middle.
function sideOf(balance) {
    const by = far(balance);
    if (by === 0)
        return qsTr("Centre");
    return balance < 0 ? qsTr("Left %1%").arg(by) : qsTr("Right %1%").arg(by);
}

// The balance knob's value, 0 (left) to 1 (right), and back.
function knobOf(balance) {
    return (Math.max(-1, Math.min(1, balance)) + 1) / 2;
}

function balanceOf(knob) {
    return Math.max(0, Math.min(1, knob)) * 2 - 1;
}

// The device each side plays to or records from: its own over the default's.
function playsTo(chosen, ownOutput, outputs) {
    return outputs.find(d => d.node === ownOutput) ?? chosen?.output ?? null;
}

function recordsFrom(chosen, ownInput, inputs) {
    return inputs.find(d => d.node === ownInput) ?? chosen?.input ?? null;
}

// Whether the mic is a headset's own in Music mode, which has none: Input is then off.
function micInMusic(mode, chosen, ownInput) {
    return mode === "music" && (ownInput === "" || ownInput === (chosen?.input?.node ?? ""));
}

// A side's picker: "Default · <device>" first while the default has a device for the side, then
// every other device of the side. With nothing to follow it lists the side's devices alone, none
// picked, `missing` in their place, and is off with none to pick. `devices` are the side's,
// `following` the default's device for it or null, `own` the side's own node or "". Each entry of
// `picks` is the node a pick sets, "" for the default.
function sidePicker(devices, following, own, missing, iconOf) {
    const others = devices.filter(d => d.node !== following?.node);
    if (!following) {
        return {
            options: others.map(d => d.name),
            icons: others.map(d => iconOf(d.kind)),
            picks: others.map(d => d.node),
            picked: others.findIndex(d => d.node === own),
            placeholder: missing,
            disabled: others.length === 0
        };
    }
    const at = others.findIndex(d => d.node === own);
    return {
        options: [qsTr("Default · %1").arg(following.name), ...others.map(d => d.name)],
        icons: [iconOf(following.kind), ...others.map(d => iconOf(d.kind))],
        picks: ["", ...others.map(d => d.node)],
        picked: at < 0 ? 0 : at + 1,
        placeholder: "",
        disabled: false
    };
}

// An app's picker: "Default" while it follows its side's device, then every device of the side.
// `device` is the node it is moved to, "" while it follows.
function appPicker(devices, following, device, iconOf) {
    const at = devices.findIndex(d => d.node === device);
    return {
        options: [qsTr("Default"), ...devices.map(d => d.name)],
        icons: [iconOf(following?.kind ?? ""), ...devices.map(d => iconOf(d.kind))],
        picks: ["", ...devices.map(d => d.node)],
        picked: at < 0 ? 0 : at + 1
    };
}

// The device an app linked to `linked` is on of its own: none while it is its side's, and none
// while it is no listed device, as a filter in front of the default is.
function appDevice(linked, side, devices) {
    return linked === (side?.node ?? "") || !devices.some(d => d.node === linked) ? "" : linked;
}

// Whether the output, the mic or an app is on a device of its own, off its side's.
function moved(state) {
    const output = state.ownOutput !== "" && state.ownOutput !== (state.chosen?.output?.node ?? "");
    const input = state.ownInput !== "" && state.ownInput !== (state.chosen?.input?.node ?? "");
    const plays = state.playing.some(app => app.device !== "" && app.device !== state.playsTo);
    const records = state.recording.some(app => app.device !== "" && app.device !== state.recordsFrom);
    return output || input || plays || records;
}
