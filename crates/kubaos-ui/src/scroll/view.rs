//! What a scroll is on the window: its content laid out past its box, its fades and its
//! thumb.
//!
//! # Owns
//!
//! - [`View`], round iced's own scrollable, which scrolls.
//!
//! # Not here
//!
//! - How it is built: [`super::Scroll`]. Where its thumb goes: [`super::thumb`].

use std::cell::Cell;
use std::slice;
use std::time::Instant;

use iced::Element;
use iced::Event;
use iced::Length;
use iced::Padding;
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
use iced::advanced::widget::Id;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::operation;
use iced::advanced::widget::operation::scrollable::AbsoluteOffset;
use iced::advanced::widget::tree;
use iced::window;

use super::Clear;
use super::FADE;
use super::Fades;
use super::Glide;
use super::thumb::Place;
use super::thumb::Rail;
use super::thumb::Thumb;
use crate::fade::Edge;
use crate::fade::mask;
use crate::motion::Tween;
use crate::probe::Fixed;
use crate::probe::Role;
use crate::tokens::Duration;
use crate::tokens::Easing;

/// `content`, a scrollable, laid out `reach` larger than this box on each side and placed that far
/// outside it: the box is what lines up with its neighbours, and the content may draw in the room
/// around it.
pub(super) struct View<'a, M> {
    pub content: Element<'a, M>,
    pub id: Option<Id>,
    pub reach: Padding,
    /// The room to the header above, which a head fade hides.
    pub gap: f32,
    /// The room at its foot, inside it, which a foot fade hides.
    pub band: f32,
    pub fades: Fades,
    /// Its thumb, unless it shows none.
    pub thumb: Option<Thumb>,
    /// What its thumb runs along.
    pub rail: Rail,
    /// How far in from its edges a control scrolled into view stops, past its fades' reach.
    pub clear: f32,
    /// How far a wheel's notch scrolls it, where that is its own.
    pub notch: Option<f32>,
    /// Whether the content is held to its end, where iced counts its offset from.
    pub anchor_bottom: bool,
}

/// Where the thumb was taken hold of.
#[derive(Debug, Clone, Copy)]
struct Grip {
    /// Where the pointer was, down the window.
    at: f32,
    /// How far down the content was.
    top: f32,
}

/// A scroll sent some way ([`Glide`]).
#[derive(Debug, Clone, Copy)]
struct Gliding {
    from: f32,
    sent: Glide,
    /// The first frame it is drawn moving on, so a slow update before it is no part of the way.
    began: Option<Instant>,
}

impl Gliding {
    /// How far down the content is at `now`, and whether it is there.
    fn at(&mut self, now: Instant) -> (f32, bool) {
        let gone = now.saturating_duration_since(*self.began.get_or_insert(now));
        let Glide { by, motion } = self.sent;
        let share = if motion.is_reduced() {
            1.0
        } else {
            motion.progress(Duration::Medium, Easing::Standard, gone)
        };
        (self.from + by * share, share >= 1.0)
    }
}

struct State {
    place: Place,
    gliding: Option<Gliding>,
    head: Tween,
    foot: Tween,
    lit: Tween,
    grip: Option<Grip>,
    /// Whether it has been drawn: until it has, nothing has been seen to move, so its fades are
    /// where they end up.
    drawn: Cell<bool>,
}

impl State {
    /// Its fades on their way to what `place` asks for.
    fn fade(&mut self) {
        let now = Instant::now();
        let targets = [self.place.scrolled(), self.place.more()].map(|on| f32::from(u8::from(on)));
        for (tween, target) in [&mut self.head, &mut self.foot].into_iter().zip(targets) {
            if self.drawn.get() {
                tween.to(target, now);
            } else {
                *tween = fade(target);
            }
        }
    }

    /// The pointer on the thumb, `over` it or holding it: whether it has `event` for itself, and
    /// how far down it drags the content.
    fn drag(
        &mut self,
        event: &Event,
        bounds: Rectangle,
        rail: Rail,
        cursor: mouse::Cursor,
        over: bool,
    ) -> (bool, Option<f32>) {
        match (event, self.grip) {
            (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), _) if over => {
                self.grip = cursor.position().map(|at| Grip {
                    at: at.y,
                    top: self.place.top,
                });
                (true, None)
            }
            (Event::Mouse(mouse::Event::CursorMoved { position }), Some(grip)) => {
                let top = self.place.dragged(bounds, rail, grip.top, position.y - grip.at);
                (true, Some(top))
            }
            (Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)), Some(_)) => {
                self.grip = None;
                (true, None)
            }
            _ => (false, None),
        }
    }

    fn moving(&self, now: Instant) -> bool {
        [&self.head, &self.foot, &self.lit]
            .iter()
            .any(|tween| tween.moving(now))
    }
}

fn fade(value: f32) -> Tween {
    Tween::new(value, Duration::Micro, Easing::Standard)
}

/// Reads where the first scrollable it comes to is, or scrolls it.
struct Read {
    place: Place,
    to: Option<f32>,
    /// Whether an offset counts from the content's end.
    from_end: bool,
    found: bool,
}

impl Operation for Read {
    fn traverse(&mut self, _operate: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn operation::Scrollable,
    ) {
        if self.found {
            return;
        }
        self.found = true;
        self.place = Place {
            top: translation.y,
            shown: bounds.height,
            height: content_bounds.height,
        };
        if let Some(to) = self.to {
            let y = if self.from_end { self.place.overflow() - to } else { to };
            state.scroll_to(AbsoluteOffset { x: None, y: Some(y) });
            self.place.top = to;
        }
    }
}

impl<M> View<'_, M> {
    /// Where the content is, scrolled `to` first when there is one.
    fn read(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, to: Option<f32>) -> Place {
        let mut read = Read {
            place: Place::default(),
            to,
            from_end: self.anchor_bottom,
            found: false,
        };
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], content, renderer, &mut read);
        }
        read.place
    }

    /// Reads where the content now is; whether it has moved.
    fn follow(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, to: Option<f32>) -> bool {
        let place = self.read(tree, layout, renderer, to);
        let state = tree.state.downcast_mut::<State>();
        let moved = state.place != place;
        state.place = place;
        state.fade();
        moved
    }

    /// The fades at the view's top and its bottom, at `now`.
    fn edges(&self, state: &State, now: Instant) -> [Edge; 2] {
        let edge = |on: bool, clear: f32, tween: &Tween| Edge {
            clear,
            over: f32::from(FADE.px()),
            strength: if on { tween.value(now) } else { 0.0 },
        };
        [
            edge(self.fades.head, self.reach.top, &state.head),
            edge(self.fades.foot, self.reach.bottom + self.band, &state.foot),
        ]
    }

    /// How far in from its edges a control is clear of its fades.
    fn clear(&self) -> Clear {
        Clear {
            id: self.id.clone(),
            above: self.reach.top + self.clear,
            below: self.reach.bottom + self.band + self.clear,
        }
    }

    /// `event` as iced's scrollable takes it: a wheel's notch as far as this scroll's own.
    fn wheeled(&self, event: &Event) -> Option<Event> {
        match (event, self.notch) {
            (
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Lines { x, y },
                }),
                Some(notch),
            ) => Some(Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Pixels { x: *x, y: y * notch },
            })),
            _ => None,
        }
    }

    /// The thumb's box, where there is one.
    fn thumb(&self, state: &State, track: Rectangle) -> Option<(Thumb, Rectangle)> {
        Some((self.thumb?, state.place.thumb(track, self.rail)?))
    }
}

impl<M> Widget<M, Theme, Renderer> for View<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            place: Place::default(),
            gliding: None,
            head: fade(0.0),
            foot: fade(0.0),
            lit: fade(0.0),
            grip: None,
            drawn: Cell::new(false),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(slice::from_ref(&self.content));
    }

    // The box's size: a set length of the content's is the box's plus the reach.
    fn size(&self) -> Size<Length> {
        let size = self.content.as_widget().size();
        let less = |length: Length, by: f32| match length {
            Length::Fixed(px) => Length::Fixed((px - by).max(0.0)),
            other => other,
        };
        Size::new(less(size.width, self.reach.x()), less(size.height, self.reach.y()))
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let both = Size::new(self.reach.x(), self.reach.y());
        let wider = layout::Limits::with_compression(limits.min() + both, limits.max() + both, limits.compression());
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &wider)
            .move_to(Point::new(-self.reach.left, -self.reach.top));
        let size = node.size();
        let node = layout::Node::with_children(
            Size::new((size.width - both.width).max(0.0), (size.height - both.height).max(0.0)),
            vec![node],
        );
        self.follow(tree, Layout::new(&node), renderer, None);
        node
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let Some(content) = layout.children().next() else {
            return;
        };
        let bounds = layout.bounds();
        operation.custom(None, bounds, &mut self.clear());
        let mut sent: Option<Glide> = None;
        operation.custom(None, bounds, &mut sent);
        if let Some(sent) = sent {
            let state = tree.state.downcast_mut::<State>();
            state.gliding = Some(Gliding {
                from: state.place.top,
                sent,
                began: None,
            });
        }
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], content, renderer, operation);
        // The operation may have scrolled it.
        self.follow(tree, layout, renderer, None);
        // A scroll held to its box fades under what its own part draws.
        if self.fades.head && self.gap > 0.0 {
            let mut role = Role::Component {
                name: "HeaderFade".to_owned(),
                variant: String::new(),
                fixed: Fixed::NONE,
            };
            let over = Rectangle {
                y: bounds.y - self.gap,
                height: self.gap + f32::from(FADE.px()),
                ..bounds
            };
            operation.custom(None, over, &mut role);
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
        let track = layout.bounds();
        let state = tree.state.downcast_mut::<State>();
        let over = self.thumb(state, track).is_some_and(|(_, thumb)| cursor.is_over(thumb));
        let (taken, mut to) = state.drag(event, track, self.rail, cursor, over);
        // A hand on it stops it where it is.
        if taken || matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. })) && cursor.is_over(track) {
            state.gliding = None;
        }
        if let Some(gliding) = state.gliding.as_mut() {
            if let Event::Window(window::Event::RedrawRequested(now)) = event {
                let (top, there) = gliding.at(*now);
                to = Some(top);
                if there {
                    state.gliding = None;
                }
            }
            shell.request_redraw();
        }
        let held = over || state.grip.is_some();
        let lit = f32::from(u8::from(held));
        if (state.lit.target() - lit).abs() > f32::EPSILON {
            state.lit.to(lit, Instant::now());
            shell.request_redraw();
        }
        if let Event::Window(window::Event::RedrawRequested(at)) = event
            && state.moving(*at)
        {
            shell.request_redraw();
        }
        if taken {
            shell.capture_event();
        } else if let Some(content) = layout.children().next() {
            // The thumb lies over the content, which the pointer on it doesn't reach; the wheel
            // scrolls all the same.
            let wheel = matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }));
            let cursor = if held && !wheel {
                mouse::Cursor::Unavailable
            } else {
                cursor
            };
            let wheeled = self.wheeled(event);
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                wheeled.as_ref().unwrap_or(event),
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if self.follow(tree, layout, renderer, to) {
            shell.request_redraw();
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
        let state = tree.state.downcast_ref::<State>();
        let thumb = self.thumb(state, layout.bounds());
        if state.grip.is_some() || thumb.is_some_and(|(_, thumb)| cursor.is_over(thumb)) {
            return mouse::Interaction::Idle;
        }
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |content| {
                self.content
                    .as_widget()
                    .mouse_interaction(&tree.children[0], content, cursor, viewport, renderer)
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
        let Some(content) = layout.children().next() else {
            return;
        };
        let now = Instant::now();
        let state = tree.state.downcast_ref::<State>();
        state.drawn.set(true);
        let thumb = self.thumb(state, layout.bounds());
        let cursor = match thumb {
            Some((_, thumb)) if state.grip.is_some() || cursor.is_over(thumb) => mouse::Cursor::Unavailable,
            _ => cursor,
        };
        let [head, foot] = self.edges(state, now);
        mask(renderer, content.bounds(), viewport, head, foot, |renderer| {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, content, cursor, viewport);
        });
        if let Some((thumb, bounds)) = thumb {
            thumb.draw(renderer, bounds, viewport, state.lit.value(now));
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
