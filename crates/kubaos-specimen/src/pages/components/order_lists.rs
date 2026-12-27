//! The components page's "Order lists" section: the `OrderList` page's
//! (`design/mockups/src/pages/molecules/order-list.ts`) samples, with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/OrderLists.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::order_list::Keyboard;
use kubaos_ui::component::order_list::OrderList;
use kubaos_ui::component::order_list::order_list;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::roomy;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Order lists",
    lede: Some(
        "Things in an order that matters, each offered or not: the web search's engines, a row lifted mid-drag, the first lifted, disabled, the keyboard on a row and on its switch, Google moved up, a name short, long and translated, two and five, and in a window.",
    ),
    view,
};

/// A name to add first, short and long.
pub(super) const NAME: (&str, &str) = ("Kagi", "Search the whole of the company wiki and its attachments");

/// The web search's engines on first boot's Kotodama card.
const ENGINES: [(&str, bool); 3] = [("DuckDuckGo", true), ("Google", true), ("Wikipedia", false)];

fn list<'a>(items: impl IntoIterator<Item = (impl Into<String>, bool)>) -> OrderList<'a, Message> {
    order_list(items)
        .on_move(|_, _| Message::Sample)
        .on_toggle(|_, _| Message::Sample)
}

/// An order list in a dialog's room.
fn sample<'a>(look: &Look, list: OrderList<'a, Message>) -> Element<'a, Message> {
    within(f32::from(Size::Dialog.px()), list.view(look))
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let long = translate(NAME.1);
    let named = [NAME.0, NAME.1, long.as_str()].map(|name| {
        sample(
            look,
            list(
                [(name.to_owned(), true)]
                    .into_iter()
                    .chain(ENGINES.map(|(name, on)| (name.to_owned(), on))),
            ),
        )
    });
    let samples = [
        sample(look, list(ENGINES)),
        sample(look, list(ENGINES).lifted(Some(1))),
        sample(look, list(ENGINES).lifted(Some(0))),
        sample(look, list(ENGINES).disabled(true)),
        sample(look, list(ENGINES).keyboard(Some(Keyboard::Row(1)))),
        sample(
            look,
            list(ENGINES).keyboard(Some(Keyboard::Switch { row: 1, pressed: false })),
        ),
        sample(
            look,
            list([("Google", true), ("DuckDuckGo", true), ("Wikipedia", false)]),
        ),
    ]
    .into_iter()
    .chain(named)
    .chain([
        sample(look, list(ENGINES.into_iter().take(2))),
        sample(
            look,
            list(ENGINES.into_iter().chain([("Kagi", false), ("Brave", true)])),
        ),
        within(roomy(look), list(ENGINES).view(look)),
    ]);
    flow(look, Space::S24, samples)
}
