pragma ComponentBehavior: Bound

import QtQuick
import KubaOS.Components as K

// One to eight cities' cards: up to four in the first row and the rest in a second, `space.s8`
// apart, each row's cards sharing its width equally, so a short last row stretches its cards. With
// none it is nothing.
Item {
    id: root

    // The cities, each a `CityCard`'s properties: `[{ city, time, temperature, offset, hour,
    // weather, readings, seed }]`.
    property var cities: []
    // Whether the cards take a press, `opened()`.
    property bool pressable: true

    // Pressed: the city at `index`.
    signal opened(int index)

    readonly property int aRow: 4
    readonly property int most: 8
    readonly property bool fillWidth: true
    readonly property var probe: ({
            role: "component",
            name: "CityRow",
            variant: String(cards.count),
            fixed: {
                width: false,
                height: false
            }
        })
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property int count: Math.min(root.cities.length, root.most)
    readonly property int rows: Math.ceil(root.count / root.aRow)

    implicitHeight: Math.max(0, root.rows * (Tokens.size.city_card + Tokens.space.s8) - Tokens.space.s8)
    visible: root.count > 0

    // The card of the city at `index`, for `WeatherCarry`.
    function cardAt(index: int): CityCard {
        return cards.itemAt(index) as CityCard;
    }

    // Where the card at `index` starts in its row and how wide it is, in whole device pixels: the
    // ones left over go one each to the first (`kubaos-ui`'s `grid::shares`).
    function shareOf(index: int): var {
        const row = Math.floor(index / root.aRow);
        const count = Math.min(root.aRow, root.count - row * root.aRow);
        const at = index % root.aRow;
        const gap = Math.round(Tokens.space.s8 * root.dpr);
        const room = Math.max(0, Math.floor(root.width * root.dpr + 1e-3) - gap * (count - 1));
        const each = Math.floor(room / count);
        const spare = room - each * count;
        const wide = at < spare ? each + 1 : each;
        return {
            x: ((each + gap) * at + Math.min(at, spare)) / root.dpr,
            width: wide / root.dpr
        };
    }

    Repeater {
        id: cards

        // The count, so a city's new reading changes its card and doesn't make another.
        model: root.count

        K.CityCard {
            id: card

            required property int index
            readonly property var told: root.cities[card.index] ?? ({})
            readonly property var share: root.shareOf(card.index)

            x: card.share.x
            y: Math.floor(card.index / root.aRow) * (Tokens.size.city_card + Tokens.space.s8)
            width: card.share.width
            height: implicitHeight
            pressable: root.pressable
            city: card.told.city ?? ""
            time: card.told.time ?? ""
            temperature: card.told.temperature ?? ""
            offset: card.told.offset ?? ""
            hour: card.told.hour ?? 0
            weather: card.told.weather ?? "clear"
            readings: card.told.readings ?? ({})
            seed: card.told.seed ?? 0
            onActivated: root.opened(card.index)
        }
    }
}
