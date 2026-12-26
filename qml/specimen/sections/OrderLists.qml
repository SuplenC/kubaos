import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Order lists" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/order_lists.rs` draws with `kubaos-ui`, box for
// box. The OrderList mockup page's samples, with its words, in the rooms it draws them in.
K.Section {
    id: section

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real roomy: Math.floor(1070.4 * section.dpr) / section.dpr
    readonly property var engines: [["DuckDuckGo", true], ["Google", true], ["Wikipedia", false]]
    readonly property string longName: "Search the whole of the company wiki and its attachments"

    title: "Order lists"
    description: "Things in an order that matters, each offered or not: the web search's engines, a row lifted mid-drag, the first lifted, disabled, Google moved up, a name short, long and translated, two and five, and in a window."

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            // Each sample's things, the one lifted, whether it is disabled, and its room.
            model: [[section.engines, -1, false], [section.engines, 1, false], [section.engines, 0, false], [section.engines, -1, true], [[["Google", true], ["DuckDuckGo", true], ["Wikipedia", false]], -1, false]].concat(["Kagi", section.longName, Samples.translated(section.longName)].map(name => [[[name, true]].concat(section.engines), -1, false]), [[section.engines.slice(0, 2), -1, false], [section.engines.concat([["Kagi", false], ["Brave", true]]), -1, false], [section.engines, -1, false, section.roomy]])

            Room {
                id: room

                required property var modelData

                across: room.modelData[3] ?? K.Tokens.size.dialog

                K.OrderList {
                    items: room.modelData[0].map(([name, on]) => ({
                                name: name,
                                on: on
                            }))
                    lifted: room.modelData[1]
                    disabled: room.modelData[2]
                }
            }
        }
    }
}
