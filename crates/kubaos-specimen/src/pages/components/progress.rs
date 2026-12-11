//! The components page's "Progress" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Progress.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::figure::figure;
use kubaos_ui::component::progress::bar;
use kubaos_ui::component::progress::captioned;
use kubaos_ui::component::progress::danger_bar;
use kubaos_ui::component::progress::spinner;
use kubaos_ui::focus::Tone;
use kubaos_ui::icon::Icon;
use kubaos_ui::icon::icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Gap;
use kubaos_ui::layout::fill;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::line;
use kubaos_ui::text::text;
use kubaos_ui::tokens;
use kubaos_ui::tokens::IconSize;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::COLUMN;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Progress",
    lede: Some(
        "Work that knows how far it is, as a bar: nothing, a sliver, part and all of it; on a danger banner; labelled, long and translated; with a count, with a caption over its end, and in a row. Work that doesn't, as a spinner.",
    ),
    view,
};

/// A bar's label and its caption, long.
pub(super) const LONG: [&str; 2] = [
    "Downloading the system image from the mirror closest to you",
    "Noch ungefähr vier Minuten, bis die Installation auf dieser Festplatte fertig ist",
];

/// A bar under its label and how far it is.
fn labelled<'a>(look: &Look, words: &str, number: &str, bar: Element<'a, Message>) -> Element<'a, Message> {
    let muted = look.colors.on_surface_variant;
    let label = stack(look, Space::S4)
        .width(Extent::Fill)
        .push(line(words, Type::Label, muted));
    let head = row(look, Space::S12)
        .center()
        .push(label)
        .push(figure(look, number, Type::LabelNumber, muted));
    stack(look, Space::S8).width(Extent::Fill).push(head).push(bar).into()
}

/// The Progress bar page's samples (`design/mockups/src/pages/molecules/progress-bar.ts`).
fn samples<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let part = |words: &str| labelled(look, words, "42%", bar(look, 0.42));
    let caption = |words: &str| captioned(look, bar(look, 0.41), Some((Icon::Timer, words.to_owned())));
    let count = stack(look, Space::S4)
        .width(Extent::Fill)
        .push(bar(look, 0.6))
        .push(text("3 of 5", Type::Small, c.on_surface_variant));
    let job = row(look, Space::S8)
        .center()
        .push(icon(look, Icon::HourglassTop, IconSize::S16, c.primary))
        .push(line(
            "Updating KubaOS · Fetching packages",
            Type::Small,
            c.on_surface_variant,
        ));
    let in_a_row = row(look, Space::S12)
        .center()
        .push(stack(look, Gap::NONE).width(Extent::Fill).push(job))
        .push(within(COLUMN / 4.0, bar(look, 0.62)));
    let drawn: [Element<'a, Message>; 15] = [
        bar(look, 0.0),
        bar(look, 0.005),
        bar(look, 0.42),
        bar(look, 1.0),
        danger_bar(look, 0.0),
        danger_bar(look, 0.42),
        part("Downloading"),
        part("Downloading the system image"),
        part(LONG[0]),
        part(translated(LONG[0])),
        labelled(look, "Erasing the disk", "42%", danger_bar(look, 0.42)),
        labelled(look, "Downloading the system image", "38%", bar(look, 0.375)),
        count.into(),
        in_a_row.into(),
        captioned(look, bar(look, 0.01), None),
    ];
    let captions = ["About 3 minutes left", LONG[1], translated(LONG[1])].map(caption);
    let next = button("Fetch a chunk")
        .kind(Kind::Tonal)
        .size(ButtonSize::Sm)
        .icon(Icon::Download)
        .on_press(Message::Sample)
        .view(look);
    let drawn = drawn.into_iter().chain(captions).map(|each| within(COLUMN, each));
    flow(look, Space::S24, drawn.chain([next]))
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let bars = stack(look, Space::S16)
        .push(bar(look, 0.0))
        .push(bar(look, 0.42))
        .push(bar(look, 1.0));
    // Held 0.7 of a turn in, as the mockups' shots hold theirs.
    let held = 0.7 * f32::from(tokens::SPINNER_TURN) / 1000.0;
    let beside = row(look, Space::S24)
        .center()
        .extend(
            IconSize::ALL
                .into_iter()
                .take(3)
                .map(|size| spinner(look, size, held, Tone::Accent)),
        )
        .push(text("Poking at the hardware…", Type::Body, c.on_surface_variant));
    let pages = row(look, Space::S48)
        .center()
        .push(spinner(look, IconSize::S32, held, Tone::Accent))
        .push(spinner(look, IconSize::S48, held, Tone::Accent))
        .push(spinner(look, IconSize::S20, held, Tone::Error));
    let spinners = stack(look, Space::S16).push(beside).push(pages);
    let install = stack(look, Space::S12)
        .push(
            row(look, Space::S12)
                .bottom()
                .push(text("Installing", Type::Title, c.on_surface))
                .push(fill())
                .push(text("42%", Type::HeroNumber, c.on_surface)),
        )
        .push(bar(look, 0.42))
        .push(
            row(look, Space::S12)
                .center()
                .push(text("Unpacking the system", Type::BodyStrong, c.on_surface))
                .push(text("1.8 / 4.2 GB", Type::Mono, c.primary))
                .push(fill())
                .push(text("01:42", Type::Mono, c.on_surface_variant)),
        );
    stack(look, Space::S32)
        .push(samples(look))
        .push(
            row(look, Space::S48)
                .push(stack(look, Space::S16).width(Extent::Fill).push(bars).push(spinners))
                .push(stack(look, Gap::NONE).width(Extent::Fill).push(install)),
        )
        .into()
}
