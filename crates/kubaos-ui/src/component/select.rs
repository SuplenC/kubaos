//! Selects: one of a list too long for radio rows or tabs. Shut, a select is a field's box showing
//! its pick, and open the same box grows into its list, turning to the shell's glass; inline, it is
//! words and a chevron in a line of text, its list a menu on a popover by them.
//!
//! The app owns the state: the pick, and a [`List`] for each select, which says whether it is open
//! and which option is highlighted. The select sends what the pointer does as [`Act`]s, the app
//! turns keys into them with [`List::key`], and [`List::act`] takes both, so real keys, a scripted
//! tour and the tests all go through one code path. The keyboard stays on the select throughout.
//!
//! # Owns
//!
//! - [`select`], built up with [`Select`]; its options, [`choice`]; its list's state, [`List`].
//!
//! # Not here
//!
//! - The options' look: [`crate::component::menu`]. The shut box's: [`crate::component::field`].

use std::fmt;
use std::rc::Rc;

use iced::Element;
use iced::Length;
use iced::widget;

use crate::color;
use crate::component::anchored::anchored;
use crate::component::button::Preview;
use crate::component::field::ControlSize;
use crate::component::menu::ITEM_INSET;
use crate::component::menu::MENU_INSET;
use crate::component::menu::SYMBOL;
use crate::component::menu::Under;
use crate::component::menu::glass_popover;
use crate::component::menu::menu_item;
use crate::control::Ink;
use crate::control::control;
use crate::elevation::Snapshot;
use crate::elevation::Turning;
use crate::elevation::glass;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::Inset;
use crate::layout::row;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::middle;
use crate::snap::snap;
use crate::text::inked_line_leaving;
use crate::text::line;
use crate::tokens;
use crate::tokens::IconSize;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

mod chevron;
mod list;
mod picker;
mod rows;

use chevron::chevron;
pub use list::Act;
pub use list::List;
use picker::Picker;
pub(crate) use picker::starts;
use rows::Rows;

/// One option of a select, built up with its methods.
#[derive(Debug, Clone)]
pub struct Choice {
    label: String,
    icon: Option<Icon>,
    description: Option<String>,
    trailing: Option<Icon>,
}

/// An option reading `label` on one line, ending in an ellipsis where it doesn't fit.
#[must_use]
pub fn choice(label: impl Into<String>) -> Choice {
    Choice {
        label: label.into(),
        icon: None,
        description: None,
        trailing: None,
    }
}

impl Choice {
    /// A symbol of its own, in its row, and before the value while it is the pick.
    #[must_use]
    pub fn icon(self, icon: Icon) -> Self {
        Choice {
            icon: Some(icon),
            ..self
        }
    }

    /// A short line under its words, in the list only: two lines at most.
    #[must_use]
    pub fn description(self, description: impl Into<String>) -> Self {
        Choice {
            description: Some(description.into()),
            ..self
        }
    }

    /// A quiet symbol at its row's end, in the list only: a device's crossed-out mic.
    #[must_use]
    pub fn trailing(self, icon: Icon) -> Self {
        Choice {
            trailing: Some(icon),
            ..self
        }
    }
}

/// What a select sends its app ([`Act`]) as a message of the app's.
type OnAct<'a, M> = Rc<dyn Fn(Act) -> M + 'a>;

/// A select drawn open in the flow of a page, for a sample of it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Drawn {
    /// How far open, 0 to 1.
    way: f32,
    up: bool,
}

/// A select, built up then drawn with [`Select::view`].
pub struct Select<'a, M> {
    choices: Vec<Choice>,
    picked: Option<usize>,
    placeholder: String,
    icon: Option<Icon>,
    inline: bool,
    size: ControlSize,
    focused: bool,
    preview: Option<Preview>,
    list: List,
    drawn: Option<Drawn>,
    under: Under<'a>,
    on_act: Option<OnAct<'a, M>>,
}

impl<M> fmt::Debug for Select<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Select")
            .field("choices", &self.choices)
            .field("picked", &self.picked)
            .field("inline", &self.inline)
            .field("list", &self.list)
            .finish_non_exhaustive()
    }
}

/// A select of `choices`, the one at `picked` picked: a field's box as wide as its room.
#[must_use]
pub fn select<'a, M>(choices: impl IntoIterator<Item = Choice>, picked: Option<usize>) -> Select<'a, M> {
    Select {
        choices: choices.into_iter().collect(),
        picked,
        placeholder: String::new(),
        icon: None,
        inline: false,
        size: ControlSize::Md,
        focused: false,
        preview: None,
        list: List::default(),
        drawn: None,
        under: Under::Compositor,
        on_act: None,
    }
}

impl<'a, M: Clone + 'a> Select<'a, M> {
    /// What it shows while nothing is picked.
    #[must_use]
    pub fn placeholder(self, placeholder: impl Into<String>) -> Self {
        Select {
            placeholder: placeholder.into(),
            ..self
        }
    }

    /// A symbol before the value, where the pick has none of its own.
    #[must_use]
    pub fn icon(self, icon: Icon) -> Self {
        Select {
            icon: Some(icon),
            ..self
        }
    }

    /// Its words and a chevron alone, in a line of text.
    #[must_use]
    pub fn inline(self) -> Self {
        Select { inline: true, ..self }
    }

    #[must_use]
    pub fn size(self, size: ControlSize) -> Self {
        Select { size, ..self }
    }

    /// Whether the keyboard is on it.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Select { focused, ..self }
    }

    /// Shown hovered or pressed whatever the pointer does: the specimen's view of them.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Select {
            preview: Some(preview),
            ..self
        }
    }

    /// What its list is doing.
    #[must_use]
    pub fn list(self, list: &List) -> Self {
        Select {
            list: list.clone(),
            ..self
        }
    }

    /// Drawn open in the page's flow, the option at `at` highlighted, its list taking its room: a
    /// sample of it.
    #[must_use]
    pub fn drawn_open(self, at: usize) -> Self {
        let mut list = List::default();
        list.act(Act::Open(at));
        Select {
            list,
            drawn: Some(Drawn { way: 1.0, up: false }),
            ..self
        }
    }

    /// Drawn growing upward ([`Select::drawn_open`]).
    #[must_use]
    pub fn drawn_up(self, at: usize) -> Self {
        let mut drawn = self.drawn_open(at);
        drawn.drawn = Some(Drawn { way: 1.0, up: true });
        drawn
    }

    /// Drawn as it ends folding ([`Select::drawn_open`]): its box alone.
    #[must_use]
    pub fn drawn_folded(self) -> Self {
        let mut drawn = self.drawn_open(0);
        drawn.drawn = Some(Drawn { way: 0.0, up: false });
        drawn
    }

    /// Its list opens over the window's own content, as `snapshot` caught it
    /// ([`crate::elevation::snapshot`]). Until the snapshot is there, `None`, it stays shut.
    #[must_use]
    pub fn over_window(self, snapshot: Option<&'a Snapshot>) -> Self {
        Select {
            under: Under::Window(snapshot),
            ..self
        }
    }

    /// `on_act` with each thing the pointer does; a select without it is disabled.
    #[must_use]
    pub fn on_act(self, on_act: impl Fn(Act) -> M + 'a) -> Self {
        Select {
            on_act: Some(Rc::new(on_act)),
            ..self
        }
    }

    /// Not to be used now, whatever it is given to do.
    #[must_use]
    pub fn disabled(self) -> Self {
        Select { on_act: None, ..self }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        if self.inline {
            self.inline_view(look)
        } else {
            self.field_view(look)
        }
    }

    fn pick(&self) -> Option<&Choice> {
        self.choices.get(self.picked?)
    }

    /// The words it shows: the pick's, or the placeholder.
    fn value(&self) -> String {
        self.pick()
            .map_or_else(|| self.placeholder.clone(), |pick| pick.label.clone())
    }

    /// Whether its list is open, over the window only once its snapshot is there.
    fn open(&self) -> bool {
        self.list.is_open()
            && !matches!(self.under, Under::Window(None))
            && self.drawn.is_none_or(|drawn| drawn.way > 0.0)
    }

    fn variant(&self) -> [&'static str; 3] {
        let icons = self.icon.is_some() || self.choices.iter().any(|choice| choice.icon.is_some());
        let described = self.choices.iter().any(|choice| choice.description.is_some());
        let drawn_open = self.drawn.is_some();
        let words = [
            self.inline.then_some("inline"),
            icons.then_some("icon"),
            described.then_some("two-line"),
            drawn_open.then_some("open"),
            (self.size == ControlSize::Sm).then_some("Sm"),
        ];
        let mut variant = [""; 3];
        for (slot, word) in variant.iter_mut().zip(words.into_iter().flatten()) {
            *slot = word;
        }
        variant
    }

    /// Its options one under the other, `pad` inside their list; none until it first opens.
    fn rows(&self, look: &Look, pad: f32) -> Rows<'a, M> {
        let shown = if self.list.was_open() {
            self.choices.as_slice()
        } else {
            &[]
        };
        let items = shown
            .iter()
            .enumerate()
            .map(|(index, choice)| self.item(look, index, choice));
        Rows::new(items, pad, &self.list, self.picked, self.open(), self.on_act.clone())
    }

    fn item(&self, look: &Look, index: usize, choice: &Choice) -> Element<'a, M> {
        let here = self.list.highlighted() == index;
        let mut item = menu_item(choice.label.clone())
            .picked(self.picked == Some(index))
            .highlighted(here && !self.list.is_pointed());
        if let Some(glyph) = choice.icon {
            item = item.icon(glyph);
        }
        if let Some(description) = &choice.description {
            item = item.description(description.clone());
        }
        if let Some(glyph) = choice.trailing {
            item = item.trailing(glyph);
        }
        if self.list.taken() == Some(index) {
            item = item.preview(Preview::Pressed);
        } else if here && self.list.is_pointed() {
            item = item.preview(Preview::Hovered);
        }
        if let Some(on_act) = &self.on_act {
            item = item.on_press(on_act(Act::Pick(index)));
        }
        item.view(look)
    }

    fn field_view(self, look: &Look) -> Element<'a, M> {
        let fixed = if self.drawn.is_some() {
            Fixed::NONE
        } else {
            Fixed::HEIGHT
        };
        let variant = self.variant();
        let rows = self.rows(look, f32::from(MENU_INSET.px()));
        let surface = glass(look, Radius::Control, Element::<M>::from(widget::Space::new()));
        let surface = match self.under {
            Under::Window(snapshot) => surface.over_window(snapshot),
            Under::Compositor => surface,
        };
        let picker = Picker {
            look: *look,
            head: self.head(look),
            rows: Element::new(rows),
            size: self.size,
            focused: self.focused,
            preview: self.preview,
            open: self.open(),
            taken: self.list.taken().is_some(),
            picked: self.picked,
            drawn: self.drawn,
            glass: Turning::to(&surface),
            on_act: self.on_act,
        };
        probe::component("Select", variant, fixed, Element::new(picker))
    }

    /// The value row: its symbol, its words and its chevron.
    fn head(&self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let (ink, muted) = if self.on_act.is_none() {
            let grey = color::alpha(c.on_surface, Opacity::DisabledContent.value());
            (grey, grey)
        } else if self.pick().is_none() {
            (c.on_surface_variant, c.on_surface_variant)
        } else {
            (c.on_surface, c.on_surface_variant)
        };
        let style = self.size.style();
        let mark = style.icon();
        let mut parts = row(look, Space::S8).center().width(Extent::Fill);
        if let Some(glyph) = self.pick().and_then(|pick| pick.icon).or(self.icon) {
            parts = parts.push(icon(look, glyph, mark, muted));
        }
        let words = snap(look.scale, line(self.value(), style, ink));
        let parts = parts.push(widget::container(words).width(Length::Fill)).push(chevron(
            look,
            mark,
            Some(muted),
            picker::OPENS,
            self.open(),
            &self.list,
        ));
        widget::container(middle(look.scale, parts))
            .width(Length::Fill)
            .height(self.size.height())
            .padding(Inset::x(Space::S12).padding())
            .into()
    }

    fn inline_view(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let variant = self.variant();
        let open = self.open();
        let mark: IconSize = Type::Small.icon();
        let apart = Space::S4;
        let after = f32::from(apart.px() + mark.px());
        let words = row(look, apart)
            .center()
            .push(inked_line_leaving(self.value(), Type::Small, after))
            .push(chevron(
                look,
                mark,
                None,
                crate::fade::Timing::POPOVER,
                open,
                &self.list,
            ));
        let lit = color::recipe(&c, look.mode, &tokens::PRIMARY_LIT);
        let ink = Ink {
            rest: c.on_surface_variant,
            lit,
            lit_off: lit,
        };
        let press = self.on_act.as_ref().map(|on_act| {
            on_act(if self.list.is_open() {
                Act::Close
            } else {
                Act::Open(self.picked.unwrap_or(0))
            })
        });
        let words = control(look, words, Radius::Row, ink)
            .focused(self.focused || open)
            .pin(self.preview.map(Preview::pin))
            .on_press_maybe(press);
        let words = probe::component("Select", variant, Fixed::HEIGHT, words);
        let Some(on_act) = self.on_act.as_ref().filter(|_| self.drawn.is_none()) else {
            return words;
        };
        // The options' words start where the pick's do.
        let symbol = if self.choices.iter().any(|choice| choice.icon.is_some()) {
            SYMBOL.px() + Space::S8.px()
        } else {
            0
        };
        let back = f32::from(MENU_INSET.px() + ITEM_INSET.px() + symbol);
        let taken = self.list.taken().is_some();
        anchored(look, words, self.menu(look), open, on_act(Act::Close))
            .hung(apart, back, taken)
            .into()
    }

    /// An inline select's menu on its popover, which floats by its words while open.
    fn menu(&self, look: &Look) -> Element<'a, M> {
        let rows = self.rows(look, 0.0);
        let card = glass_popover(
            Some(Extent::Fixed(Size::Menu)),
            Inset::all(MENU_INSET),
            Element::new(rows),
        );
        match self.under {
            Under::Window(snapshot) => card.over_window(snapshot),
            Under::Compositor => card,
        }
        .view(look)
    }

    /// An inline select's menu in the page's flow: a sample of it open, under its words.
    #[must_use]
    pub fn drawn_menu(&self, look: &Look) -> Element<'a, M> {
        self.menu(look)
    }
}

#[cfg(test)]
mod tests;
