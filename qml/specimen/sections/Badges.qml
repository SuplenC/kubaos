import QtQuick
import KubaOS.Components as K

// The components page's "Badges" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/badges.rs` draws with `kubaos-ui`, box for box.
K.Section {
    title: "Badges"
    description: "What is new about something: a count, or a dot with no number to give, in the error colour, or in the accent for something unread. In another fixed meaning, only a dot. Then a symbol with one on its corner, at every size."

    K.Stack {
        gap: K.Tokens.space.s16

        K.Row {
            gap: K.Tokens.space.s24
            align: "centre"

            Repeater {
                model: [3, 42, 99, 128, 0]

                K.Badge {
                    required property int modelData

                    count: modelData
                }
            }

            K.Badge {
                count: 3
                accent: true
            }

            K.Badge {
                accent: true
            }

            Repeater {
                model: ["success", "warning", "sharing", "microphone", "recording"]

                K.Badge {
                    required property string modelData

                    meaning: modelData
                }
            }
        }

        K.Row {
            gap: K.Tokens.space.s16
            align: "centre"

            K.BadgedIcon {
                name: "system_update_alt"
                badged: true
                count: 3
            }

            K.BadgedIcon {
                name: "system_update_alt"
                badged: true
            }

            K.BadgedIcon {
                name: "vpn_lock"
                badged: true
            }

            K.BadgedIcon {
                name: "notifications"
                badged: true
                accent: true
            }

            K.BadgedIcon {
                name: "mic"
                badged: true
                meaning: "microphone"
            }
        }

        Repeater {
            model: [K.Tokens.icon.s16, K.Tokens.icon.s20, K.Tokens.icon.s24]

            K.Row {
                id: counts

                required property int modelData

                gap: K.Tokens.space.s16
                align: "centre"

                // No badge, then a dot, then counts.
                Repeater {
                    model: [-1, 0, 1, 3, 42, 99, 128]

                    K.BadgedIcon {
                        required property int modelData

                        name: "notifications"
                        size: counts.modelData
                        badged: modelData >= 0
                        count: Math.max(modelData, 0)
                    }
                }
            }
        }
    }
}
