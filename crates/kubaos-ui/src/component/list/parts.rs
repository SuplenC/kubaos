//! The parts of a well between its rows.
//!
//! # Owns
//!
//! - A section's label ([`list_label`]), a note where rows would be ([`list_note`]), a drawer's
//!   line ([`list_disclosure`]) and where a dragged row lands ([`dropping`]).
//!
//! # Not here
//!
//! - The drawer's rows, which the app puts after its line while it is open.

use iced::Border;
use iced::Element;
use iced::Length;
use iced::Shadow;
use iced::Theme;
use iced::widget;
use iced::widget::container;

use super::ROW_GAP;
use super::room::Hung;
use crate::component::button::ButtonSize;
use crate::component::button::Kind;
use crate::component::button::button;
use crate::layout::Inset;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::middle;
use crate::snap::snap;
use crate::text::line;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// How far in a label's, a note's and a disclosure's words are.
const INSET: Space = Space::S12;

/// A section's label among a well's rows. After rows, `after_rows`, it stands 12 clear of them
/// besides the 4 they carry.
pub fn list_label<'a, M: 'a>(look: &Look, words: impl Into<String>, after_rows: bool) -> Element<'a, M> {
    let inset = Inset::x(INSET);
    let inset = if after_rows { inset.top(Space::S12) } else { inset };
    let words = snap(look.scale, line(words, Type::Label, look.colors.on_surface_variant));
    let label = widget::container(words).width(Length::Fill).padding(inset.padding());
    let variant = if after_rows { "after-rows" } else { "" };
    probe::component("ListLabel", [variant, "", ""], Fixed::HEIGHT, label)
}

/// A note among a well's rows, where rows would be: one line, a one-line row tall; `failed`, in
/// `error`, for what went wrong.
pub fn list_note<'a, M: 'a>(look: &Look, words: impl Into<String>, failed: bool) -> Element<'a, M> {
    let c = look.colors;
    let ink = if failed { c.error } else { c.on_surface_variant };
    let words = snap(look.scale, line(words, Type::Body, ink));
    let note = widget::container(middle(look.scale, widget::container(words).width(Length::Fill)))
        .height(f32::from(Size::Row.px()))
        .padding(Inset::NONE.left(INSET).padding());
    let variant = if failed { "failed" } else { "" };
    probe::component("ListNote", [variant, "", ""], Fixed::HEIGHT, note)
}

/// The line over a drawer of rows, built by [`list_disclosure`].
#[derive(Debug)]
pub struct Disclosure<M> {
    words: String,
    open: bool,
    lit: bool,
    on_toggle: Option<M>,
}

/// A drawer's line: `words` saying what it holds, then a button saying Hide while it is `open`,
/// Show while it isn't, its chevron turning with it.
pub fn list_disclosure<M>(words: impl Into<String>, open: bool) -> Disclosure<M> {
    Disclosure {
        words: words.into(),
        open,
        lit: false,
        on_toggle: None,
    }
}

impl<'a, M: Clone + 'a> Disclosure<M> {
    /// Whether the keyboard is on the line, which lights its button.
    #[must_use]
    pub fn lit(self, lit: bool) -> Self {
        Disclosure { lit, ..self }
    }

    /// What a press anywhere on it sends, and Enter with the keyboard on it.
    #[must_use]
    pub fn on_toggle(self, message: M) -> Self {
        Disclosure {
            on_toggle: Some(message),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let words = snap(look.scale, line(self.words, Type::Body, look.colors.on_surface_variant));
        let toggle = button(if self.open { "Hide" } else { "Show" })
            .kind(Kind::Text)
            .size(ButtonSize::Sm)
            .alternatives(&["Show", "Hide"])
            .disclosure(self.open)
            .focused(self.lit)
            .on_press_maybe(self.on_toggle.clone())
            .view(look);
        let content = widget::row![widget::container(words).width(Length::Fill), toggle]
            .spacing(f32::from(Space::S8.px()))
            .height(Length::Fill)
            .align_y(iced::Alignment::Center);
        let pressable = widget::button(crate::snap::placed(look.scale, content))
            .width(Length::Fill)
            .height(f32::from(Size::Row.px()))
            .padding(Inset::NONE.left(INSET).padding())
            .on_press_maybe(self.on_toggle)
            .style(|_theme: &Theme, _status| widget::button::Style {
                background: None,
                shadow: Shadow::default(),
                snap: true,
                ..widget::button::Style::default()
            });
        let variant = if self.open { "open" } else { "" };
        probe::component("ListDisclosure", [variant, "", ""], Fixed::HEIGHT, pressable)
    }
}

/// `row`, which the dragged row would land before: the drop line in the middle of the gap above it,
/// as long as the rows' words, taking no room of its own.
pub fn dropping<'a, M: 'a>(look: &Look, row: impl Into<Element<'a, M>>) -> Element<'a, M> {
    let ink = look.colors.primary;
    let line = widget::container(widget::Space::new())
        .width(Length::Fill)
        .height(look.scale.thin())
        .style(move |_theme| container::Style {
            background: Some(ink.into()),
            border: Border::default().rounded(radius(Radius::Full)),
            ..container::Style::default()
        });
    let above = f32::midpoint(f32::from(ROW_GAP.px()), look.scale.thin());
    Element::new(Hung {
        row: row.into(),
        line: probe::between("ListDropLine", ["", "", ""], Fixed::NONE, line),
        inset: f32::from(INSET.px()),
        above: look.scale.snap(above),
    })
}
