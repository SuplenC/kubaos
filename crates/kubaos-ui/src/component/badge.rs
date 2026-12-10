//! Badges: a count, or a dot, over an icon's corner, saying what is new about it; and a symbol
//! with one.
//!
//! # Owns
//!
//! - [`badge`], [`accent_badge`] and [`meaning_badge`], the [`Meaning`]s a dot can be in, and
//!   [`MOST`], the most one counts to.
//! - [`badged_icon`], a symbol with a [`Mark`] on its corner.
//!
//! # Not here
//!
//! - The icon tile a badge can sit on: [`crate::component::icon_tile`].

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size as IcedSize;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::mouse;
use iced::widget;
use iced::widget::container;

use crate::icon;
use crate::icon::Icon;
use crate::layout::Inset;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::scale::Scale;
use crate::snap::centre_x;
use crate::snap::snap;
use crate::text::text;
use crate::tokens::IconSize;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// The most a badge counts to; past it, it reads as this and a plus.
pub const MOST: u32 = 99;

/// A fixed meaning of the palette a badge can be in besides the error's, each only as a dot: it
/// has no `on_*` colour a count could be drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Meaning {
    Success,
    Warning,
    /// Something shared off the machine.
    Sharing,
    /// The microphone heard: an app records from it.
    Microphone,
    /// A recording running.
    Recording,
}

impl Meaning {
    fn word(self) -> &'static str {
        match self {
            Meaning::Success => "success",
            Meaning::Warning => "warning",
            Meaning::Sharing => "sharing",
            Meaning::Microphone => "microphone",
            Meaning::Recording => "recording",
        }
    }

    fn color(self, look: &Look) -> Color {
        let c = look.colors;
        match self {
            Meaning::Success => c.success,
            Meaning::Warning => c.warning,
            Meaning::Sharing => c.sharing,
            Meaning::Microphone => c.microphone,
            Meaning::Recording => c.recording,
        }
    }
}

/// A badge: `count` in a pill a line of label text tall, or a dot when there is no count, in the
/// error colour so it reads over any icon. One digit makes a circle; more pad 4 either side.
pub fn badge<'a, M: 'a>(look: &Look, count: Option<u32>) -> Element<'a, M> {
    let c = look.colors;
    drawn(look, count, c.error, c.on_error, "")
}

/// A [`badge`] in the accent: something unread rather than something wrong, as an unread
/// notification's dot on its tile.
pub fn accent_badge<'a, M: 'a>(look: &Look, count: Option<u32>) -> Element<'a, M> {
    let c = look.colors;
    drawn(look, count, c.primary, c.on_primary, "accent")
}

/// A dot in a fixed meaning: something shared, the microphone heard, a recording running.
pub fn meaning_badge<'a, M: 'a>(look: &Look, meaning: Meaning) -> Element<'a, M> {
    let fill = meaning.color(look);
    drawn(look, None, fill, fill, meaning.word())
}

/// A badge in `fill`, its count in `ink`, with `tone` after its kind in its variant.
fn drawn<'a, M: 'a>(look: &Look, count: Option<u32>, fill: Color, ink: Color, tone: &'static str) -> Element<'a, M> {
    let pill_style = move |_theme: &iced::Theme| container::Style {
        background: Some(Background::Color(fill)),
        border: Border::default().rounded(radius(Radius::Full)),
        ..container::Style::default()
    };
    let Some(n) = count else {
        let side = f32::from(Size::BadgeDot.px());
        let dot = widget::container(widget::Space::new())
            .width(side)
            .height(side)
            .style(pill_style);
        return probe::component("Badge", ["dot", tone, ""], Fixed::HEIGHT, dot);
    };
    let words = if n > MOST { format!("{MOST}+") } else { n.to_string() };
    let height = f32::from(Size::Badge.px());
    let label = snap(look.scale, text(words, Type::Label, ink));
    let pill = if n < 10 {
        widget::container(centre_x(look.scale, label)).width(height)
    } else {
        widget::container(label).padding(Inset::x(Space::S4).padding())
    };
    let view = pill.height(height).style(pill_style);
    probe::overhanging("Badge", ["count", tone, ""], Fixed::HEIGHT, view)
}

/// What a [`badged_icon`]'s badge says: a count, or a dot for none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// [`badge`]: something wrong, or waiting.
    Error(Option<u32>),
    /// [`accent_badge`]: something unread.
    Accent(Option<u32>),
    /// [`meaning_badge`]: only a dot.
    Meaning(Meaning),
}

impl Mark {
    fn view<'a, M: 'a>(self, look: &Look) -> Element<'a, M> {
        match self {
            Mark::Error(count) => badge(look, count),
            Mark::Accent(count) => accent_badge(look, count),
            Mark::Meaning(meaning) => meaning_badge(look, meaning),
        }
    }

    fn kind(self) -> &'static str {
        match self {
            Mark::Error(Some(_)) | Mark::Accent(Some(_)) => "count",
            Mark::Error(None) | Mark::Accent(None) | Mark::Meaning(_) => "dot",
        }
    }
}

/// `glyph` at `size` (the bar's 16, or a row's 20 or 24) in `color`, with `mark`'s badge centred
/// on its top right corner. Its box is the symbol's height; while a badge shows, it takes the half
/// of the badge past the symbol as room on both sides, so the badge keeps the row's gap from the
/// symbol beside it and the symbol stays centred. The badge hangs past the box's top, so no
/// ancestor may clip to it.
pub fn badged_icon<'a, M: 'a>(
    look: &Look,
    glyph: Icon,
    size: IconSize,
    color: Color,
    mark: Option<Mark>,
) -> Element<'a, M> {
    let kind = mark.map_or("", Mark::kind);
    let view: Element<'a, M> = Element::new(Badged {
        symbol: icon::icon(look, glyph, size, color),
        side: f32::from(size.px()),
        badge: mark.map(|mark| mark.view(look)),
        scale: look.scale,
    });
    probe::component("BadgedIcon", [kind, icon::size_word(size), ""], Fixed::HEIGHT, view)
}

/// A symbol and the badge on its corner, laid out by [`badged_icon`].
struct Badged<'a, M> {
    symbol: Element<'a, M>,
    /// The symbol's side, in logical pixels.
    side: f32,
    badge: Option<Element<'a, M>>,
    scale: Scale,
}

impl<'a, M> Badged<'a, M> {
    fn parts(&self) -> impl Iterator<Item = &Element<'a, M>> {
        std::iter::once(&self.symbol).chain(&self.badge)
    }

    fn parts_mut(&mut self) -> impl Iterator<Item = &mut Element<'a, M>> {
        std::iter::once(&mut self.symbol).chain(&mut self.badge)
    }
}

impl<M> Widget<M, Theme, Renderer> for Badged<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.parts().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let parts: Vec<_> = self.parts().collect();
        tree.diff_children(&parts);
    }

    fn size(&self) -> IcedSize<Length> {
        IcedSize::new(Length::Shrink, Length::Fixed(self.side))
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, _limits: &layout::Limits) -> layout::Node {
        let side = self.side;
        let mut trees = tree.children.iter_mut();
        let mut lay = |part: &mut Element<'_, M>, limits: layout::Limits| {
            trees
                .next()
                .map(|tree| part.as_widget_mut().layout(tree, renderer, &limits))
        };
        let square = layout::Limits::new(IcedSize::ZERO, IcedSize::new(side, side));
        let symbol = lay(&mut self.symbol, square).unwrap_or_default();
        let Some(badge) = self.badge.as_mut().and_then(|badge| lay(badge, layout::Limits::NONE)) else {
            return layout::Node::with_children(IcedSize::new(side, side), vec![symbol]);
        };
        let size = badge.size();
        let overhang = self.scale.snap_up(size.width / 2.0);
        let at = Point::new(
            self.scale.snap(overhang + side - size.width / 2.0),
            self.scale.snap(-size.height / 2.0),
        );
        layout::Node::with_children(
            IcedSize::new(side + overhang * 2.0, side),
            vec![symbol.move_to(Point::new(overhang, 0.0)), badge.move_to(at)],
        )
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((part, tree), layout) in self.parts_mut().zip(&mut tree.children).zip(layout.children()) {
                part.as_widget_mut().operate(tree, layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        for ((part, tree), layout) in self.parts_mut().zip(&mut tree.children).zip(layout.children()) {
            part.as_widget_mut()
                .update(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for ((part, tree), layout) in self.parts().zip(&tree.children).zip(layout.children()) {
            part.as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        // Neither a symbol nor a badge has an overlay; the symbol's stands for both.
        let content = layout.children().next()?;
        self.symbol
            .as_widget_mut()
            .overlay(&mut tree.children[0], content, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
