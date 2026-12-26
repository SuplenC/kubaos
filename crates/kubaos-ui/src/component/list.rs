//! Rows in a well.
//!
//! The well is a content box: the content radius, `surface_container_low` at `opacity.well`, 8
//! inside, its rows 4 apart, so a row's corners are concentric inside it at the row radius. Its
//! hairline and its focus tube lie over what it holds, so a row at its edge never covers them. A
//! list taller than its room scrolls inside the well, 12 round its rows, its thumb in the well's
//! padding at the right.
//!
//! A flush list ([`flush_list`]) has no well: its rows lie straight on the surface under it, with
//! no fill, edge or padding of its own, where the surface holds the list alone (a sheet of
//! counters). The focus tube still lights its edge.
//!
//! # Owns
//!
//! - The wells: [`list`], [`flush_list`], [`flowing_list`], [`scrolling_list`] and [`empty_list`].
//! - What they hold: rows ([`list_row`], [`loading_row`]), and the parts between them
//!   ([`list_label`], [`list_note`], [`list_disclosure`], [`dropping`]).
//! - A list that a scan updates as it shows, which never jumps: [`live`].
//!
//! # Not here
//!
//! - Which row the keyboard is on, its keys, and what is scrolled into view: the app's.

use std::fmt;

use iced::Background;
use iced::Border;
use iced::Element;
use iced::Length;
use iced::widget;
use iced::widget::container;

use crate::color;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::grid::Grid;
use crate::layout::Extent;
use crate::layout::Inset;
use crate::layout::grid;
use crate::layout::stack;
use crate::look::Corner;
use crate::look::Look;
use crate::look::nested;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::centre_x;
use crate::text::line;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

pub mod live;
mod parts;
mod room;
mod row;

pub use self::parts::Disclosure;
pub use self::parts::dropping;
pub use self::parts::list_disclosure;
pub use self::parts::list_label;
pub use self::parts::list_note;
pub use self::row::ListRow;
pub use self::row::list_row;
pub use self::row::loading_row;

/// The well's corners: it holds content.
const WELL_RADIUS: Radius = Radius::Content;
/// The well's padding.
const WELL_INSET: Space = Space::S8;
/// The room round the rows of a well that scrolls.
pub(crate) const SCROLL_INSET: Space = Space::S12;
/// The gap between rows.
const ROW_GAP: Space = Space::S4;
/// The gap between the columns of a flowing list.
const COLUMN_GAP: Space = Space::S16;
/// The rows' corners, concentric inside the well; a well and inset that can't be stop the build.
const ROW_RADIUS: Corner = nested(WELL_RADIUS.corner(), WELL_INSET);

/// `rows` in a well, its edge lit as the focus tube while the list has the keyboard. The rows show
/// which one the keyboard is on themselves.
pub fn list<'a, M: 'a>(look: &Look, rows: impl IntoIterator<Item = Element<'a, M>>, focused: bool) -> Element<'a, M> {
    let well = Well {
        inset: Inset::all(WELL_INSET),
        ..Well::new("List", focused)
    };
    well.view(look, stack(look, ROW_GAP).extend(rows))
}

/// `rows` 4 apart straight on the surface, with no well: no fill, edge or padding. The focus tube
/// lights their edge while the list has the keyboard, at the rows' own corner, so the tube and a
/// lit or hovered row at its edge are one shape.
pub fn flush_list<'a, M: 'a>(
    look: &Look,
    rows: impl IntoIterator<Item = Element<'a, M>>,
    focused: bool,
) -> Element<'a, M> {
    let well = Well {
        flush: true,
        ..Well::new("List", focused)
    };
    well.view(look, stack(look, ROW_GAP).extend(rows))
}

/// How many columns [`flowing_list`]'s rows flow into in a well `width` wide: as many as it holds,
/// each two thirds of a text column at least.
pub fn flow_columns(width: f32) -> u16 {
    let least = f32::from(Size::Column.px()) * 2.0 / 3.0;
    let gap = f32::from(COLUMN_GAP.px());
    let room = width - 2.0 * f32::from(WELL_INSET.px());
    let mut columns = 1;
    while f32::from(columns + 1) * (least + gap) <= room + gap {
        columns += 1;
    }
    columns
}

/// `rows` in a well, `columns` to a line ([`flow_columns`]): a list of things to tick, as first
/// boot's apps.
pub fn flowing_list<'a, M: 'a>(
    look: &Look,
    columns: u16,
    rows: impl IntoIterator<Item = Element<'a, M>>,
    focused: bool,
) -> Element<'a, M> {
    if columns <= 1 {
        return list(look, rows, focused);
    }
    let mut rows = rows.into_iter().peekable();
    let mut lines = Vec::new();
    while rows.peek().is_some() {
        let line = rows
            .by_ref()
            .take(usize::from(columns))
            .fold(grid(look, columns, COLUMN_GAP), Grid::push);
        lines.push(line.into());
    }
    list(look, lines, focused)
}

/// A list whose rows scroll inside its well, built up then drawn with [`ScrollingList::view`].
pub struct ScrollingList<'a, M> {
    rows: Vec<Element<'a, M>>,
    /// Whether each row is a live list's room, which holds its own gap.
    live: bool,
    focused: bool,
    thumb_lit: bool,
    height: Extent,
    id: Option<widget::Id>,
    on_scroll: Option<Box<dyn Fn(widget::scrollable::Viewport) -> M + 'a>>,
}

impl<M> fmt::Debug for ScrollingList<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScrollingList")
            .field("rows", &self.rows.len())
            .field("live", &self.live)
            .field("focused", &self.focused)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

/// `rows` in a well as [`list`] has them, scrolled inside it when they are taller than its room:
/// they run up to the well's edge, 12 clear of it at the first and the last.
pub fn scrolling_list<'a, M: 'a>(
    rows: impl IntoIterator<Item = Element<'a, M>>,
    focused: bool,
) -> ScrollingList<'a, M> {
    ScrollingList {
        rows: rows.into_iter().collect(),
        live: false,
        focused,
        thumb_lit: false,
        height: Extent::Fill,
        id: None,
        on_scroll: None,
    }
}

impl<'a, M: 'a> ScrollingList<'a, M> {
    /// How tall the well is; all the room there is unless set.
    #[must_use]
    pub fn height(self, height: Extent) -> Self {
        ScrollingList { height, ..self }
    }

    /// Its thumb shown as under the pointer.
    #[must_use]
    pub fn thumb_lit(self) -> Self {
        ScrollingList {
            thumb_lit: true,
            ..self
        }
    }

    /// The id the app scrolls the rows by.
    #[must_use]
    pub fn id(self, id: impl Into<widget::Id>) -> Self {
        ScrollingList {
            id: Some(id.into()),
            ..self
        }
    }

    /// `on_scroll` with where the rows are scrolled to, each time they move.
    #[must_use]
    pub fn on_scroll(self, on_scroll: impl Fn(widget::scrollable::Viewport) -> M + 'a) -> Self {
        ScrollingList {
            on_scroll: Some(Box::new(on_scroll)),
            ..self
        }
    }

    /// Its row `count` from the top, or its last where it has fewer, called `id`, so a template
    /// can find how tall the list is at the least.
    pub(crate) fn marked(mut self, count: usize, id: &widget::Id) -> Self {
        let Some(last) = count.min(self.rows.len()).checked_sub(1) else {
            return self;
        };
        let row = self.rows.remove(last);
        self.rows.insert(last, widget::container(row).id(id.clone()).into());
        self
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let rows: Element<'a, M> = if self.live {
            rooms(self.rows, Inset::all(SCROLL_INSET).bottom(ROW_GAP))
        } else {
            stack(look, ROW_GAP)
                .extend(self.rows)
                .padding(Inset::all(SCROLL_INSET))
                .into()
        };
        let mut scrolled = crate::scroll::flush(look, rows).height(Extent::Fill);
        if self.thumb_lit {
            scrolled = scrolled.thumb_lit();
        }
        if let Some(id) = self.id {
            scrolled = scrolled.id(id);
        }
        if let Some(on_scroll) = self.on_scroll {
            scrolled = scrolled.on_scroll(on_scroll);
        }
        let well = Well {
            height: self.height,
            scrolls: true,
            ..Well::new("ScrollingList", self.focused)
        };
        well.view(look, scrolled)
    }
}

/// A live list's `rooms`, one under the other, `inset` inside.
fn rooms<'a, M: 'a>(rooms: Vec<Element<'a, M>>, inset: Inset) -> Element<'a, M> {
    widget::column(rooms)
        .width(Length::Fill)
        .padding(inset.padding())
        .into()
}

/// The well with nothing in it: `message`, centred on one line.
pub fn empty_list<'a, M: 'a>(look: &Look, message: impl Into<String>) -> Element<'a, M> {
    let words = centre_x(look.scale, line(message, Type::Body, look.colors.on_surface_variant));
    let well = Well {
        inset: Inset::all(WELL_INSET),
        ..Well::new("EmptyList", false)
    };
    well.view(look, widget::container(words).padding(Inset::y(Space::S16).padding()))
}

/// A list's well, round what it holds.
#[derive(Debug, Clone, Copy)]
struct Well {
    /// The component it is.
    name: &'static str,
    inset: Inset,
    height: Extent,
    focused: bool,
    /// Its content scrolls under its edge.
    scrolls: bool,
    /// No fill or edge: its rows on the surface under it.
    flush: bool,
}

impl Well {
    fn new(name: &'static str, focused: bool) -> Well {
        Well {
            name,
            inset: Inset::NONE,
            height: Extent::Shrink,
            focused,
            scrolls: false,
            flush: false,
        }
    }

    fn view<'a, M: 'a>(self, look: &Look, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
        let fill = color::alpha(look.colors.surface_container_low, Opacity::Well.value());
        // A container's border takes the place of its fill, so there the edge is the colour of one
        // over the other.
        let edge = if self.scrolls {
            look.outline_soft()
        } else {
            color::over(look.outline_soft(), fill)
        };
        let border = Border {
            color: edge,
            width: look.hairline(),
            radius: radius(WELL_RADIUS).into(),
        };
        let held = widget::container(content)
            .padding(self.inset.padding())
            .width(Length::Fill)
            .height(self.height.length());
        // A flush list's edge is its rows' edge: the tube takes their corner.
        let (well, corner): (Element<'a, M>, Corner) = if self.flush {
            (held.into(), ROW_RADIUS)
        } else {
            let held = held.style(move |_theme| container::Style {
                background: Some(Background::Color(fill)),
                border: if self.scrolls {
                    Border::default().rounded(border.radius)
                } else {
                    border
                },
                ..container::Style::default()
            });
            let well = if self.scrolls {
                self.rimmed(held, border)
            } else {
                held.into()
            };
            (well, WELL_RADIUS.corner())
        };
        let view = focus_ring(look, well, corner, self.focused, Tone::Accent);
        let variant = if self.flush { "Flush" } else { "" };
        probe::component(self.name, [variant, "", ""], Fixed::NONE, view)
    }

    /// `held` with its edge over the rows that scroll under it: drawn as the container's border it
    /// would sit under them, since the scroll draws its rows in a layer of its own, after the
    /// container's. A stack draws its upper child in a layer after the lower one's.
    fn rimmed<'a, M: 'a>(self, held: widget::Container<'a, M>, border: Border) -> Element<'a, M> {
        let rim = widget::container(widget::Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| container::Style {
                border,
                ..container::Style::default()
            });
        widget::Stack::with_children([held.into(), rim.into()])
            .width(Length::Fill)
            .height(self.height.length())
            .into()
    }
}

#[cfg(test)]
mod tests;
