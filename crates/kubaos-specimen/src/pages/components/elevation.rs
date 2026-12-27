//! The components page's "Elevation" section: the samples of the mockups' Elevation page, drawn
//! with `kubaos-ui`'s recipes.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Elevation.qml` draws with `KubaOS.Components`: the
//!   ladder's steps, a part with its own fill casting each shadow alone, a field's sunken edge, and
//!   a shell card on the glass.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The recipes: `kubaos_ui::elevation`.

use iced::Background;
use iced::Border;
use iced::Element;
use iced::widget;
use iced::widget::container;
use kubaos_ui::Look;
use kubaos_ui::component::card::card;
use kubaos_ui::elevation::Cast;
use kubaos_ui::elevation::Raised;
use kubaos_ui::elevation::Step;
use kubaos_ui::elevation::Sunken;
use kubaos_ui::elevation::glass;
use kubaos_ui::elevation::raised;
use kubaos_ui::elevation::shadowed;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::look::radius;
use kubaos_ui::probe;
use kubaos_ui::probe::Fixed;
use kubaos_ui::snap::centre;
use kubaos_ui::snap::centre_x;
use kubaos_ui::snap::snap;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Role;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Elevation",
    lede: Some(
        "Each step of the ladder on its day fill, a role lighter at night, with its two shadows and its rim; a part with its own fill casting the glass's, a step's and the lifted shadow alone, and the glass lifted; a field's sunken edge; a shell card on the glass.",
    ),
    view,
};

/// Each step's number, its variant's words.
const STEPS: [&str; 5] = ["0", "1", "2", "3", "4"];

/// The fill a step's sample takes by day, as the Elevation page lays them out.
fn day_fill(step: Step) -> Role {
    match step {
        Step::One | Step::Three => Role::SurfaceContainerHigh,
        Step::Two | Step::Four => Role::SurfaceContainer,
    }
}

/// A step's sample: its number in a box a large control square, at the control radius, raised to
/// the step, or on the plane's own surface at step 0.
fn step_sample<'a>(look: &Look, step: Option<Step>) -> Element<'a, Message> {
    let number = STEPS[usize::from(step.map_or(0, Step::number))];
    let side = Extent::Fixed(Size::ControlLg).length();
    // Across as a stack centres, an odd spare device pixel after the number, as both toolkits do.
    let number_text = centre_x(look.scale, text(number, Type::Label, look.colors.on_surface));
    let words = widget::container(centre(look.scale, number_text))
        .width(side)
        .height(side);
    let sample = if let Some(step) = step {
        raised(look, Raised::new(step, day_fill(step)), Radius::Control, words)
    } else {
        let surface = look.colors.surface;
        words
            .style(move |_theme| container::Style {
                background: Some(Background::Color(surface)),
                border: Border::default().rounded(radius(Radius::Control)),
                ..container::Style::default()
            })
            .into()
    };
    probe::component("Raised", ["Step", number, ""], Fixed::BOTH, sample)
}

/// A part with its own fill casting `cast` alone, its variant `variant`: a large control square at
/// the control radius, filled `surface_container_high`.
fn shadowed_sample<'a>(look: &Look, cast: Cast, variant: [&'static str; 3]) -> Element<'a, Message> {
    let side = Extent::Fixed(Size::ControlLg).length();
    let fill = look.colors.surface_container_high;
    let part = widget::container(widget::Space::new())
        .width(side)
        .height(side)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(fill)),
            border: Border::default().rounded(radius(Radius::Control)),
            ..container::Style::default()
        });
    probe::component(
        "Shadowed",
        variant,
        Fixed::BOTH,
        shadowed(look, cast, Radius::Control, part),
    )
}

/// The glass lifted off what it lay on, as a carried part is: a large control square at the
/// control radius, casting the lifted shadow in place of the glass's two layers.
fn lifted_glass_sample<'a>(look: &Look) -> Element<'a, Message> {
    let side = Extent::Fixed(Size::ControlLg).length();
    let content = widget::Space::new().width(side).height(side);
    probe::component(
        "Glass",
        ["Lifted", "", ""],
        Fixed::HOLDS,
        glass(look, Radius::Control, content).lifted(),
    )
}

/// A field's edge, the input recipe: words in its room, a rail wide and a regular control tall.
fn sunken_sample<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let fill = c.surface_container_high;
    let edge = Sunken::INPUT.border(look, Radius::Control);
    let field = widget::container(snap(
        look.scale,
        text("Passphrase", Type::BodyLarge, c.on_surface_variant),
    ))
    .padding(Inset::x(Space::S12).padding())
    .width(Extent::Fixed(Size::Rail).length())
    .height(Extent::Fixed(Size::ControlMd).length())
    .center_y(Extent::Fixed(Size::ControlMd).length())
    .style(move |_theme| container::Style {
        background: Some(Background::Color(fill)),
        border: edge,
        ..container::Style::default()
    });
    probe::component("Sunken", ["Input", "", ""], Fixed::BOTH, field)
}

/// A shell card on the glass, as the Elevation page's desktop has it under the bar: a heading
/// over a card a thumbnail wide.
fn glass_sample<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    // A card holds its parts `space.s16` apart, as the mockups' card does, here a single one.
    let body = stack(look, Space::S4)
        .width(Extent::Fill)
        .push(text("Projects", Type::BodyStrong, c.on_surface))
        .push(text("12 folders · 3.4 GB", Type::Small, c.on_surface_variant));
    let held = card(look, stack(look, Space::S16).width(Extent::Fill).push(body));
    let content = widget::container(
        stack(look, Space::S16)
            .width(Extent::Fill)
            .push(text("Recent", Type::Subheading, c.on_surface))
            .push(widget::container(held).width(Extent::Fixed(Size::ThumbnailWidth).length())),
    )
    .padding(Inset::all(Space::S16).padding())
    .width(Extent::Fixed(Size::Panel).length());
    probe::component(
        "Glass",
        ["", "", ""],
        Fixed::HOLDS,
        glass(look, Radius::Surface, content),
    )
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let steps = std::iter::once(None).chain(Step::ALL.map(Some));
    stack(look, Space::S32)
        .push(row(look, Space::S24).extend(steps.map(|step| step_sample(look, step))))
        .push(row(look, Space::S24).extend([
            shadowed_sample(look, Cast::Glass, ["Glass", "", ""]),
            shadowed_sample(look, Cast::Step(Step::Two), ["Step", "2", ""]),
            shadowed_sample(look, Cast::Lifted, ["Lifted", "", ""]),
            lifted_glass_sample(look),
        ]))
        .push(sunken_sample(look))
        .push(glass_sample(look))
        .into()
}
