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
    readonly property var titles: ["Erase", "Erase the whole disk and install KubaOS on it"]
    readonly property var lines: ["Everything on it goes.", "Wipes all three partitions, Windows and its recovery partition included."]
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
    readonly property var modes: [section.merged(section.erase, {
            checked: true
        }), section.alongside]
    readonly property var suites: [section.merged(section.shell, {
            picks: "many",
            checked: true
        }), section.merged(section.desktop, {
            picks: "many"
        }), section.merged(section.media, {
            picks: "many",
            checked: true
        }), section.merged(section.games, {
            picks: "many"
        })]
    // What the developer tools bring, at an lg card's foot.
    readonly property var foot: [{
            glyph: "code",
            label: "Rust, Go and Python"
        }, {
            glyph: "terminal",
            label: "Git and its tools"
        }]
    readonly property var lg: section.merged(section.shell, {
        size: "Lg",
        picks: "many",
        checked: true
    })
    // The states table's rows: one of a set and any of it, each not picked and picked.
    readonly property var rows: [section.alongside, section.merged(section.erase, {
            checked: true
        }), section.merged(section.desktop, {
            picks: "many"
        }), section.merged(section.shell, {
            picks: "many",
            checked: true
        })]

    // `spec` with `more` over it.
    function merged(spec: var, more: var): var {
        return Object.assign({}, spec, more);
    }

    // `spec` in a state of the page's states table.
    function inState(spec: var, state: string): var {
        return section.merged(spec, {
            focused: state === "lit" || state === "signs-off",
            preview: state === "pressed" ? "pressed" : "",
            disabled: state === "disabled",
            signs: state === "signs-off" ? 0 : K.Look.signs
        });
    }

    // A set of `picks` with `count` cards, the first picked.
    function set(picks: string, count: int): var {
        return [section.erase, section.alongside, section.shell, section.desktop, section.media, section.games].slice(0, count).map((spec, index) => section.merged(spec, {
                    picks: picks,
                    checked: index === 0
                }));
    }

    title: "Choice cards"
    description: "Cards picked from a set: one of it, as radios, and any of it, as checkboxes; a title alone and no symbol; md and lg, lg without its mark and lg disabled with its foot; each resting, lit, pressed and disabled, and with the signs off; a title and a line short, long and translated; sets of two, three and six; and a set in a window."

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
        foot: spec.foot ?? []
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

    // Cards as a set of two across, a column wide unless it says otherwise.
    component Set: Room {
        id: group

        property var cards: []

        across: section.column

        K.ChoiceGroup {
            Repeater {
                model: group.cards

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
                }, section.shell, section.lg, section.merged(section.lg, {
                    mark: false
                }), section.merged(section.shell, {
                    size: "Lg",
                    picks: "many",
                    foot: section.foot,
                    disabled: true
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
            model: [section.titles[0], section.titles[1], Samples.translated(section.titles[1])].map(words => section.merged(section.erase, {
                        title: words,
                        checked: true
                    }))

            One {
            }
        }

        Repeater {
            model: [section.lines[0], section.lines[1], Samples.translated(section.lines[1])].map(words => section.merged(section.erase, {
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
            across: section.roomy
            cards: [section.merged(section.erase, {
                    title: section.titles[0],
                    checked: true
                }), section.alongside]
        }
    }
}
