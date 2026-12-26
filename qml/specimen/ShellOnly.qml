import QtQuick
import KubaOS.Components as K
import "shell" as S

// The parts only `KubaOS.Components` has, each in its states, beside the components page: the
// shell's own and the ones `kubaos-ui` hasn't got yet. Kuba reviews them here as he does the
// rest. They have no iced twin to be held to, so `main.qml` reports this page in frames of its
// own, which the mockups' check holds the mockups to, laid out a part at a time as the components
// page is: the header alone, then each section alone, then, in the frames only, the header with
// the last two sections under it. A part `kubaos-ui` gains moves from here to a section of the
// components page, on both sides.
K.Page {
    id: root

    // Whether the page's header is shown.
    property bool head: true
    // The first section shown: the one a part laid out alone shows, which its title names.
    readonly property Item firstSection: sections.children[0] ?? null

    K.Stack {
        gap: K.Tokens.space.s40

        K.Header {
            visible: root.head
            accent: "見本"
            title: "Shell only"
            subtitle: "Parts only the shell's library has, in their states. The mockups are held to them; the parity check leaves them out."
        }

        K.Stack {
            id: sections

            visible: sections.children.length > 0
            gap: K.Tokens.space.s48

            S.BarItems {
            }

            S.ClockPills {
            }

            S.BarWorkspaces {
            }

            S.DayStrips {
            }

            S.WeatherSkies {
            }

            S.ClockCards {
            }

            S.TimeKeeping {
            }

            S.DepthPictures {
            }

            S.Locks {
            }

            S.PowerMenus {
            }

            S.CastLights {
            }

            S.NotificationCards {
            }

            S.NotificationGroups {
            }

            S.NotificationPopups {
            }

            S.PanelPages {
            }

            S.Osds {
            }

            S.ListDetails {
            }

            S.NotificationSurfaces {
            }

            S.ControlCenters {
            }

            S.SysmonSurfaces {
            }

            S.CountersSurfaces {
            }

            S.CountersParts {
            }

            S.AudioPanels {
            }

            S.BarAudio {
            }
        }
    }
}
