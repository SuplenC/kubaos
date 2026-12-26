//! Pictures that never move what is around them: a box of a fixed aspect ratio, reserved before the
//! picture has loaded, with a placeholder in it until then.
//!
//! A picture sized by its own pixels is nothing tall until it decodes, then pushes everything after
//! it down: a grid of thumbnails jumps as each arrives. [`media`] takes its height from its width
//! and an [`Aspect`] token instead, so the box is the same before and after the load.
//!
//! # Owns
//!
//! - [`media`], a picture or its placeholder in a box of an aspect ratio, built up with [`Media`];
//!   [`Picture`], where the picture is.
//!
//! # Not here
//!
//! - Decoding and caching pictures: the app's, which hands over a handle once one is ready.

use std::fmt;
use std::marker::PhantomData;

use iced::Background;
use iced::Color;
use iced::ContentFit;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::widget;
use iced::widget::container;
use iced::widget::image;

use crate::color;
use crate::component::skeleton;
use crate::layout::stack;
use crate::look::Corner;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::scale::Scale;
use crate::text::text;
use crate::tokens;
pub use crate::tokens::Aspect;
use crate::tokens::Opacity;
use crate::tokens::Space;
use crate::tokens::Type;

/// Where a media box's picture is. An `Option` of a handle is one: none yet is on its way.
#[derive(Debug, Clone, Default)]
pub enum Picture {
    /// On its way: the placeholder breathes.
    #[default]
    Loading,
    Loaded(image::Handle),
    /// It can't be read: the placeholder stays, held still.
    Broken,
}

impl From<Option<image::Handle>> for Picture {
    fn from(handle: Option<image::Handle>) -> Self {
        handle.map_or(Picture::Loading, Picture::Loaded)
    }
}

/// A picture in its box, built by [`media`]; it becomes an [`Element`].
pub struct Media<'a, M> {
    look: Look,
    picture: Picture,
    aspect: Aspect,
    corner: Corner,
    caption: Option<String>,
    dimmed: bool,
    message: PhantomData<fn() -> &'a M>,
}

impl<M> fmt::Debug for Media<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Media")
            .field("picture", &self.picture)
            .field("aspect", &self.aspect)
            .field("corner", &self.corner)
            .field("caption", &self.caption)
            .field("dimmed", &self.dimmed)
            .finish_non_exhaustive()
    }
}

/// `picture` filling a box as wide as the room (a thumbnail's width where the room has no end) and
/// as tall as `aspect` makes it, cut to cover it, with `corner`'s radius; without a picture yet,
/// the box holds a block skeleton of its own. Its height lands on a whole device pixel, so what
/// follows it does too.
pub fn media<'a, M: 'a>(
    look: &Look,
    picture: impl Into<Picture>,
    aspect: Aspect,
    corner: impl Into<Corner>,
) -> Media<'a, M> {
    Media {
        look: *look,
        picture: picture.into(),
        aspect,
        corner: corner.into(),
        caption: None,
        dimmed: false,
        message: PhantomData,
    }
}

impl<'a, M: 'a> Media<'a, M> {
    /// A line about the picture, [`Space::S8`] under the box and wrapping in its width.
    #[must_use]
    pub fn caption(self, caption: impl Into<String>) -> Self {
        Media {
            caption: Some(caption.into()),
            ..self
        }
    }

    /// Whether it is of a control that can't be used now: the picture and the caption at the
    /// disabled opacity, and the placeholder the disabled container.
    #[must_use]
    pub fn dimmed(self, dimmed: bool) -> Self {
        Media { dimmed, ..self }
    }
}

impl<'a, M: 'a> From<Media<'a, M>> for Element<'a, M> {
    fn from(media: Media<'a, M>) -> Self {
        let Media {
            look,
            picture,
            aspect,
            corner,
            caption,
            dimmed,
            message: _,
        } = media;
        let c = look.colors;
        let filled = |colour: Color| {
            widget::container(widget::Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_theme| container::Style {
                    background: Some(Background::Color(colour)),
                    border: iced::Border::default().rounded(radius(corner)),
                    ..container::Style::default()
                })
        };
        let inner: Element<'a, M> = match picture {
            Picture::Loaded(handle) => widget::image(handle)
                .opacity(if dimmed { Opacity::DisabledContent.value() } else { 1.0 })
                .content_fit(ContentFit::Cover)
                .width(Length::Fill)
                .height(Length::Fill)
                .border_radius(radius(corner))
                .into(),
            Picture::Loading | Picture::Broken if dimmed => {
                filled(color::alpha(c.on_surface, Opacity::DisabledContainer.value())).into()
            }
            Picture::Loading => skeleton::glass(&look, Length::Fill, Length::Fill, corner),
            Picture::Broken => filled(skeleton::at_rest(&look)).into(),
        };
        let framed = Element::new(Framed {
            content: inner,
            aspect,
            scale: look.scale,
        });
        let view = probe::component("Media", ["", "", ""], Fixed::NONE, framed);
        let Some(caption) = caption else {
            return view;
        };
        let ink = if dimmed {
            color::alpha(c.on_surface, Opacity::DisabledContent.value())
        } else {
            c.on_surface_variant
        };
        stack(&look, Space::S8)
            .push(view)
            .push(text(caption, Type::Small, ink))
            .into()
    }
}

/// The height of a box `width` wide at `aspect`, down to the 4 px grid, so it lands on whole device
/// pixels at every scale. Boxes side by side in a grid, whose columns differ by a device pixel at
/// most, then come out one height, and what sits on their foot lines up across the row.
pub fn height(width: f32, aspect: Aspect, _scale: Scale) -> f32 {
    let [w, h] = aspect.ratio();
    let grid = f32::from(tokens::GRID);
    (width * f32::from(h) / f32::from(w) / grid).floor() * grid
}

/// A box as wide as the room and as tall as its aspect makes it, its content laid out to fill it.
struct Framed<'a, M> {
    content: Element<'a, M>,
    aspect: Aspect,
    scale: Scale,
}

impl<M> Widget<M, Theme, Renderer> for Framed<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        // In a parent with no end across (a shrinking row, a sideways scroll) the room is
        // infinite, and so would the height be: the box then takes a thumbnail's width.
        let room = limits.width(Length::Fill).max().width;
        let width = if room.is_finite() {
            room
        } else {
            f32::from(crate::tokens::Size::ThumbnailWidth.px())
        };
        let size = Size::new(width, height(width, self.aspect, self.scale));
        let node =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &layout::Limits::new(size, size));
        layout::Node::with_children(size, vec![node])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let Some(content) = layout.children().next() else {
            return;
        };
        let widget = &mut self.content;
        operation.traverse(&mut |operation| {
            widget
                .as_widget_mut()
                .operate(&mut tree.children[0], content, renderer, operation);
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
        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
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
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, content, cursor, viewport);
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
        let content = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], content, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
