import QtQuick
import KubaOS.Components as K
import "samples.js" as Samples

// The components page's "Logs" section, drawn with `KubaOS.Components`: the section
// `crates/kubaos-specimen/src/pages/components/logs.rs` draws with `kubaos-ui`, box for box.
// The Log mockup page's samples, with its words.
K.Section {
    id: section

    readonly property string longLine: "==> Copying the system closure into /mnt/nix/store: 4,812 paths, 6.3 GiB, from the install medium's own store"
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : 1
    // The inside of the mockups' window, down to a whole device pixel.
    readonly property real roomy: Math.floor(1070.4 * section.dpr) / section.dpr
    // How tall a log of four lines is.
    readonly property real four: 4 * K.Tokens.type.mono.line + 2 * K.Tokens.space.s12
    // An install going on.
    readonly property var stream: [
        {
            level: "step",
            text: "==> Copying the system"
        },
        {
            level: "info",
            text: "Copying /nix/store/0b6kmd…-glibc-2.40 (31 MiB)"
        },
        {
            level: "info",
            text: "Copying /nix/store/7xq1fd…-systemd-257.3 (94 MiB)"
        },
        {
            level: "debug",
            text: "nix copy --to /mnt --no-check-sigs /run/current-system"
        },
        {
            level: "info",
            text: "Copying /nix/store/ahm2l9…-linux-6.14.2 (142 MiB)"
        },
        {
            level: "warn",
            text: "Slow write: 38 MB/s to /dev/nvme0n1p2"
        },
        {
            level: "info",
            text: "Copying /nix/store/c4p9rw…-hyprland-0.48.1 (22 MiB)"
        },
        {
            level: "step",
            text: "==> Installing the boot loader"
        },
        {
            level: "info",
            text: "Writing GRUB to /boot/efi"
        },
        {
            level: "debug",
            text: "grub-install --target=x86_64-efi --efi-directory=/boot/efi"
        }
    ]
    readonly property var samples: {
        const install = Samples.install;
        const many = [...section.stream, ...section.stream, ...section.stream];
        const step = words => ({
                    level: "step",
                    text: words
                });
        const first = words => ({
                    lines: [step(words), ...install.slice(1)]
                });
        const level = name => ({
                    lines: [...section.stream, ...install].filter(line => line.level === name).slice(0, 1)
                });
        return [
            {
                lines: install,
                tall: true
            },
            {
                lines: install,
                unwrapped: true,
                tall: true
            },
            {
                lines: many,
                tall: true
            },
            {
                lines: many,
                down: 0.4,
                tall: true
            },
            {
                lines: install
            },
            {
                lines: install,
                focused: true
            },
            {
                lines: install,
                focused: true,
                signs: 0
            },
            {
                lines: many,
                thumbLit: true
            }, first("==> Partitioning"), first(section.longLine), first(Samples.translated(section.longLine)),
            {
                lines: []
            },
            {
                lines: install.slice(0, 1)
            }, ...["error", "warn", "step", "info", "debug"].map(level),
            {
                lines: [step("==> Partitioning"), ...install],
                tall: true,
                across: section.roomy
            }];
    }

    title: "Logs"
    description: "The log behind an error or a progress bar: wrapping, one line each, at its newest line and scrolled up; four lines tall at rest, lit, lit with the signs off and with its thumb under the pointer; words long and translated; none, one, and one of each level; and across a page."

    K.Flow {
        gap: K.Tokens.space.s24

        Repeater {
            model: section.samples

            Room {
                id: room

                required property var modelData

                across: modelData.across ?? K.Tokens.size.column

                K.Log {
                    lines: room.modelData.lines
                    unwrapped: room.modelData.unwrapped ?? false
                    down: room.modelData.down ?? -1
                    focused: room.modelData.focused ?? false
                    signs: room.modelData.signs ?? K.Look.signs
                    thumbLit: room.modelData.thumbLit ?? false
                    implicitHeight: room.modelData.tall ? K.Tokens.size.log : section.four
                }
            }
        }
    }
}
