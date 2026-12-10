//! The components page's "Selects and menus" section: the selects, then the samples of the
//! mockups' Menu and Popover pages.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Menus.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::menu::MenuItem;
use kubaos_ui::component::menu::menu;
use kubaos_ui::component::menu::menu_heading;
use kubaos_ui::component::menu::menu_item;
use kubaos_ui::component::menu::menu_popover;
use kubaos_ui::component::menu::menu_separator;
use kubaos_ui::component::menu::popover;
use kubaos_ui::component::menu::scrolled_menu;
use kubaos_ui::component::select::select;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::grid;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::PICTURES;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Selects and menus",
    lede: Some(
        "A select, shut; a popover, the shell's glass at the control radius, holding words 12 inside or a menu 4 inside; menus of actions, choices and headed groups; and an item alone, resting, under the keyboard, pressed and disabled.",
    ),
    view,
};

/// The keys of the menu samples' shortcuts.
const OPEN_KEYS: [&str; 1] = ["Enter"];

const COPY_KEYS: [&str; 2] = ["Ctrl", "C"];

const ACTION: &str = "Open the folder this download was saved in";

const NOTE: &str = "Saved to Downloads, next to the three other copies of the same file you saved this morning.";

/// The samples' words shown translated too.
pub(super) const LONG: [&str; 2] = [ACTION, NOTE];

/// How far the held samples' sweep has gone: part of the way, and let go early.
const HELD_REACH: f32 = 0.4;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The most items the months' menu shows before it scrolls.
const MOST: u16 = 8;

/// The id the months' menu is scrolled by.
pub const MONTHS_MENU: &str = "specimen-months";

/// How far down it is scrolled, October at its end.
pub const MONTHS_SCROLLED: f32 = 64.0;

type Item = MenuItem<'static, Message>;

fn action(label: &str) -> Item {
    menu_item(label).on_press(Message::Sample)
}

fn copy_path() -> Item {
    action("Copy path").icon(Icon::ContentPaste).shortcut(&COPY_KEYS)
}

fn quit() -> Item {
    action("Quit").icon(Icon::Logout).danger()
}

fn hold(reach: f32) -> Item {
    menu_item("Hold to remove")
        .icon(Icon::Delete)
        .held(reach, Message::Sample, Message::Sample)
}

/// `entries` on a menu's popover.
fn card<'a>(look: &Look, entries: impl IntoIterator<Item = Element<'a, Message>>) -> Element<'a, Message> {
    menu_popover(menu(entries)).view(look)
}

/// `item` alone, in the room a menu gives it.
fn alone(look: &Look, item: Item) -> Element<'static, Message> {
    let width = Size::Menu.px() - 2 * Space::S4.px();
    widget::container(item.view(look)).width(f32::from(width)).into()
}

/// The menu popover holding a note, a short sentence of words.
fn note(look: &Look, words: &'static str) -> Element<'static, Message> {
    let c = look.colors;
    let content = stack(look, Space::S4)
        .width(Extent::Fill)
        .push(text("Downloads", Type::BodyStrong, c.on_surface))
        .push(text(words, Type::Small, c.on_surface_variant));
    popover(Extent::Fixed(Size::Menu), content).view(look)
}

fn choices<'a>(look: &Look) -> Element<'a, Message> {
    let items = ["None", "Germany", "Italy", "Poland"].map(|name| {
        let picked = name == "Poland";
        action(name).checked(picked).highlighted(picked).view(look)
    });
    card(look, items)
}

fn tracks<'a>(look: &Look) -> Element<'a, Message> {
    card(
        look,
        [
            menu_heading(look, "Audio"),
            action("English").checked(true).highlighted(true).view(look),
            action("Polish").checked(false).view(look),
            menu_separator(look),
            menu_heading(look, "Subtitles"),
            action("Off").checked(false).view(look),
            action("English").checked(true).view(look),
        ],
    )
}

fn counter<'a>(look: &Look) -> Element<'a, Message> {
    card(
        look,
        [
            action("Rename").icon(Icon::Draw).highlighted(true).view(look),
            action("Reset now").icon(Icon::RestartAlt).view(look),
            action("Auto reset").icon(Icon::Repeat).submenu().view(look),
            action("History").icon(Icon::History).view(look),
            menu_separator(look),
            hold(0.0).view(look),
        ],
    )
}

fn actions<'a>(look: &Look) -> Element<'a, Message> {
    card(
        look,
        [
            action("Open")
                .icon(Icon::FolderOpen)
                .shortcut(&OPEN_KEYS)
                .highlighted(true)
                .view(look),
            copy_path().view(look),
            menu_separator(look),
            action("Pin to the top").icon(Icon::PushPin).view(look),
            menu_item::<Message>("Forget").icon(Icon::Close).view(look),
            menu_separator(look),
            quit().view(look),
        ],
    )
}

/// The Popover page's tray menu.
fn tray<'a>(look: &Look) -> Element<'a, Message> {
    card(
        look,
        [
            action("Open").icon(Icon::FolderOpen).shortcut(&OPEN_KEYS).view(look),
            copy_path().view(look),
            menu_separator(look),
            quit().view(look),
        ],
    )
}

fn worded<'a>(look: &Look, words: &str) -> Element<'a, Message> {
    card(
        look,
        [
            action(words)
                .icon(Icon::FolderOpen)
                .shortcut(&OPEN_KEYS)
                .highlighted(true)
                .view(look),
            copy_path().view(look),
        ],
    )
}

fn months<'a>(look: &Look) -> Element<'a, Message> {
    let items = MONTHS.map(|name| {
        let picked = name == "October";
        action(name).checked(picked).highlighted(picked).view(look)
    });
    menu_popover(scrolled_menu(MOST, MONTHS_MENU, items)).view(look)
}

/// An item lit, then lit and pressed.
fn states<'a>(look: &Look, item: fn() -> Item) -> [Element<'a, Message>; 2] {
    [
        alone(look, item().highlighted(true)),
        alone(look, item().highlighted(true).preview(Preview::Pressed)),
    ]
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let closed = stack(look, Space::S16)
        .width(Extent::Fill)
        .push(select("Every 5 minutes").on_press(Message::Sample).view(look))
        .push(
            select("Every 5 minutes")
                .on_press(Message::Sample)
                .focused(true)
                .view(look),
        )
        .push(select::<Message>("Unavailable").view(look));
    let moves = card(
        look,
        [
            action("Open").icon(Icon::FolderOpen).view(look),
            action("Copy path").icon(Icon::ContentPaste).view(look),
        ],
    );
    let gone = |label: &str, glyph: Icon| menu_item::<Message>(label).icon(glyph);
    let alike: [Element<'a, Message>; 12] = [
        alone(look, copy_path()),
        alone(look, gone("Copy path", Icon::ContentPaste).shortcut(&COPY_KEYS)),
        alone(look, action("Poland").checked(true)),
        alone(look, menu_item::<Message>("Poland").checked(true)),
        alone(look, action("Italy").checked(false)),
        alone(look, quit()),
        alone(look, gone("Quit", Icon::Logout).danger()),
        alone(look, hold(0.0)),
        alone(look, hold(HELD_REACH).highlighted(true)),
        alone(look, action("Spotify").picture(PICTURES[0].clone()).checked(true)),
        alone(look, action("mpv").initial().checked(false)),
        alone(look, action("VPN Connections").submenu()),
    ];
    // A value of its own at the words' end: a counter's Auto reset.
    let reach = card(
        look,
        [
            action("Never").checked(false).view(look),
            action("When it reaches")
                .value("10")
                .checked(true)
                .highlighted(true)
                .view(look),
        ],
    );
    grid(look, 3, Space::S24)
        .push(closed)
        .push(tray(look))
        .push(note(look, "Saved."))
        .push(note(look, NOTE))
        .push(note(look, translated(NOTE)))
        .push(actions(look))
        .push(choices(look))
        .push(tracks(look))
        .push(counter(look))
        .push(card(look, [quit().view(look)]))
        .push(card(
            look,
            [action("Open").icon(Icon::FolderOpen).shortcut(&OPEN_KEYS).view(look)],
        ))
        .push(months(look))
        .push(moves)
        .push(reach)
        .push(worded(look, "Open"))
        .push(worded(look, ACTION))
        .push(worded(look, translated(ACTION)))
        .extend(alike)
        .extend(states(look, copy_path))
        .extend(states(look, || action("Poland").checked(true)))
        .extend(states(look, quit))
        .into()
}
