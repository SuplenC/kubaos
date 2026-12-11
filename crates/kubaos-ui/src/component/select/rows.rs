//! A select's options one under the other, at most eight in view before they scroll, the
//! highlighted one kept in view.

use std::slice;

use iced::Element;
use iced::Event;
use iced::Length;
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
use iced::advanced::renderer;
use iced::advanced::widget::Id;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::operation::Scrollable;
use iced::advanced::widget::operation::scrollable::AbsoluteOffset;
use iced::advanced::widget::tree;
use iced::widget;
use iced::widget::scrollable;

use super::Act;
use super::List;
use super::OnAct;

/// The most options in view before the list scrolls.
const MOST: usize = 8;

/// The rows kept above the pick as the list opens scrolled, so it reads among its neighbours.
const ABOVE: f32 = 3.0;

pub(super) struct Rows<'a, M> {
    scroll: Element<'a, M>,
    count: usize,
    pad: f32,
    at: usize,
    pointed: bool,
    picked: usize,
    open: bool,
    on_act: Option<OnAct<'a, M>>,
}

impl<'a, M: 'a> Rows<'a, M> {
    /// `items`, `pad` inside the list, which `list` says the highlight of.
    pub(super) fn new(
        items: impl Iterator<Item = Element<'a, M>>,
        pad: f32,
        list: &List,
        picked: Option<usize>,
        open: bool,
        on_act: Option<OnAct<'a, M>>,
    ) -> Self {
        let items: Vec<_> = items.collect();
        let count = items.len();
        let column = widget::Column::with_children(items).width(Length::Fill).padding(pad);
        let scroll = widget::scrollable(column)
            .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::hidden()))
            .width(Length::Fill);
        Rows {
            scroll: scroll.into(),
            count,
            pad,
            at: list.highlighted(),
            pointed: list.is_pointed(),
            picked: picked.unwrap_or(0),
            open,
            on_act,
        }
    }
}

/// What the list last showed, so it scrolls as it opens and as its highlight moves.
#[derive(Debug, Default)]
struct Seen {
    /// The highlight it last brought into view; none while it is shut.
    at: Option<usize>,
}

/// Where each row lies in the list, from its scroll's `node`.
fn places(node: &layout::Node) -> Vec<Rectangle> {
    node.children()
        .first()
        .map(|column| column.children().iter().map(layout::Node::bounds).collect())
        .unwrap_or_default()
}

/// Scrolls a list to `opening`'s place, where it opens, then as little as it takes to bring `row`
/// into view with `pad` clear of the edge.
struct Bring {
    opening: Option<Rectangle>,
    row: Rectangle,
    pad: f32,
}

impl Operation for Bring {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        let most = (content.height - bounds.height).max(0.0);
        let from = self
            .opening
            .map_or(translation.y, |pick| pick.y - self.pad - ABOVE * pick.height);
        let top = self.row.y - self.pad;
        let foot = self.row.y + self.row.height + self.pad - bounds.height;
        let y = from.min(top).max(foot).clamp(0.0, most);
        state.scroll_to(AbsoluteOffset { x: None, y: Some(y) });
    }
}

/// Reads how far a list is scrolled.
#[derive(Default)]
struct Scrolled(f32);

impl Operation for Scrolled {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.0 = translation.y;
    }
}

impl<M> Rows<'_, M> {
    /// The option under `cursor`.
    fn under(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> Option<usize> {
        let at = cursor.position_over(layout.bounds())?;
        let scroll = layout.children().next()?;
        let mut scrolled = Scrolled::default();
        self.scroll
            .as_widget_mut()
            .operate(&mut tree.children[0], scroll, renderer, &mut scrolled);
        let y = at.y + scrolled.0;
        let column = scroll.children().next()?;
        column
            .children()
            .position(|row| (row.bounds().y..row.bounds().y + row.bounds().height).contains(&y))
    }
}

impl<M> Widget<M, Theme, Renderer> for Rows<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Seen>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Seen::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.scroll)]
    }

    fn diff(&self, tree: &mut Tree) {
        if !self.open {
            tree.state.downcast_mut::<Seen>().at = None;
        }
        tree.diff_children(slice::from_ref(&self.scroll));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let width = limits.max().width;
        let mut lay = |tall: f32| {
            let room = layout::Limits::new(Size::ZERO, Size::new(width, tall));
            self.scroll
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &room)
        };
        let mut node = lay(f32::INFINITY);
        let mut rows = places(&node);
        if self.count > MOST {
            let last = rows[MOST - 1];
            node = lay(last.y + last.height + self.pad);
            rows = places(&node);
        }
        let seen = tree.state.downcast_mut::<Seen>();
        if self.open
            && seen.at != Some(self.at)
            && let Some(&row) = rows.get(self.at)
        {
            let opening = seen.at.is_none().then(|| rows.get(self.picked).copied()).flatten();
            let mut bring = Bring {
                opening,
                row,
                pad: self.pad,
            };
            self.scroll
                .as_widget_mut()
                .operate(&mut tree.children[0], Layout::new(&node), renderer, &mut bring);
            seen.at = Some(self.at);
        }
        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(scroll) = layout.children().next() {
            self.scroll
                .as_widget_mut()
                .operate(&mut tree.children[0], scroll, renderer, operation);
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
        // Only a pointer that moves takes the highlight: a list opening under a resting one keeps
        // it on the pick.
        if self.open
            && let Event::Mouse(mouse::Event::CursorMoved { .. }) = event
            && let Some(index) = self.under(tree, layout, cursor, renderer)
            && (index != self.at || !self.pointed)
            && let Some(on_act) = &self.on_act
        {
            shell.publish(on_act(Act::Point(index)));
        }
        if let Some(scroll) = layout.children().next() {
            self.scroll.as_widget_mut().update(
                &mut tree.children[0],
                event,
                scroll,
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
            .map_or_else(mouse::Interaction::default, |scroll| {
                self.scroll
                    .as_widget()
                    .mouse_interaction(&tree.children[0], scroll, cursor, viewport, renderer)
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
        if let Some(scroll) = layout.children().next() {
            self.scroll
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, scroll, cursor, viewport);
        }
    }
}
