import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Choice cards" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/choice_cards.rs` draws with `kubaos-ui`, box for
// box. The ChoiceCard mockup page's samples, with its words, in the rooms it draws them in.
K.Section {
    id: section

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    readonly property real roomy: Math.floor(1070.4 * section.dpr) / section.dpr
    // A set's room on a page, a column of text; one card's, half of it less half the gap.
    readonly property real column: K.Tokens.size.column
    readonly property real half: (section.column - K.Tokens.space.s16) / 2
    readonly property var title: ["Erase", "Erase the whole disk and install KubaOS on it"]
    readonly property var line: ["Everything on it goes.", "Wipes all three partitions, Windows and its recovery partition included."]
    readonly property var erase: ({
            glyph: "hard_drive",
            title: "Erase the disk",
            subtitle: "Everything on it goes."
        })
    readonly property var alongside: ({
            glyph: "storage",
            title: "Install alongside",
            subtitle: "Keep Windows, shrink it by 120 GB."
        })
    readonly property var shell: ({
            glyph: "terminal",
            title: "Developer tools",
            subtitle: "Compilers, Git and the language servers."
        })
    readonly property var desktop: ({
            glyph: "desktop_windows",
            title: "Office",
            subtitle: "LibreOffice and a PDF reader."
        })
    readonly property var media: ({
            glyph: "headphones",
            title: "Media",
            subtitle: "Players for music and video."
        })
    readonly property var games: ({
            glyph: "mood",
            title: "Games",
            subtitle: "Steam and its runtime."
        })
    readonly property var modes: [section.with(section.erase, {
            checked: true
        }), section.alongside]
    readonly property var suites: [section.with(section.shell, {
            picks: "many",
            checked: true
        }), section.with(section.desktop, {
            picks: "many"
        }), section.with(section.media, {
            picks: "many",
            checked: true
        }), section.with(section.games, {
            picks: "many"
        })]
    readonly property var lg: section.with(section.shell, {
        size: "Lg",
        picks: "many",
        checked: true
    })
    // The states table's rows: one of a set and any of it, each not picked and picked.
    readonly property var rows: [section.alongside, section.with(section.erase, {
            checked: true
        }), section.with(section.desktop, {
            picks: "many"
        }), section.with(section.shell, {
            picks: "many",
            checked: true
        })]

    // `spec` with `more` over it.
    function with(spec: var, more: var): var {
        return Object.assign({}, spec, more);
    }

    // `spec` in a state of the page's states table.
    function inState(spec: var, state: string): var {
        return section.with(spec, {
            focused: state === "lit" || state === "signs-off",
            preview: state === "pressed" ? "pressed" : "",
            disabled: state === "disabled",
            signs: state === "signs-off" ? 0 : K.Look.signs
        });
    }

    // A set of `picks` with `count` cards, the first picked.
    function set(picks: string, count: int): var {
        return [section.erase, section.alongside, section.shell, section.desktop, section.media, section.games].slice(0, count).map((spec, index) => section.with(spec, {
                    picks: picks,
                    checked: index === 0
                }));
    }

    title: "Choice cards"
    description: "Cards picked from a set: one of it, as radios, and any of it, as checkboxes; a title alone and no symbol; md and lg, lg without its mark; each resting, lit, pressed and disabled, and with the signs off; a title and a line short, long and translated; sets of two, three and six; and a set in a window."

    // A card as `spec` says.
    component Shown: K.ChoiceCard {
        required property var spec

        title: spec.title
        subtitle: spec.subtitle ?? ""
        glyph: spec.glyph ?? ""
        picks: spec.picks ?? "one"
        checked: spec.checked ?? false
        size: spec.size ?? "Md"
        mark: spec.mark ?? true
        enabled: !(spec.disabled ?? false)
        focused: spec.focused ?? false
        preview: spec.preview ?? ""
        signs: spec.signs ?? K.Look.signs
    }

    // A card in a room of its own.
    component One: Room {
        id: one

        required property var modelData

        across: section.half

        Shown {
            spec: one.modelData
        }
    }

    // Cards as a set of two across, in `room`.
    component Set: Room {
        id: set

        property var cards: []
        property real room: section.column

        across: set.room

        K.ChoiceGroup {
            Repeater {
                model: set.cards

                Shown {
                    required property var modelData

                    spec: modelData
                }
            }
        }
    }

    K.Flow {
        gap: K.Tokens.space.s24

        Set {
            cards: section.modes
        }

        Set {
            cards: section.suites
        }

        Repeater {
            model: [{
                    glyph: "dark_mode",
                    title: "Dark",
                    checked: true
                }, {
                    title: section.erase.title,
                    subtitle: section.erase.subtitle
                }, section.shell, section.lg, section.with(section.lg, {
                    mark: false
                })]

            One {
            }
        }

        Repeater {
            // Each state of each row. Qt's JavaScript has no `flatMap`.
            model: ["rest", "lit", "pressed", "disabled", "signs-off"].reduce((all, state) => all.concat(section.rows.map(spec => section.inState(spec, state))), [])

            One {
            }
        }

        Repeater {
            model: [section.title[0], section.title[1], Samples.translated(section.title[1])].map(words => section.with(section.erase, {
                        title: words,
                        checked: true
                    }))

            One {
            }
        }

        Repeater {
            model: [section.line[0], section.line[1], Samples.translated(section.line[1])].map(words => section.with(section.erase, {
                        subtitle: words
                    }))

            One {
            }
        }

        Set {
            cards: section.set("one", 2)
        }

        Set {
            cards: section.set("one", 3)
        }

        Set {
            cards: section.set("many", 6)
        }

        Repeater {
            model: ["rest", "lit"]

            Set {
                required property string modelData

                cards: section.modes.map(spec => section.inState(spec, modelData))
            }
        }

        Set {
            room: section.roomy
            cards: [section.with(section.erase, {
                    title: section.title[0],
                    checked: true
                }), section.alongside]
        }
    }
}
