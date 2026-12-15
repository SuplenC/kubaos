// The control center's stand-in data, the mockup's (`design/mockups/src/pages/shell/
// control-center-parts.ts`): the networks, the devices, the forms, the layouts and the outputs, as
// the rows `RadioTab.qml` takes and the props of the rest.
.pragma library

var date = "Tuesday, 27 October · 64% 3h 12m left";

// A row as `RadioTab.qml` takes it, from the few fields a mockup row names.
function row(spec) {
    return {
        key: spec.key ?? spec.title,
        kind: spec.kind ?? "row",
        title: spec.title ?? "",
        subtitle: spec.subtitle ?? "",
        subtitleIcon: spec.subtitleIcon ?? "",
        icon: spec.icon ?? "",
        accent: spec.accent ?? false,
        checked: spec.checked ?? false,
        forgettable: spec.forgettable ?? false,
        failed: spec.failed ?? false,
        folded: false
    };
}

function label(words) {
    return row({ key: `label:${words}`, kind: "label", title: words });
}

function note(words, failed) {
    return row({ key: `note:${words}`, kind: "note", title: words, failed: failed ?? false });
}

function skeletons(count) {
    return Array.from({ length: count }, (_, n) => row({ key: `skeleton:${n}`, kind: "skeleton" }));
}

var wifiKnown = [
    { title: "Shinjuku-5G", subtitle: "Connected · 5 GHz", subtitleIcon: "lock", icon: "signal_wifi_4_bar", accent: true, checked: true },
    { title: "Golden Gai", subtitle: "Saved", subtitleIcon: "lock", icon: "network_wifi_3_bar", forgettable: true }
];

var wifiNearby = [
    { title: "7SPOT", subtitle: "Open", icon: "network_wifi_2_bar" },
    { title: "Omoide Yokocho", subtitle: "Secured", subtitleIcon: "lock", icon: "network_wifi_2_bar" },
    { title: "Kabukicho Free Wi-Fi", subtitle: "Open", icon: "network_wifi_1_bar" }
];

// The Wi-Fi tab's rows: Known, then Nearby, or a scan's skeletons, or a note.
function wifiRows(state, nearby, known) {
    const near = nearby ?? wifiNearby;
    const shownKnown = state === "scanning" ? [] : (known ?? wifiKnown);
    const out = [];
    if (shownKnown.length > 0)
        out.push(label("Known"), ...shownKnown.map(row));
    out.push(label("Nearby"));
    if (state === "scanning")
        out.push(...skeletons(3));
    else if (state === "none" || near.length === 0)
        out.push(note(shownKnown.length === 0 ? "No networks in range" : "No other networks in range"));
    else
        out.push(...near.map(row));
    return out;
}

// Twelve networks in range, the mockup's "Many".
function many() {
    return Array.from({ length: 12 }, (_, n) => Object.assign({}, wifiNearby[n % 3], {
        title: `${wifiNearby[n % 3].title} ${n + 1}`
    }));
}

// The nearby networks with the first one's name `words`.
function nearbyNamed(words) {
    return [Object.assign({}, wifiNearby[0], { title: words }), ...wifiNearby.slice(1)];
}

var btKnown = [
    { title: "MX Master 3S", subtitle: "Connected · 45%", subtitleIcon: "battery_1_bar", icon: "mouse", accent: true, checked: true },
    { title: "WH-1000XM4", subtitle: "Connected · 80%", subtitleIcon: "battery_3_bar", icon: "headphones", accent: true, checked: true },
    { title: "Keychron K3", subtitle: "Not connected", icon: "keyboard", forgettable: true },
    { title: "Pixel 9", subtitle: "Not connected", icon: "smartphone", forgettable: true }
];

var btNearby = [
    { title: "JBL Flip 6", subtitle: "Very close", icon: "speaker" },
    { title: "MX Keys Mini", subtitle: "Nearby", icon: "keyboard" },
    { title: "Galaxy Watch", subtitle: "Far", icon: "bluetooth" }
];

var btUnnamed = ["4C:2F:9A:01:BE:77", "D8:3A:DD:5E:10:C2", "F1:07:63:A4:29:8B"].map(address => ({
            title: address,
            subtitle: "Not paired",
            icon: "bluetooth"
        }));

// The Bluetooth tab's rows: Known, Nearby, then the line over the drawer of unnamed devices,
// `unnamed` "closed", "open" or "none".
function btRows(state, unnamed, nearby) {
    const near = nearby ?? btNearby;
    const out = [label("Known"), ...btKnown.map(row), label("Nearby")];
    if (state === "scanning")
        out.push(...skeletons(2));
    else if (state === "failed")
        out.push(note("Discovery failed: the adapter is busy", true));
    else if (state === "none" || near.length === 0)
        out.push(note("Nothing in pairing mode nearby"));
    else
        out.push(...near.map(row));
    const drawer = unnamed ?? "closed";
    if (drawer !== "none") {
        out.push(row({ key: "disclosure:unnamed", kind: "disclosure", title: `${btUnnamed.length} unnamed devices` }));
        if (drawer === "open")
            out.push(...btUnnamed.map(row));
    }
    return out;
}

// The nearby devices with the first one's name `words`, keyed apart from a known device of that name.
function btNamed(words) {
    return [Object.assign({}, btNearby[0], { key: `nearby:${words}`, title: words }), ...btNearby.slice(1)];
}

// The connection forms, as `ConnectForm.qml`'s props.
var wifiForm = { icon: "network_wifi_2_bar", title: "Omoide Yokocho", subtitle: "Secured · WPA2", subtitleIcon: "lock", ask: "field", placeholder: "Password", secret: true, action: "Connect", ready: false };
var openForm = { icon: "network_wifi_2_bar", title: "7SPOT", subtitle: "Open network", action: "Connect" };
var btForm = { icon: "speaker", title: "JBL Flip 6", subtitle: "Not paired · Very close", action: "Pair" };

function wifi(patch) {
    return Object.assign({}, wifiForm, patch ?? {});
}

function bt(patch) {
    return Object.assign({}, btForm, patch ?? {});
}

var layouts = [
    { name: "English (US)", spelling: "us" },
    { name: "German", spelling: "de" }
];

var four = [...layouts, { name: "Polish", spelling: "pl" }, { name: "Japanese", spelling: "jp" }];

var matches = [
    { title: "Polish", subtitle: "pl" },
    { title: "Polish (legacy, with dead keys)", subtitle: "pl(legacy)" },
    { title: "Polish (programmer Dvorak)", subtitle: "pl(dvp)" }
];

var outputs = [
    { title: "Built-in Audio Analog Stereo", subtitle: "Built-in · Default output", icon: "speaker", checked: true },
    { title: "WH-1000XM4", subtitle: "Bluetooth", icon: "bluetooth", checked: false }
];

var powerStops = ["Super Saver", "Power Saver", "Balanced", "Performance", "Max Performance"];
var powerIcons = ["bedtime", "eco", "balance", "bolt", "rocket_launch"];
