//! The components page's "Logs" section: the Log page's
//! (`design/mockups/src/pages/molecules/log.ts`) samples, with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Logs.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::error::Level;
use kubaos_ui::component::error::Log;
use kubaos_ui::component::error::log;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::COLUMN;
use super::samples::roomy;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Logs",
    lede: Some(
        "The log behind an error or a progress bar: wrapping, one line each, at its newest line and scrolled up; four lines tall at rest, lit, lit with the signs off and with its thumb under the pointer; words long and translated; none, one, and one of each level; and across a page.",
    ),
    view,
};

type Line = (Level, &'static str);

/// A line, long.
pub(super) const LONG: &str =
    "==> Copying the system closure into /mnt/nix/store: 4,812 paths, 6.3 GiB, from the install medium's own store";

/// The install that failed.
pub(super) const INSTALL: [Line; 6] = [
    (Level::Step, "==> Partitioning /dev/nvme0n1"),
    (Level::Info, "Wiping the old partition table"),
    (Level::Debug, "sgdisk --zap-all /dev/nvme0n1"),
    (Level::Warn, "/dev/nvme0n1p2 is mounted at /run/media/kuba/data"),
    (
        Level::Error,
        "Problem opening /dev/nvme0n1 for reading! Error is 16 (Device or resource busy)",
    ),
    (Level::Error, "partition: sgdisk exited 2"),
];

/// An install going on.
const STREAM: [Line; 10] = [
    (Level::Step, "==> Copying the system"),
    (Level::Info, "Copying /nix/store/0b6kmd…-glibc-2.40 (31 MiB)"),
    (Level::Info, "Copying /nix/store/7xq1fd…-systemd-257.3 (94 MiB)"),
    (Level::Debug, "nix copy --to /mnt --no-check-sigs /run/current-system"),
    (Level::Info, "Copying /nix/store/ahm2l9…-linux-6.14.2 (142 MiB)"),
    (Level::Warn, "Slow write: 38 MB/s to /dev/nvme0n1p2"),
    (Level::Info, "Copying /nix/store/c4p9rw…-hyprland-0.48.1 (22 MiB)"),
    (Level::Step, "==> Installing the boot loader"),
    (Level::Info, "Writing GRUB to /boot/efi"),
    (
        Level::Debug,
        "grub-install --target=x86_64-efi --efi-directory=/boot/efi",
    ),
];

/// A log four lines tall.
fn short(log: Log<'_>) -> Element<'_, Message> {
    let height = 4 * Type::Mono.line() + 2 * Space::S12.px();
    widget::container(log.height(Extent::Fill))
        .height(f32::from(height))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let many: Vec<Line> = STREAM.iter().copied().cycle().take(3 * STREAM.len()).collect();
    let first = |words: &'static str| {
        let mut lines = INSTALL;
        lines[0].1 = words;
        short(log(look, &lines))
    };
    let mut headed = vec![(Level::Step, "==> Partitioning")];
    headed.extend(INSTALL);
    let dark = look.with_signs_off(true);
    let levels = Level::ALL.map(|level| {
        let line = STREAM.into_iter().chain(INSTALL).find(|line| line.0 == level);
        short(log(look, line.as_slice()))
    });
    let drawn = [
        log(look, &INSTALL).into(),
        log(look, &INSTALL).unwrapped().into(),
        log(look, &many).into(),
        log(look, &many).down(0.4).into(),
        short(log(look, &INSTALL)),
        short(log(look, &INSTALL).focused(true)),
        short(log(&dark, &INSTALL).focused(true)),
        short(log(look, &many).thumb_lit()),
        first("==> Partitioning"),
        first(LONG),
        first(translated(LONG)),
        short(log(look, &[])),
        short(log(look, &INSTALL[..1])),
    ];
    let wide = within(roomy(look), log(look, &headed));
    let drawn = drawn.into_iter().chain(levels).map(|each| within(COLUMN, each));
    flow(look, Space::S24, drawn.chain([wide]))
}
