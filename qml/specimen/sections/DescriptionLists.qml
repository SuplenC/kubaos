import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Description lists" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/description_lists.rs` draws with `kubaos-ui`, box for box.
// The `DescriptionList` mockup page's samples, with its words.
K.Section {
    id: section

    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The inside of the mockups' window, down to a whole device pixel.
    readonly property real roomy: Math.floor(1070.4 * section.dpr) / section.dpr
    // All the room the mockups' stage has across.
    readonly property real wide: 2 * K.Tokens.size.column + K.Tokens.space.s32
    readonly property string disk: "Samsung SSD 990 PRO, 2 TB"
    readonly property string longValue: "Everything on the disk is erased, then KubaOS takes all of it and encrypts it with your passphrase and your YubiKey"
    readonly property string longLabel: "Where everything goes"
    readonly property string longDetail: "/dev/disk/by-id/nvme-Samsung_SSD_990_PRO_2TB_S73WNJ0W123456X-part2"
    readonly property string longModel: "Lenovo ThinkPad X1 Carbon Gen 12 Aura Edition (21KC00BWPB) with Intel vPro"
    readonly property var account: section.fact("Account", "Kuba", "kuba@hoshi.local")
    readonly property var encryption: section.fact("Encryption", "On, with a passphrase and your YubiKey")
    readonly property var diskFact: section.fact("Disk", section.disk, "/dev/nvme0n1")
    readonly property var version: section.fact("Version", "KubaOS 0.4", "0.4.0+20261101.5cb2a85")
    // What Last chance says the install will do.
    readonly property var install: [section.diskFact, section.encryption, section.account, section.version]
    readonly property var kernel: section.acting("Kernel", "6.17.0-5-generic", copyKernel)
    readonly property var desktop: section.acting("Desktop", "Hyprland 0.52.1", copyDesktop)
    readonly property var kubaos: section.acting("KubaOS", "Shinjuku 0.4.0", copyKubaos, "on Ubuntu 26.04 · 42c4611")
    readonly property var session: section.acting("Session", "Wayland", copySession)
    // The system's facts, each with a button that copies it.
    readonly property var system: [section.kernel, section.desktop, section.kubaos, section.session]
    readonly property var samples: {
        const lists = [section.install, [section.encryption], [section.diskFact, section.version], section.system];
        lists.push([Object.assign({}, section.kernel, {
                    action: litKernel
                }), section.desktop, section.kubaos, section.session]);
        lists.push([section.kernel, section.desktop, Object.assign({}, section.kubaos, {
                    action: litKubaos
                }), section.session]);
        lists.push([section.kernel, section.desktop, section.fact("Serial number", "Hidden")]);
        const lit = [litKernel, litDesktop, litKubaos, litSession];
        lists.push(section.system.map((fact, at) => Object.assign({}, fact, {
                    action: lit[at]
                })));
        for (const value of ["On", section.longValue, Samples.translated(section.longValue)])
            lists.push([section.fact("Encryption", value), section.account]);
        for (const label of ["Disk", section.longLabel, Samples.translated(section.longLabel)])
            lists.push([section.fact(label, section.disk), section.account]);
        for (const detail of ["/dev/sda", section.longDetail, Samples.translated(section.longDetail)])
            lists.push([section.fact("Disk", section.disk, detail)]);
        for (const model of ["Lenovo ThinkPad", section.longModel, Samples.translated(section.longModel)])
            lists.push([section.acting("Maker and model", model, litMaker), section.kernel]);
        const drawn = lists.map(facts => ({
                    facts: facts
                }));
        for (const across of [K.Tokens.size.panel / 2, section.roomy, section.wide])
            drawn.push({
                facts: section.install,
                across: across
            });
        return drawn;
    }

    function fact(label: string, value: string, sub = ""): var {
        return {
            label: label,
            value: value,
            sub: sub
        };
    }

    function acting(label: string, value: string, action: Component, sub = ""): var {
        return {
            label: label,
            value: value,
            sub: sub,
            action: action
        };
    }

    title: "Description lists"
    description: "Facts beside their labels, a quarter of the width, on one baseline; a path or an email gets a mono line of its own. With an action at a line's end, shown while its line has the pointer or the keyboard; words long and translated; and narrow."

    component Copy: K.IconButton {
        icon: "content_paste"
        kind: "Text"
        size: "Sm"
    }

    Component {
        id: copyKernel

        Copy {
            label: "Copy kernel"
        }
    }

    Component {
        id: litKernel

        Copy {
            label: "Copy kernel"
            focused: true
        }
    }

    Component {
        id: litDesktop

        Copy {
            label: "Copy desktop"
            focused: true
        }
    }

    Component {
        id: copyDesktop

        Copy {
            label: "Copy desktop"
        }
    }

    Component {
        id: copyKubaos

        Copy {
            label: "Copy kubaos"
        }
    }

    Component {
        id: litKubaos

        Copy {
            label: "Copy kubaos"
            focused: true
        }
    }

    Component {
        id: litSession

        Copy {
            label: "Copy session"
            focused: true
        }
    }

    Component {
        id: copySession

        Copy {
            label: "Copy session"
        }
    }

    Component {
        id: litMaker

        Copy {
            label: "Copy maker and model"
            focused: true
        }
    }

    K.Flow {
        gap: K.Tokens.space.s40

        Repeater {
            model: section.samples

            Room {
                id: room

                required property var modelData

                across: modelData.across ?? K.Tokens.size.column - 2 * K.Tokens.space.s16

                K.DescriptionList {
                    facts: room.modelData.facts
                }
            }
        }
    }
}
