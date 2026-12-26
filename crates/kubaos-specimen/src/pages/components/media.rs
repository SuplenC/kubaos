//! The components page's "Media" section: the Media mockup page's samples, with its words, in the
//! rooms it draws them in, so the mockup check finds a twin for each.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Media.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`. Pictures
//!   to pick: [`super::picture_choices`].

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::Mode;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::card::card;
use kubaos_ui::component::card::card_header;
use kubaos_ui::component::media::Aspect;
use kubaos_ui::component::media::Media;
use kubaos_ui::component::media::Picture;
use kubaos_ui::component::media::media;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::COLUMN;
use super::samples::PICTURES;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Media",
    lede: Some(
        "Pictures in a box of a fixed aspect, reserved before they load, so nothing moves when they arrive. Alone and with a caption: the picture, on its way, one that can't be read and one of a control that can't be used now. Then the caption long and translated, half a column and a column wide, and in a card, at the row radius.",
    ),
    view,
};

/// The caption, short and long.
pub(super) const CAPTION: (&str, &str) = (
    "Shinjuku, night",
    "Shinjuku, night: the neon sign over the alley behind the station, after the rain",
);

/// A picture's room in a picker.
fn thumbnail() -> f32 {
    f32::from(Size::ThumbnailWidth.px())
}

/// A picture's room on a page: half a column, less half the gap between two.
fn half() -> f32 {
    (COLUMN - f32::from(Space::S16.px())) / 2.0
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let photo = || Picture::Loaded(PICTURES[usize::from(look.mode == Mode::Light)].clone());
    let shown = |picture: Picture| -> Media<'a, Message> { media(look, picture, Aspect::Wallpaper, Radius::Control) };
    let states = |caption: Option<&'static str>| {
        [
            shown(photo()),
            shown(Picture::Loading),
            shown(Picture::Broken),
            shown(photo()).dimmed(true),
        ]
        .map(|each| match caption {
            Some(words) => within(thumbnail(), each.caption(words)),
            None => within(thumbnail(), each),
        })
    };
    let long =
        [CAPTION.1.to_owned(), translate(CAPTION.1)].map(|words| within(thumbnail(), shown(photo()).caption(words)));
    let again = button("Load again")
        .kind(Kind::Tonal)
        .size(ButtonSize::Sm)
        .icon(Icon::RestartAlt)
        .on_press(Message::Sample);
    let live = stack(look, Space::S16)
        .push(shown(photo()).caption("Kōbō's wallpaper, 16:10"))
        .push(again.view(look));
    let held = stack(look, Space::S16)
        .width(Extent::Fill)
        .push(card_header(look, None, "Wallpaper", None))
        .push(media(look, photo(), Aspect::Wallpaper, Radius::Row));
    flow(
        look,
        Space::S24,
        states(None)
            .into_iter()
            .chain(states(Some(CAPTION.0)))
            .chain(long)
            .chain([
                within(half(), shown(photo())),
                within(half(), card(look, held)),
                within(COLUMN, live),
                within(COLUMN, shown(photo())),
            ]),
    )
}
