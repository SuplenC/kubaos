//! An order list's rows: each laid out as a row of the layout, and the list that stacks them,
//! drags them and glides them to their places.
//!
//! # Owns
//!
//! - [`line`], one row, and [`Rows`], the list of them.
//!
//! # Not here
//!
//! - What the list holds and sends: [`super::OrderList`].

use std::collections::HashMap;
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
use iced::Shadow;
use iced::Size;
use iced::Theme;
use iced::Vector;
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
use iced::alignment;

use super::Moved;
use crate::color;
use crate::control::Fade;
use crate::fade;
use crate::focus;
use crate::icon::Icon;
use crate::icon::icon;
use crate::look::Look;
use crate::look::outset;
use crate::look::radius;
use crate::motion::ease;
use crate::probe;
use crate::probe::Align;
use crate::probe::Axis;
use crate::probe::Tag;
use crate::text::aligned;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size as Sized;
use crate::tokens::Space;
use crate::tokens::Type;

/// One row: its handle, its `name` filling, and `toggle`, a switch, laid out as a row of the
/// layout `space.s12` apart, centred down it, `space.s16` in at its sides.
pub(super) fn line<'a, M: 'a>(look: &Look, name: String, toggle: Element<'a, M>) -> Element<'a, M> {
    let c = look.colors;
    let row = Line {
        look: *look,
        handle: icon(look, Icon::SwapVert, Type::Body.icon(), c.on_surface_variant),
        name: aligned(
            name,
            Type::Body,
            c.on_surface,
            alignment::Horizontal::Left,
            Length::Fill,
        ),
        toggle,
    };
    probe::probe(
        Tag::Layout {
            axis: Axis::X,
            gap: f32::from(Space::S12.px()),
            align: Align::Centre,
        },
        Element::new(row),
    )
}

struct Line<'a, M> {
    look: Look,
    handle: Element<'a, M>,
    name: Element<'a, M>,
    toggle: Element<'a, M>,
}

impl<'a, M> Line<'a, M> {
    fn parts(&self) -> [&Element<'a, M>; 3] {
        [&self.handle, &self.name, &self.toggle]
    }

    fn parts_mut(&mut self) -> [&mut Element<'a, M>; 3] {
        [&mut self.handle, &mut self.name, &mut self.toggle]
    }
}

impl<M> Widget<M, Theme, Renderer> for Line<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.parts().map(Tree::new).into()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts().map(Element::as_widget));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    /// As wide as its room, `size.control_md` tall at the least; the handle and the switch take
    /// what they need and the name what is left, each centred down the room under the hairline
    /// its box keeps at its top (`limits.min().height` above the row's own, read as that hairline).
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let scale = self.look.scale;
        let width = limits.max().width;
        let side = f32::from(Space::S16.px());
        let between = f32::from(Space::S12.px());
        let top = limits.min().height;
        let loose = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let [handle, name, toggle] = self.parts_mut();
        let handle = handle.as_widget_mut().layout(&mut tree.children[0], renderer, &loose);
        let toggle = toggle.as_widget_mut().layout(&mut tree.children[2], renderer, &loose);
        let room = (width - 2.0 * side - handle.size().width - toggle.size().width - 2.0 * between).max(0.0);
        let name = name.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(room, f32::INFINITY)),
        );
        let tallest = handle.size().height.max(name.size().height).max(toggle.size().height);
        let height = (top + tallest).max(f32::from(Sized::ControlMd.px()));
        let inside = height - top;
        let down = |node: &layout::Node| top + scale.centre(inside - node.size().height);
        let at_name = side + handle.size().width + between;
        let at_toggle = width - side - toggle.size().width;
        let handle_y = down(&handle);
        let name_y = down(&name);
        let toggle_y = down(&toggle);
        layout::Node::with_children(
            Size::new(width, height),
            vec![
                handle.move_to(Point::new(side, handle_y)),
                name.move_to(Point::new(at_name, name_y)),
                toggle.move_to(Point::new(at_toggle, toggle_y)),
            ],
        )
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.traverse(&mut |operation| {
            for ((part, state), layout) in self
                .parts_mut()
                .into_iter()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                part.as_widget_mut().operate(state, layout, renderer, operation);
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
        for ((part, state), layout) in self
            .parts_mut()
            .into_iter()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            part.as_widget_mut()
                .update(state, event, layout, cursor, renderer, clipboard, shell, viewport);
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
        self.parts()
            .into_iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((part, state), layout)| {
                part.as_widget()
                    .mouse_interaction(state, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        for ((part, state), layout) in self.parts().into_iter().zip(&tree.children).zip(layout.children()) {
            part.as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }
}

/// The rows of an order list, back to back with a hairline between them.
pub(super) struct Rows<'a, M> {
    pub(super) look: Look,
    /// Each row's name, its key, in the rows' order.
    pub(super) keys: Vec<String>,
    pub(super) lines: Vec<Element<'a, M>>,
    pub(super) on_move: Option<Moved<'a, M>>,
    pub(super) disabled: bool,
    pub(super) lifted: Option<usize>,
    pub(super) focused: Option<usize>,
}

/// A drag in progress: the row's key, and where the pointer was when the row last moved.
#[derive(Debug, Clone)]
struct Drag {
    key: String,
    /// Where the pointer was, down the list, when the row came to the place it stands at.
    from: f32,
    /// The place the row stands at, as the owner's order last put it.
    at: usize,
    /// How far apart the rows are: the dragged row's height.
    pitch: f32,
    /// The place last asked for, while the pointer stays on its row: a place the owner refused
    /// is not asked for again.
    asked: Option<usize>,
    /// Whether a move was asked since the list was last drawn: one between two views, so a move
    /// is never asked from a place the owner has not answered yet.
    sent: bool,
}

/// A row gliding to its place: how far from it it started, and when.
#[derive(Debug, Clone, Copy)]
struct Glide {
    by: f32,
    at: Instant,
}

/// What the list keeps between views.
#[derive(Debug)]
struct State {
    /// How far the list has receded, 0 to 1, fading over `short` as its CSS twin's opacity does.
    off: Fade,
    keys: Vec<String>,
    /// Where each row's top was laid out last, by its key.
    tops: HashMap<String, f32>,
    /// Whether the order changed since it was last laid out.
    reordered: bool,
    glides: HashMap<String, Glide>,
    drag: Option<Drag>,
}

impl State {
    /// How far the row `key` stands from its place at `now`.
    fn offset(&self, key: &str, look: &Look, now: Instant) -> f32 {
        let Some(glide) = self.glides.get(key) else {
            return 0.0;
        };
        let total = look.motion.duration(Duration::Medium).as_secs_f32();
        if total <= 0.0 {
            return 0.0;
        }
        let t = (now.saturating_duration_since(glide.at).as_secs_f32() / total).min(1.0);
        glide.by * (1.0 - ease(Easing::StandardDecel, t))
    }

    fn gliding(&self, look: &Look, now: Instant) -> bool {
        let total = look.motion.duration(Duration::Medium);
        self.glides
            .values()
            .any(|glide| now.saturating_duration_since(glide.at) < total)
    }
}

impl<M> Rows<'_, M> {
    /// The row lifted now: the one being dragged, or the one a sample lifts.
    fn lifted_at(&self, state: &State) -> Option<usize> {
        state
            .drag
            .as_ref()
            .and_then(|drag| self.keys.iter().position(|key| *key == drag.key))
            .or(self.lifted)
    }

    /// The handle's box in a row laid out at `row`.
    fn handle(row: Layout<'_>) -> Option<Rectangle> {
        row.children().next().map(|handle| handle.bounds())
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Rows<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            off: Fade::new(f32::from(u8::from(self.disabled)), Duration::Short, Instant::now()),
            keys: self.keys.clone(),
            tops: HashMap::new(),
            reordered: false,
            glides: HashMap::new(),
            drag: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.lines.iter().map(Tree::new).collect()
    }

    /// Each row keeps its state by its key, so a row moved keeps its own switch's.
    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        state
            .off
            .to(f32::from(u8::from(self.disabled)), self.look.motion, Instant::now());
        if self.disabled {
            state.drag = None;
        }
        if state.keys != self.keys {
            let mut old: HashMap<String, Tree> = state.keys.drain(..).zip(tree.children.drain(..)).collect();
            let reordered: Vec<Tree> = self
                .keys
                .iter()
                .zip(&self.lines)
                .map(|(key, row)| old.remove(key).unwrap_or_else(|| Tree::new(row)))
                .collect();
            tree.children = reordered;
            state.keys.clone_from(&self.keys);
            state.reordered = true;
            // However far the owner moved the row, asked or not, the drag goes on from there.
            if let Some(drag) = &mut state.drag
                && let Some(now) = self.keys.iter().position(|key| *key == drag.key)
                && now != drag.at
            {
                #[expect(clippy::cast_precision_loss, reason = "a few rows")]
                let moved = (now as f32 - drag.at as f32) * drag.pitch;
                drag.from += moved;
                drag.at = now;
                drag.asked = None;
            }
        }
        if let Some(drag) = &mut state.drag {
            drag.sent = false;
        }
        tree.diff_children(&self.lines);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let width = limits.max().width;
        let hairline = self.look.hairline();
        let mut y = 0.0;
        let mut nodes = Vec::with_capacity(self.lines.len());
        for (index, (row, state)) in self.lines.iter_mut().zip(&mut tree.children).enumerate() {
            // A row after the first keeps the hairline at its top: the row reads it as the least
            // height above its content.
            let top = if index == 0 { 0.0 } else { hairline };
            let node = row.as_widget_mut().layout(
                state,
                renderer,
                &layout::Limits::new(Size::new(0.0, top), Size::new(width, f32::INFINITY)),
            );
            let height = node.size().height;
            nodes.push(node.move_to(Point::new(0.0, y)));
            y += height;
        }
        let state = tree.state.downcast_mut::<State>();
        let now = Instant::now();
        if state.reordered && !self.look.motion.is_reduced() {
            for (key, node) in self.keys.iter().zip(&nodes) {
                let top = node.bounds().y;
                if let Some(before) = state.tops.get(key)
                    && (before - top).abs() > f32::EPSILON
                {
                    let by = before - top + state.offset(key, &self.look, now);
                    state.glides.insert(key.clone(), Glide { by, at: now });
                }
            }
        }
        state.reordered = false;
        state.tops = self
            .keys
            .iter()
            .zip(&nodes)
            .map(|(key, node)| (key.clone(), node.bounds().y))
            .collect();
        layout::Node::with_children(Size::new(width, y), nodes)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.traverse(&mut |operation| {
            for ((row, state), layout) in self.lines.iter_mut().zip(&mut tree.children).zip(layout.children()) {
                row.as_widget_mut().operate(state, layout, renderer, operation);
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
        let state = tree.state.downcast_mut::<State>();
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event {
            if state.gliding(&self.look, *now) || state.off.moving(self.look.motion, *now) {
                shell.request_redraw();
            } else {
                state.glides.clear();
            }
        }
        if self.disabled {
            return;
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if self.on_move.is_some() => {
                let grabbed = layout
                    .children()
                    .zip(&self.keys)
                    .enumerate()
                    .find(|(_, (row, _))| Self::handle(*row).is_some_and(|handle| cursor.is_over(handle)));
                if let (Some((place, (row, key))), Some(pointer)) = (grabbed, cursor.position()) {
                    state.drag = Some(Drag {
                        key: key.clone(),
                        from: pointer.y,
                        at: place,
                        pitch: row.bounds().height,
                        asked: None,
                        sent: false,
                    });
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if state.drag.is_some() => {
                if let (Some(drag), Some(on_move)) = (&mut state.drag, &self.on_move)
                    // The cursor, not the event's position: a scrollable round the list hands it
                    // on scrolled, as the press read it, and levitated once it leaves.
                    && let Some(position) = cursor.land().position()
                    && let Some(at) = self.keys.iter().position(|key| *key == drag.key)
                    && let Some(row) = layout.children().nth(at)
                {
                    drag.pitch = row.bounds().height;
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "a pointer's travel in rows: a few, rounded first"
                    )]
                    let by = ((position.y - drag.from) / drag.pitch).round() as isize;
                    let to = at.saturating_add_signed(by).min(self.keys.len().saturating_sub(1));
                    if to == at {
                        drag.asked = None;
                    } else if !drag.sent && drag.asked != Some(to) {
                        drag.asked = Some(to);
                        drag.sent = true;
                        shell.publish(on_move(at, to));
                    }
                }
                shell.capture_event();
                return;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.drag.is_some() => {
                state.drag = None;
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            _ => {}
        }
        for ((row, state), layout) in self.lines.iter_mut().zip(&mut tree.children).zip(layout.children()) {
            row.as_widget_mut()
                .update(state, event, layout, cursor, renderer, clipboard, shell, viewport);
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
        if self.disabled {
            return mouse::Interaction::default();
        }
        let state = tree.state.downcast_ref::<State>();
        if state.drag.is_some() {
            return mouse::Interaction::Grabbing;
        }
        if self.on_move.is_some()
            && layout
                .children()
                .any(|row| Self::handle(row).is_some_and(|handle| cursor.is_over(handle)))
        {
            return mouse::Interaction::Grab;
        }
        self.lines
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((row, state), layout)| {
                row.as_widget()
                    .mouse_interaction(state, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        let look = &self.look;
        let state = tree.state.downcast_ref::<State>();
        let now = Instant::now();
        let lifted = self.lifted_at(state);
        let off = state.off.value(look.motion, now);
        let opacity = 1.0 - (1.0 - Opacity::DisabledContent.value()) * off;
        let reach = f32::from(Space::S24.px() + Space::S8.px());
        let rows: Vec<_> = self
            .lines
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .zip(&self.keys)
            .enumerate()
            .collect();
        fade::group(renderer, layout.bounds().expand(reach), opacity, |renderer| {
            // A row's hairline is its own top edge: it glides with the row, over the row's fill.
            let drawn = |renderer: &mut Renderer, index: usize, row: &Element<'_, M>, child, row_layout: Layout<'_>| {
                let bounds = row_layout.bounds();
                if Some(index) == lifted {
                    lift(renderer, look, bounds);
                }
                if index > 0 {
                    hairline(renderer, look, bounds);
                }
                row.as_widget()
                    .draw(child, renderer, theme, style, row_layout, cursor, viewport);
                if Some(index) == self.focused {
                    cold_tube(renderer, look, bounds);
                }
            };
            for (index, (((row, child), row_layout), key)) in &rows {
                if Some(*index) == lifted {
                    continue;
                }
                let by = Vector::new(0.0, state.offset(key, look, now));
                renderer.with_translation(by, |renderer| drawn(renderer, *index, row, child, *row_layout));
            }
            // The lifted row stands over the others.
            if let Some((index, (((row, child), row_layout), key))) =
                rows.iter().find(|(index, _)| Some(*index) == lifted)
            {
                let by = Vector::new(0.0, state.offset(key, look, now));
                renderer.with_translation(by, |renderer| {
                    renderer.with_layer(row_layout.bounds().expand(reach), |renderer| {
                        drawn(renderer, *index, row, child, *row_layout);
                    });
                });
            }
        });
    }
}

/// The hairline at the top of a row after the first.
fn hairline(renderer: &mut Renderer, look: &Look, row: Rectangle) {
    let line = Rectangle {
        height: look.hairline(),
        ..row
    };
    renderer.fill_quad(
        renderer::Quad {
            bounds: line,
            snap: true,
            ..renderer::Quad::default()
        },
        Background::Color(look.colors.outline_variant),
    );
}

/// A lifted row's fill, `surface_container_highest` at the small radius, with the raised shadow:
/// `space.s8` down and `space.s24` blur, `surface_container_lowest` at `opacity.scrim`.
fn lift(renderer: &mut Renderer, look: &Look, row: Rectangle) {
    let c = look.colors;
    renderer.fill_quad(
        renderer::Quad {
            bounds: row,
            border: Border::default().rounded(radius(Radius::Small)),
            shadow: Shadow {
                color: color::alpha(c.surface_container_lowest, Opacity::Scrim.value()),
                offset: Vector::new(0.0, f32::from(Space::S8.px())),
                blur_radius: f32::from(Space::S24.px()),
            },
            snap: true,
        },
        Background::Color(c.surface_container_highest),
    );
}

/// The keyboard's cold tube round a row, `focus.tube` thick outside its edge, with its near glow.
fn cold_tube(renderer: &mut Renderer, look: &Look, row: Rectangle) {
    let cold = look.colors.cold;
    let tube = look.scale.stroke(tokens::FOCUS_TUBE);
    let near = |d| focus::fade(d, tokens::FOCUS_NEAR, tokens::FOCUS_NEAR_OPACITY);
    let ring = row.expand(tube);
    for (out, opacity) in focus::bands(look.scale, tokens::FOCUS_NEAR, near) {
        renderer.fill_quad(
            renderer::Quad {
                bounds: ring.expand(out),
                border: Border {
                    color: color::alpha(cold, opacity),
                    width: out,
                    radius: outset(Radius::Small, tube + out).into(),
                },
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(Color::TRANSPARENT),
        );
    }
    renderer.fill_quad(
        renderer::Quad {
            bounds: ring,
            border: Border {
                color: cold,
                width: tube,
                radius: outset(Radius::Small, tube).into(),
            },
            snap: true,
            ..renderer::Quad::default()
        },
        Background::Color(Color::TRANSPARENT),
    );
}
