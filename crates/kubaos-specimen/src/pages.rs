//! The specimen's pages, each a header and its sections.
//!
//! # Owns
//!
//! - Picking the page, and each page's content: [`type_scale`], [`colour`], [`space`],
//!   [`components`], [`templates`], [`icons`] and [`motion`].
//!
//! # Not here
//!
//! - The bar above them: [`crate::specimen`].

mod colour;
pub mod components;
pub mod icons;
mod motion;
mod space;
mod templates;
mod type_scale;

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::elevation::Snapshot;
use kubaos_ui::layout::header;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Space;

use crate::pages::components::Part;
use crate::specimen::Message;
use crate::specimen::Page;
use crate::specimen::Specimen;

/// The page `specimen` shows; `behind`, a snapshot of the window, is what its glass over the
/// window's own content blurs, none until it is taken.
pub fn view<'a>(specimen: &Specimen, look: &Look, behind: Option<&Snapshot>) -> Element<'a, Message> {
    let (accent, lede) = match specimen.page {
        Page::Type => (
            "書体",
            "Geist for the interface, Geist Mono for anything typed or read by a machine, M PLUS 1 \
             Accents for the Japanese accents. Eleven sizes, 64 for the hero and 80 for the lock \
             screen's clock alone; every line height a multiple of 4.",
        ),
        Page::Colour => (
            "色",
            "Roles, never hex: matugen derives them from the wallpaper. These are the fallback, from \
             the default wallpaper, with each pair's contrast.",
        ),
        Page::Space => (
            "間隔",
            "Everything on a 4 px grid, so it lands on whole device pixels at 1, 1.25, 1.5 and 2. \
             Hairlines are one device pixel; nested corners are concentric.",
        ),
        Page::Components => (
            "部品",
            "The closed set: every kind and size, resting, hovered, pressed, focused and disabled.",
        ),
        Page::Templates => (
            "構成",
            "Whole windows, their parts left for the app to fill: the ones only the apps build. The \
             shell's are on the QML specimen's \"Shell only\" page.",
        ),
        Page::Icons => (
            "記号",
            "KubaOS Symbols: Tabler's outline icons, and four of ours where Tabler has none, drawn \
             with a stroke of whole device pixels. The comparison that picked Tabler follows.",
        ),
        Page::Motion => (
            "動き",
            "Seven durations, seven curves. Each animation takes the pair for what it is, never by \
             feel.",
        ),
    };
    let body = match specimen.page {
        Page::Type => type_scale::view(look),
        Page::Colour => colour::view(look),
        Page::Space => space::view(look, behind),
        Page::Components => components::view(look, specimen.part),
        Page::Templates => templates::view(look),
        Page::Icons => icons::view(look),
        Page::Motion => motion::view(look, specimen.seconds, specimen.live),
    };
    let mut page = stack(look, Space::S40);
    if specimen.part.has_head() {
        page = page.push(header(look, accent, specimen.page.title()).subtitle(lede));
    }
    if specimen.part != Part::Head {
        page = page.push(body);
    }
    page.into()
}
