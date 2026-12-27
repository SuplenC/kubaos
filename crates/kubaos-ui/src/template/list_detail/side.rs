//! What is under a [`super::ListDetail`]'s header, giving way as the window gets shorter.
//!
//! # Owns
//!
//! - [`Under`], which shares the room out: the list takes what is left, down to its first rows;
//!   then the keys go, and past that it is taller than its room and scrolls.
//!
//! # Not here
//!
//! - The scroll round it, and what the parts are: [`super`].

use std::cell::Cell;
use std::rc::Rc;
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
use iced::advanced::widget::Id;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::window;

use crate::component::list::SCROLL_INSET;
use crate::fade;
use crate::fade::Fade;
use crate::fade::Timing;
use crate::motion::Motion;
use crate::probe::Align;
use crate::probe::Axis;
use crate::probe::Tag;
use crate::probe::probe;
use crate::tokens::Duration;
use crate::tokens::Easing;

/// The keys fade in their room before they give it up, and take it back before they fade in.
const KEYS: Timing = Timing {
    comes: (Duration::Short, Easing::Standard),
    goes: (Duration::Short, Easing::Standard),
};

pub(super) struct Under<'a, M> {
    pub list: Element<'a, M>,
    /// The id of the row the list is never shorter than the foot of.
    pub least: Id,
    /// The parts under the list, each on whole device pixels.
    pub rest: Vec<Element<'a, M>>,
    pub keys: Option<Element<'a, M>>,
    /// The room kept under it all.
    pub foot: f32,
    pub motion: Motion,
    /// The room it scrolls in, which the scroll round it was given.
    pub shown: Rc<Cell<Size>>,
}

impl<'a, M: 'a> Under<'a, M> {
    pub fn view(self) -> Element<'a, M> {
        let mut parts = vec![self.list];
        parts.extend(self.rest);
        let keys = self.keys.map(|keys| {
            parts.push(keys);
            parts.len() - 1
        });
        let shared = Shared {
            parts,
            keys,
            least: self.least,
            foot: self.foot,
            // The fade is as short as reduced motion's, so it stays with it.
            motion: self.motion.no_reduced(),
            shown: self.shown,
        };
        let tag = Tag::Layout {
            axis: Axis::Y,
            gap: 0.0,
            align: Align::Start,
        };
        probe(tag, Element::new(shared))
    }
}

/// The list, then the rest, the keys last.
struct Shared<'a, M> {
    parts: Vec<Element<'a, M>>,
    /// Where the keys are among the parts.
    keys: Option<usize>,
    least: Id,
    foot: f32,
    motion: Motion,
    shown: Rc<Cell<Size>>,
}

/// The keys coming and going; none before the first layout, which places them at once.
#[derive(Debug, Default)]
struct State {
    keys: Option<Fade>,
    /// Whether the keys take their room in the last layout.
    roomed: bool,
}

/// Finds the foot of the container called `id`.
struct FootOf<'a> {
    id: &'a Id,
    foot: Option<f32>,
}

impl Operation for FootOf<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(self.id) {
            self.foot = Some(bounds.y + bounds.height);
        }
    }
}

impl<M> Shared<'_, M> {
    /// How tall the list is at the least, `width` wide: its first rows and the well round them, or
    /// as tall as it is where it has none.
    fn least(&mut self, tree: &mut Tree, renderer: &Renderer, width: f32) -> f32 {
        let list = self.parts[0].as_widget_mut();
        let room = layout::Limits::new(Size::ZERO, Size::new(width, self.shown.get().height));
        let node = list.layout(tree, renderer, &room);
        let mut row = FootOf {
            id: &self.least,
            foot: None,
        };
        list.operate(tree, Layout::new(&node), renderer, &mut row);
        match row.foot {
            Some(foot) => foot + f32::from(SCROLL_INSET.px()),
            None => 0.0,
        }
    }

    fn parts<'b>(&'b self, layout: Layout<'b>) -> impl Iterator<Item = (usize, &'b Element<'b, M>, Layout<'b>)>
    where
        M: 'b,
    {
        layout
            .children()
            .zip(&self.parts)
            .enumerate()
            .map(|(index, (layout, part))| (index, part, layout))
    }
}

impl<M> Widget<M, Theme, Renderer> for Shared<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let width = limits.max().width;
        let shown = self.shown.get().height;
        let natural = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let mut nodes: Vec<layout::Node> = self
            .parts
            .iter_mut()
            .zip(&mut tree.children)
            .skip(1)
            .map(|(part, tree)| part.as_widget_mut().layout(tree, renderer, &natural))
            .collect();
        let height = |node: &layout::Node| node.size().height;
        let keys = self.keys.map_or(0.0, |keys| height(&nodes[keys - 1]));
        let rest = nodes.iter().map(height).sum::<f32>() - keys + self.foot;
        let least = self.least(&mut tree.children[0], renderer, width);

        let fits = shown + 1e-3 >= least + rest + keys;
        let state = tree.state.downcast_mut::<State>();
        let now = Instant::now();
        let fade = state.keys.get_or_insert_with(|| Fade::new(KEYS, fits));
        fade.to(fits, self.motion, now);
        state.roomed = fits || fade.moving(self.motion, now);
        let keys = if state.roomed { keys } else { 0.0 };

        let list = layout::Limits::new(Size::ZERO, Size::new(width, (shown - rest - keys).max(least)));
        nodes.insert(
            0,
            self.parts[0]
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &list),
        );
        if let Some(keys) = self.keys.filter(|_| !state.roomed) {
            nodes.truncate(keys);
        }
        let mut y = 0.0;
        for node in &mut nodes {
            *node = std::mem::take(node).move_to(Point::new(0.0, y));
            // The list fills the room it was given, whatever it needs of it.
            y += if y == 0.0 {
                list.max().height
            } else {
                node.size().height
            };
        }
        layout::Node::with_children(Size::new(width, y), nodes)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.traverse(&mut |operation| {
            for ((part, tree), layout) in self.parts.iter_mut().zip(&mut tree.children).zip(layout.children()) {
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
        let state = tree.state.downcast_ref::<State>();
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && let Some(keys) = state.keys
        {
            if keys.moving(self.motion, *now) {
                shell.request_redraw();
            } else if state.roomed && !keys.shown() {
                shell.invalidate_layout();
            }
        }
        for ((part, tree), layout) in self.parts.iter_mut().zip(&mut tree.children).zip(layout.children()) {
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
        self.parts(layout)
            .map(|(index, part, layout)| {
                part.as_widget()
                    .mouse_interaction(&tree.children[index], layout, cursor, viewport, renderer)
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
        let state = tree.state.downcast_ref::<State>();
        let opacity = state.keys.map_or(1.0, |keys| keys.value(self.motion, Instant::now()));
        for (index, part, layout) in self.parts(layout) {
            let draw = |renderer: &mut Renderer| {
                part.as_widget()
                    .draw(&tree.children[index], renderer, theme, style, layout, cursor, viewport);
            };
            if self.keys == Some(index) {
                fade::group(renderer, layout.bounds(), opacity, draw);
            } else {
                draw(renderer);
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
        overlay::from_children(&mut self.parts, tree, layout, renderer, viewport, translation)
    }
}
