//! An item's light: what it looks like lit, laid over what it looks like at rest and faded in as
//! one picture as the keyboard reaches it, and out as it leaves, over `short` on `standard`.
//!
//! # Owns
//!
//! - [`lighting`], the item and its lit face laid out as one.
//!
//! # Not here
//!
//! - Which item is lit: the app's. The item and its inks: [`super::MenuItem`].

use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::window;

use crate::color;
use crate::component::Shade;
use crate::fade;
use crate::focus::Light;
use crate::look::Corner;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Motion;
use crate::motion::Tween;
use crate::tokens::Duration;
use crate::tokens::Easing;

/// What a lit item lies on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::component) struct Fill {
    pub rest: Color,
    /// Pressed, over `micro`.
    pub pressed: Color,
    pub corner: Corner,
}

/// `item`, an item at rest, with `copy` (its content in its lit ink, on `fill`) over it while
/// `lit`. Only `item` takes input and reports its boxes; its lit face is paint. `pressed` shows it
/// pressed whatever the pointer does. `shade` is its state layer, under its content and over
/// `fill`, for an item that has none laid over it.
pub(in crate::component) fn lighting<'a, M: 'a>(
    look: &Look,
    item: Element<'a, M>,
    copy: Element<'a, M>,
    fill: Fill,
    lit: bool,
    pressed: bool,
    shade: Option<Shade>,
) -> Element<'a, M> {
    Element::new(Lighting {
        item,
        copy,
        fill,
        lit,
        pressed,
        shade,
        motion: look.motion,
    })
}

struct Lighting<'a, M> {
    item: Element<'a, M>,
    copy: Element<'a, M>,
    fill: Fill,
    lit: bool,
    pressed: bool,
    shade: Option<Shade>,
    motion: Motion,
}

struct State {
    light: Light,
    press: Tween,
    /// How much of the state layer shows.
    shaded: Tween,
    /// The pointer went down on the item and hasn't come up.
    down: bool,
    over: bool,
}

impl<M> Lighting<'_, M> {
    fn pressing(&self, state: &State) -> f32 {
        f32::from(u8::from(self.pressed || state.down && state.over))
    }

    fn shading(&self, over: bool, down: bool) -> f32 {
        self.shade.map_or(0.0, |shade| shade.opacity(over, down))
    }
}

impl<M> Widget<M, Theme, Renderer> for Lighting<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    // An item lit from the start, the first of a menu as it opens, is lit at once.
    fn state(&self) -> tree::State {
        tree::State::new(State {
            light: Light::new(self.lit, Instant::now()),
            press: Tween::new(f32::from(u8::from(self.pressed)), Duration::Micro, Easing::Standard),
            shaded: Tween::new(self.shading(false, false), Duration::Micro, Easing::Standard),
            down: false,
            over: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.item), Tree::new(&self.copy)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        let now = Instant::now();
        let pressing = self.pressing(state);
        state.light.to(self.lit, self.motion, now);
        state.press.to(pressing, now);
        let shading = self.shading(state.over, state.down);
        state.shaded.to(shading, now);
        tree.diff_children(&[&self.item, &self.copy].map(Element::as_widget));
    }

    fn size(&self) -> Size<Length> {
        self.item.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.item.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let item = self
            .item
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        // The copy is laid out in exactly the item's box, so its words sit on the item's own.
        let exact = layout::Limits::new(item.size(), item.size());
        let copy = self
            .copy
            .as_widget_mut()
            .layout(&mut tree.children[1], renderer, &exact);
        layout::Node::with_children(item.size(), vec![item, copy])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(item) = layout.children().next() {
            self.item
                .as_widget_mut()
                .operate(&mut tree.children[0], item, renderer, operation);
        }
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
        let state = tree.state.downcast_mut::<State>();
        state.over = cursor.is_over(layout.bounds());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if state.over => state.down = true,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => state.down = false,
            Event::Window(window::Event::RedrawRequested(at))
                if state.light.moving(self.motion, *at) || state.press.moving(*at) || state.shaded.moving(*at) =>
            {
                shell.request_redraw();
            }
            _ => {}
        }
        let pressing = self.pressing(state);
        if (pressing - state.press.target()).abs() > f32::EPSILON {
            state.press.to(pressing, Instant::now());
            shell.request_redraw();
        }
        let shading = self.shading(state.over, state.down);
        if (shading - state.shaded.target()).abs() > f32::EPSILON {
            state.shaded.to(shading, Instant::now());
            shell.request_redraw();
        }
        if let Some(item) = layout.children().next() {
            self.item.as_widget_mut().update(
                &mut tree.children[0],
                event,
                item,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |item| {
                self.item
                    .as_widget()
                    .mouse_interaction(&tree.children[0], item, cursor, viewport, renderer)
            })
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
        let mut parts = layout.children();
        let (Some(item), Some(copy)) = (parts.next(), parts.next()) else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        let now = Instant::now();
        let light = state.light.value(self.motion, now);
        let bounds = layout.bounds();
        let shaded = state.shaded.value(now);
        let shade = |renderer: &mut Renderer| {
            if let Some(shade) = self.shade {
                shade.draw(renderer, bounds, self.fill.corner, shaded);
            }
        };
        // Lit right through, it is drawn alone: the edges of the words under it would show.
        if light < 1.0 {
            shade(renderer);
            self.item
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, item, cursor, viewport);
        }
        let Some(clip) = bounds.expand(1.0).intersection(viewport) else {
            return;
        };
        fade::group(renderer, clip, light, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border::default().rounded(radius(self.fill.corner)),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(color::mix(self.fill.rest, self.fill.pressed, state.press.value(now))),
            );
            shade(renderer);
            self.copy
                .as_widget()
                .draw(&tree.children[1], renderer, theme, style, copy, cursor, viewport);
        });
    }
}
