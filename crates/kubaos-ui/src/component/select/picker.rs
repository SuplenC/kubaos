//! A select as a field: its box, shut, and the same box grown into its list.
//!
//! Open or folding, it is drawn over the window ([`Grown`]), past whatever clips the select, so it
//! takes no room but its shut box's. A sample of it open ([`Drawn`]) takes its room on the page.

use std::time::Duration as StdDuration;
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
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::window;

use super::Act;
use super::Drawn;
use super::OnAct;
use crate::color;
use crate::component::button::Preview;
use crate::component::field::ControlSize;
use crate::component::field::Face;
use crate::control;
use crate::control::rise;
use crate::elevation::Kept;
use crate::elevation::Sunken;
use crate::elevation::Turning;
use crate::fade::Fade;
use crate::fade::Timing;
use crate::fade::rounded;
use crate::focus::Light;
use crate::focus::Neon;
use crate::focus::Tone;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Motion;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Radius;
use crate::tokens::Space;

/// How its box grows into its list and folds back.
pub(super) const OPENS: Timing = Timing {
    comes: (Duration::Medium, Easing::EmphasizedDecel),
    goes: (Duration::Short, Easing::EmphasizedAccel),
};

/// When a select turning `open` starts to: one that folds over a pick shows its row pressed first.
pub(crate) fn starts(open: bool, taken: bool, motion: Motion) -> Instant {
    let wait = if !open && taken {
        motion.duration(Duration::Micro)
    } else {
        StdDuration::ZERO
    };
    Instant::now() + wait
}

pub(super) struct Picker<'a, M> {
    pub look: Look,
    /// The value row, a shut select's height.
    pub head: Element<'a, M>,
    /// Its options.
    pub rows: Element<'a, M>,
    pub size: ControlSize,
    pub focused: bool,
    pub preview: Option<Preview>,
    pub open: bool,
    /// It folds over a pick.
    pub taken: bool,
    pub picked: Option<usize>,
    pub drawn: Option<Drawn>,
    pub glass: Turning,
    /// None for a disabled one.
    pub on_act: Option<OnAct<'a, M>>,
}

struct State {
    hovered: bool,
    /// The pointer went down on the value row and hasn't come up.
    down: bool,
    hover: control::Fade,
    press: control::Fade,
    light: Light,
    open: Fade,
    /// Which way it grew, settled as it opens.
    up: Option<bool>,
    kept: Kept,
}

/// The children of a select's [`Tree`].
const HEAD: usize = 0;
const ROWS: usize = 1;

impl<M> Picker<'_, M> {
    fn enabled(&self) -> bool {
        self.on_act.is_some()
    }

    fn height(&self) -> f32 {
        self.size.height()
    }

    /// How far open it is, 0 to 1.
    fn way(&self, state: &State, now: Instant) -> f32 {
        match self.drawn {
            Some(drawn) => drawn.way,
            None => state.open.value(self.look.motion, now),
        }
    }

    /// Whether it is drawn over the window: open, or folding.
    fn grown(&self, state: &State) -> bool {
        self.drawn.is_none() && !self.glass.waits() && (self.open || self.way(state, Instant::now()) > 0.0)
    }

    /// Sends each of its states toward where it is now. Open or folding, nothing lights it: the
    /// keyboard is in its list.
    fn refresh(&self, state: &mut State, now: Instant) {
        let motion = self.look.motion;
        let shut = self.enabled() && self.drawn.is_none() && !self.open && self.way(state, now) <= 0.0;
        let on = |on: bool| f32::from(u8::from(on));
        let hovered = state.hovered || self.preview == Some(Preview::Hovered);
        let pressed = state.down && state.hovered || self.preview == Some(Preview::Pressed);
        state.hover.to(on(shut && hovered), motion, now);
        state.press.to(on(shut && pressed), motion, now);
        state.light.to(shut && self.focused, motion, now);
    }

    fn moving(&self, state: &State, now: Instant) -> bool {
        let motion = self.look.motion;
        state.hover.moving(motion, now)
            || state.press.moving(motion, now)
            || state.light.moving(motion, now)
            || state.open.moving(motion, now)
    }

    /// Its value row alone, `width` across.
    fn shut_node(&mut self, tree: &mut Tree, renderer: &Renderer, width: f32) -> layout::Node {
        let size = Size::new(width, self.height());
        self.head
            .as_widget_mut()
            .layout(&mut tree.children[HEAD], renderer, &layout::Limits::new(size, size))
    }

    /// Its list and its value row, `width` across, the list over the row or under it.
    fn grown_node(&mut self, tree: &mut Tree, renderer: &Renderer, width: f32, up: bool) -> layout::Node {
        let head = self.shut_node(tree, renderer, width);
        let room = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let rows = self
            .rows
            .as_widget_mut()
            .layout(&mut tree.children[ROWS], renderer, &room);
        let (row, drop) = (self.height(), rows.size().height);
        let (head, rows) = if up {
            (head.move_to(Point::new(0.0, drop)), rows)
        } else {
            (head, rows.move_to(Point::new(0.0, row)))
        };
        layout::Node::with_children(Size::new(width, row + drop), vec![rows, head])
    }

    /// Its box and what it holds, shut.
    fn draw_shut(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        head: Layout<'_>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let now = Instant::now();
        let bounds = head.bounds();
        self.face(state, now).draw(renderer, &self.look, bounds);
        self.draw_head(tree, renderer, theme, style, head, viewport);
        self.draw_light(state, renderer, bounds, now, viewport);
    }

    /// Its box grown `way` of the way over `layout`, its list and its value row.
    fn draw_grown(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        (theme, style): (&Theme, &renderer::Style),
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut parts = layout.children();
        let (Some(rows), Some(head)) = (parts.next(), parts.next()) else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        let now = Instant::now();
        let way = self.way(state, now);
        let whole = layout.bounds();
        let up = rows.bounds().y < head.bounds().y;
        let hidden = rows.bounds().height * (1.0 - way);
        let bounds = Rectangle {
            y: if up { whole.y + hidden } else { whole.y },
            height: whole.height - hidden,
            ..whole
        };
        let face = self.face(state, now);
        self.glass
            .draw(renderer, &state.kept, [bounds, whole], viewport, (face.fill, way));
        if let Some(clip) = bounds.intersection(viewport) {
            let list = |renderer: &mut Renderer| {
                self.rows
                    .as_widget()
                    .draw(&tree.children[ROWS], renderer, theme, style, rows, cursor, &clip);
            };
            // A row cut by the surface's edge would show past its corner.
            if way < 1.0 || scrolls(rows) {
                let corner = radius(Radius::Control);
                rounded(renderer, bounds, corner, |renderer| renderer.with_layer(clip, list));
            } else {
                renderer.with_layer(clip, list);
            }
            // Over the list, which scrolls away under it.
            renderer.with_layer(clip, |renderer| self.draw_rule(renderer, rows.bounds(), up));
        }
        renderer.with_layer(*viewport, |renderer| {
            let line = Border {
                color: color::alpha(face.line, 1.0 - way),
                width: self.look.hairline(),
                radius: radius(Radius::Control).into(),
            };
            fill(renderer, bounds, line, Color::TRANSPARENT);
            self.draw_head(tree, renderer, theme, style, head, viewport);
        });
        self.draw_light(state, renderer, head.bounds(), now, viewport);
    }

    /// The rule between the value row and the list, at the list's edge.
    fn draw_rule(&self, renderer: &mut Renderer, rows: Rectangle, up: bool) {
        let inset = f32::from(Space::S12.px());
        let thick = self.look.hairline();
        let rule = Rectangle {
            x: rows.x + inset,
            y: if up { rows.y + rows.height - thick } else { rows.y },
            width: rows.width - 2.0 * inset,
            height: thick,
        };
        fill(renderer, rule, Border::default(), Sunken::SOFT.line(&self.look));
    }

    fn draw_head(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        head: Layout<'_>,
        viewport: &Rectangle,
    ) {
        self.head.as_widget().draw(
            &tree.children[HEAD],
            renderer,
            theme,
            style,
            head,
            mouse::Cursor::Unavailable,
            viewport,
        );
    }

    fn draw_light(
        &self,
        state: &State,
        renderer: &mut Renderer,
        bounds: Rectangle,
        now: Instant,
        viewport: &Rectangle,
    ) {
        let motion = self.look.motion;
        let lit = state.light.value(motion, now);
        if lit > 0.0 {
            let press = state.press.value(motion, now);
            Neon::tube(&self.look, Radius::Control, Tone::Accent).draw(renderer, bounds, lit, press, viewport);
        }
    }

    fn face(&self, state: &State, now: Instant) -> Face {
        if !self.enabled() {
            return Face::disabled(&self.look);
        }
        let motion = self.look.motion;
        let lit = state.light.value(motion, now);
        let rise = rise(state.hover.value(motion, now), state.press.value(motion, now));
        Face::usable(&self.look, lit.max(rise), 0.0)
    }

    fn publish(&self, act: Act, shell: &mut Shell<'_, M>) {
        if let Some(on_act) = &self.on_act {
            shell.publish(on_act(act));
        }
    }

    /// The pointer's press on the value row, `over` it: `act` as it lets go there.
    fn press(&self, state: &mut State, event: &Event, over: bool, act: Act, shell: &mut Shell<'_, M>) {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over && !shell.is_event_captured() => {
                state.down = true;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.down => {
                state.down = false;
                if over {
                    self.publish(act, shell);
                }
                shell.request_redraw();
            }
            _ => {}
        }
    }
}

/// Whether `rows`, the list, shows less than all its options.
fn scrolls(rows: Layout<'_>) -> bool {
    let options = rows.children().next().and_then(|view| view.children().next());
    options.is_some_and(|options| options.bounds().height > rows.bounds().height)
}

fn fill(renderer: &mut Renderer, bounds: Rectangle, border: Border, colour: Color) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border,
            snap: true,
            ..renderer::Quad::default()
        },
        Background::Color(colour),
    );
}

impl<M> Widget<M, Theme, Renderer> for Picker<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let now = Instant::now();
        let on = |preview: Preview| f32::from(u8::from(self.preview == Some(preview)));
        tree::State::new(State {
            hovered: false,
            down: false,
            hover: control::Fade::new(on(Preview::Hovered), Duration::Short, now),
            press: control::Fade::new(on(Preview::Pressed), Duration::Micro, now),
            light: Light::new(self.focused && self.enabled() && !self.open, now),
            open: Fade::new(OPENS, self.open),
            up: None,
            kept: Kept::default(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.head), Tree::new(&self.rows)]
    }

    fn diff(&self, tree: &mut Tree) {
        let motion = self.look.motion;
        let state = tree.state.downcast_mut::<State>();
        if self.open && !state.open.shown() {
            state.up = None;
        }
        state.open.to(self.open, motion, starts(self.open, self.taken, motion));
        self.refresh(state, Instant::now());
        tree.diff_children(&[&self.head, &self.rows].map(Element::as_widget));
    }

    fn size(&self) -> Size<Length> {
        let height = if self.drawn.is_some() {
            Length::Shrink
        } else {
            Length::Fixed(self.height())
        };
        Size::new(Length::Fill, height)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let scale = self.look.scale;
        let width = scale.snap_up(limits.max().width.max(limits.min().width));
        match self.drawn {
            Some(drawn) if drawn.way > 0.0 => self.grown_node(tree, renderer, width, drawn.up),
            _ => {
                let head = self.shut_node(tree, renderer, width);
                layout::Node::with_children(head.size(), vec![head])
            }
        }
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let mut parts = layout.children();
        if parts.len() > 1
            && let Some(rows) = parts.next()
        {
            self.rows
                .as_widget_mut()
                .operate(&mut tree.children[ROWS], rows, renderer, operation);
        }
        if let Some(head) = parts.next() {
            self.head
                .as_widget_mut()
                .operate(&mut tree.children[HEAD], head, renderer, operation);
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
        if let Some(head) = layout.children().last() {
            self.head.as_widget_mut().update(
                &mut tree.children[HEAD],
                event,
                head,
                mouse::Cursor::Unavailable,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        let state = tree.state.downcast_mut::<State>();
        if let Event::Window(window::Event::Resized(size)) = event {
            state.kept.resized(*size);
        }
        let grown = self.grown(state);
        let over = self.enabled() && self.drawn.is_none() && cursor.is_over(layout.bounds());
        if over != state.hovered {
            state.hovered = over;
            shell.request_redraw();
        }
        if !grown {
            self.press(state, event, over, Act::Open(self.picked.unwrap_or(0)), shell);
        }
        self.refresh(state, Instant::now());
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && self.moving(state, *now)
        {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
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
        if self.grown(tree.state.downcast_ref::<State>()) {
            return;
        }
        let mut parts = layout.children();
        if parts.len() > 1 {
            self.draw_grown(tree, renderer, (theme, style), layout, cursor, viewport);
        } else if let Some(head) = parts.next() {
            self.draw_shut(tree, renderer, theme, style, head, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        if !self.grown(tree.state.downcast_ref::<State>()) {
            return None;
        }
        Some(overlay::Element::new(Box::new(Grown {
            shut: layout.bounds() + translation,
            clip: *viewport,
            picker: self,
            tree,
        })))
    }
}

/// A select over the window, its box grown into its list.
struct Grown<'a, 'b, M> {
    picker: &'b mut Picker<'a, M>,
    tree: &'b mut Tree,
    /// Where its shut box is on the window.
    shut: Rectangle,
    /// The room that clips it there.
    clip: Rectangle,
}

/// Whether a list `drop` tall goes over a select `shut` in `room`: where it is too tall for the
/// room under it and there is more over it.
pub(super) fn grows_up(shut: Rectangle, drop: f32, room: Rectangle) -> bool {
    let below = room.y + room.height - (shut.y + shut.height);
    below < drop && shut.y - room.y > below
}

impl<M> overlay::Overlay<M, Theme, Renderer> for Grown<'_, '_, M> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let picker = &mut *self.picker;
        let scale = picker.look.scale;
        let grown = self.tree.state.downcast_ref::<State>().up;
        let mut node = picker.grown_node(self.tree, renderer, self.shut.width, grown == Some(true));
        let drop = node.size().height - picker.height();
        let up = grown.unwrap_or_else(|| {
            let window = Rectangle::with_size(bounds);
            let room = self.clip.intersection(&window).unwrap_or(window);
            let up = grows_up(self.shut, drop, room);
            if up {
                node = picker.grown_node(self.tree, renderer, self.shut.width, up);
            }
            self.tree.state.downcast_mut::<State>().up = Some(up);
            up
        });
        let y = if up { self.shut.y - drop } else { self.shut.y };
        node.move_to(Point::new(scale.snap(self.shut.x), scale.snap(y)))
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(rows) = layout.children().next() {
            self.picker
                .rows
                .as_widget_mut()
                .operate(&mut self.tree.children[ROWS], rows, renderer, operation);
        }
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
        let mut parts = layout.children();
        let (Some(rows), Some(head)) = (parts.next(), parts.next()) else {
            return;
        };
        let picker = &mut *self.picker;
        // Folding, it takes no input.
        let cursor = if picker.open {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        if picker.open {
            let state = self.tree.state.downcast_mut::<State>();
            let pressed = matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_)));
            if pressed && !cursor.is_over(layout.bounds()) {
                picker.publish(Act::Close, shell);
            }
            picker.press(state, event, cursor.is_over(head.bounds()), Act::Close, shell);
        }
        picker.rows.as_widget_mut().update(
            &mut self.tree.children[ROWS],
            event,
            rows,
            cursor,
            renderer,
            clipboard,
            shell,
            &rows.bounds(),
        );
    }

    fn mouse_interaction(&self, layout: Layout<'_>, cursor: mouse::Cursor, renderer: &Renderer) -> mouse::Interaction {
        let mut parts = layout.children();
        let (Some(rows), Some(head)) = (parts.next(), parts.next()) else {
            return mouse::Interaction::default();
        };
        if !self.picker.open || !cursor.is_over(layout.bounds()) {
            return mouse::Interaction::default();
        }
        if cursor.is_over(head.bounds()) {
            return mouse::Interaction::Pointer;
        }
        self.picker
            .rows
            .as_widget()
            .mouse_interaction(&self.tree.children[ROWS], rows, cursor, &rows.bounds(), renderer)
            .max(mouse::Interaction::Idle)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let cursor = if self.picker.open {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        let everywhere = Rectangle::with_size(Size::INFINITE);
        self.picker
            .draw_grown(self.tree, renderer, (theme, style), layout, cursor, &everywhere);
    }
}
