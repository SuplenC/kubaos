//! The log behind an error or a progress bar: `mono` lines in a sunken well of their own.
//!
//! It follows its newest line while it is at its end. Scrolled up, what is read holds still as
//! lines arrive below it and as lines leave from its top. Its words select with a drag and copy.
//!
//! # Owns
//!
//! - [`log`], its lines' [`Level`]s, and how it scrolls, selects and answers the keys.
//!
//! # Not here
//!
//! - Opening it under what it explains, and which control has the keyboard: the app.

use std::fmt;
use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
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
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::clipboard;
use iced::advanced::graphics::text::cosmic_text::Cursor;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::operation;
use iced::advanced::widget::operation::scrollable::AbsoluteOffset;
use iced::advanced::widget::operation::scrollable::RelativeOffset;
use iced::advanced::widget::tree;
use iced::alignment::Horizontal;
use iced::keyboard;
use iced::keyboard::Key;
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget;
use iced::window;

use crate::color;
use crate::elevation::Sunken;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::layout::Extent;
use crate::layout::Gap;
use crate::layout::Inset;
use crate::layout::stack;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Tween;
use crate::probe;
use crate::probe::Fixed;
use crate::probe::Role;
use crate::probe::Sideways;
use crate::text::aligned;
use crate::text::text;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Space;
use crate::tokens::Type;

/// How loud a log line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warn,
    /// The start of a step.
    Step,
    Info,
    Debug,
}

impl Level {
    /// Every level, loudest first.
    pub const ALL: [Level; 5] = [Level::Error, Level::Warn, Level::Step, Level::Info, Level::Debug];

    fn colour(self, look: &Look) -> Color {
        let c = look.colors;
        match self {
            Level::Error => c.error,
            Level::Warn => c.warning,
            Level::Step => c.cold,
            Level::Info => c.on_surface,
            Level::Debug => c.on_surface_variant,
        }
    }
}

/// `lines`, oldest first, built up and then an [`Element`]: [`tokens::Size::Log`] tall, each line
/// breaking between words.
pub fn log<'a>(look: &Look, lines: &[(Level, &'a str)]) -> Log<'a> {
    Log {
        look: *look,
        lines: lines.to_vec(),
        height: Extent::Fixed(tokens::Size::Log),
        first: 0,
        unwrapped: false,
        focused: false,
        down: None,
        thumb_lit: false,
    }
}

/// See [`log`].
#[derive(Debug, Clone)]
pub struct Log<'a> {
    look: Look,
    lines: Vec<(Level, &'a str)>,
    height: Extent,
    first: usize,
    unwrapped: bool,
    focused: bool,
    down: Option<f32>,
    thumb_lit: bool,
}

impl Log<'_> {
    #[must_use]
    pub fn height(self, height: Extent) -> Self {
        Log { height, ..self }
    }

    /// How many lines before its first have left it: a log that keeps its newest few hundred gives
    /// the room of those that leave back without moving what is read.
    #[must_use]
    pub fn first(self, first: usize) -> Self {
        Log { first, ..self }
    }

    /// Each line on one line, the log scrolling across too, rather than breaking between words.
    #[must_use]
    pub fn unwrapped(self) -> Self {
        Log {
            unwrapped: true,
            ..self
        }
    }

    /// Whether the keyboard is on it: its edge lights and its keys scroll, select and copy.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Log { focused, ..self }
    }

    /// It starts scrolled `down`, 0 to 1 of the way, in place of at its newest line.
    #[must_use]
    pub fn down(self, down: f32) -> Self {
        Log {
            down: Some(down),
            ..self
        }
    }

    /// Its thumb shown as under the pointer.
    #[must_use]
    pub fn thumb_lit(self) -> Self {
        Log {
            thumb_lit: true,
            ..self
        }
    }
}

impl<'a, M: 'a> From<Log<'a>> for Element<'a, M> {
    fn from(log: Log<'a>) -> Self {
        let look = log.look;
        let mut column = stack(&look, Gap::NONE).padding(Inset::xy(Space::S16, Space::S12));
        if !log.unwrapped {
            column = column.width(Extent::Fill);
        }
        let shown = log.lines.iter().map(|&(level, line)| {
            let line = line.to_owned();
            let colour = level.colour(&look);
            if log.unwrapped {
                text(line, Type::Mono, colour)
            } else {
                aligned(line, Type::Mono, colour, Horizontal::Left, Length::Fill)
            }
        });
        let view = Element::new(View {
            content: column.extend(shown).into(),
            look,
            lines: log.lines.iter().map(|&(_, line)| line).collect(),
            height: log.height.length(),
            first: log.first,
            unwrapped: log.unwrapped,
            focused: log.focused,
            down: log.down,
            thumb_lit: log.thumb_lit,
        });
        let lit = focus_ring(&look, view, Radius::Content, log.focused, Tone::Accent);
        probe::component("Log", ["", "", ""], Fixed::NONE, lit)
    }
}

type Paragraph = <Renderer as iced::advanced::text::Renderer>::Paragraph;

struct View<'a, M> {
    /// The lines, a column of text.
    content: Element<'a, M>,
    look: Look,
    lines: Vec<&'a str>,
    height: Length,
    first: usize,
    unwrapped: bool,
    focused: bool,
    down: Option<f32>,
    thumb_lit: bool,
}

impl<M> fmt::Debug for View<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("View")
            .field("lines", &self.lines.len())
            .finish_non_exhaustive()
    }
}

/// A place in the lines: which one, and how many bytes into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
struct At {
    line: usize,
    byte: usize,
}

/// Where the thumb was taken hold of: the pointer down the window, and how far down the lines were.
#[derive(Debug, Clone, Copy)]
struct Grip {
    at: f32,
    top: f32,
}

struct State {
    /// How far the lines are scrolled.
    offset: Vector,
    /// How far they can be.
    reach: Vector,
    /// How tall the box and the lines are.
    shown: f32,
    height: f32,
    /// Whether it follows its newest line.
    follows: bool,
    /// Whether it has been laid out, and so is where it starts.
    placed: bool,
    /// The first line's place in the whole log, and how tall each line is, when last laid out.
    first: usize,
    heights: Vec<f32>,
    /// Where a selection starts and where it has been dragged to.
    selected: Option<(At, At)>,
    selecting: bool,
    grip: Option<Grip>,
    /// How far the thumb is in its colour under the pointer.
    lit: Tween,
    modifiers: Modifiers,
}

impl State {
    /// Moves to `top`, following the newest line from there when that is the end; whether it moved.
    fn scroll_to(&mut self, top: f32) -> bool {
        let top = top.clamp(0.0, self.reach.y);
        let moved = (top - self.offset.y).abs() > f32::EPSILON;
        self.offset.y = top;
        self.follows = top >= self.reach.y - 1.0;
        moved
    }

    fn scroll_across(&mut self, left: f32) -> bool {
        let left = left.clamp(0.0, self.reach.x);
        let moved = (left - self.offset.x).abs() > f32::EPSILON;
        self.offset.x = left;
        moved
    }

    /// The selection from its start to its end, if it holds anything.
    fn selection(&self) -> Option<(At, At)> {
        let (from, to) = self.selected?;
        (from != to).then(|| (from.min(to), from.max(to)))
    }

    /// The lines before `first` have left: the selection moves up with its lines, and what is read
    /// stays where it is.
    fn drop_before(&mut self, first: usize) {
        let gone = first.saturating_sub(self.first);
        if gone > 0 {
            let given: f32 = self.heights.iter().take(gone).sum();
            if !self.follows {
                self.offset.y -= given;
            }
            let up = |at: At| {
                let line = at.line.checked_sub(gone);
                line.map_or(At::default(), |line| At { line, ..at })
            };
            self.selected = self.selected.map(|(from, to)| (up(from), up(to)));
        }
        self.first = first;
    }
}

impl operation::Scrollable for State {
    fn snap_to(&mut self, offset: RelativeOffset<Option<f32>>) {
        if let Some(y) = offset.y {
            self.scroll_to(y * self.reach.y);
        }
    }

    fn scroll_to(&mut self, offset: AbsoluteOffset<Option<f32>>) {
        if let Some(y) = offset.y {
            State::scroll_to(self, y);
        }
    }

    fn scroll_by(&mut self, offset: AbsoluteOffset, _bounds: Rectangle, _content_bounds: Rectangle) {
        State::scroll_to(self, self.offset.y + offset.y);
    }
}

impl<M> View<'_, M> {
    /// The thumb's box along `bounds`, while there is more than shows.
    fn thumb(&self, state: &State, bounds: Rectangle) -> Option<Rectangle> {
        if state.reach.y <= 1.0 {
            return None;
        }
        let scale = self.look.scale;
        let inset = f32::from(Space::S8.px());
        let width = f32::from(tokens::Size::Scrollbar.px());
        let tall = Self::thumb_height(state, bounds);
        let room = bounds.height - 2.0 * inset - tall;
        Some(Rectangle {
            x: bounds.x + bounds.width - f32::from(Space::S4.px()) - width,
            y: scale.snap(bounds.y + inset + room * state.offset.y / state.reach.y),
            width,
            height: scale.snap(tall),
        })
    }

    fn thumb_height(state: &State, bounds: Rectangle) -> f32 {
        let room = bounds.height - 2.0 * f32::from(Space::S8.px());
        (room * state.shown / state.height).max(f32::from(Space::S24.px()))
    }

    /// Line `index`'s shaped text.
    fn paragraph(tree: &Tree, index: usize) -> Option<&Paragraph> {
        let line = tree.children.first()?.children.get(index)?;
        Some(line.state.downcast_ref::<widget::text::State<Paragraph>>().raw())
    }

    /// The place in the lines under `point`, in the window.
    fn hit(tree: &Tree, layout: Layout<'_>, point: Point) -> At {
        let state = tree.state.downcast_ref::<State>();
        let point = point + state.offset;
        let Some(content) = layout.children().next() else {
            return At::default();
        };
        let mut last = At::default();
        for (line, node) in content.children().enumerate() {
            let bounds = node.bounds();
            let Some(paragraph) = Self::paragraph(tree, line) else {
                break;
            };
            let within = (point.y - bounds.y).clamp(0.0, bounds.height - 1.0);
            let inside = Point::new(point.x - bounds.x, within);
            if line == 0 || point.y >= bounds.y {
                let byte = if point.y < content.bounds().y {
                    0
                } else {
                    paragraph
                        .buffer()
                        .hit(inside.x.max(0.0), inside.y)
                        .map_or(0, |cursor| cursor.index)
                };
                last = At { line, byte };
            }
            if point.y < bounds.y + bounds.height {
                break;
            }
        }
        last
    }

    /// The whole of it selected.
    fn all(&self) -> Option<(At, At)> {
        let line = self.lines.len().checked_sub(1)?;
        let byte = self.lines[line].len();
        Some((At::default(), At { line, byte }))
    }

    /// The bytes of line `index` from `from` to `to`.
    fn cut(&self, index: usize, from: At, to: At) -> (usize, usize) {
        let start = if index == from.line { from.byte } else { 0 };
        let whole = self.lines.get(index).map_or(0, |line| line.len());
        (start, if index == to.line { to.byte.min(whole) } else { whole })
    }

    /// The words selected, a line each.
    fn words(&self, from: At, to: At) -> String {
        (from.line..=to.line)
            .filter_map(|index| {
                let (start, end) = self.cut(index, from, to);
                self.lines.get(index)?.get(start..end)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// `key` on the log: whether it was one of its keys.
    fn key(&self, state: &mut State, key: &Key, modifiers: Modifiers, clipboard: &mut dyn Clipboard) -> bool {
        let line = f32::from(Type::Mono.line());
        let page = state.shown - line;
        let top = state.offset.y;
        let to = match key.as_ref() {
            Key::Character("a") if modifiers.command() => {
                state.selected = self.all();
                return true;
            }
            Key::Character("c") if modifiers.command() => {
                let Some((from, to)) = state.selection() else {
                    return false;
                };
                clipboard.write(clipboard::Kind::Standard, self.words(from, to));
                return true;
            }
            Key::Named(Named::ArrowDown) | Key::Character("j") => top + line,
            Key::Named(Named::ArrowUp) | Key::Character("k") => top - line,
            Key::Named(Named::PageDown) => top + page,
            Key::Named(Named::PageUp) => top - page,
            Key::Named(Named::Home) => 0.0,
            Key::Named(Named::End) => state.reach.y,
            _ => return false,
        };
        state.scroll_to(to);
        true
    }

    /// Follows the pointer: the thumb, a drag over the words, the wheel. Whether it took `event`.
    fn point(&self, tree: &mut Tree, event: &mouse::Event, layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let thumb = self.thumb(state, bounds);
        match *event {
            mouse::Event::ButtonPressed(mouse::Button::Left) => {
                let Some(at) = cursor.position_over(bounds) else {
                    let state = tree.state.downcast_mut::<State>();
                    state.selected = None;
                    return false;
                };
                let hit = Self::hit(tree, layout, at);
                let state = tree.state.downcast_mut::<State>();
                if thumb.is_some_and(|thumb| thumb.contains(at)) {
                    state.grip = Some(Grip {
                        at: at.y,
                        top: state.offset.y,
                    });
                } else {
                    state.selected = Some((hit, hit));
                    state.selecting = true;
                }
                true
            }
            mouse::Event::CursorMoved { position } => {
                let hit = Self::hit(tree, layout, position);
                let state = tree.state.downcast_mut::<State>();
                if let Some(grip) = state.grip {
                    let room = bounds.height - 2.0 * f32::from(Space::S8.px()) - Self::thumb_height(state, bounds);
                    state.scroll_to(grip.top + (position.y - grip.at) / room.max(1.0) * state.reach.y);
                    return true;
                }
                if !state.selecting {
                    return false;
                }
                if let Some((_, to)) = &mut state.selected {
                    *to = hit;
                }
                // Dragged past an edge, it scrolls by as much.
                let past = (position.y - bounds.y - bounds.height).max(0.0) + (position.y - bounds.y).min(0.0);
                state.scroll_to(state.offset.y + past);
                true
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                let state = tree.state.downcast_mut::<State>();
                let held = state.selecting || state.grip.is_some();
                state.selecting = false;
                state.grip = None;
                held
            }
            mouse::Event::WheelScrolled { delta } if cursor.is_over(bounds) => {
                let line = f32::from(Type::Mono.line());
                let state = tree.state.downcast_mut::<State>();
                let (mut x, mut y) = match delta {
                    mouse::ScrollDelta::Lines { x, y } => (x * WHEEL_LINES * line, y * WHEEL_LINES * line),
                    mouse::ScrollDelta::Pixels { x, y } => (x, y),
                };
                if state.modifiers.shift() && x.abs() <= f32::EPSILON {
                    (x, y) = (y, 0.0);
                }
                let across = state.scroll_across(state.offset.x - x);
                state.scroll_to(state.offset.y - y) || across
            }
            _ => false,
        }
    }

    /// The selection over the lines in `seen`, in the content's own place.
    fn draw_selection(&self, tree: &Tree, renderer: &mut Renderer, content: Layout<'_>, seen: &Rectangle) {
        let Some((from, to)) = tree.state.downcast_ref::<State>().selection() else {
            return;
        };
        let ink = color::alpha(self.look.colors.primary, Opacity::Selection.value());
        for (index, node) in content.children().enumerate() {
            let bounds = node.bounds();
            if index < from.line || index > to.line || !bounds.intersects(seen) {
                continue;
            }
            let Some(paragraph) = Self::paragraph(tree, index) else {
                continue;
            };
            let (start, end) = self.cut(index, from, to);
            for run in paragraph.buffer().layout_runs() {
                let Some((x, width)) = run.highlight(Cursor::new(0, start), Cursor::new(0, end)) else {
                    continue;
                };
                let highlight = Rectangle {
                    x: bounds.x + x,
                    y: bounds.y + run.line_top,
                    width,
                    height: run.line_height,
                };
                let quad = renderer::Quad {
                    bounds: highlight,
                    snap: true,
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(quad, Background::Color(ink));
            }
        }
    }
}

/// How many lines a notch of the wheel scrolls.
const WHEEL_LINES: f32 = 3.0;

impl<M> Widget<M, Theme, Renderer> for View<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            offset: Vector::ZERO,
            reach: Vector::ZERO,
            shown: 0.0,
            height: 0.0,
            follows: true,
            placed: false,
            first: self.first,
            heights: Vec::new(),
            selected: None,
            selecting: false,
            grip: None,
            lit: Tween::new(0.0, Duration::Micro, Easing::Standard),
            modifiers: Modifiers::empty(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, self.height)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let size = limits.resolve(Length::Fill, self.height, Size::ZERO);
        let widest = if self.unwrapped { f32::INFINITY } else { size.width };
        let room = layout::Limits::new(Size::new(size.width, 0.0), Size::new(widest, f32::INFINITY));
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &room);
        let state = tree.state.downcast_mut::<State>();
        state.drop_before(self.first);
        state.heights = content.children().iter().map(|line| line.size().height).collect();
        state.shown = size.height;
        state.height = content.size().height;
        let spare = |content: f32, shown: f32| (content - shown).max(0.0);
        state.reach = Vector::new(
            spare(content.size().width, size.width),
            spare(content.size().height, size.height),
        );
        if !state.placed
            && let Some(down) = self.down
        {
            state.scroll_to(self.look.scale.snap(state.reach.y * down));
        }
        state.placed = true;
        let top = if state.follows { state.reach.y } else { state.offset.y };
        state.scroll_to(top);
        state.scroll_across(state.offset.x);
        layout::Node::with_children(size, vec![content])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let Some(content) = layout.children().next() else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        let offset = state.offset;
        let lines = &mut self.content;
        let tree = &mut tree.children[0];
        // A scroll of its own in the log's box, which would else stand for the two of them.
        if self.unwrapped {
            operation.custom(None, layout.bounds(), &mut Sideways);
        } else {
            operation.custom(None, layout.bounds(), &mut Role::Scroll { reach: None });
        }
        operation.traverse(&mut |operation| {
            operation.scrollable(None, layout.bounds(), content.bounds(), offset, state);
            operation.traverse(&mut |operation| {
                lines.as_widget_mut().operate(tree, content, renderer, operation);
            });
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let taken = match event {
            Event::Mouse(event) => self.point(tree, event, layout, cursor),
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                tree.state.downcast_mut::<State>().modifiers = *modifiers;
                false
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) if self.focused => {
                self.key(tree.state.downcast_mut::<State>(), key, *modifiers, clipboard)
            }
            _ => false,
        };
        if taken {
            shell.capture_event();
            shell.request_redraw();
        }
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => Instant::now(),
        };
        let state = tree.state.downcast_ref::<State>();
        let over = self
            .thumb(state, layout.bounds())
            .is_some_and(|thumb| cursor.is_over(thumb));
        let lit = f32::from(u8::from(over || state.grip.is_some()));
        let state = tree.state.downcast_mut::<State>();
        if (state.lit.target() - lit).abs() > f32::EPSILON || state.lit.moving(now) {
            state.lit.to(lit, now);
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        let thumb = self.thumb(state, layout.bounds());
        if state.grip.is_some() || thumb.is_some_and(|thumb| cursor.is_over(thumb)) {
            mouse::Interaction::Idle
        } else if state.selecting || cursor.is_over(layout.bounds()) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let look = &self.look;
        let c = look.colors;
        let bounds = layout.bounds();
        let (Some(seen), Some(content)) = (bounds.intersection(viewport), layout.children().next()) else {
            return;
        };
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border::default().rounded(radius(Radius::Content)),
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(color::alpha(c.surface_container_lowest, Opacity::Log.value())),
        );
        let state = tree.state.downcast_ref::<State>();
        let offset = Vector::new(look.scale.snap(state.offset.x), look.scale.snap(state.offset.y));
        renderer.with_layer(seen, |renderer| {
            renderer.with_translation(Vector::ZERO - offset, |renderer| {
                let seen = seen + offset;
                self.draw_selection(tree, renderer, content, &seen);
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    content,
                    mouse::Cursor::Unavailable,
                    &seen,
                );
            });
        });
        // The edge and the thumb lie over the lines that scroll under them.
        renderer.with_layer(seen, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Sunken::SOFT.border(look, Radius::Content),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(Color::TRANSPARENT),
            );
            let Some(thumb) = self.thumb(state, bounds) else {
                return;
            };
            let lit = if self.thumb_lit {
                1.0
            } else {
                state.lit.value(Instant::now())
            };
            renderer.fill_quad(
                renderer::Quad {
                    bounds: thumb,
                    border: Border::default().rounded(radius(Radius::Full)),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(color::mix(c.outline_variant, c.outline, lit)),
            );
        });
    }
}

#[cfg(test)]
mod tests;
