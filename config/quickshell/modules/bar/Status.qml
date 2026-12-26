import QtQuick
import KubaOS.Components as K
import qs.services

// System indicators: the power mode, the network, Bluetooth, the output's volume (so its mute
// shows on the bar until a mute pill of its own does) and the battery. Click opens the control
// center, scroll changes the volume. On a narrow bar it sheds them one at a time (`shed`): the
// battery's share, the power mode, the volume, the network, then Bluetooth, and the battery's
// symbol stays. With no battery the network's stays in its place.
BarItem {
    id: root

    // How far it has shed, 0 for nothing to 5 for its last symbol alone.
    property int shed: 0
    readonly property string share: `${Math.round(Battery.percentage * 100)}%`

    // How many symbols it shows and whether the battery's share follows them, so far shed.
    function shownAt(shed: int): var {
        const network = shed < 4 || !Battery.available;
        const symbols = [shed < 2, network, shed < 5 && Bt.available, shed < 3, Battery.available];
        return {
            symbols: symbols.filter(Boolean).length,
            share: shed < 1 && Battery.available
        };
    }

    // Its width at rest so far shed, and whether it is one symbol alone then.
    function extent(shed: int): var {
        const at = root.shownAt(shed);
        const lone = at.symbols === 1 && !at.share;
        const words = at.share ? K.Tokens.space.s4 + K.Look.snapUp(K.Advances.of(K.Tokens.type.mono, false, root.share), root.dpr) : 0;
        const symbols = at.symbols * K.Tokens.icon.s16 + (at.symbols - 1) * K.Tokens.space.s8;
        const width = symbols + words + (lone ? 2 * K.Tokens.space.s4 : 0);
        return {
            width,
            lone
        };
    }

    opens: true
    lone: root.extent(root.shed).lone
    tooltip: [Net.wired ? "Wired" : Net.active?.name ?? (Net.wifiEnabled ? "Wi-Fi not connected" : "Wi-Fi off"), `Volume ${Audio.muted ? "muted" : Math.round(Audio.volume * 100) + "%"}`, Battery.available ? `Battery ${root.share}` : ""].filter(Boolean).join("  ·  ")
    onClicked: Panels.toggle("controlcenter")
    onScrolled: steps => Audio.setVolume(Audio.volume + steps * 0.05)

    component StatusIcon: K.Icon {
        size: K.Tokens.icon.s16
        color: K.Tokens.color.on_surface_variant
    }

    K.PillRoom {
        shown: root.shed < 2

        StatusIcon {
            name: Power.icon
        }
    }

    K.PillRoom {
        shown: root.shed < 4 || !Battery.available

        StatusIcon {
            name: Net.icon
        }
    }

    K.PillRoom {
        shown: root.shed < 5 && Bt.available

        StatusIcon {
            name: Bt.icon
        }
    }

    K.PillRoom {
        shown: root.shed < 3

        StatusIcon {
            name: Audio.icon
        }
    }

    K.PillRoom {
        shown: Battery.available

        StatusIcon {
            name: Battery.icon
            color: Battery.low ? K.Tokens.color.error : Battery.charging ? K.Tokens.color.primary : K.Tokens.color.on_surface_variant
        }

        K.PillWords {
            visible: root.shed < 1
            text: root.share
            style: K.Tokens.type.mono
            color: K.Tokens.color.on_surface
        }
    }
}
