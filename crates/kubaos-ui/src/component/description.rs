//! Description lists: facts beside their labels, as a summary reads them.
//!
//! A line may end in an action (a small Text icon button), in a column of its own past the values:
//! it shows while the pointer is on its line or the keyboard is on it, and takes no press while it
//! is hidden.
//!
//! # Owns
//!
//! - [`description_list`] and [`Fact`], one label and its value.
//!
//! # Not here
//!
//! - Rows that are picked or pressed: [`crate::component::list`].

use std::fmt;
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
use iced::advanced::text::Paragraph as _;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::window;

use crate::fade::group;
use crate::grid::weighted;
use crate::look::Look;
use crate::motion::Tween;
use crate::probe;
use crate::probe::Fixed;
use crate::scale::Scale;
use crate::snap::snapped;
use crate::text::line;
use crate::text::one_line;
use crate::text::text;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Size as SizeToken;
use crate::tokens::Space;
use crate::tokens::Type;

/// Between a label's column, its value's and its action's, and between one fact and the next.
const GAP: Space = Space::S8;

/// One fact: its label, its value, an optional quieter line under the value and an optional action
/// at its line's end.
pub struct Fact<'a, M> {
    label: &'a str,
    value: String,
    sub: Option<String>,
    action: Option<Element<'a, M>>,
    pinned: bool,
}

impl<M> fmt::Debug for Fact<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Fact")
            .field("label", &self.label)
            .field("value", &self.value)
            .field("sub", &self.sub)
            .field("action", &self.action.is_some())
            .finish_non_exhaustive()
    }
}

impl<'a, M> Fact<'a, M> {
    #[must_use]
    pub fn new(label: &'a str, value: impl Into<String>) -> Fact<'a, M> {
        Fact {
            label,
            value: value.into(),
            sub: None,
            action: None,
            pinned: false,
        }
    }

    /// A second line under the value, in mono, one line: a path, an email, a version, which
    /// break badly wrapped mid-token, so they get a line of their own.
    #[must_use]
    pub fn detail(self, detail: impl Into<String>) -> Self {
        Fact {
            sub: Some(detail.into()),
            ..self
        }
    }

    /// What can be done with it, at its line's end: a small Text icon button. It shows while the
    /// pointer is on the line, and while it has the keyboard ([`Fact::focused`]).
    #[must_use]
    pub fn action(self, action: impl Into<Element<'a, M>>) -> Self {
        Fact {
            action: Some(action.into()),
            ..self
        }
    }

    /// Whether the keyboard is on its action, which then shows.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Fact {
            pinned: focused,
            ..self
        }
    }
}

/// `facts` one under the other, 8 apart: each label in `small` a quarter of the width, its value in
/// `body` the rest, wrapping, the two on one baseline. A label is never narrower than its longest
/// word.
pub fn description_list<'a, M: 'a>(look: &Look, facts: impl IntoIterator<Item = Fact<'a, M>>) -> Element<'a, M> {
    let c = look.colors;
    let mut children = Vec::new();
    let mut lines = Vec::new();
    let mut words = Vec::new();
    for fact in facts {
        words.extend(fact.label.split(' '));
        let line_of = Line {
            detail: fact.sub.is_some(),
            action: fact.action.is_some(),
            pinned: fact.pinned,
        };
        children.push(text(fact.label, Type::Small, c.on_surface_variant));
        children.push(text(fact.value, Type::Body, c.on_surface));
        children.extend(fact.sub.map(|sub| line(sub, Type::Mono, c.on_surface_variant)));
        children.extend(fact.action);
        lines.push(line_of);
    }
    let least = words
        .into_iter()
        .map(|word| Paragraph::with_text(one_line(word, Type::Small)).min_width())
        .fold(0.0, f32::max);
    let acting = lines.iter().any(|line| line.action);
    let view = Element::new(Facts {
        children,
        lines,
        acting,
        least,
        scale: look.scale,
    });
    let variant = if acting { "actions" } else { "" };
    probe::component("DescriptionList", [variant, "", ""], Fixed::NONE, view)
}

type Paragraph = <Renderer as iced::advanced::text::Renderer>::Paragraph;

/// What a fact's line holds past its label and value.
#[derive(Debug, Clone, Copy)]
struct Line {
    detail: bool,
    action: bool,
    /// Its action shows whatever the pointer does.
    pinned: bool,
}

impl Line {
    /// How many children it has: its label, its value, its detail and its action.
    fn children(self) -> usize {
        2 + usize::from(self.detail) + usize::from(self.action)
    }
}

struct Facts<'a, M> {
    /// Each line's label, value, detail and action, one line after another.
    children: Vec<Element<'a, M>>,
    lines: Vec<Line>,
    /// Whether any line has an action, which gives every line the column for one.
    acting: bool,
    /// How wide the longest word of the labels is.
    least: f32,
    scale: Scale,
}

/// How far each line's action shows, and the boxes of the lines the pointer is looked for in.
#[derive(Default)]
struct State {
    shown: Vec<Tween>,
    lines: Vec<Rectangle>,
}

fn action_fade(shown: bool) -> Tween {
    Tween::new(f32::from(u8::from(shown)), Duration::Short, Easing::Standard)
}

impl<M> Facts<'_, M> {
    /// The index of each line's action among the children.
    fn actions(&self) -> impl Iterator<Item = Option<usize>> + '_ {
        let mut first = 0;
        self.lines.iter().map(move |line| {
            first += line.children();
            line.action.then(|| first - 1)
        })
    }

    /// Which line child `index` is the action of.
    fn line_of_action(&self, index: usize) -> Option<usize> {
        self.actions().position(|action| action == Some(index))
    }
}

/// How far down a line of `style` its baseline is, in whole device pixels: Geist's rounded ascent
/// and descent centred in the line, the odd pixel under them, as the mockups' browser sets a line.
fn baseline(style: Type, scale: Scale) -> f32 {
    let size = scale.to_device(f32::from(style.size()));
    let (ascent, descent) = ((1.005 * size).round(), (0.295 * size).round());
    let spare = scale.to_device(f32::from(style.line())).round() - ascent - descent;
    (spare / 2.0).floor() + ascent
}

impl<M> Widget<M, Theme, Renderer> for Facts<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            shown: self.lines.iter().map(|line| action_fade(line.pinned)).collect(),
            lines: Vec::new(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
        let state = tree.state.downcast_mut::<State>();
        state.shown.resize_with(self.lines.len(), || action_fade(false));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let scale = self.scale;
        let width = limits.width(Length::Fill).max().width;
        let gap = f32::from(GAP.px());
        let quarter = weighted(width, &[1, 3], GAP, scale)[0].width;
        let label_width = quarter.max(scale.snap_up(self.least));
        let value_x = label_width + gap;
        let action = f32::from(SizeToken::ControlSm.px());
        let end = if self.acting { action + gap } else { 0.0 };
        let value_width = (width - value_x - end).max(0.0);
        let drop = (baseline(Type::Body, scale) - baseline(Type::Small, scale)) / scale.factor();
        let within = |width: f32| layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let mut nodes = Vec::with_capacity(self.children.len());
        let mut boxes = Vec::with_capacity(self.lines.len());
        let mut children = self.children.iter_mut().zip(&mut tree.children);
        let mut y = 0.0;
        for line in &self.lines {
            let mut lay = |width: f32| {
                children.next().map_or_else(layout::Node::default, |(child, state)| {
                    snapped(scale, &child.as_widget_mut().layout(state, renderer, &within(width)))
                })
            };
            let label = lay(label_width);
            let value = lay(value_width);
            let detail = line.detail.then(|| lay(value_width));
            let pressable = line.action.then(|| lay(action));
            let detail_y = value.size().height + f32::from(Space::S4.px());
            let value_height = detail
                .as_ref()
                .map_or(value.size().height, |detail| detail_y + detail.size().height);
            let height = scale.snap_up((drop + label.size().height).max(value_height));
            nodes.push(label.move_to(Point::new(0.0, y + drop)));
            nodes.push(value.move_to(Point::new(value_x, y)));
            nodes.extend(detail.map(|detail| detail.move_to(Point::new(value_x, y + detail_y))));
            nodes.extend(pressable.map(|node| {
                // Centred down the line and no part of its height, the odd device pixel after it.
                let down = scale.centre(height - node.size().height);
                let x = width - node.size().width;
                node.move_to(Point::new(x, y + down))
            }));
            boxes.push(Rectangle::new(Point::new(0.0, y), Size::new(width, height)));
            y += height + gap;
        }
        tree.state.downcast_mut::<State>().lines = boxes;
        layout::Node::with_children(Size::new(width, (y - gap).max(0.0)), nodes)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.container(None, layout.bounds());
        let now = Instant::now();
        let shown = &tree.state.downcast_ref::<State>().shown;
        let drawn: Vec<bool> = (0..self.children.len())
            .map(|index| {
                self.line_of_action(index)
                    .is_none_or(|line| shown[line].value(now) > 0.0)
            })
            .collect();
        operation.traverse(&mut |operation| {
            let children = self.children.iter_mut().zip(&mut tree.children);
            for (((child, state), node), drawn) in children.zip(layout.children()).zip(&drawn) {
                if !drawn {
                    continue;
                }
                child.as_widget_mut().operate(state, node, renderer, operation);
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
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => Instant::now(),
        };
        let origin = layout.position() - Point::ORIGIN;
        let Tree { state, children, .. } = tree;
        let state = state.downcast_mut::<State>();
        for ((shown, line), bounds) in state.shown.iter_mut().zip(&self.lines).zip(&state.lines) {
            let shows = line.action && (line.pinned || cursor.is_over(*bounds + origin));
            let target = f32::from(u8::from(shows));
            let turned = (shown.target() - target).abs() > f32::EPSILON;
            shown.to(target, now);
            if turned || shown.moving(now) {
                shell.request_redraw();
            }
        }
        let hidden: Vec<bool> = (0..self.children.len())
            .map(|index| {
                let line = self.line_of_action(index);
                line.is_some_and(|line| state.shown[line].target() <= 0.0)
            })
            .collect();
        for (((child, tree), node), hidden) in self
            .children
            .iter_mut()
            .zip(children)
            .zip(layout.children())
            .zip(hidden)
        {
            let cursor = if hidden { mouse::Cursor::Unavailable } else { cursor };
            child
                .as_widget_mut()
                .update(tree, event, node, cursor, renderer, clipboard, shell, viewport);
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
        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, state), node)| {
                child
                    .as_widget()
                    .mouse_interaction(state, node, cursor, viewport, renderer)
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
        let state = tree.state.downcast_ref::<State>();
        for (index, ((child, tree), node)) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .enumerate()
        {
            let draw = |renderer: &mut Renderer| {
                child
                    .as_widget()
                    .draw(tree, renderer, theme, style, node, cursor, viewport);
            };
            let shown = self
                .line_of_action(index)
                .map_or(1.0, |line| state.shown[line].value(now));
            if shown >= 1.0 {
                draw(renderer);
            } else if shown > 0.0 {
                group(
                    renderer,
                    node.bounds().expand(f32::from(tokens::FOCUS_FAR)),
                    shown,
                    draw,
                );
            }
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
        overlay::from_children(&mut self.children, tree, layout, renderer, viewport, translation)
    }
}
