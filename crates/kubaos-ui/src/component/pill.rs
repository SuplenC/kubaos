//! Pills: the bar's items, symbols and short words side by side, lying flat on its glass.
//!
//! A pill is `size.bar_row` tall, its content `space.s8` apart, centred on device pixels, with no
//! fill and no ends of its own. Only what must be seen across the room (a recording, the screen
//! shared, the camera in use) sits in a filled capsule inside it, `size.bar_capsule` tall; one item
//! of a flat pill can sit in a capsule of its own (an alarm ringing).
//!
//! A pressable one is a control in the state model ([`crate::control`]), though never a stop for
//! Tab, so it never lights: its capsules take the state layer, and its content dips as it is
//! pressed. When its content changes, what stays keeps its place, what leaves fades out as its room
//! closes and what arrives fades in as its room opens.
//!
//! # Owns
//!
//! - [`pill`], built up with [`Pill`], its [`Item`]s and its [`PillTone`].
//!
//! # Not here
//!
//! - What stays and what changes: [`change`]. The row and the capsule in it: [`rooms`]. The edge
//!   light that answers the pointer on a flat pill: the bar's.

mod change;
mod rooms;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::Transformation;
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

use self::change::Slot;
use self::change::Way;
use self::change::changed;
use self::change::still;
use self::rooms::Capsule;
use self::rooms::Pressed;
use self::rooms::Rooms;
use self::rooms::Shared;
use self::rooms::draw_capsule;
use crate::color;
use crate::component::badge::Mark;
use crate::component::badge::badged_icon;
use crate::component::button::Preview;
use crate::component::hint::Held;
use crate::component::hint::Opens;
use crate::component::hint::placed_hint;
use crate::control::Face;
use crate::control::Ink;
use crate::control::Moment;
use crate::control::control;
use crate::icon::Icon;
use crate::icon::inked;
use crate::layout::Gap;
use crate::look::Look;
use crate::probe;
use crate::probe::Align;
use crate::probe::Axis;
use crate::probe::Fixed;
use crate::probe::Tag;
use crate::snap::whole;
use crate::text;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::IconSize;
use crate::tokens::Radius;
use crate::tokens::ScaleFactor;
use crate::tokens::Space;
use crate::tokens::Type;

/// What a pill says about its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PillTone {
    /// The bar's own, flat.
    #[default]
    Neutral,
    /// A preview build, flat, its words in `cold`.
    Preview,
    /// The screen being recorded, in a capsule.
    Recording,
    /// The screen shared, in a capsule.
    Sharing,
    /// The camera in use, in a capsule.
    Camera,
}

impl PillTone {
    /// The colour of its words and symbols.
    fn ink(self, look: &Look) -> Color {
        let c = look.colors;
        match self {
            PillTone::Neutral => c.on_surface,
            PillTone::Preview => c.cold,
            PillTone::Recording | PillTone::Camera => c.on_error_container,
            PillTone::Sharing => c.on_sharing_container,
        }
    }

    /// Its capsule's fill, or none for one lying flat.
    fn capsule(self, look: &Look) -> Option<Color> {
        let c = look.colors;
        match self {
            PillTone::Neutral | PillTone::Preview => None,
            PillTone::Recording | PillTone::Camera => Some(c.error_container),
            PillTone::Sharing => Some(c.sharing_container),
        }
    }
}

/// What one item in a flat pill can be that the rest are not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CapsuleTone {
    /// A timer or an alarm ringing, until it is answered.
    Ringing,
}

/// One thing in a pill's row.
#[derive(Debug, Clone, PartialEq)]
pub struct Item(Content);

#[derive(Debug, Clone, PartialEq)]
enum Content {
    Symbol(Icon),
    Badged(Icon, Mark),
    Words(String),
    Paired(Vec<Item>),
    Capsule(CapsuleTone, Vec<Item>),
}

impl Item {
    /// A symbol in the pill's ink, the bar's 16.
    pub fn symbol(glyph: Icon) -> Item {
        Item(Content::Symbol(glyph))
    }

    /// A symbol with a badge on its corner.
    pub fn badged(glyph: Icon, mark: Mark) -> Item {
        Item(Content::Badged(glyph, mark))
    }

    /// Words in the pill's ink.
    pub fn words(words: impl Into<String>) -> Item {
        Item(Content::Words(words.into()))
    }

    /// A symbol and its own value, `space.s4` apart: one thing in the row.
    pub fn paired(symbol: Item, value: Item) -> Item {
        Item(Content::Paired(vec![symbol, value]))
    }

    /// A symbol and its value ringing, in a capsule of their own on `primary`, the pill's other
    /// items flat beside it.
    pub fn ringing(symbol: Item, value: Item) -> Item {
        Item(Content::Capsule(CapsuleTone::Ringing, vec![symbol, value]))
    }

    /// The items in a row of them.
    fn inside(&self) -> &[Item] {
        match &self.0 {
            Content::Paired(items) | Content::Capsule(_, items) => items,
            Content::Symbol(_) | Content::Badged(..) | Content::Words(_) => &[],
        }
    }
}

/// A pill of items, built up then drawn with [`Pill::view`].
#[derive(Debug)]
pub struct Pill<'a, M> {
    items: Vec<Item>,
    tone: PillTone,
    end: Option<Space>,
    gap: Gap,
    on_press: Option<M>,
    tooltip: Option<&'a str>,
    opens: Opens,
    preview: Option<Preview>,
    from: Option<Vec<Item>>,
}

/// A pill of `items`, flat and at rest until it is given a tone or a press.
pub fn pill<'a, M>(items: impl IntoIterator<Item = Item>) -> Pill<'a, M> {
    Pill {
        items: items.into_iter().collect(),
        tone: PillTone::default(),
        end: None,
        gap: Space::S8.into(),
        on_press: None,
        tooltip: None,
        opens: Opens::Below,
        preview: None,
        from: None,
    }
}

impl<'a, M: Clone + 'a> Pill<'a, M> {
    #[must_use]
    pub fn tone(self, tone: PillTone) -> Self {
        Pill { tone, ..self }
    }

    /// Room round a lone symbol, `space.s4` at each end, which the bar's edge light measures it by.
    #[must_use]
    pub fn lone(self) -> Self {
        self.end(Space::S4)
    }

    /// The room at each end, where a pill sets its own.
    #[must_use]
    pub fn end(self, end: Space) -> Self {
        Pill { end: Some(end), ..self }
    }

    /// The gap between its items, `space.s8` until it is given another.
    #[must_use]
    pub fn gap(self, gap: impl Into<Gap>) -> Self {
        Pill {
            gap: gap.into(),
            ..self
        }
    }

    /// What a press on it sends.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        Pill {
            on_press: Some(message),
            ..self
        }
    }

    /// Its name, in a hint under a pressable one while the pointer is on it.
    #[must_use]
    pub fn tooltip(self, name: &'a str) -> Self {
        Pill {
            tooltip: Some(name),
            ..self
        }
    }

    /// Its hint above it whatever the room.
    #[must_use]
    pub fn hint_above(self) -> Self {
        Pill {
            opens: Opens::Above,
            ..self
        }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Pill {
            preview: Some(preview),
            ..self
        }
    }

    /// Caught at the start of its change from `items`, whatever the time: a sample of the change.
    #[must_use]
    pub fn changing_from(self, items: impl IntoIterator<Item = Item>) -> Self {
        Pill {
            from: Some(items.into_iter().collect()),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let pressed = Shared::new(Cell::new(Pressed::default()));
        let capsule = self.tone.capsule(look);
        let end = self.end.or(capsule.map(|_| Space::S8));
        let ink = self.tone.ink(look);
        let body = Element::new(Body {
            look: *look,
            items: self.items,
            from: self.from,
            end: end.map_or(0.0, |end| f32::from(end.px())),
            gap: self.gap.px(),
            ink,
            capsule,
            pressed: Rc::clone(&pressed),
            line: None,
        });
        let view = match self.on_press {
            None => body,
            Some(message) => {
                let pressable: Element<'a, M> = control(look, body, Radius::Full, Ink::steady(ink))
                    .face(Told(pressed))
                    .on_press_maybe(Some(message))
                    .pin(self.preview.map(Preview::pin))
                    .into();
                match self.tooltip {
                    Some(name) => {
                        let shown = self.preview.is_some();
                        placed_hint(look, pressable, name, shown, Held::Centred, self.opens)
                    }
                    None => pressable,
                }
            }
        };
        probe::component("Pill", ["", "", ""], Fixed::HEIGHT, view)
    }
}

/// A control's face that draws nothing: it tells the content drawn after it how far the press has
/// gone, for its capsules and its dip.
struct Told(Shared);

impl Face for Told {
    fn draw(&self, _renderer: &mut Renderer, _bounds: Rectangle, moment: Moment) {
        self.0.set(Pressed {
            rise: moment.rise,
            press: moment.press,
        });
    }
}

/// A pill's content, as tall as the bar's row: its line of items, and the capsule behind them.
struct Body<'a, M> {
    look: Look,
    items: Vec<Item>,
    /// The items it is caught changing from, for a sample.
    from: Option<Vec<Item>>,
    end: f32,
    gap: f32,
    ink: Color,
    capsule: Option<Color>,
    pressed: Shared,
    /// The line of items, built as it is laid out: while it changes it holds what is leaving too,
    /// which only the state knows.
    line: Option<Element<'a, M>>,
}

/// The items a pill shows, and how it last changed to them.
struct State {
    items: Vec<Item>,
    change: Option<Change>,
}

struct Change {
    slots: Vec<Slot>,
    /// When it began, or none for a sample caught at its start.
    at: Option<Instant>,
}

impl Change {
    fn elapsed(&self, now: Instant) -> std::time::Duration {
        self.at
            .map_or_else(Default::default, |at| now.saturating_duration_since(at))
    }
}

/// What a line's items are built with.
struct Build<'l> {
    look: &'l Look,
    ink: Color,
    pressed: &'l Shared,
    /// How far the change has gone, 0 to 1.
    open: f32,
    /// How much of what is being built shows, 0 to 1.
    shown: f32,
}

impl Build<'_> {
    /// How much of an item doing `way` shows.
    fn within(&self, way: Way) -> Self {
        let open = match way {
            Way::Stays => 1.0,
            Way::Leaves => 1.0 - self.open,
            Way::Arrives => self.open,
        };
        Build {
            shown: self.shown * open,
            ..*self
        }
    }

    fn faded(&self, colour: Color) -> Color {
        color::alpha(colour, colour.a * self.shown)
    }

    fn rooms<'a, M: 'a>(&self, slots: &[Slot], gap: f32) -> Element<'a, M> {
        Element::new(Rooms {
            look: *self.look,
            gap,
            items: slots
                .iter()
                .map(|slot| (self.within(slot.way).item(slot), slot.way))
                .collect(),
            open: self.open,
        })
    }

    /// The rows inside it are at rest but where they change, and report themselves as the rows
    /// they are.
    fn item<'a, M: 'a>(&self, slot: &Slot) -> Element<'a, M> {
        let gap = f32::from(Space::S4.px());
        match &slot.item.0 {
            Content::Symbol(glyph) => inked(self.look, *glyph, IconSize::S16),
            Content::Words(words) => whole(self.look.scale, text::inked(words.clone(), Type::ButtonSmall)),
            Content::Badged(glyph, mark) => {
                // A badge has colours of its own, so it fades with its room by them.
                let mut look = *self.look;
                let c = &mut look.colors;
                for colour in [
                    &mut c.error,
                    &mut c.on_error,
                    &mut c.primary,
                    &mut c.on_primary,
                    &mut c.success,
                    &mut c.warning,
                    &mut c.sharing,
                    &mut c.microphone,
                    &mut c.recording,
                ] {
                    *colour = self.faded(*colour);
                }
                badged_icon(&look, *glyph, IconSize::S16, self.faded(self.ink), Some(*mark))
            }
            Content::Paired(_) => probe::probe(line(gap), self.rooms(&slot.inside, gap)),
            Content::Capsule(CapsuleTone::Ringing, _) => {
                let c = self.look.colors;
                let capsule = Element::new(Capsule {
                    look: *self.look,
                    content: self.rooms(&slot.inside, gap),
                    fill: self.faded(c.primary),
                    ink: self.faded(c.on_primary),
                    pressed: Rc::clone(self.pressed),
                });
                probe::probe(line(gap), capsule)
            }
        }
    }
}

/// A row of items `gap` apart, as the geometry check reads it.
fn line(gap: f32) -> Tag {
    Tag::Layout {
        axis: Axis::X,
        gap,
        align: Align::Centre,
    }
}

impl<'a, M: 'a> Body<'a, M> {
    /// The line of items as `state` has it now.
    fn build(&self, state: &State, now: Instant) -> Element<'a, M> {
        let build = Build {
            look: &self.look,
            ink: self.ink,
            pressed: &self.pressed,
            open: state.change.as_ref().map_or(1.0, |change| {
                let elapsed = change.elapsed(now);
                self.look
                    .motion
                    .progress(Duration::Medium, Easing::StandardDecel, elapsed)
            }),
            shown: 1.0,
        };
        match &state.change {
            Some(change) => build.rooms(&change.slots, self.gap),
            None => probe::probe(line(self.gap), build.rooms(&still(&self.items), self.gap)),
        }
    }

    fn changing(&self, change: &Change, now: Instant) -> bool {
        change.at.is_none() || change.elapsed(now) < self.look.motion.duration(Duration::Medium)
    }

    /// The line's box or its capsule's across the whole pill, which dips as it is pressed.
    fn clip(&self, bounds: Rectangle, line: f32) -> Rectangle {
        let height = match self.capsule {
            Some(_) => f32::from(tokens::Size::BarCapsule.px()),
            None => line,
        };
        Rectangle {
            y: bounds.y + self.look.scale.centre(bounds.height - height),
            height,
            ..bounds
        }
    }
}

impl<'a, M: 'a> Widget<M, Theme, Renderer> for Body<'a, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            items: self.items.clone(),
            change: self.from.as_ref().map(|from| Change {
                slots: changed(from, &self.items),
                at: None,
            }),
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.items == self.items {
            return;
        }
        state.change = (!self.look.motion.is_reduced()).then(|| Change {
            slots: changed(&state.items, &self.items),
            at: Some(Instant::now()),
        });
        state.items.clone_from(&self.items);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fixed(f32::from(tokens::Size::BarRow.px())))
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, _limits: &layout::Limits) -> layout::Node {
        let now = Instant::now();
        let state = tree.state.downcast_mut::<State>();
        if state.change.as_ref().is_some_and(|change| !self.changing(change, now)) {
            state.change = None;
        }
        let line = self.line.insert(self.build(tree.state.downcast_ref::<State>(), now));
        match tree.children.first_mut() {
            Some(kept) => kept.diff(&*line),
            None => tree.children.push(Tree::new(&*line)),
        }
        let node = line
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &layout::Limits::NONE);
        let height = f32::from(tokens::Size::BarRow.px());
        let size = node.size();
        let width = self.look.scale.snap_up(size.width + self.end * 2.0);
        let down = self.look.scale.centre(height - size.height);
        layout::Node::with_children(Size::new(width, height), vec![node.move_to(Point::new(self.end, down))])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let (Some(line), Some(inside)) = (&mut self.line, layout.children().next()) {
            line.as_widget_mut()
                .operate(&mut tree.children[0], inside, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        // The rooms are as wide as the change has gone, so each frame of it lays the line out; the
        // one after its end settles it.
        let moving = state.change.as_ref().is_some_and(|change| change.at.is_some());
        if moving && matches!(event, Event::Window(iced::window::Event::RedrawRequested(_))) {
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (Some(line), Some(inside)) = (&self.line, layout.children().next()) else {
            return;
        };
        let pressed = self.pressed.get();
        let clip = self.clip(layout.bounds(), inside.bounds().height);
        let inked = renderer::Style { text_color: self.ink };
        let drawn = |renderer: &mut Renderer| {
            if let Some(fill) = self.capsule {
                draw_capsule(renderer, &self.look, clip, fill, pressed.rise);
            }
            line.as_widget()
                .draw(&tree.children[0], renderer, theme, &inked, inside, cursor, viewport);
        };
        if pressed.press > 0.0 {
            let dip = 1.0 + (ScaleFactor::PressDip.value() - 1.0) * pressed.press;
            let centre = clip.center() - Point::ORIGIN;
            renderer.with_transformation(about(centre, dip), drawn);
        } else {
            drawn(renderer);
        }
    }
}

/// Everything drawn `scale` as large about `centre`.
fn about(centre: Vector, scale: f32) -> Transformation {
    Transformation::translate(centre.x, centre.y)
        * Transformation::scale(scale)
        * Transformation::translate(-centre.x, -centre.y)
}

#[cfg(test)]
mod tests;
