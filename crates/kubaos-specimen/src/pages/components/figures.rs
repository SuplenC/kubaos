//! The components page's "Figures" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Figures.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::figure::figure;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Figures",
    lede: Some(
        "A number that ticks, in a box as wide as the same text with every digit a 0, so what sits beside it holds still: the clock's time, a timer, a stopwatch.",
    ),
    view,
};

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let shown = |words: &'static str, style| figure(look, words, style, look.colors.on_surface);
    stack(look, Space::S16)
        .push(
            row(look, Space::S32)
                .bottom()
                .push(shown("21:47", Type::HeroNumber))
                .push(shown("4:59", Type::Headline))
                .push(shown("1:02:11.4", Type::BodyStrong)),
        )
        .push(
            row(look, Space::S32).extend(
                ["0:00.3", "0:09", "59:59", "1:00:00", "1:02:11.4", "1:02:11.4 1:02:11.4"]
                    .map(|words| shown(words, Type::Headline)),
            ),
        )
        .into()
}
