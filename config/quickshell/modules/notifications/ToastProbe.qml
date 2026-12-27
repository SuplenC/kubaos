import QtQuick

// Logs where the popups and the open panels are, as `toast probe: ...`
// lines in Quickshell's log, each time that changes (polled every frame or
// so, to catch a glide). Frame.qml loads it only when Quickshell runs with
// KUBAOS_TOAST_PROBE=1; `c_notifications` (test/lib/e2e.sh) reads the lines.
//
//   toast probe: panel=X,Y,W,H ... stack=NAME,CARDS,X,Y,W,H ... motion=MOTION
//
// A panel is listed while any of it is on screen; CARDS counts the
// notifications a stack shows now, each of a popup's (0 while it waits).
// MOTION is `gliding` while a listed panel opens, closes or settles
// (`K.Sheet.moving`) or a stack glides beside a card or back (its `moving`),
// and `settled` once they all stand still.
Timer {
    id: probe

    required property var panels
    // The stacks by name: `popups`.
    required property var stacks
    property string last: ""

    function rect(d: Item): string {
        return [d.x, d.y, d.width, d.height].map(Math.round).join(",");
    }

    interval: 16
    repeat: true
    running: true
    onTriggered: {
        const parts = probe.panels.filter(d => d.active).map(d => `panel=${rect(d)}`);
        let moving = probe.panels.some(d => d.active && d.moving);
        for (const name in probe.stacks) {
            const stack = probe.stacks[name];
            parts.push(`stack=${name},${stack.drawn},${rect(stack)}`);
            moving = moving || stack.moving;
        }
        parts.push(`motion=${moving ? "gliding" : "settled"}`);
        const line = parts.join(" ");
        if (line === probe.last)
            return;
        probe.last = line;
        console.info(`toast probe: ${line}`);
    }
}
