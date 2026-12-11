//! Hints: a control's name in a small bubble beside it, while the pointer is over it or the
//! keyboard is on it. An icon-only button has no other words, so its hint is its accessible label.
//!
//! # Owns
//!
//! - [`hint`], [`hint_at_start`] and [`placed_hint`], where a bubble sits ([`Held`], [`Opens`]),
//!   the bubble alone ([`bubble`]), and the floating that a tooltip's card shares ([`floating`]).
//!
//! # Not here
//!
//! - The tooltip's card: [`crate::component::tooltip`].

use std::cell::Cell;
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
use iced::widget;
use iced::widget::text::IntoFragment;

use crate::elevation;
use crate::fade;
use crate::focus::Light;
use crate::layout::Inset;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Motion;
use crate::probe;
use crate::probe::Fixed;
use crate::probe::Floating;
use crate::probe::Role;
use crate::probe::Tag;
use crate::scale::Scale;
use crate::snap::whole;
use crate::text;
use crate::tokens::Radius;
use crate::tokens::Space;
use crate::tokens::Type;

/// Where a hint's bubble sits across its control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    /// Centred on it: every hint that fits.
    Centred,
    /// Its start on the control's: a control that starts something wider than itself (a slider's
    /// icon, a row's name), so a long name never hangs past that edge.
    Start,
    /// Its end on the control's: a control at the window's end (a page title's reset).
    End,
}

/// Which side of its control a hint's bubble opens on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opens {
    /// Below, unless the box that cuts or scrolls its control has no room for it there: then
    /// above, so a bubble never makes a well scroll or hangs past what holds it.
    Below,
    /// Above whatever the room: a part that always sits at its container's foot (a toolbar at a
    /// well's foot).
    Above,
}

/// `content` with `label` in a bubble under it while hovered, or while `shown` (the keyboard is on
/// it): the inverse colours, `label` type, the row radius, centred `space.s8` below it.
pub fn hint<'a, M: 'a>(look: &Look, content: impl Into<Element<'a, M>>, label: &'a str, shown: bool) -> Element<'a, M> {
    placed_hint(look, content, label, shown, Held::Centred, Opens::Below)
}

/// [`hint`], its bubble held to the control's start rather than centred: for a control that starts
/// something wider than itself, a row's name, whose hint reads from where the name does.
pub fn hint_at_start<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    label: &'a str,
    shown: bool,
) -> Element<'a, M> {
    placed_hint(look, content, label, shown, Held::Start, Opens::Below)
}

/// [`hint`], its bubble `held` across its control and opening as `opens` says. Wherever it is
/// held, a bubble that would run past a side of the box that cuts its control moves along that side
/// until it is whole inside, `space.s8` from the edge. It fades in and out over `short` on
/// `standard` and never flickers; over a disabled control it still shows under the pointer.
pub fn placed_hint<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    label: impl IntoFragment<'a>,
    shown: bool,
    held: Held,
    opens: Opens,
) -> Element<'a, M> {
    let bubble = widget::container(words(look, label, None)).padding(Inset::xy(Space::S8, Space::S4).padding());
    let side = match opens {
        Opens::Below => Side::Below,
        Opens::Above => Side::Above,
    };
    Element::new(Hint {
        content: content.into(),
        bubble: bubble.into(),
        shown,
        place: Place { side, held },
        look: Some(Bubbled {
            fill: look.colors.on_surface,
            ink: look.colors.surface,
        }),
        scale: look.scale,
        motion: look.motion,
    })
}

/// The bubble alone, saying `label`, in the flow where it is put: a sample of the bubble itself.
pub fn bubble<'a, M: 'a>(look: &Look, label: &'a str) -> Element<'a, M> {
    let c = look.colors;
    let drawn = widget::container(words(look, label, Some(c.surface)))
        .padding(Inset::xy(Space::S8, Space::S4).padding())
        .style(move |_theme| widget::container::Style {
            background: Some(Background::Color(c.on_surface)),
            border: Border::default().rounded(radius(Radius::Row)),
            ..widget::container::Style::default()
        });
    probe::component("Hint", ["", "", ""], Fixed::HEIGHT, drawn)
}

/// A bubble's words, in `colour` or its overlay's, their box rounded up to whole device pixels as
/// the bubble's is.
fn words<'a, M: 'a>(look: &Look, label: impl IntoFragment<'a>, colour: Option<Color>) -> Element<'a, M> {
    let shaped = widget::text(label)
        .font(text::font(Type::Label))
        .size(f32::from(Type::Label.size()))
        .line_height(text::line_height(Type::Label));
    let shaped = match colour {
        Some(colour) => shaped.color(colour),
        None => shaped,
    };
    probe::probe(Tag::Text, whole(look.scale, shaped))
}

/// [`hint`] beside its control, `space.s8` past its end, at the pointer's height and kept within
/// the control's: for a strip taller than its bubble, a collapsible's rail. Shown with no pointer
/// over it, it stands at the strip's middle.
pub(crate) fn hint_beside<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    label: impl Into<String>,
    shown: bool,
) -> Element<'a, M> {
    Element::new(Hint {
        content: content.into(),
        bubble: widget::container(words(look, label.into(), None))
            .padding(Inset::xy(Space::S8, Space::S4).padding())
            .into(),
        shown,
        place: Place {
            side: Side::Beside(None),
            held: Held::Start,
        },
        look: Some(Bubbled {
            fill: look.colors.on_surface,
            ink: look.colors.surface,
        }),
        scale: look.scale,
        motion: look.motion,
    })
}

/// Which side of its control a floating bubble takes, and how it moves when there is no room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Side {
    /// Under it, or over it where the box that cuts its control has no room below.
    Below,
    /// Over it, whatever the room.
    Above,
    /// Over it, starting where it starts: a tooltip, whose card is taller than the room a
    /// control's foot usually leaves, and wider than a chip at a toolbar's start, so centred it
    /// would hang past the panel. With no room above it, under it instead, still starting where
    /// it starts: a control in a header at the window's top.
    Card,
    /// Past its end, centred this far down it, or at its middle.
    Beside(Option<f32>),
}

/// Where a bubble floats: its side and where it is held across.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    side: Side,
    held: Held,
}

/// A hint's own look, which its overlay draws: its fill and the colour of its words. A
/// tooltip's card draws itself.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bubbled {
    fill: Color,
    ink: Color,
}

/// `content` with `bubble` floating 8 from it on `side`, kept inside the window, while hovered or
/// while `shown`, fading in and out over `short` on `standard`.
pub(crate) fn floating<'a, M: 'a>(
    look: &Look,
    content: impl Into<Element<'a, M>>,
    bubble: impl Into<Element<'a, M>>,
    shown: bool,
    side: Side,
    held: Held,
) -> Element<'a, M> {
    Element::new(Hint {
        content: content.into(),
        bubble: bubble.into(),
        shown,
        place: Place { side, held },
        look: None,
        scale: look.scale,
        motion: look.motion,
    })
}

struct Hint<'a, M> {
    content: Element<'a, M>,
    bubble: Element<'a, M>,
    shown: bool,
    place: Place,
    /// A hint's look, or none for a card that draws its own.
    look: Option<Bubbled>,
    scale: Scale,
    motion: Motion,
}

/// Whether the pointer is over the control, how far its bubble shows, and the box that last cut
/// the control as it was drawn.
struct State {
    hovered: bool,
    light: Light,
    /// How far down the control the pointer is.
    at: Option<f32>,
    /// The box that cuts the control, from the control's top left, as the last draw saw it.
    cut: Cell<Option<Rectangle>>,
}

impl<M> Hint<'_, M> {
    fn open(&self, state: &State) -> bool {
        self.shown || state.hovered
    }

    /// Where its bubble goes now: one beside its control follows the pointer down it.
    fn placed(&self, state: &State) -> Place {
        let side = match self.place.side {
            Side::Beside(_) => Side::Beside(state.at.filter(|_| state.hovered || !self.shown)),
            side => side,
        };
        Place { side, ..self.place }
    }
}

impl<M> Widget<M, Theme, Renderer> for Hint<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        // A bubble shown from the start (a pinned sample, a control focused as it is made) shows
        // at once; one the pointer or the keyboard brings fades in.
        tree::State::new(State {
            hovered: false,
            light: Light::new(self.shown, Instant::now()),
            at: None,
            cut: Cell::new(None),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::new(&self.bubble)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        let open = self.open(state);
        state.light.to(open, self.motion, Instant::now());
        tree.diff_children(&[&self.content, &self.bubble].map(Element::as_widget));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let (content_tree, rest) = tree.children.split_at_mut(1);
        self.content
            .as_widget_mut()
            .operate(&mut content_tree[0], layout, renderer, operation);
        // A bubble shown is part of what its control holds for the geometry check, floating beside
        // it as the mockups' is.
        let state = tree.state.downcast_ref::<State>();
        if !self.open(state) {
            return;
        }
        let node = bubble_node(&mut self.bubble, &mut rest[0], renderer, self.scale);
        let placed = place(self.placed(state), layout.bounds(), node.size(), None, self.scale);
        let node = node.move_to(placed);
        let bounds = Rectangle::new(placed, node.size());
        // A card's own probe names it.
        let mut role = Floating(if self.look.is_some() {
            Role::Component {
                name: "Hint".to_owned(),
                variant: String::new(),
                fixed: Fixed::HEIGHT,
            }
        } else {
            Role::Box
        });
        operation.custom(None, bounds, &mut role);
        let bubble = &mut self.bubble;
        operation.traverse(&mut |operation| {
            if let Some(child) = Layout::new(&node).children().next() {
                bubble.as_widget_mut().operate(&mut rest[0], child, renderer, operation);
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
        let over = cursor.is_over(layout.bounds());
        let now = Instant::now();
        let state = tree.state.downcast_mut::<State>();
        if state.hovered != over {
            state.hovered = over;
            let open = self.open(state);
            state.light.to(open, self.motion, now);
            shell.invalidate_layout();
            shell.request_redraw();
        }
        if matches!(self.place.side, Side::Beside(_))
            && let Some(at) = cursor.position_in(layout.bounds()).map(|at| at.y)
            && state.at != Some(at)
        {
            state.at = Some(at);
            shell.request_redraw();
        }
        if let Event::Window(iced::window::Event::RedrawRequested(at)) = event
            && state.light.moving(self.motion, *at)
        {
            shell.request_redraw();
        }
        self.content.as_widget_mut().update(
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
        self.content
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
        // The viewport is the box that cuts the control, in the control's own coordinates: kept
        // from it, it stays right however far a scroll round it has moved the two together.
        let at = layout.bounds().position();
        tree.state.downcast_ref::<State>().cut.set(Some(Rectangle {
            x: viewport.x - at.x,
            y: viewport.y - at.y,
            ..*viewport
        }));
        self.content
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
        let state = tree.state.downcast_ref::<State>();
        let opacity = state.light.value(self.motion, Instant::now());
        let cut = state.cut.get();
        let placed = self.placed(state);
        let (content_tree, rest) = tree.children.split_at_mut(1);
        let inner = self
            .content
            .as_widget_mut()
            .overlay(&mut content_tree[0], layout, renderer, viewport, translation);
        let anchor = layout.bounds() + translation;
        let bubble = (opacity > 0.0).then(|| {
            overlay::Element::new(Box::new(Bubble {
                content: &mut self.bubble,
                tree: &mut rest[0],
                anchor,
                cut: cut.map(|cut| Rectangle {
                    x: cut.x + anchor.x,
                    y: cut.y + anchor.y,
                    ..cut
                }),
                place: placed,
                look: self.look,
                opacity,
                scale: self.scale,
            }))
        });
        let all: Vec<_> = inner.into_iter().chain(bubble).collect();
        (!all.is_empty()).then(|| overlay::Group::with_children(all).overlay())
    }
}

/// The bubble laid out at its own size, rounded up to whole device pixels.
fn bubble_node<M>(bubble: &mut Element<'_, M>, tree: &mut Tree, renderer: &Renderer, scale: Scale) -> layout::Node {
    let node = bubble
        .as_widget_mut()
        .layout(tree, renderer, &layout::Limits::new(Size::ZERO, Size::INFINITE));
    let size = node.size();
    let size = Size::new(scale.snap_up(size.width), scale.snap_up(size.height));
    layout::Node::with_children(size, vec![node])
}

/// Half of `spare` logical pixels on a whole device pixel, a tie rounded up, as the mockups'
/// `round(nearest, …)` rounds: how far a bubble sits from its control's start, centred on it,
/// whether it is wider than the control or not.
fn across(spare: f32, scale: Scale) -> f32 {
    let f = scale.factor();
    (spare * f / 2.0 + 0.5 + 1e-3).floor() / f
}

/// Where a bubble `size` big floats beside `anchor`, its control, on whole device pixels: on its
/// side and held across as `place` says, moved whole inside `cut`, the box that cuts the control
/// (the window, a scrolling pane), `space.s8` from its sides, where it would run past them.
fn place(place: Place, anchor: Rectangle, size: Size, cut: Option<Rectangle>, scale: Scale) -> Point {
    let apart = f32::from(Space::S8.px());
    let below = anchor.y + anchor.height + apart;
    let above = anchor.y - apart - size.height;
    if let Side::Beside(at) = place.side {
        // Nearest, a tie up, as the mockups' `round(nearest, …)`; then within the control.
        let at = at.unwrap_or(anchor.height / 2.0) - size.height / 2.0;
        let y = (at * scale.factor() + 0.5 + 1e-3).floor() / scale.factor();
        let y = y.min(anchor.height - size.height).max(0.0);
        return Point::new(scale.snap(anchor.x + anchor.width + apart), scale.snap(anchor.y + y));
    }
    let y = match place.side {
        Side::Below => match cut {
            Some(cut) if below + size.height > cut.y + cut.height => above,
            _ => below,
        },
        Side::Above => above,
        Side::Card => {
            if above < cut.map_or(0.0, |cut| cut.y) {
                below
            } else {
                above
            }
        }
        Side::Beside(_) => anchor.y,
    };
    let x = match place.held {
        Held::Centred => anchor.x + across(anchor.width - size.width, scale),
        Held::Start => anchor.x,
        Held::End => anchor.x + anchor.width - size.width,
    };
    let x = scale.snap(x);
    let x = match cut {
        Some(cut) if place.side == Side::Card => x.clamp(cut.x, (cut.x + cut.width - size.width).max(cut.x)),
        Some(cut) => {
            let start = cut.x + apart - x;
            let end = cut.x + cut.width - apart - (x + size.width);
            x + if start > 0.0 {
                scale.snap(start)
            } else if end < 0.0 {
                scale.snap(end)
            } else {
                0.0
            }
        }
        None => x,
    };
    Point::new(x, scale.snap(y))
}

struct Bubble<'a, 'b, M> {
    content: &'b mut Element<'a, M>,
    tree: &'b mut Tree,
    /// The control's bounds on the window.
    anchor: Rectangle,
    /// The box that cuts the control on the window, when it has been drawn.
    cut: Option<Rectangle>,
    place: Place,
    look: Option<Bubbled>,
    opacity: f32,
    scale: Scale,
}

impl<M> overlay::Overlay<M, Theme, Renderer> for Bubble<'_, '_, M> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let node = bubble_node(self.content, self.tree, renderer, self.scale);
        let window = Rectangle::with_size(bounds);
        // A card keeps inside the window; a hint inside the box that cuts its control.
        let cut = match self.place.side {
            Side::Card => window,
            Side::Below | Side::Above | Side::Beside(_) => {
                self.cut.and_then(|cut| cut.intersection(&window)).unwrap_or(window)
            }
        };
        let at = place(self.place, self.anchor, node.size(), Some(cut), self.scale);
        let y = at.y.max(0.0);
        node.move_to(Point::new(at.x, y))
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let Some(bubble) = layout.children().next() else {
            return;
        };
        // A card's shadow fades with it; a hint casts none.
        let reach = if self.look.is_some() {
            0.0
        } else {
            elevation::SHADOW_REACH
        };
        let bounds = layout.bounds().expand(reach);
        fade::group(renderer, bounds, self.opacity, |renderer| {
            let style = match self.look {
                Some(look) => {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: layout.bounds(),
                            border: Border::default().rounded(radius(Radius::Row)),
                            snap: true,
                            ..renderer::Quad::default()
                        },
                        Background::Color(look.fill),
                    );
                    renderer::Style { text_color: look.ink }
                }
                None => *style,
            };
            self.content.as_widget().draw(
                self.tree,
                renderer,
                theme,
                &style,
                bubble,
                cursor,
                &Rectangle::with_size(Size::INFINITE),
            );
        });
    }
}
