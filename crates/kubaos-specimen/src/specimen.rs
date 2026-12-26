//! The specimen's state and its view: a bar with the pages, then the page.
//!
//! # Owns
//!
//! - [`Specimen`], what is shown ([`Page`], mode, scale, the motion clock), and [`view`].
//!
//! # Not here
//!
//! - Each page's content: [`crate::pages`]. The window: [`crate::app`]. Screenshots:
//!   [`crate::shot`].

use iced::Background;
use iced::Border;
use iced::Element;
use iced::Length;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::Mode;
use kubaos_ui::Scale;
use kubaos_ui::color;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::button::icon_button;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::component::chip::chip;
use kubaos_ui::component::keycap::key_hints;
use kubaos_ui::elevation::Snapshot;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Gap;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::container;
use kubaos_ui::layout::divider;
use kubaos_ui::layout::fill;
use kubaos_ui::layout::page;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::look::radius;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Opacity;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use crate::pages;
use crate::pages::components::Part;

/// A page of the specimen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Type,
    Colour,
    Space,
    Components,
    Templates,
    Icons,
    Motion,
}

impl Page {
    pub const ALL: [Page; 7] = [
        Page::Type,
        Page::Colour,
        Page::Space,
        Page::Components,
        Page::Templates,
        Page::Icons,
        Page::Motion,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Page::Type => "Type",
            Page::Colour => "Colour",
            Page::Space => "Space and shape",
            Page::Components => "Components",
            Page::Templates => "Templates",
            Page::Icons => "Icons",
            Page::Motion => "Motion",
        }
    }

    /// The page's name in file names.
    pub fn slug(self) -> &'static str {
        match self {
            Page::Type => "type",
            Page::Colour => "colour",
            Page::Space => "space",
            Page::Components => "components",
            Page::Templates => "templates",
            Page::Icons => "icons",
            Page::Motion => "motion",
        }
    }

    /// The page whose [`Page::slug`] is `slug`, if there is one.
    pub fn from_slug(slug: &str) -> Option<Page> {
        Page::ALL.into_iter().find(|page| page.slug() == slug)
    }

    /// The page after this one, wrapping round; `back` goes the other way.
    pub fn step(self, back: bool) -> Page {
        let at = Page::ALL.iter().position(|&p| p == self).unwrap_or(0);
        let n = Page::ALL.len();
        Page::ALL[if back { (at + n - 1) % n } else { (at + 1) % n }]
    }
}

/// What the specimen shows.
#[derive(Debug, Clone, Copy)]
pub struct Specimen {
    pub page: Page,
    pub mode: Mode,
    /// The scale the page is judged at: the window's in the live specimen, the shot's otherwise.
    pub scale: Scale,
    /// Seconds on the motion samples' clock.
    pub seconds: f32,
    /// In a window: the page scrolls. In a screenshot it is laid out whole.
    pub live: bool,
    /// What of the components page is shown: [`Part::Whole`] on every other page.
    pub part: Part,
}

impl Specimen {
    /// What is shown, in frame and file names: the page's slug, and on the components page laid
    /// out a part at a time, the part's after it (`components-buttons`).
    pub fn name(&self) -> String {
        match self.part {
            Part::Whole => self.page.slug().to_owned(),
            part => format!("{}-{}", self.page.slug(), part.slug()),
        }
    }

    /// The parts `page` is laid out in for the checks and the screenshots: the components page's,
    /// a part at a time, and every other page whole.
    pub fn parts(page: Page) -> Vec<Part> {
        match page {
            Page::Components => Part::each().collect(),
            _ => vec![Part::Whole],
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Page(Page),
    Mode(Mode),
    /// The window's display scale changed.
    Scaled(f32),
    Frame(std::time::Instant),
    Key(iced::keyboard::Event),
    /// The page scrolled to this offset.
    Scrolled(iced::Vector),
    /// The window's snapshot for the glass over its own content, with the number it was asked
    /// for under.
    Behind(u64, Snapshot),
    /// The window was resized.
    Resized,
    /// A press on a sample: the components look enabled, and nothing happens.
    Sample,
}

/// The id of the specimen's whole content, which a screenshot measures.
pub const ROOT: &str = "specimen-root";

/// The id of the live specimen's scroll, which a new page starts at the top of.
pub const SCROLL: &str = "specimen-scroll";

/// The specimen, `behind` the snapshot of its window that the glass over the window's own content
/// blurs, none until it is taken.
pub fn view<'a>(specimen: &'a Specimen, behind: Option<&Snapshot>) -> Element<'a, Message> {
    let look = Look::new(specimen.mode, specimen.scale);
    let content = pages::view(specimen, &look, behind);
    let body: Element<'_, Message> = if specimen.live {
        widget::scrollable(page(&look, content))
            .id(SCROLL)
            .on_scroll(|viewport| {
                let offset = viewport.absolute_offset();
                Message::Scrolled(iced::Vector::new(offset.x, offset.y))
            })
            .height(Length::Fill)
            .style(move |_theme, status| scroller(&look, status))
            .into()
    } else {
        page(&look, content)
    };
    let mut whole = stack(&look, Gap::NONE);
    if specimen.part.has_head() {
        whole = whole.push(bar(specimen, &look)).push(divider(&look));
    }
    let whole = whole.push(body);
    widget::container(whole)
        .id(ROOT)
        .width(Length::Fill)
        .height(if specimen.live { Length::Fill } else { Length::Shrink })
        .style(move |_theme| widget::container::Style::default().background(look.colors.surface))
        .into()
}

/// The bar above the page: the pages, then the mode and the scale it is shown at.
fn bar<'a>(specimen: &Specimen, look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let mut tabs = row(look, Space::S4).center();
    for page in Page::ALL {
        let kind = if page == specimen.page { Kind::Tonal } else { Kind::Text };
        tabs = tabs.push(
            button(page.title())
                .kind(kind)
                .size(ButtonSize::Sm)
                .on_press(Message::Page(page))
                .view(look),
        );
    }
    // The bar is the same size in both modes: switching modes changes colours, never geometry.
    let scale = format!("{}×", specimen.scale.factor());
    let (other, glyph, label) = match specimen.mode {
        Mode::Dark => (Mode::Light, Icon::LightMode, "Light mode"),
        Mode::Light => (Mode::Dark, Icon::DarkMode, "Dark mode"),
    };
    // A toolbar band: the container padding at the sides, as the page under it, and a small
    // control's room above and below.
    container(
        row(look, Space::S16)
            .center()
            .padding(Inset::y(Space::S16))
            .width(Extent::Fill)
            .push(text("KubaOS design specimen", Type::Subheading, c.on_surface))
            .push(tabs)
            .push(fill())
            .push(key_hints(
                look,
                &[("Tab", "next page"), ("← →", "pages"), ("M", "mode")],
            ))
            .push(chip::<Message>(ChipKind::Neutral, scale).view(look))
            .push(
                icon_button(glyph, label)
                    .kind(Kind::Text)
                    .size(ButtonSize::Sm)
                    .on_press(Message::Mode(other))
                    .view(look),
            ),
    )
}

/// Kōbō's scroller: no rail, a thin pill in the muted text colour, stronger under the pointer.
fn scroller(look: &Look, status: widget::scrollable::Status) -> widget::scrollable::Style {
    let c = look.colors;
    let hot = matches!(
        status,
        widget::scrollable::Status::Hovered { .. } | widget::scrollable::Status::Dragged { .. }
    );
    let strength = if hot {
        Opacity::Placeholder.value()
    } else {
        Opacity::DisabledContent.value()
    };
    let rail = widget::scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: widget::scrollable::Scroller {
            background: Background::Color(color::alpha(c.on_surface_variant, strength)),
            border: Border::default().rounded(radius(Radius::Full)),
        },
    };
    widget::scrollable::Style {
        container: widget::container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: widget::scrollable::AutoScroll {
            background: Background::Color(c.surface_container_high),
            border: Border::default().rounded(radius(Radius::Full)),
            shadow: iced::Shadow::default(),
            icon: c.on_surface,
        },
    }
}

#[cfg(test)]
mod tests;
