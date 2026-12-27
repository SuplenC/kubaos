.pragma library

// What `services/Session.qml` reads about the machine's start.

// The seconds the last start took, as `systemd-analyze` adds them: the firmware's and the loader's
// time before the kernel, and the kernel's to the desktop, from busctl's JSON answer for the
// manager's `FirmwareTimestampMonotonic` and `FinishTimestampMonotonic` (`{"type":"t","data":µs}`
// a line each), or -1 when the answer can't be read or the start hasn't finished.
function startSeconds(text) {
    const values = [];
    for (const line of String(text).split("\n")) {
        if (line.trim() === "")
            continue;
        try {
            values.push(Number(JSON.parse(line).data));
        } catch (e) {
            return -1;
        }
    }
    if (values.length !== 2 || !values.every(each => Number.isFinite(each)) || values[1] <= 0)
        return -1;
    return (values[0] + values[1]) / 1e6;
}

// Whether a disk in `text`, /etc/crypttab, waits for a person as the machine starts: an entry with
// no key file (`none`, `-` or nothing) that no TPM unlocks.
function asksAtStart(text) {
    return String(text).split("\n").some(line => {
        const fields = line.trim().split(/\s+/);
        if (fields[0] === "" || fields[0].startsWith("#") || fields.length < 2)
            return false;
        const key = fields[2] ?? "none";
        const options = fields[3] ?? "";
        return (key === "none" || key === "-") && !options.split(",").some(option => option.startsWith("tpm2-device"));
    });
}
