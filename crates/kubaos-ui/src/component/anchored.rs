//! A popover by its anchor: floating over the window `space.s8` off the control that opens it.
//!
//! # Owns
//!
//! - [`anchored`], a control with the popover it opens (built up with [`Anchored`]), and the
//!   floating that the shortcuts' popover shares ([`Card`], [`Stand`]).
//!
//! # Not here
//!
//! - Whether it is open, Esc, and where the keyboard goes as it closes: the app's.
//! - The popover's surface and what it holds: [`crate::component::menu`].

use std::time::Instant;

use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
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
use iced::advanced::widget::tree;
use iced::window;

use crate::component::select::starts;
use crate::elevation;
use crate::fade;
use crate::fade::Fade;
use crate::fade::Timing;
use crate::look::Look;
use crate::motion::Motion;
use crate::scale::Scale;
use crate::tokens::Space;

/// `control` with `popover` floating off it while `open`: 8 above it, centred across it and held
/// inside the window; below it where there is no room above. A press outside both asks for
/// `on_close`.
///
/// It fades in as it opens, `open` from the frame its glass has its snapshot, and out as it
/// closes, so `popover` is given whether it is open or not, its snapshot kept until it next opens.
/// On its way out it takes no input.
pub fn anchored<'a, M: Clone + 'a>(
    look: &Look,
    control: impl Into<Element<'a, M>>,
    popover: impl Into<Element<'a, M>>,
    open: bool,
    on_close: M,
) -> Anchored<'a, M> {
    Anchored {
        control: control.into(),
        popover: popover.into(),
        open,
        on_close,
        stand: Stand {
            above: true,
            across: Across::Centred,
            apart: Space::S8,
            margin: None,
        },
        taken: false,
        scale: look.scale,
        motion: look.motion,
    }
}

/// A control with the popover it opens, built by [`anchored`].
pub struct Anchored<'a, M> {
    control: Element<'a, M>,
    popover: Element<'a, M>,
    open: bool,
    on_close: M,
    stand: Stand,
    /// It closes over a pick.
    taken: bool,
    scale: Scale,
    motion: Motion,
}

impl<M> std::fmt::Debug for Anchored<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Anchored")
            .field("open", &self.open)
            .field("stand", &self.stand)
            .finish_non_exhaustive()
    }
}

impl<M> Anchored<'_, M> {
    /// Below its control, or above it where there is no room below: a control at the window's top.
    #[must_use]
    pub fn below(mut self) -> Self {
        self.stand.above = false;
        self
    }

    /// `apart` under its control, or over it where there is no room below, from `back` before the
    /// control's start: an inline select's menu. Once something in it is `taken` it closes only
    /// after that has shown pressed.
    #[must_use]
    pub(crate) fn hung(mut self, apart: Space, back: f32, taken: bool) -> Self {
        self.stand = Stand {
            above: false,
            across: Across::Start { back },
            apart,
            margin: None,
        };
        self.taken = taken;
        self
    }

    /// Held `margin` in from the window's sides: its room's padding.
    #[must_use]
    pub fn margin(mut self, margin: Space) -> Self {
        self.stand.margin = Some(margin);
        self
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Anchored<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Fade>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Fade::new(Timing::POPOVER, self.open))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.control), Tree::new(&self.popover)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state
            .downcast_mut::<Fade>()
            .to(self.open, self.motion, starts(self.open, self.taken, self.motion));
        tree.diff_children(&[&self.control, &self.popover].map(Element::as_widget));
    }

    fn size(&self) -> Size<Length> {
        self.control.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.control
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.control
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        if let Event::Window(window::Event::RedrawRequested(at)) = event
            && tree.state.downcast_ref::<Fade>().moving(self.motion, *at)
        {
            shell.request_redraw();
        }
        self.control.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.control
            .as_widget()
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
        self.control
            .as_widget()
            .draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let anchor = layout.bounds() + translation;
        let opacity = tree.state.downcast_ref::<Fade>().value(self.motion, Instant::now());
        let [control_tree, popover_tree] = &mut tree.children[..] else {
            return None;
        };
        let inner = self
            .control
            .as_widget_mut()
            .overlay(control_tree, layout, renderer, viewport, translation);
        let popover = (self.open || opacity > 0.0).then(|| {
            overlay::Element::new(Box::new(Card {
                content: &mut self.popover,
                tree: popover_tree,
                anchor,
                stand: self.stand,
                scale: self.scale,
                opacity,
                inert: !self.open,
                on_outside: self.open.then(|| self.on_close.clone()),
            }))
        });
        let all: Vec<_> = inner.into_iter().chain(popover).collect();
        (!all.is_empty()).then(|| overlay::Group::with_children(all).overlay())
    }
}

impl<'a, M: Clone + 'a> From<Anchored<'a, M>> for Element<'a, M> {
    fn from(anchored: Anchored<'a, M>) -> Self {
        Element::new(anchored)
    }
}

/// How a card stands across its anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Across {
    /// From `back` before its anchor's start.
    Start { back: f32 },
    /// Centred on it.
    Centred,
}

/// Where a card stands off its anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Stand {
    /// Above the anchor, or below it; the other where the window has no room for it there.
    above: bool,
    across: Across,
    /// How far off its edge.
    apart: Space,
    /// How far in from the window's sides it is held.
    margin: Option<Space>,
}

impl Stand {
    /// Above its anchor, from its start.
    pub(crate) const START: Stand = Stand {
        above: true,
        across: Across::Start { back: 0.0 },
        apart: Space::S8,
        margin: None,
    };

    /// Where a card `size` big stands off `anchor` in a window `window` big, on whole device
    /// pixels.
    fn place(self, anchor: Rectangle, size: Size, window: Size, scale: Scale) -> Point {
        let apart = f32::from(self.apart.px());
        let above = anchor.y - apart - size.height;
        let below = anchor.y + anchor.height + apart;
        let y = match self.above {
            true if above < 0.0 => below,
            false if below + size.height > window.height && above >= 0.0 => above,
            true => above,
            false => below,
        };
        let x = match self.across {
            Across::Start { back } => anchor.x - back,
            Across::Centred => anchor.x + (anchor.width - size.width) / 2.0,
        };
        let margin = self.margin.map_or(0.0, |margin| f32::from(margin.px()));
        let most = (window.width - margin - size.width).max(margin);
        Point::new(scale.snap(x).clamp(margin, most), scale.snap(y).max(0.0))
    }
}

/// A card floating over the window by its anchor.
pub(crate) struct Card<'a, 'b, M> {
    pub content: &'b mut Element<'a, M>,
    pub tree: &'b mut Tree,
    /// The anchor's bounds on the window.
    pub anchor: Rectangle,
    pub stand: Stand,
    pub scale: Scale,
    /// How much of it shows.
    pub opacity: f32,
    /// Takes no input: a tooltip, or a popover fading out.
    pub inert: bool,
    /// Asked for on a press outside the card and its anchor: a popover's close.
    pub on_outside: Option<M>,
}

impl<M: Clone> overlay::Overlay<M, Theme, Renderer> for Card<'_, '_, M> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let node = self
            .content
            .as_widget_mut()
            .layout(self.tree, renderer, &layout::Limits::new(Size::ZERO, bounds));
        let size = node.size();
        let size = Size::new(self.scale.snap_up(size.width), self.scale.snap_up(size.height));
        let at = self.stand.place(self.anchor, size, bounds, self.scale);
        layout::Node::with_children(size, vec![node]).move_to(at)
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
    ) {
        if let Some(on_outside) = &self.on_outside
            && let Event::Mouse(mouse::Event::ButtonPressed(_)) = event
            && !cursor.is_over(layout.bounds())
            && !cursor.is_over(self.anchor)
        {
            shell.publish(on_outside.clone());
        }
        if self.inert {
            return;
        }
        if let Some(card) = layout.children().next() {
            self.content.as_widget_mut().update(
                self.tree,
                event,
                card,
                cursor,
                renderer,
                clipboard,
                shell,
                &Rectangle::with_size(Size::INFINITE),
            );
        }
    }

    fn mouse_interaction(&self, layout: Layout<'_>, cursor: mouse::Cursor, renderer: &Renderer) -> mouse::Interaction {
        if self.inert {
            return mouse::Interaction::default();
        }
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |card| {
                self.content.as_widget().mouse_interaction(
                    self.tree,
                    card,
                    cursor,
                    &Rectangle::with_size(Size::INFINITE),
                    renderer,
                )
            })
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let Some(card) = layout.children().next() else {
            return;
        };
        let bounds = layout.bounds().expand(elevation::SHADOW_REACH);
        fade::group(renderer, bounds, self.opacity, |renderer| {
            self.content.as_widget().draw(
                self.tree,
                renderer,
                theme,
                style,
                card,
                cursor,
                &Rectangle::with_size(Size::INFINITE),
            );
        });
    }
}

#[cfg(test)]
mod tests;
