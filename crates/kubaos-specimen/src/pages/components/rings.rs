//! The components page's "Rings" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Rings.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::ring::RingSize;
use kubaos_ui::component::ring::ring;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Rings",
    lede: Some(
        "A timer's time left: an arc emptying clockwise from the top over a faint track, at a row lead's size and a pill's.",
    ),
    view,
};

/// How much of the sample timers is left.
const LEFT: f32 = 0.8;

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let lead = ring(RingSize::Lead, LEFT);
    let pill = ring(RingSize::Pill, LEFT);
    let states = [
        ("running", lead, pill),
        ("paused", lead.paused(), pill.paused()),
        ("ended", lead.ended(), pill.ended()),
    ];
    row(look, Space::S32)
        .bottom()
        .extend(states.map(|(state, lead, pill)| {
            let pair = row(look, Space::S16)
                .center()
                .push(lead.view(look))
                .push(pill.view(look));
            stack(look, Space::S12)
                .center()
                .push(pair)
                .push(text(state, Type::Small, look.colors.on_surface_variant))
                .into()
        }))
        .push(ring(RingSize::Lead, 1.0).view(look))
        .push(ring(RingSize::Lead, 0.02).view(look))
        .into()
}
