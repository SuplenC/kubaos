import QtQuick
import KubaOS.Components as K
import qs.services

// The system monitor on a narrow bar: CPU, RAM and the temperature as rings in one circle, its hint
// naming each with its number. Click opens the monitor's panel.
BarItem {
    id: root

    readonly property list<string> names: ["cpu", "ram", "temp"]

    wanted: Sysmon.available && !!Sysmon.settings.pill
    opens: true
    lone: true
    padding: 0
    tooltip: {
        const sample = Sysmon.sample;
        const parts = [["CPU", sample?.cpu?.usage, "%"], ["RAM", sample?.memory?.percent, "%"], ["Temperature", sample?.cpu?.temp, " °C"]];
        return parts.filter(([, value]) => value !== null && value !== undefined).map(([name, value, unit]) => `${name} ${Math.round(value)}${unit}`).join("  ·  ");
    }
    onClicked: Sysmon.toggle()

    K.LoadRings {
        loads: root.names.map(name => Sysmon.metric(name)).filter(Boolean).map(metric => ({
                    share: metric.fill,
                    level: metric.level
                }))
    }
}
