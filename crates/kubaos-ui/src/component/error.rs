//! Errors: what broke and what to do next, with the log behind it.
//!
//! # Owns
//!
//! - [`error_block`], and [`log`] with its lines' [`Level`]s.
//!
//! # Not here
//!
//! - The box an error is said in and its rail: [`crate::component::status`].

use iced::Element;
use iced::Length;
use iced::alignment::Horizontal;
use iced::widget::text::IntoFragment;

pub use self::log::Level;
pub use self::log::Log;
pub use self::log::log;
use crate::color;
use crate::component::status::StatusSize;
use crate::component::status::status;
use crate::focus::Tone;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::text::aligned;
use crate::text::text;
use crate::tokens::Opacity;
use crate::tokens::Space;
use crate::tokens::Type;

mod log;

/// Past this many characters a message drops from the subheading to body size: a whole command
/// line in 16 px semibold is a wall.
const LONG_MESSAGE: usize = 90;

/// The error: `message`, what broke, and under it `hint`, the next thing to try, in a status
/// message's box whose rail burns in the error colour.
pub fn error_block<'a, M: 'a>(
    look: &Look,
    message: impl IntoFragment<'a>,
    hint: impl IntoFragment<'a>,
) -> Element<'a, M> {
    let c = look.colors;
    let message = message.into_fragment();
    let long = message.chars().count() > LONG_MESSAGE;
    let style = if long { Type::BodyStrong } else { Type::Subheading };
    let said = row(look, Space::S16)
        .center()
        .push(icon(look, Icon::Error, Type::Subheading.icon(), c.error))
        .push(
            stack(look, Space::S4)
                .width(Extent::Fill)
                .push(aligned(message, style, c.on_surface, Horizontal::Left, Length::Fill))
                .push(text(hint, Type::Body, c.on_surface_variant)),
        );
    let fill = color::alpha(c.error_container, Opacity::ErrorFill.value());
    let view = status(look, Tone::Error, fill, StatusSize::Regular, said);
    probe::component(
        "ErrorBlock",
        [if long { "long" } else { "" }, "", ""],
        Fixed::NONE,
        view,
    )
}
