//! Collapsibles: a titled part that opens to show more, and closes to keep out of the way.
//!
//! The header is a control as tall as a row of a list: a chevron pointing on while it is shut and
//! down while it is open, its title, and a few words at its end when it has a summary. Open, what
//! it holds sits 8 under it in line with the title, an unlit rail of neon down its start side
//! under the chevron, which closes it too. The room under the header eases open and shut.
//!
//! # Owns
//!
//! - [`collapsible`], built up with [`Collapsible`], its room's motion and its rail.
//! - [`bring_back`], which scrolls a header back into view once its rail has closed it.
//!
//! # Not here
//!
//! - Whether it is open, and where the keyboard is: the app's.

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
use iced::advanced::widget::Id;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::widget;

use crate::color;
use crate::component::Pin;
use crate::component::button::Preview;
use crate::component::hint::hint_beside;
use crate::control::Control;
use crate::control::Face;
use crate::control::Ink;
use crate::control::Moment;
use crate::control::control;
use crate::control::state_layer;
use crate::focus::CONTENT_BLURS;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::focus::line_glow;
use crate::icon::Icon;
use crate::icon::pointing;
use crate::layout::Extent;
use crate::layout::Gap;
use crate::layout::Inset;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Motion;
use crate::probe;
use crate::probe::Fixed;
use crate::text::inked_line;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Role;
use crate::tokens::Size as SizeToken;
use crate::tokens::Space;
use crate::tokens::Type;

mod bring_back;

pub use self::bring_back::bring_back;

/// How the rail looks whatever the pointer does, its hint shown: a sample of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailPreview {
    /// Its line burning.
    Lit,
    /// Under a press.
    Pressed,
}

/// A collapsible, built up by [`collapsible`]; it becomes an [`Element`].
#[expect(
    clippy::struct_excessive_bools,
    reason = "Facts a part states apart: its owner's, and the keyboard and a key's press each frame."
)]
pub struct Collapsible<'a, M> {
    look: Look,
    title: String,
    summary: Option<String>,
    open: bool,
    content: Element<'a, M>,
    id: Option<Id>,
    on: Role,
    hangs: bool,
    on_toggle: Option<M>,
    on_rail: Option<M>,
    focused: bool,
    pressed: bool,
    preview: Option<Preview>,
    rail: Option<RailPreview>,
}

impl<M> std::fmt::Debug for Collapsible<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Collapsible")
            .field("title", &self.title)
            .field("summary", &self.summary)
            .field("open", &self.open)
            .finish_non_exhaustive()
    }
}

/// `content` under a header reading `title`, shown while `open`, in line with the title. Without
/// [`Collapsible::on_toggle`] it is disabled: its title, its chevron, its summary and its rail at
/// the disabled opacity, with no hover, no press and no focus. What it holds is the caller's to
/// disable and dim with it.
pub fn collapsible<'a, M>(
    look: &Look,
    title: impl Into<String>,
    open: bool,
    content: impl Into<Element<'a, M>>,
) -> Collapsible<'a, M> {
    Collapsible {
        look: *look,
        title: title.into(),
        summary: None,
        open,
        content: content.into(),
        id: None,
        on: Role::Surface,
        hangs: false,
        on_toggle: None,
        on_rail: None,
        focused: false,
        pressed: false,
        preview: None,
        rail: None,
    }
}

impl<'a, M: Clone + 'a> Collapsible<'a, M> {
    /// A few words at the header's end saying what it holds, there open or shut: `3 · 310 MB`.
    #[must_use]
    pub fn summary(self, summary: impl Into<String>) -> Self {
        Collapsible {
            summary: Some(summary.into()),
            ..self
        }
    }

    /// `message` as its header or its rail is pressed.
    #[must_use]
    pub fn on_toggle(self, message: M) -> Self {
        Collapsible {
            on_toggle: Some(message),
            ..self
        }
    }

    /// `message` as its rail is pressed instead: an app whose part can be longer than its view
    /// answers it by closing the part and scrolling its header back ([`bring_back`]).
    #[must_use]
    pub fn on_rail(self, message: M) -> Self {
        Collapsible {
            on_rail: Some(message),
            ..self
        }
    }

    /// What [`bring_back`] finds its header by.
    #[must_use]
    pub fn id(self, id: impl Into<Id>) -> Self {
        Collapsible {
            id: Some(id.into()),
            ..self
        }
    }

    /// The surface it sits on, a window's [`Role::Surface`] unless it says otherwise: with reduce
    /// motion, what it holds fades in out of it.
    #[must_use]
    pub fn on(self, on: Role) -> Self {
        Collapsible { on, ..self }
    }

    /// Its header reaches past the edges of its room by the header's inset, so its chevron stands
    /// where the words above and under it start.
    #[must_use]
    pub fn hangs(self) -> Self {
        Collapsible { hangs: true, ..self }
    }

    /// Whether the keyboard is on the header.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Collapsible { focused, ..self }
    }

    /// Whether Enter or Space holds the focused header down: its tube runs white-hot.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        Collapsible { pressed, ..self }
    }

    /// Its header shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Collapsible {
            preview: Some(preview),
            ..self
        }
    }

    /// Its rail shown lit or pressed whatever the pointer does.
    #[must_use]
    pub fn rail_preview(self, rail: RailPreview) -> Self {
        Collapsible {
            rail: Some(rail),
            ..self
        }
    }

    /// Its header: the chevron, the title and the summary, in the state model.
    fn header(&self) -> Element<'a, M> {
        let look = &self.look;
        let c = look.colors;
        let enabled = self.on_toggle.is_some();
        let lit = self.focused && enabled;
        let quiet = |content: Element<'a, M>| -> Control<'a, M> {
            control(look, content, Radius::Control, Ink::steady(c.on_surface_variant))
                .enabled(enabled)
                .part()
        };
        let chevron = quiet(pointing(look, Icon::ExpandMore, Type::BodyStrong.icon(), self.open));
        let title = stack(look, Gap::NONE)
            .width(Extent::Fill)
            .push(inked_line(self.title.clone(), Type::BodyStrong));
        let mut line = row(look, Space::S12)
            .center()
            .width(Extent::Fill)
            .push(chevron)
            .push(title);
        if let Some(summary) = &self.summary {
            let words = quiet(crate::snap::whole(look.scale, inked_line(summary.clone(), Type::Label)));
            // The row offers what the chevron and the two gaps leave.
            let beside = f32::from(Type::BodyStrong.icon().px()) + 2.0 * f32::from(Space::S12.px());
            line = line.push(Element::new(UpToHalf {
                content: words.into(),
                beside,
            }));
        }
        let inset = Inset::x(Space::S12).padding();
        let body = widget::container(line)
            .width(Length::Fill)
            .padding(inset)
            .center_y(f32::from(SizeToken::Row.px()));
        let pressable = control(
            look,
            crate::snap::placed(look.scale, body),
            Radius::Control,
            Ink::steady(c.on_surface),
        )
        .focused(lit)
        .key_pressed(self.pressed && lit)
        .on_press_maybe(self.on_toggle.clone())
        .pin(self.preview.map(Preview::pin));
        focus_ring(look, pressable, Radius::Control, lit, Tone::Accent)
            .hot()
            .pressed(self.pressed && lit)
            .into()
    }

    /// Its rail: a strip that takes the pointer, its line down the middle, its hint beside.
    fn strip(&self) -> Element<'a, M> {
        let look = &self.look;
        let enabled = self.on_toggle.is_some();
        let strip = widget::Space::new().width(Length::Fill).height(Length::Fill);
        let pressable = control(look, strip, Radius::Full, Ink::steady(look.colors.on_surface))
            .face(Rail { look: *look })
            .focused(enabled && self.rail == Some(RailPreview::Lit))
            .on_press_maybe(
                self.on_toggle
                    .clone()
                    .map(|toggle| self.on_rail.clone().unwrap_or(toggle)),
            )
            .pin((self.rail == Some(RailPreview::Pressed)).then_some(Pin::Pressed));
        if !enabled {
            return pressable.into();
        }
        hint_beside(look, pressable, format!("Close {}", self.title), self.rail.is_some())
    }
}

impl<'a, M: Clone + 'a> From<Collapsible<'a, M>> for Element<'a, M> {
    fn from(part: Collapsible<'a, M>) -> Self {
        let look = &part.look;
        let header = part.header();
        let rail = part.strip();
        let content = widget::container(crate::snap::whole(look.scale, part.content))
            .width(Length::Fill)
            .padding(
                Inset::NONE
                    .top(Space::S8)
                    .right(Space::S12)
                    .padding()
                    .left(content_start()),
            );
        let hang = if part.hangs { f32::from(Space::S12.px()) } else { 0.0 };
        probe::component(
            "Collapsible",
            [if part.open { "open" } else { "" }, "", ""],
            Fixed::HOLDS,
            Element::new(Room {
                look: *look,
                parts: [header, content.into(), rail],
                open: part.open,
                id: part.id,
                on: part.on.of(&look.colors),
                hang,
            }),
        )
    }
}

/// How far in what it holds starts: in line with the title, past the chevron and its gap.
fn content_start() -> f32 {
    2.0 * f32::from(Space::S12.px()) + f32::from(Type::BodyStrong.icon().px())
}

/// The rail's face: the state layer across the strip, and the line down its middle.
struct Rail {
    look: Look,
}

impl Face for Rail {
    fn draw(&self, renderer: &mut Renderer, bounds: Rectangle, moment: Moment) {
        let look = &self.look;
        let c = look.colors;
        let quad = |renderer: &mut Renderer, bounds: Rectangle, corner: f32, colour: Color| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border::default().rounded(corner),
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(colour),
            );
        };
        if moment.enabled && moment.rise > 0.0 {
            quad(renderer, bounds, radius(Radius::Full), state_layer(look, moment.rise));
        }
        let width = look.scale.stroke(f32::from(match look.mode {
            Mode::Dark => tokens::TABS_RAIL,
            Mode::Light => tokens::TABS_RAIL_DAY,
        }));
        let line = Rectangle {
            x: bounds.x + look.scale.snap((bounds.width - width) / 2.0),
            width,
            ..bounds
        };
        if moment.on() > 0.0 {
            for ring in line_glow(look.scale, width, CONTENT_BLURS) {
                ring.draw(renderer, line, color::alpha(c.primary, moment.on()));
            }
        }
        let unlit = color::alpha(c.primary, Opacity::SpinnerTrack.value());
        let colour = if moment.enabled {
            let lit = color::mix(Tone::Accent.glass(look), Tone::Accent.core(look), moment.signs);
            color::mix(unlit, lit, moment.lit)
        } else {
            color::alpha(unlit, Opacity::DisabledContent.value())
        };
        quad(renderer, line, 0.0, colour);
    }
}

/// `content`, a line at a row's end, no wider than half of the row, which `beside` of it is
/// already taken from.
struct UpToHalf<'a, M> {
    content: Element<'a, M>,
    beside: f32,
}

impl<M> Widget<M, Theme, Renderer> for UpToHalf<'_, M> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let half = f32::midpoint(limits.max().width, self.beside);
        self.content
            .as_widget_mut()
            .layout(tree, renderer, &limits.max_width(half))
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content.as_widget_mut().operate(tree, layout, renderer, operation);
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
        self.content
            .as_widget_mut()
            .update(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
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
        self.content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }
}

/// How far open a room is, 0 to 1, and since when it moves.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Reveal {
    from: f32,
    to: f32,
    at: Instant,
}

impl Reveal {
    fn new(open: bool, now: Instant) -> Reveal {
        let to = f32::from(u8::from(open));
        Reveal { from: to, to, at: now }
    }

    /// Opens or shuts from wherever it is at `now`; the same again changes nothing.
    fn to(&mut self, open: bool, motion: Motion, now: Instant) {
        let to = f32::from(u8::from(open));
        if (to - self.to).abs() > f32::EPSILON {
            *self = Reveal {
                from: self.value(motion, now),
                to,
                at: now,
            };
        }
    }

    fn pace(&self) -> (Duration, Easing) {
        if self.to > self.from {
            (Duration::Medium, Easing::StandardDecel)
        } else {
            (Duration::Short, Easing::StandardAccel)
        }
    }

    /// How far open it is at `now`; with reduce motion all the way at once.
    fn value(&self, motion: Motion, now: Instant) -> f32 {
        if motion.is_reduced() {
            return self.to;
        }
        let (duration, easing) = self.pace();
        let t = motion.progress(duration, easing, now.saturating_duration_since(self.at));
        self.from + (self.to - self.from) * t
    }

    /// Whether its room is still easing at `now`, which cuts what it holds.
    fn moving(&self, motion: Motion, now: Instant) -> bool {
        !motion.is_reduced() && self.running(motion, now)
    }

    /// How much of the surface round it still covers what it holds, with reduce motion: it fades
    /// in over [`Duration::Short`].
    fn veil(&self, motion: Motion, now: Instant) -> f32 {
        if !motion.is_reduced() || self.to <= self.from {
            return 0.0;
        }
        let elapsed = now.saturating_duration_since(self.at);
        1.0 - motion.progress(Duration::Short, Easing::Standard, elapsed)
    }

    /// Whether anything about it changes at `now`.
    fn running(&self, motion: Motion, now: Instant) -> bool {
        let elapsed = now.saturating_duration_since(self.at);
        elapsed < motion.duration(self.pace().0) && (self.to - self.from).abs() > f32::EPSILON
    }
}

/// The header over the room it opens.
struct Room<'a, M> {
    look: Look,
    /// The header, what it holds and the rail down that, in this order.
    parts: [Element<'a, M>; 3],
    open: bool,
    id: Option<Id>,
    /// The colour of the surface it sits on.
    on: Color,
    hang: f32,
}

struct State {
    reveal: Reveal,
    /// Whether the last layout laid out what it holds.
    laid: bool,
    /// Whether it was still moving at the last frame.
    moved: bool,
}

impl<M> Room<'_, M> {
    /// The room under the header as it is laid out, cut to how far open it is.
    fn under(layout: Layout<'_>) -> Rectangle {
        let bounds = layout.bounds();
        let header = layout.children().next().map_or(0.0, |header| header.bounds().height);
        Rectangle {
            y: bounds.y + header,
            height: bounds.height - header,
            ..bounds
        }
    }
}

/// How many of a room's parts take the pointer and report themselves: the header alone, or what it
/// holds too once it is open, which a room easing shut no longer does.
fn live(open: bool, tree: &Tree) -> usize {
    if open && tree.state.downcast_ref::<State>().laid {
        3
    } else {
        1
    }
}

impl<M> Widget<M, Theme, Renderer> for Room<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            reveal: Reveal::new(self.open, Instant::now()),
            laid: false,
            moved: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        state.reveal.to(self.open, self.look.motion, Instant::now());
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let width = limits.max().width;
        let [header, content, rail] = &mut self.parts;
        let [header_tree, content_tree, rail_tree] = &mut tree.children[..] else {
            return layout::Node::new(Size::ZERO);
        };
        let hung = layout::Limits::new(Size::ZERO, Size::new(width + 2.0 * self.hang, f32::INFINITY));
        let header = header
            .as_widget_mut()
            .layout(header_tree, renderer, &hung)
            .move_to(Point::new(-self.hang, 0.0));
        let top = header.size().height;
        let state = tree.state.downcast_mut::<State>();
        let open = state.reveal.value(self.look.motion, Instant::now());
        state.laid = open > 0.0;
        if !state.laid {
            return layout::Node::with_children(Size::new(width, top), vec![header]);
        }
        let content = content
            .as_widget_mut()
            .layout(
                content_tree,
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY)),
            )
            .move_to(Point::new(0.0, top));
        let held = content.size().height;
        let gap = f32::from(Space::S8.px());
        let strip = f32::from(SizeToken::CollapsibleRail.px());
        let chevron = f32::from(Type::BodyStrong.icon().px());
        let rail = rail
            .as_widget_mut()
            .layout(
                rail_tree,
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(strip, (held - gap).max(0.0))),
            )
            .move_to(Point::new(
                self.look
                    .scale
                    .snap(f32::from(Space::S12.px()) + (chevron - strip) / 2.0),
                top + gap,
            ));
        let shown = self.look.scale.snap(held * open);
        layout::Node::with_children(Size::new(width, top + shown), vec![header, content, rail])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let (Some(id), Some(header)) = (&self.id, layout.children().next()) {
            operation.container(Some(id), header.bounds());
        }
        let live = live(self.open, tree);
        let parts = &mut self.parts;
        operation.traverse(&mut |operation| {
            for ((part, tree), layout) in parts
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .take(live)
            {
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
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event {
            let motion = self.look.motion;
            let state = tree.state.downcast_mut::<State>();
            // The layout after the last frame of a move is the one it ends on.
            let running = state.reveal.running(motion, *now);
            if running || state.moved {
                state.moved = running;
                shell.invalidate_layout();
                shell.request_redraw();
            }
        }
        let live = live(self.open, tree);
        for ((part, tree), layout) in self
            .parts
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .take(live)
        {
            part.as_widget_mut()
                .update(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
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
        self.parts
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .take(live(self.open, tree))
            .map(|((part, tree), layout)| {
                part.as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        let now = Instant::now();
        let motion = self.look.motion;
        let state = tree.state.downcast_ref::<State>();
        let mut parts = self.parts.iter().zip(&tree.children).zip(layout.children());
        if let Some(((header, tree), layout)) = parts.next() {
            header
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
        let under = Self::under(layout);
        if !state.reveal.moving(motion, now) && self.open {
            // Open and still, it cuts nothing: a lit control's glow runs past the room.
            for ((part, tree), layout) in parts {
                part.as_widget()
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            }
            let veil = state.reveal.veil(motion, now);
            if veil > 0.0 {
                renderer.with_layer(*viewport, |renderer| {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: under,
                            snap: true,
                            ..renderer::Quad::default()
                        },
                        Background::Color(color::alpha(self.on, veil)),
                    );
                });
            }
            return;
        }
        if let Some(cut) = under.intersection(viewport) {
            renderer.with_layer(cut, |renderer| {
                for ((part, tree), layout) in parts {
                    part.as_widget()
                        .draw(tree, renderer, theme, style, layout, cursor, &cut);
                }
            });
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
        let live = live(self.open, tree);
        let all: Vec<_> = self
            .parts
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .take(live)
            .filter_map(|((part, tree), layout)| {
                part.as_widget_mut()
                    .overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();
        (!all.is_empty()).then(|| overlay::Group::with_children(all).overlay())
    }
}
