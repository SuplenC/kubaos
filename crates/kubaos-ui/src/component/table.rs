//! Tables: readings in columns, a dense row each, as the system monitor's processes are.
//!
//! A row is a line of body text with 4 above and below ([`Size::RowCompact`]), so many fit, and
//! the whole row is one control on the shared state model ([`crate::control`]): the pointer over
//! it lays the state layer across all its cells, the picked row takes the secondary container, and
//! the row the keyboard is on lights its tube, hot while a key holds it down unless it is picked.
//! Numbers sit at their column's right edge in `mono_large`, so their digits line up. A table is
//! never narrower than its columns need to hold their widest numbers: in less room it keeps that
//! width, and its place scrolls or cuts it.
//!
//! The table is one stop for Tab. Its app keeps which row the keyboard is on and moves it with
//! [`reached`].
//!
//! # Owns
//!
//! - [`table`], its [`Column`]s, [`table_row`], built up with [`TableRow`], and [`reached`].
//!
//! # Not here
//!
//! - Label and value pairs: [`crate::component::description`].

use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size as IcedSize;
use iced::Theme;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::keyboard::Key;
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget;

use crate::color;
use crate::component::button::Preview;
use crate::control::Fill;
use crate::control::Ink;
use crate::control::control;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::grid::weighted;
use crate::layout::Inset;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::scale::Scale;
use crate::snap::snap;
use crate::snap::snapped;
use crate::text::advance;
use crate::text::line;
use crate::text::text;
use crate::tokens;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// One column of a [`table`]: its title, its share of the width, and whether it holds numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column<'a> {
    title: &'a str,
    weight: u16,
    numeric: bool,
}

impl<'a> Column<'a> {
    /// A column of words titled `title`, `weight` shares of the width.
    #[must_use]
    pub fn new(title: &'a str, weight: u16) -> Column<'a> {
        Column {
            title,
            weight,
            numeric: false,
        }
    }

    /// A column of numbers: at its right edge, in mono.
    #[must_use]
    pub fn numeric(self) -> Column<'a> {
        Column { numeric: true, ..self }
    }
}

/// `rows` under a header naming `columns`.
pub fn table<'a, M: Clone + 'a>(
    look: &Look,
    columns: &[Column<'_>],
    rows: impl IntoIterator<Item = TableRow<M>>,
) -> Element<'a, M> {
    let c = look.colors;
    let rows: Vec<TableRow<M>> = rows.into_iter().collect();
    let least = narrowest(columns, &rows, look.scale);
    let weights: Vec<u16> = columns.iter().map(|column| column.weight).collect();
    let titles = columns.iter().map(|column| {
        let title = text(column.title.to_owned(), Type::Label, c.on_surface_variant);
        Cell {
            content: title,
            numeric: column.numeric,
        }
    });
    let header = widget::container(columns_of(look, weights, titles))
        .width(Length::Fill)
        .padding(Inset::xy(Space::S12, Space::S4).padding());
    let rows = rows.into_iter().map(|row| row.view(look, columns));
    let rows = std::iter::once(header.into()).chain(rows);
    let view = widget::Column::with_children(rows.map(|row| snap(look.scale, row))).width(Length::Fill);
    let held = Element::new(Held {
        content: view.into(),
        least,
    });
    probe::component("Table", ["", "", ""], Fixed::NONE, held)
}

/// The least width of a table of `rows` at `scale`, its ends included. `columns` keep their shares,
/// so the numbers widest for their column's share set it; words end in an ellipsis and ask for
/// nothing.
fn narrowest<M>(columns: &[Column<'_>], rows: &[TableRow<M>], scale: Scale) -> f32 {
    let shares: f32 = columns.iter().map(|column| f32::from(column.weight.max(1))).sum();
    let needed = columns
        .iter()
        .enumerate()
        .filter(|(_, column)| column.numeric)
        .map(|(at, column)| {
            let numbers = rows.iter().filter_map(|row| row.cells.get(at));
            let widest = numbers
                .map(|number| advance(number, Type::MonoLarge))
                .fold(advance(column.title, Type::Label), f32::max);
            scale.snap_up(scale.snap_up(widest) * shares / f32::from(column.weight.max(1)))
        })
        .fold(0.0, f32::max);
    let gap = scale.snap(f32::from(Space::S12.px()));
    let ends = 2.0 * f32::from(Space::S12.px());
    needed + gap * columns.len().saturating_sub(1) as f32 + ends
}

/// One row of a table, its `cells` left to right, built up then drawn with [`TableRow::view`].
#[derive(Debug)]
pub struct TableRow<M> {
    cells: Vec<String>,
    selected: bool,
    focused: bool,
    pressed: bool,
    preview: Option<Preview>,
    on_press: Option<M>,
}

/// A row of `cells`, one per column, each one line ending in an ellipsis where it doesn't fit.
pub fn table_row<M>(cells: Vec<String>) -> TableRow<M> {
    TableRow {
        cells,
        selected: false,
        focused: false,
        pressed: false,
        preview: None,
        on_press: None,
    }
}

impl<M: Clone> TableRow<M> {
    /// The picked row: the secondary container.
    #[must_use]
    pub fn selected(self, selected: bool) -> Self {
        TableRow { selected, ..self }
    }

    /// Whether the keyboard is on it. A row the pointer put the keyboard on is only hovered.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        TableRow { focused, ..self }
    }

    /// Whether Enter holds the focused row down.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        TableRow { pressed, ..self }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        TableRow {
            preview: Some(preview),
            ..self
        }
    }

    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        TableRow {
            on_press: Some(message),
            ..self
        }
    }

    /// The row laid out in `columns`, the table's.
    pub fn view<'a>(self, look: &Look, columns: &[Column<'_>]) -> Element<'a, M>
    where
        M: 'a,
    {
        let c = look.colors;
        let (main, muted) = if self.selected {
            (
                c.on_secondary_container,
                color::alpha(c.on_secondary_container, Opacity::SubduedText.value()),
            )
        } else {
            (c.on_surface, c.on_surface_variant)
        };
        let weights: Vec<u16> = columns.iter().map(|column| column.weight).collect();
        let cells = self.cells.into_iter().zip(columns).map(|(words, column)| {
            let content = if column.numeric {
                text(words, Type::MonoLarge, muted)
            } else {
                line(words, Type::Body, main)
            };
            Cell {
                content,
                numeric: column.numeric,
            }
        });
        let lit = self.focused && self.on_press.is_some();
        let pressed = self.pressed && lit;
        let content = widget::container(columns_of(look, weights, cells))
            .width(Length::Fill)
            .height(f32::from(Size::RowCompact.px()))
            .padding(Inset::xy(Space::S12, Space::S4).padding());
        let mut row = control(look, content, Radius::Row, Ink::steady(main))
            .focused(lit)
            .key_pressed(pressed)
            .on_press_maybe(self.on_press)
            .pin(self.preview.map(Preview::pin));
        if self.selected {
            let pressed = color::recipe(&c, look.mode, &tokens::SECONDARY_CONTAINER_PRESSED);
            row = row.fill(Fill::steady(c.secondary_container, pressed));
        }
        let ring = focus_ring(look, row, Radius::Row, lit, Tone::Accent).pressed(pressed);
        let view: Element<'a, M> = if self.selected { ring.into() } else { ring.hot().into() };
        probe::component("TableRow", ["", "", ""], Fixed::HEIGHT, view)
    }
}

/// One cell: what it shows, and whether it is a number, at its column's right edge.
struct Cell<'a, M> {
    content: Element<'a, M>,
    numeric: bool,
}

/// `cells` side by side, 12 apart, each its share of `weights` wide. They are part of their row, so
/// the geometry check is told of their words alone.
fn columns_of<'a, M: 'a>(
    look: &Look,
    weights: Vec<u16>,
    cells: impl IntoIterator<Item = Cell<'a, M>>,
) -> Element<'a, M> {
    let (cells, numeric) = cells.into_iter().map(|cell| (cell.content, cell.numeric)).unzip();
    Element::new(Split {
        cells,
        numeric,
        weights,
        scale: look.scale,
    })
}

struct Split<'a, M> {
    cells: Vec<Element<'a, M>>,
    numeric: Vec<bool>,
    weights: Vec<u16>,
    scale: Scale,
}

impl<M> Widget<M, Theme, Renderer> for Split<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.cells.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.cells);
    }

    fn size(&self) -> IcedSize<Length> {
        IcedSize::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let width = limits.width(Length::Fill).max().width;
        let columns = weighted(width, &self.weights, Space::S12, self.scale);
        let cells = self.cells.iter_mut().zip(&mut tree.children);
        let nodes: Vec<layout::Node> = cells
            .zip(&self.numeric)
            .zip(columns)
            .map(|(((cell, state), &numeric), column)| {
                // Never cut, in a row drawn outside a table and narrower than its numbers too.
                let room = if numeric { f32::INFINITY } else { column.width };
                let limits = layout::Limits::new(IcedSize::ZERO, IcedSize::new(room, f32::INFINITY));
                let node = snapped(self.scale, &cell.as_widget_mut().layout(state, renderer, &limits));
                let spare = if numeric { column.width - node.size().width } else { 0.0 };
                node.move_to(Point::new(column.x + spare, 0.0))
            })
            .collect();
        let height = nodes.iter().map(|node| node.size().height).fold(0.0, f32::max);
        layout::Node::with_children(IcedSize::new(width, height), nodes)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let cells = self.cells.iter_mut().zip(&mut tree.children);
        for ((cell, state), node) in cells.zip(layout.children()) {
            cell.as_widget_mut().operate(state, node, renderer, operation);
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
        let cells = self.cells.iter().zip(&tree.children);
        for ((cell, state), node) in cells.zip(layout.children()) {
            cell.as_widget()
                .draw(state, renderer, theme, style, node, cursor, viewport);
        }
    }
}

/// A table's header and rows, at least `least` wide whatever room there is.
struct Held<'a, M> {
    content: Element<'a, M>,
    least: f32,
}

impl<M> Widget<M, Theme, Renderer> for Held<'_, M> {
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

    fn size(&self) -> IcedSize<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let room = IcedSize::new(limits.max().width.max(self.least), limits.max().height);
        let limits = layout::Limits::new(limits.min(), room);
        self.content.as_widget_mut().layout(tree, renderer, &limits)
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
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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

/// The row of a table of `rows` the keyboard goes to from the one it is `at` as `key` goes down:
/// the arrows, j and k, or Ctrl+N or J and Ctrl+P or K, to the next and the last one, wrapping
/// round, and Home and End; none for a key that moves nowhere.
pub fn reached(key: &Key, modifiers: Modifiers, at: usize, rows: usize) -> Option<usize> {
    if rows == 0 {
        return None;
    }
    let next = (at + 1) % rows;
    let last = (at + rows - 1) % rows;
    match key.as_ref() {
        Key::Named(Named::ArrowDown) | Key::Character("j") => Some(next),
        Key::Named(Named::ArrowUp) | Key::Character("k") => Some(last),
        Key::Named(Named::Home) => Some(0),
        Key::Named(Named::End) => Some(rows - 1),
        Key::Character("n") if modifiers.control() => Some(next),
        Key::Character("p") if modifiers.control() => Some(last),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
