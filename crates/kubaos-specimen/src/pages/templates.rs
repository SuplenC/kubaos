//! The templates page: every template `kubaos-ui` has, filled with its mockup page's samples.
//!
//! It is the iced side's alone, as the "Shell only" page is QML's: a template is a window or a
//! panel, and each library builds the one its own surfaces open.
//!
//! # Owns
//!
//! - The order of the templates, and laying them out as the page.
//!
//! # Not here
//!
//! - What each template shows: its module. The page's header and the bar: [`super`].

mod list_details;

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::layout::section;

use crate::specimen::Message;

pub fn view<'a>(look: &Look) -> Element<'a, Message> {
    section(
        look,
        "ListDetail",
        Some(
            "Kōbō's setup: what's left to do beside how to do it, at its window's size and at its least, where the keys give way to the cards; a card waiting on a reboot, one to do, and the machine offline.",
        ),
        list_details::view(look),
    )
}
