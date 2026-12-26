//! Banners: a message that matters on the page itself, with what to do about it inside.
//!
//! A banner says something the user must read before going on: what an install is about to erase,
//! a step that needs a reboot, a faster way to do something. Its actions sit inside it, so a
//! destructive one is read with the sentence that names what goes. Every tone is the same flat
//! box; its tone is the rail of neon down its start side.
//!
//! # Owns
//!
//! - [`banner`], a page's, and a small one outside a card; [`line`], the one line inside a card;
//!   both built up with [`Banner`]. [`tip`] and [`tip_line`], the two a tip is.
//! - [`BannerTone`].
//!
//! # Not here
//!
//! - What broke and what to try next, with a log behind it: [`crate::component::error`]. A question
//!   that stops everything: [`crate::component::dialog`].

use iced::Color;
use iced::Element;
use iced::alignment;
use iced::widget;

use crate::component::button_bar::ButtonBar;
use crate::component::keycap;
use crate::component::keycap::sentence;
use crate::component::status::StatusSize;
use crate::component::status::status;
use crate::elevation::above;
use crate::focus::Tone;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::Stack;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::placed;
use crate::text::text;
use crate::tokens;
use crate::tokens::Role;
use crate::tokens::Space;
use crate::tokens::Type;

/// How much a banner matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerTone {
    /// Worth knowing: where an install goes, what a step will do.
    Info,
    /// Worth acting on soon: a battery that may not last, a step left to do.
    Warning,
    /// About to destroy something: a disk about to be erased.
    Danger,
    /// How to do something faster.
    Tip,
}

impl BannerTone {
    pub const ALL: [BannerTone; 4] = [
        BannerTone::Info,
        BannerTone::Warning,
        BannerTone::Danger,
        BannerTone::Tip,
    ];

    /// What its rail and its symbol are lit in.
    fn neon(self) -> Tone {
        match self {
            BannerTone::Info => Tone::Accent,
            BannerTone::Warning => Tone::Warning,
            BannerTone::Danger => Tone::Error,
            BannerTone::Tip => Tone::Cold,
        }
    }

    fn name(self, size: StatusSize) -> &'static str {
        match (self, size) {
            (BannerTone::Info, StatusSize::Regular) => "Info",
            (BannerTone::Info, StatusSize::Small) => "Info Small",
            (BannerTone::Info, StatusSize::Line) => "Info Line",
            (BannerTone::Warning, StatusSize::Regular) => "Warning",
            (BannerTone::Warning, StatusSize::Small) => "Warning Small",
            (BannerTone::Warning, StatusSize::Line) => "Warning Line",
            (BannerTone::Danger, StatusSize::Regular) => "Danger",
            (BannerTone::Danger, StatusSize::Small) => "Danger Small",
            (BannerTone::Danger, StatusSize::Line) => "Danger Line",
            (BannerTone::Tip, StatusSize::Regular) => "Tip",
            (BannerTone::Tip, StatusSize::Small) => "Tip Small",
            (BannerTone::Tip, StatusSize::Line) => "Tip Line",
        }
    }
}

/// What to do about it.
enum Actions<'a, M> {
    None,
    Bar(Box<ButtonBar<'a, M>>),
    Row(Element<'a, M>),
}

/// A banner, built up then drawn with [`Banner::view`].
pub struct Banner<'a, M> {
    tone: BannerTone,
    size: StatusSize,
    glyph: Option<Icon>,
    title: String,
    body: String,
    paragraphs: Vec<String>,
    actions: Actions<'a, M>,
    aside: Option<Element<'a, M>>,
    foot: Option<Element<'a, M>>,
    on: Role,
    /// Its words as they are, a `[…]` in them never a key.
    plain: bool,
}

impl<M> std::fmt::Debug for Banner<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Banner")
            .field("tone", &self.tone)
            .field("size", &self.size)
            .field("title", &self.title)
            .field("body", &self.body)
            .finish_non_exhaustive()
    }
}

/// A page's banner in `tone`: `glyph` beside `title` and `body`, which wrap to the room there is,
/// each `[Key]` in them a keycap. An empty body leaves the title alone, a line tall: a warning that
/// says it all in its title.
pub fn banner<'a, M>(
    tone: BannerTone,
    glyph: Icon,
    title: impl Into<String>,
    body: impl Into<String>,
) -> Banner<'a, M> {
    Banner {
        tone,
        size: StatusSize::Regular,
        glyph: Some(glyph),
        title: title.into(),
        body: body.into(),
        paragraphs: Vec::new(),
        actions: Actions::None,
        aside: None,
        foot: None,
        on: Role::Surface,
        plain: false,
    }
}

/// A banner in `tone` inside a card, under the row it is about: the rail and `said` alone, no box
/// and no title.
pub fn line<'a, M>(tone: BannerTone, said: impl Into<String>) -> Banner<'a, M> {
    Banner {
        size: StatusSize::Line,
        glyph: None,
        ..banner(tone, Icon::Info, "", said)
    }
}

/// A tip outside a card, under a section's heading or alone on a page: how to do something faster,
/// one whole sentence naming its keys as `[Key]` where they fall.
pub fn tip<'a, M: Clone + 'a>(said: impl Into<String>) -> Banner<'a, M> {
    banner(BannerTone::Tip, Icon::Lightbulb, "Tip", said).small()
}

/// A tip inside a card, under the setting it is about.
pub fn tip_line<'a, M: Clone + 'a>(said: impl Into<String>) -> Banner<'a, M> {
    line(BannerTone::Tip, said).symbol(Icon::Lightbulb)
}

impl<'a, M: Clone + 'a> Banner<'a, M> {
    /// Outside a card, under a section's heading or alone on a page.
    #[must_use]
    pub fn small(self) -> Self {
        Banner {
            size: StatusSize::Small,
            ..self
        }
    }

    /// Its symbol: a [`line`] has none unless it is given one.
    #[must_use]
    pub fn symbol(self, glyph: Icon) -> Self {
        Banner {
            glyph: Some(glyph),
            ..self
        }
    }

    /// Its words as they are, a `[…]` in them words and never a key: words from outside, such as a
    /// feed's, which name no keys.
    #[must_use]
    pub fn plain(self) -> Self {
        Banner { plain: true, ..self }
    }

    /// What it lies on, a window's surface unless it is said: its fill is the role above.
    #[must_use]
    pub fn on(self, on: Role) -> Self {
        Banner { on, ..self }
    }

    /// More of the body, a paragraph each, 4 apart: the steps of what to do.
    #[must_use]
    pub fn paragraphs(mut self, paragraphs: impl IntoIterator<Item = String>) -> Self {
        self.paragraphs.extend(paragraphs);
        self
    }

    /// What to do about it: the button bar 16 under the words, across their width, its boxes clear
    /// of the rail.
    #[must_use]
    pub fn actions(self, bar: ButtonBar<'a, M>) -> Self {
        Banner {
            actions: Actions::Bar(Box::new(bar.no_hang())),
            ..self
        }
    }

    /// [`Banner::actions`] with something of its surface's own in the row, as the key the held
    /// button answers to.
    #[must_use]
    pub fn actions_row(self, row: impl Into<Element<'a, M>>) -> Self {
        Banner {
            actions: Actions::Row(row.into()),
            ..self
        }
    }

    /// One button beside the words in place of a bar under them: at their end, 16 from them,
    /// centred against the title and its lines, so it takes no row of its own.
    #[must_use]
    pub fn aside(self, button: impl Into<Element<'a, M>>) -> Self {
        Banner {
            aside: Some(button.into()),
            ..self
        }
    }

    /// A line across the banner's foot, 16 under the rest: how far a held button is.
    #[must_use]
    pub fn foot(self, foot: impl Into<Element<'a, M>>) -> Self {
        Banner {
            foot: Some(foot.into()),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let (tone, size, on) = (self.tone, self.size, self.on);
        let content = match size {
            StatusSize::Regular => self.regular(look),
            StatusSize::Small => self.small_words(look),
            StatusSize::Line => self.one_line(look),
        };
        let shown = status(look, tone.neon(), above(on).of(&look.colors), size, content);
        probe::component("Banner", [tone.name(size), "", ""], Fixed::HOLDS, shown)
    }

    /// The body and its paragraphs, the empty ones left out.
    fn lines(&mut self) -> Vec<String> {
        std::iter::once(std::mem::take(&mut self.body))
            .chain(std::mem::take(&mut self.paragraphs))
            .filter(|said| !said.is_empty())
            .collect()
    }

    fn regular(mut self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let lines = self.lines();
        let plain = self.plain;
        let words = stack(look, Space::S4)
            .width(Extent::Fill)
            .push(worded(look, plain, &self.title, Type::Subheading, c.on_surface))
            .extend(
                lines
                    .iter()
                    .map(|said| worded(look, plain, said, Type::Body, c.on_surface_variant)),
            );
        let mut said = row(look, Space::S16).width(Extent::Fill);
        if let Some(glyph) = self.glyph {
            said = said.push(icon(look, glyph, Type::Subheading.icon(), self.tone.neon().tube(look)));
        }
        let mut said: Element<'a, M> = said.push(words).into();
        if let Some(button) = self.aside.take() {
            said = row(look, Space::S16)
                .center()
                .width(Extent::Fill)
                .push(said)
                .push(button)
                .into();
        }
        let content = stack(look, Space::S16).width(Extent::Fill).push(said);
        self.under(look, content)
    }

    fn small_words(mut self, look: &Look) -> Element<'a, M> {
        let tone = self.tone.neon().tube(look);
        let lines = self.lines();
        let plain = self.plain;
        let mut head = row(look, Space::S8).center();
        if let Some(glyph) = self.glyph {
            head = head.push(icon(look, glyph, Type::Label.icon(), tone));
        }
        let said = stack(look, Space::S4)
            .width(Extent::Fill)
            .push(head.push(text(std::mem::take(&mut self.title), Type::Label, tone)))
            .extend(
                lines
                    .iter()
                    .map(|said| worded(look, plain, said, Type::Small, look.colors.on_surface_variant)),
            );
        let content = stack(look, Space::S12).width(Extent::Fill).push(said);
        self.under(look, content)
    }

    fn one_line(self, look: &Look) -> Element<'a, M> {
        let even = if self.plain { keycap::even } else { keycap::keyed };
        let said = even(look, &self.body, Type::Small, look.colors.on_surface_variant);
        let mut line = row(look, Space::S8).width(Extent::Fill);
        if let Some(glyph) = self.glyph {
            // Two device pixels shorter than a line: a symbol's ink is heaviest at its foot, and set
            // dead on the line's middle it looks low beside the words.
            let tall = f32::from(tokens::Size::Keycap.px() + Space::S4.px()) - 2.0 * look.hairline();
            let symbol = icon(look, glyph, Type::Small.icon(), self.tone.neon().tube(look));
            let slot = widget::container(symbol)
                .center_y(tall)
                .align_x(alignment::Horizontal::Left);
            line = line.push(placed(look.scale, slot));
        }
        line.push(said).into()
    }

    /// `content`, then its actions and its foot under it.
    fn under(self, look: &Look, mut content: Stack<'a, M>) -> Element<'a, M> {
        match self.actions {
            Actions::None => {}
            Actions::Bar(bar) => content = content.push(bar.view(look)),
            Actions::Row(row) => content = content.push(row),
        }
        if let Some(foot) = self.foot {
            content = content.push(foot);
        }
        content.into()
    }
}

/// `words` as a banner's line: as they are when it is `plain`, else naming keys as `[Key]`.
fn worded<'a, M: 'a>(look: &Look, plain: bool, words: &str, style: Type, color: Color) -> Element<'a, M> {
    if plain {
        text(words.to_owned(), style, color)
    } else {
        sentence(look, words, style, color)
    }
}
