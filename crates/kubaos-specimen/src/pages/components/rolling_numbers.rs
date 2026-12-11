//! The components page's "Rolling numbers" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/RollingNumbers.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::rolling::RollingNumber;
use kubaos_ui::component::rolling::rolling_number;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Rolling numbers",
    lede: Some(
        "A count that rolls only the figures that change, each in a slot a whole device pixel wide, in a box as wide as its widest value: a clock's colons hold still between them, and a kanji numeral rolls as a digit does.",
    ),
    view,
};

/// The widest a counter's value is shown: three figures.
const WIDEST: &str = "000";

/// A kanji numeral's figures, 一 to 十.
const KANJI: &str = "一二三四五六七八九十";

/// `value` from 1 to 10 as a kanji numeral.
fn kanji(value: i64) -> String {
    let at = usize::try_from(value - 1).unwrap_or_default();
    KANJI.chars().skip(at).take(1).collect()
}

/// `seconds` as a player's time, its hour in front.
fn clock(seconds: i64) -> String {
    format!("{}:{:02}:{:02}", seconds / 3600, seconds % 3600 / 60, seconds % 60)
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let count = |value| rolling_number(value).widest(WIDEST).view(look);
    let counts = row(look, Space::S32)
        .center()
        .extend([0, 7, 9, 10, 42, 99, 100, 999, 1000].map(count));
    let others: [RollingNumber<'_>; 3] = [
        rolling_number(3659)
            .widest("0:00:00")
            .format(clock)
            .style(Type::LabelNumber),
        rolling_number(9).style(Type::ButtonSmall),
        rolling_number(9)
            .widest("一")
            .format(kanji)
            .figures(KANJI)
            .style(Type::Accent),
    ];
    stack(look, Space::S16)
        .push(counts)
        .push(
            row(look, Space::S32)
                .center()
                .push(row(look, Space::S8).center().push(count(128)).push(text(
                    "glasses",
                    Type::Body,
                    c.on_surface_variant,
                )))
                .extend(others.map(|number| number.view(look))),
        )
        .into()
}
