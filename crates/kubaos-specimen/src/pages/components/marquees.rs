//! The components page's "Marquees" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Marquees.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::marquee::Marquee;
use kubaos_ui::component::marquee::Part;
use kubaos_ui::component::marquee::Room;
use kubaos_ui::component::marquee::marquee;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Marquees",
    lede: Some(
        "Words in a fixed room that scroll when they run past it: words that fit, words past it at their start and under way, short ones and translated ones.",
    ),
    view,
};

/// A song's name too long for the room.
pub(super) const LONG: &str = "Everything You Wanted, Nothing You Needed (Live at the Roundhouse)";

/// `song` in `on_surface`, then a middle dot and `artist` in `on_surface_variant`.
fn playing(look: &Look, song: &str, artist: &str) -> Marquee {
    let c = look.colors;
    let part = |words: &str, color| Part {
        words: words.to_owned(),
        style: Type::Body,
        color,
    };
    marquee(
        Room::NowPlaying,
        [
            part(song, c.on_surface),
            part(" · ", c.on_surface_variant),
            part(artist, c.on_surface_variant),
        ],
    )
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let line = || row(look, Space::S32);
    stack(look, Space::S16)
        .push(
            line()
                .push(playing(look, "Into the Light", "BerryDeep").view(look))
                .push(playing(look, LONG, "The Lanterns").pinned(0).view(look))
                .push(playing(look, LONG, "The Lanterns").pinned(3).view(look)),
        )
        .push(
            line()
                .push(playing(look, "Halo", "BerryDeep").view(look))
                .push(playing(look, LONG, "BerryDeep").pinned(0).view(look))
                .push(playing(look, translated(LONG), "BerryDeep").pinned(0).view(look)),
        )
        .into()
}
