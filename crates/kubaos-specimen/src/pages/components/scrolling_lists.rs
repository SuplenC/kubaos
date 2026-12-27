//! The components page's "Scrolling lists" section: the samples of the mockups'
//! `ScrollingList`, `LiveList` and `EmptyList` pages.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/ScrollingLists.qml` draws with `KubaOS.Components`,
//!   and how far down each is scrolled ([`SCROLLED`]).
//! - The live lists caught as they change, for the motion page ([`changes`]).
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use std::time::Instant;

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::list::ListRow;
use kubaos_ui::component::list::empty_list;
use kubaos_ui::component::list::list_row;
use kubaos_ui::component::list::live::Item;
use kubaos_ui::component::list::live::Live;
use kubaos_ui::component::list::live::live_list;
use kubaos_ui::component::list::live::live_scrolling_list;
use kubaos_ui::component::list::scrolling_list;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::grid;
use kubaos_ui::layout::stack;
use kubaos_ui::motion::Motion;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::lists::body;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Scrolling lists",
    lede: Some(
        "A list taller than its room, its rows cut by the well's corners and its thumb clear of them: at its top, part of the way with the keyboard in it, at its end, with the signs off, with its thumb under the pointer, and with fewer rows than it shows; a live list, which a scan updates as it shows; and a well with nothing in it.",
    ),
    view,
};

/// The scrolled samples, by the id each is scrolled by, and how far down each is: part of the way
/// with a row cut at both edges, halfway, at its end, with its signs off and with its thumb lit,
/// and where a held row's list follows it.
pub const SCROLLED: [(&str, f32); 6] = [
    ("specimen-list-cut", 156.0),
    ("specimen-list-half", 212.0),
    ("specimen-list-end", 420.0),
    ("specimen-list-signs-off", 156.0),
    ("specimen-list-thumb", 212.0),
    ("specimen-list-held", 72.0),
];

/// The samples' long words, shown translated too.
pub(super) const LONG: [&str; 3] = [
    "Orange_Swiatlowod_4F2A_5GHz_Extender_Upstairs",
    "No Bluetooth devices nearby. Put yours in pairing mode to see it here.",
    "No Wi-Fi networks in range. Move closer to one, or plug in a cable.",
];

const NAMES: [&str; 12] = [
    "Hoshi 5G",
    "Kissa",
    "Station Free Wi-Fi",
    "Pierogarnia",
    "DIRECT-7Q-Printer",
    "Neko Guest",
    "Library",
    "Tram 12",
    "Kawa i Herbata",
    "Orange_Swiatlowod_4F2A",
    "Mieszkanie 3",
    "eduroam",
];

/// How many rows the live list in the control center shows, and one in a short room.
const FIVE: u16 = 5;
const THREE: u16 = 3;

type Row = ListRow<'static, Message>;

/// How tall a scrolling well that shows `rows` two-line rows is.
fn tall(rows: u16) -> f32 {
    f32::from(rows * Size::RowTwoLine.px() + (rows - 1) * Space::S4.px() + 2 * Space::S12.px())
}

/// The strongest signal first, as a scan sorts them.
fn bars(bars: u8) -> Icon {
    match bars {
        4 => Icon::Wifi,
        3 => Icon::NetworkWifi3Bar,
        2 => Icon::NetworkWifi2Bar,
        _ => Icon::NetworkWifi1Bar,
    }
}

fn network(name: &str, signal: u8, subtitle: &str) -> Row {
    let row = list_row(name)
        .subtitle(subtitle)
        .icon(bars(signal))
        .checked(subtitle.starts_with("Connected"))
        .on_press(Message::Sample);
    if subtitle == "Open" {
        row
    } else {
        row.subtitle_icon(Icon::Lock)
    }
}

/// The `index`th of the twelve networks, called `name`.
fn called(index: usize, name: &str) -> Row {
    let signal = match index {
        0 => 4,
        1 | 2 => 3,
        3..=5 => 2,
        _ => 1,
    };
    let subtitle = match index {
        0 => "Connected · WPA2",
        _ if index % 3 == 2 => "Open",
        _ => "Secured · WPA2",
    };
    network(name, signal, subtitle)
}

fn nth(index: usize) -> Row {
    called(index, NAMES[index])
}

/// Where a sample is scrolled to, and the row the keyboard is on, if it is.
#[derive(Clone, Copy, Default)]
struct Shown {
    id: Option<&'static str>,
    current: Option<usize>,
    thumb_lit: bool,
}

/// `rows` in a well as wide as a panel's body, showing `count` of them.
fn scrolling(look: &Look, count: u16, rows: impl IntoIterator<Item = Row>, shown: Shown) -> Element<'static, Message> {
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(index, row)| row.selected(shown.current == Some(index)).view(look));
    let mut well = scrolling_list(rows, shown.current.is_some());
    if let Some(id) = shown.id {
        well = well.id(id);
    }
    if shown.thumb_lit {
        well = well.thumb_lit();
    }
    body(widget::container(well.view(look)).height(tall(count)))
}

/// The networks a live list's scan found.
const FOUND: [(&str, u8, &str); 7] = [
    ("Hoshi 5G", 4, "Connected · WPA2"),
    ("Kissa", 3, "Secured · WPA2"),
    ("Pierogarnia", 3, "Secured · WPA2"),
    ("Station Free Wi-Fi", 2, "Open"),
    ("Neko Guest", 2, "Secured · WPA2"),
    ("Library", 1, "Open"),
    ("Tram 12", 1, "Secured · WPA2"),
];

/// A live list of `found`, settled, `current` lit, in a well showing `count` rows or as tall as
/// its rows.
fn live(
    look: &Look,
    found: &[(&str, u8, &str)],
    count: Option<u16>,
    current: Option<usize>,
) -> Element<'static, Message> {
    let items = (0..found.len()).map(|index| (index, Item::TwoLine));
    live_of(look, &Live::new(items), count, current.is_some(), |&index| {
        let (name, signal, subtitle) = found[index];
        network(name, signal, subtitle)
            .selected(current == Some(index))
            .view(look)
    })
}

fn live_of<K: Clone + PartialEq>(
    look: &Look,
    list: &Live<K>,
    count: Option<u16>,
    focused: bool,
    row: impl Fn(&K) -> Element<'static, Message>,
) -> Element<'static, Message> {
    let now = Instant::now();
    match count {
        None => body(live_list(look, list, now, focused, |key, _| row(key))),
        Some(count) => {
            let well = live_scrolling_list(look, list, now, focused, |key, _| row(key)).view(look);
            body(widget::container(well).height(tall(count)))
        }
    }
}

/// A live list in a short room the moment its rows change from `before` to `after`.
fn changing(
    look: &Look,
    id: Option<&'static str>,
    before: &[usize],
    after: &[usize],
    motion: Motion,
) -> Element<'static, Message> {
    let items = |shown: &[usize]| -> Vec<(usize, Item)> { shown.iter().map(|&index| (index, Item::TwoLine)).collect() };
    let now = Instant::now();
    let look = &look.with_motion(motion);
    let mut list = Live::new(items(before));
    list.update(items(after), None, motion, now);
    let mut well = live_scrolling_list(look, &list, now, false, |&index, _| {
        let (name, signal, subtitle) = FOUND[index];
        network(name, signal, subtitle).view(look)
    });
    if let Some(id) = id {
        well = well.id(id);
    }
    body(widget::container(well.view(look)).height(tall(THREE)))
}

/// The live list in sections, its labels kept by key as its rows are.
fn in_sections(look: &Look) -> Element<'static, Message> {
    let items = [
        ("known", Item::Label("Known".to_owned())),
        ("Hoshi 5G", Item::TwoLine),
        ("Kissa", Item::TwoLine),
        ("new", Item::Label("New".to_owned())),
        ("Pierogarnia", Item::TwoLine),
        ("Station Free Wi-Fi", Item::TwoLine),
        ("Neko Guest", Item::TwoLine),
    ];
    live_of(look, &Live::new(items), Some(FIVE), false, |&key| {
        let (name, signal, subtitle) = FOUND.into_iter().find(|found| found.0 == key).unwrap_or(FOUND[0]);
        network(name, signal, subtitle).view(look)
    })
}

/// The buttons the `LiveList` page plays a scan with.
fn scan<'a>(look: &Look) -> Element<'a, Message> {
    let action = |words, kind| {
        button::<Message>(words)
            .kind(kind)
            .size(ButtonSize::Sm)
            .on_press(Message::Sample)
            .view(look)
    };
    stack(look, Space::S8)
        .push(action("A network arrives", Kind::Tonal))
        .push(action("One leaves", Kind::Text))
        .push(action("Signals change", Kind::Text))
        .push(action("Start again", Kind::Text))
        .into()
}

/// A live list as tall as its rows, then ones a scan has just changed: two rows that change
/// places, each still where it was; a row that arrives with reduced motion, its room open, and
/// without; and one arriving above the rows in view. The motion page shows them.
pub fn changes<'a>(look: &Look) -> Element<'a, Message> {
    let [.., (held, _)] = SCROLLED;
    grid(look, 3, Space::S24)
        .push(live(look, &FOUND[..3], None, None))
        .push(changing(look, None, &[0, 1, 2], &[0, 2, 1], Motion::default()))
        .push(changing(look, None, &[0, 2], &[0, 1, 2], Motion::default().reduced()))
        .push(changing(look, None, &[0, 2], &[0, 1, 2], Motion::default()))
        .push(changing(
            look,
            Some(held),
            &[0, 2, 3, 4, 5, 6],
            &[0, 1, 2, 3, 4, 5, 6],
            Motion::default(),
        ))
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let twelve = || (0..NAMES.len()).map(nth);
    let off = look.with_signs_off(true);
    let [cut, half, end, signs_off, thumb, _] = SCROLLED.map(|(id, _)| Some(id));
    let wide = widget::container(scrolling_list(twelve().map(|row| row.view(look)), false).view(look))
        .width(f32::from(Size::Column.px()))
        .height(tall(FIVE));
    let called_first = |name: &str| {
        let rows = std::iter::once(called(1, name)).chain((2..NAMES.len()).map(nth));
        scrolling(look, THREE, rows, Shown::default())
    };
    let renamed = |name| {
        live(
            look,
            &[FOUND[0], (name, FOUND[1].1, FOUND[1].2), FOUND[2]],
            Some(THREE),
            None,
        )
    };
    let [name, bluetooth, wifi] = LONG;
    let samples = [
        scrolling(look, FIVE, twelve(), Shown::default()),
        scrolling(
            look,
            FIVE,
            twelve(),
            Shown {
                id: cut,
                current: Some(4),
                ..Shown::default()
            },
        ),
        scrolling(
            look,
            FIVE,
            twelve(),
            Shown {
                id: half,
                ..Shown::default()
            },
        ),
        scrolling(
            look,
            FIVE,
            twelve(),
            Shown {
                id: end,
                current: Some(11),
                ..Shown::default()
            },
        ),
        scrolling(
            &off,
            FIVE,
            twelve(),
            Shown {
                id: signs_off,
                current: Some(4),
                ..Shown::default()
            },
        ),
        scrolling(
            look,
            FIVE,
            twelve(),
            Shown {
                id: thumb,
                thumb_lit: true,
                ..Shown::default()
            },
        ),
        scrolling(look, FIVE, (0..2).map(nth), Shown::default()),
        scrolling(look, FIVE, (0..6).map(nth), Shown::default()),
        scrolling(look, THREE, twelve(), Shown::default()),
        called_first("Kissa"),
        called_first(name),
        called_first(translated(name)),
        live(look, &FOUND, Some(FIVE), None),
        live(look, &FOUND, Some(FIVE), Some(1)),
        in_sections(look),
        live(look, &FOUND, Some(THREE), None),
        live(look, &FOUND[..3], Some(THREE), None),
        live(look, &FOUND[..1], Some(THREE), None),
        renamed(name),
        renamed(translated(name)),
    ];
    let messages = [
        "No devices found",
        bluetooth,
        translated(bluetooth),
        "No networks found",
        wifi,
        translated(wifi),
    ];
    stack(look, Space::S24)
        .width(Extent::Fill)
        .push(wide)
        .push(grid(look, 3, Space::S24).extend(samples))
        .push(scan(look))
        .push(grid(look, 3, Space::S24).extend(messages.map(|words| body(empty_list(look, words)))))
        .into()
}
