import QtQuick
import KubaOS.Components as K
import "shell" as S

// The parts only `KubaOS.Components` has, each in its states, under the components page: the
// shell's own and the ones `kubaos-ui` hasn't got yet. Kuba
// reviews them here as he does the rest. They have no iced twin to be held to, so `main.qml`
// lays this page out under the components page but reports it in a frame of its own, which the
// mockups' check holds the mockups to. A part `kubaos-ui` gains moves from here to a section of the components page, on both
// sides.
K.Page {
    id: root

    K.Stack {
        gap: K.Tokens.space.s40

        K.Header {
            accent: "見本"
            title: "Shell only"
            subtitle: "Parts only the shell's library has, in their states. The mockups are held to them; the parity check leaves them out."
        }

        K.Stack {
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
        }
    }
}
