import QtQuick
import KubaOS.Components as K

// Logs where the toast stacks and the open panels are, as `toast probe: ...`
// lines in Quickshell's log, each time that changes (polled every frame or
// so, to catch a glide). Frame.qml loads it only when Quickshell runs with
// KUBAOS_TOAST_PROBE=1; `c_notifications` (test/lib/e2e.sh) reads the lines.
//
//   toast probe: panel=X,Y,W,H ... stack=NAME,CARDS,X,Y,W,H ...
//
// A panel is listed while any of it is on screen; CARDS counts the
// notifications a stack shows now, each of a group's (0 while it or its cards
// are faded out).
Timer {
    id: probe

    required property var panels
    // The stacks by name: `corner`, and `below` an open panel.
    required property var stacks
    property string last: ""

    function rect(d: K.Sheet): string {
        return [d.x, d.y, d.width, d.height].map(Math.round).join(",");
    }

    interval: 16
    repeat: true
    running: true
    onTriggered: {
        const parts = probe.panels.filter(d => d.active).map(d => `panel=${rect(d)}`);
        for (const name in probe.stacks)
            parts.push(`stack=${name},${probe.stacks[name].drawn},${rect(probe.stacks[name])}`);
        const line = parts.join(" ");
        if (line === probe.last)
            return;
        probe.last = line;
        console.info(`toast probe: ${line}`);
    }
}
