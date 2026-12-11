//! Tables: readings in columns, a dense row each, as the system monitor's processes are.
//!
//! A row is a line of body text with 4 above and below ([`Size::RowCompact`]), so many fit, and
//! the whole row is one control on the shared state model ([`crate::control`]): the pointer over
//! it lays the state layer across all its cells, the picked row takes the secondary container, and
//! the row the keyboard is on lights its tube, hot while a key holds it down unless it is picked.
//! Numbers sit at their column's right edge in `mono_large`, so their digits line up.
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
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size as IcedSize;
use iced::Theme;
use iced::advanced::Layout;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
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
use crate::layout::Inset;
use crate::layout::split;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::snap;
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
pub fn table<'a, M: 'a>(
    look: &Look,
    columns: &[Column<'_>],
    rows: impl IntoIterator<Item = Element<'a, M>>,
) -> Element<'a, M> {
    let c = look.colors;
    let weights: Vec<u16> = columns.iter().map(|column| column.weight).collect();
    let titles = columns.iter().map(|column| {
        cell(
            look,
            text(column.title.to_owned(), Type::Label, c.on_surface_variant),
            column.numeric,
        )
    });
    let header = widget::container(columns_of(look, &weights, titles))
        .width(Length::Fill)
        .padding(Inset::xy(Space::S12, Space::S4).padding());
    let rows = std::iter::once(header.into()).chain(rows);
    let view = widget::Column::with_children(rows.map(|row| snap(look.scale, row))).width(Length::Fill);
    probe::component("Table", ["", "", ""], Fixed::NONE, view)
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
            if column.numeric {
                cell(look, text(words, Type::MonoLarge, muted), true)
            } else {
                line(words, Type::Body, main)
            }
        });
        let lit = self.focused && self.on_press.is_some();
        let pressed = self.pressed && lit;
        let content = widget::container(columns_of(look, &weights, cells))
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

/// `cells` side by side, 12 apart, each its share of `weights` wide. They are part of their row, so
/// the geometry check is told of no grid.
fn columns_of<'a, M: 'a>(
    look: &Look,
    weights: &[u16],
    cells: impl IntoIterator<Item = Element<'a, M>>,
) -> Element<'a, M> {
    Element::new(split(look, weights, Space::S12).extend(cells))
}

/// `content` in its cell: at the right edge when it is a number, its box rounded up to whole device
/// pixels so its left edge lands on one, else where it starts.
fn cell<'a, M: 'a>(look: &Look, content: Element<'a, M>, numeric: bool) -> Element<'a, M> {
    if !numeric {
        return content;
    }
    // As wide as the number whatever its column is: past it, it runs out over its start.
    Element::new(AtEnd {
        content: snap(look.scale, content),
    })
}

struct AtEnd<'a, M> {
    content: Element<'a, M>,
}

impl<M> Widget<M, Theme, Renderer> for AtEnd<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> IcedSize<Length> {
        IcedSize::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let width = limits.width(Length::Fill).max().width;
        let content = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(IcedSize::ZERO, IcedSize::INFINITE),
        );
        let size = content.size();
        let content = content.move_to(Point::new(width - size.width, 0.0));
        layout::Node::with_children(IcedSize::new(width, size.height), vec![content])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], content, renderer, operation);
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
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, content, cursor, viewport);
        }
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
