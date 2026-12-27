//! The components page's "Lists" section: the samples of the mockups' List page.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Lists.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`. The
//!   wells that scroll, live ones and empty ones: [`super::scrolling_lists`].

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::component::list::ListRow;
use kubaos_ui::component::list::dropping;
use kubaos_ui::component::list::flow_columns;
use kubaos_ui::component::list::flowing_list;
use kubaos_ui::component::list::flush_list;
use kubaos_ui::component::list::list;
use kubaos_ui::component::list::list_disclosure;
use kubaos_ui::component::list::list_label;
use kubaos_ui::component::list::list_note;
use kubaos_ui::component::list::list_row;
use kubaos_ui::component::list::loading_row;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::grid;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Lists",
    lede: Some(
        "Rows in a well at the content radius, 8 inside, so the rows' corners are concentric in it. The focus tube lights the well's edge; the row the keyboard is on is lit, and a row the pointer put there is quiet. Two-line rows of every kind, one-line ones, rows in as many columns as fit, rows with a tip, the Command menu's, rows still being found, and the parts between them: labels, notes, a drawer's line and where a dragged row lands; then each kind of row under the pointer, lit, pressed, picked and disabled.",
    ),
    view,
};

/// How wide a panel's body is, where a list's well lives.
pub(super) fn body_width() -> f32 {
    f32::from(Size::Panel.px()) - 2.0 * f32::from(Space::S16.px())
}

/// The samples' long words, shown translated too.
pub(super) const LONG: [&str; 2] = [
    "English (United States, international with dead keys)",
    "Secured · WPA2 Enterprise · connected automatically",
];

type Row = ListRow<'static, Message>;

fn act(title: &str) -> Row {
    list_row(title).on_press(Message::Sample)
}

/// A keyboard layout: its symbol on a tile.
fn layout(title: &str, subtitle: &str) -> Row {
    act(title).subtitle(subtitle).tile(Icon::Keyboard)
}

fn english() -> Row {
    layout("English (US)", "us").accent().checked(true)
}

fn polish() -> Row {
    layout("Polish", "Programmer").checked(false)
}

fn japanese() -> Row {
    layout("Japanese", "Kana").checked(false)
}

fn hoshi() -> Row {
    act("Hoshi 5G")
        .subtitle("Connected · WPA2")
        .subtitle_icon(Icon::Lock)
        .icon(Icon::Wifi)
        .checked(true)
}

fn kissa() -> Row {
    act("Kissa")
        .subtitle("Secured · WPA3")
        .subtitle_icon(Icon::Lock)
        .icon(Icon::NetworkWifi3Bar)
}

fn station() -> Row {
    act("Station Free Wi-Fi")
        .subtitle("Open")
        .icon(Icon::NetworkWifi1Bar)
        .checked(false)
}

fn networks() -> [Row; 3] {
    [hoshi(), kissa().checked(false), station()]
}

fn samsung() -> Row {
    disk("Samsung 990 Pro")
}

fn disk(title: &str) -> Row {
    act(title)
        .subtitle("2 TB · NVMe")
        .icon(Icon::HardDrive)
        .chip(ChipKind::Accent, "Default")
        .detail("nvme0n1")
}

fn bluetooth() -> Row {
    act("Bluetooth").subtitle("2 connected").icon(Icon::Bluetooth)
}

fn plain(title: &str) -> Row {
    act(title).icon(Icon::Keyboard).checked(false)
}

/// The Command menu's Result: tall, tiled and tight, its key at its end.
fn result(title: &str, glyph: Icon) -> Row {
    act(title).tile(glyph).tall().clear().tight()
}

fn firefox() -> Row {
    result("Firefox", Icon::Public)
        .subtitle("Web browser")
        .matched(std::iter::once(0..3))
        .keys("Enter")
}

fn files() -> Row {
    result("Files", Icon::Folder)
        .subtitle("Browse the disk")
        .matched([0..1, 2..3])
        .keys("Enter")
}

fn flicker() -> Row {
    result("Neon flicker: off", Icon::Bolt)
        .matched(std::iter::once(5..6))
        .keys("Enter")
}

fn shut_down() -> Row {
    act("Shut down").icon(Icon::PowerSettingsNew).danger()
}

/// A device that sends no name.
fn unnamed(title: &str) -> Row {
    act(title).subtitle("Not paired").tile(Icon::Bluetooth).checked(false)
}

/// `held` as wide as a panel's body.
pub(super) fn body<'a>(held: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    widget::container(held).width(body_width()).into()
}

/// Rows with a tip and one without: a tip that fits its line, one that wraps, a tile's row. `tip`
/// gives a row its tip.
fn tipped(tip: fn(Row, &'static str) -> Row) -> [Row; 4] {
    [
        tip(
            act("Workspaces wrap around")
                .subtitle("Past the last, back to the first.")
                .toggle(false),
            "[Super] [Tab] goes to the next workspace.",
        ),
        tip(
            act("Resize by the edges")
                .subtitle("Drag a window's edge or corner to resize it.")
                .toggle(true),
            "Hold [Super] and drag with the right button to resize a window from anywhere on it; the left button moves it.",
        ),
        tip(
            act("Start on login")
                .subtitle("Files, Signal and Spotify")
                .tile(Icon::RocketLaunch)
                .opens(),
            "Press [Ctrl] [K] on an app in the Command menu to find Start on login among its actions.",
        ),
        act("Swipe between workspaces")
            .subtitle("Three fingers sideways step through them.")
            .toggle(true),
    ]
}

/// The rows with a tip in wells a column wide and a narrow one, with the tip's symbol, then
/// without.
fn tips(look: &Look) -> Vec<Element<'static, Message>> {
    let given: [fn(Row, &'static str) -> Row; 2] = [|row, said| row.tip(said), |row, said| row.plain_tip(said)];
    let wide = |size: Size| f32::from(size.px());
    given
        .into_iter()
        .flat_map(|tip| {
            [Size::Column, Size::Find].map(|size| {
                let held = list(look, views(look, tipped(tip)), false);
                widget::container(held).width(wide(size)).into()
            })
        })
        .collect()
}

fn views(look: &Look, rows: impl IntoIterator<Item = Row>) -> Vec<Element<'static, Message>> {
    rows.into_iter().map(|row| row.view(look)).collect()
}

/// `rows` in a well as wide as a panel's body.
fn well(look: &Look, rows: impl IntoIterator<Item = Row>) -> Element<'static, Message> {
    holding(look, views(look, rows), false)
}

fn holding<'a>(look: &Look, held: Vec<Element<'a, Message>>, focused: bool) -> Element<'a, Message> {
    body(list(look, held, focused))
}

/// Known and Nearby under their labels, the saved network forgettable, Nearby empty.
fn sections(look: &Look, saved: Row) -> Vec<Element<'static, Message>> {
    vec![
        list_label(look, "Known", false),
        hoshi().view(look),
        saved.view(look),
        list_label(look, "Nearby", true),
        list_note(look, "No other networks in range", false),
    ]
}

fn drawer_line(look: &Look, open: bool) -> Element<'static, Message> {
    list_disclosure("2 unnamed devices", open)
        .on_toggle(Message::Sample)
        .view(look)
}

/// The kinds of well, as the List page's variants show them.
fn kinds(look: &Look) -> Vec<Element<'static, Message>> {
    let pages = [
        act("Wi-Fi").subtitle("Hoshi 5G").icon(Icon::Wifi).opens(),
        bluetooth().opens(),
        act("Displays").subtitle("2 screens").icon(Icon::DesktopWindows).opens(),
    ];
    let power = [
        act("Lock").icon(Icon::Lock).keys("Super+L"),
        act("Sleep").icon(Icon::Bedtime),
        act("Restart").icon(Icon::RestartAlt),
        shut_down(),
    ];
    vec![
        holding(
            look,
            views(
                look,
                [
                    english().selected(true),
                    polish(),
                    japanese(),
                    layout("German", "No dead keys").checked(false).disabled(true),
                ],
            ),
            true,
        ),
        well(look, networks()),
        well(look, pages),
        well(look, power),
        well(
            look,
            [
                bluetooth().toggle(true),
                act("Do not disturb").icon(Icon::NotificationsOff).toggle(false),
            ],
        ),
        well(
            look,
            [
                samsung(),
                act("WD Blue")
                    .subtitle("500 GB · SATA")
                    .icon(Icon::HardDrive)
                    .chip(ChipKind::Neutral, "Too small")
                    .detail("sda"),
            ],
        ),
        well(look, [firefox().selected(true), files(), flicker()]),
        holding(
            look,
            [0.6, 0.45, 0.75]
                .map(|share| loading_row(look, share))
                .into_iter()
                .collect(),
            false,
        ),
    ]
}

/// The wells with parts between their rows.
fn parted(look: &Look) -> Vec<Element<'static, Message>> {
    let mut drawn = sections(look, kissa().forget(Message::Sample));
    drawn.push(drawer_line(look, false));
    vec![
        holding(look, sections(look, kissa().forget(Message::Sample)), false),
        holding(
            look,
            vec![
                list_label(look, "Nearby", false),
                list_note(look, "Discovery failed: the adapter is busy", true),
            ],
            false,
        ),
        holding(look, vec![station().view(look), drawer_line(look, false)], false),
        holding(
            look,
            vec![
                drawer_line(look, true),
                unnamed("4C:2F:9A:01:BE:77").view(look),
                unnamed("D8:3A:DD:5E:10:C2").view(look),
            ],
            false,
        ),
        holding(
            look,
            sections(look, kissa().forget(Message::Sample).selected(true)),
            true,
        ),
        holding(
            look,
            vec![
                dropping(look, english().view(look)),
                polish().lifted(true).view(look),
                japanese().view(look),
            ],
            false,
        ),
        holding(
            look,
            views(
                look,
                [
                    layout("Polish", "pl").adds().selected(true),
                    layout("Polish (legacy)", "pl(legacy)").adds(),
                ],
            ),
            true,
        ),
        holding(look, drawn, false),
    ]
}

/// Wells of one row or two, and their words, long and translated.
fn few(look: &Look) -> Vec<Element<'static, Message>> {
    let [title, subtitle] = LONG;
    let mut wells = vec![
        well(look, [kissa().checked(false)]),
        well(look, [flicker()]),
        well(look, [kissa().checked(false), station()]),
        well(look, [firefox(), files()]),
        well(look, [hoshi()]),
        well(look, [samsung().checked(false)]),
        well(
            look,
            [result("Obscure tool", Icon::DeployedCode).subtitle("No icon of its own")],
        ),
        well(look, [act("English (US)").checked(true), act("Polish").checked(false)]),
        holding(look, vec![loading_row(look, 0.6)], false),
    ];
    wells.extend(["Polish", title, translated(title)].map(|words| well(look, [plain(words), plain("Polish")])));
    wells.extend(["WPA2", subtitle, translated(subtitle)].map(|words| {
        let network = act("Hoshi 5G")
            .subtitle(words)
            .subtitle_icon(Icon::Lock)
            .icon(Icon::Wifi);
        well(look, [network])
    }));
    wells.extend(["Polish", title, translated(title)].map(|words| well(look, [disk(words)])));
    wells
}

/// Each kind of row at rest, under the pointer, lit, lit with the signs off, pressed, picked and
/// disabled.
fn states(look: &Look) -> Vec<Element<'static, Message>> {
    let rows: [fn() -> Row; 6] = [
        || plain("Polish"),
        || bluetooth().opens(),
        firefox,
        || samsung().checked(false),
        || bluetooth().toggle(true),
        shut_down,
    ];
    let mut wells = Vec::new();
    for (index, row) in rows.into_iter().enumerate() {
        let lit = || row().selected(true);
        wells.push(well(look, [row()]));
        wells.push(well(look, [row().preview(Preview::Hovered)]));
        wells.push(holding(look, views(look, [lit()]), true));
        let off = look.with_signs_off(true);
        wells.push(holding(&off, views(&off, [lit()]), true));
        wells.push(holding(look, views(look, [lit().preview(Preview::Pressed)]), true));
        // Only the kinds that tick are picked.
        wells.push(match index {
            0 | 3 => well(look, [row().checked(true)]),
            _ => well(look, [row()]),
        });
        wells.push(well(look, [row().disabled(true)]));
    }
    wells
}

/// The apps of a list that flows, ticked one in two.
fn apps(look: &Look) -> Vec<Element<'static, Message>> {
    let names = ["Firefox", "Signal", "Spotify", "Steam", "Krita", "Zed"];
    let rows = names.into_iter().enumerate().map(|(index, name)| {
        act(name)
            .subtitle("One line about it")
            .tile(Icon::CheckCircle)
            .checked(index % 2 == 0)
    });
    views(look, rows)
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let column = f32::from(Size::Column.px());
    let flowing = flowing_list(look, flow_columns(column), apps(look), false);
    let wide = 2.0 * column;
    let flowing_wide = flowing_list(look, flow_columns(wide), apps(look), false);
    let alone = views(look, networks());
    let counters = [
        act("Coffee").detail("3").selected(true),
        act("Glasses of water").detail("128"),
    ];
    stack(look, Space::S24)
        .width(Extent::Fill)
        .push(grid(look, 3, Space::S24).extend(kinds(look)).extend(parted(look)))
        .push(
            grid(look, 2, Space::S24)
                .push(widget::container(flowing).width(column))
                .push(
                    stack(look, Space::S24)
                        .push(body(flush_list(look, views(look, counters), true)))
                        .extend(alone.into_iter().map(|row| {
                            widget::container(row)
                                .width(body_width() - 2.0 * f32::from(Space::S8.px()))
                                .into()
                        })),
                ),
        )
        .push(widget::container(flowing_wide).width(wide))
        .push(grid(look, 2, Space::S24).extend(tips(look)))
        .push(grid(look, 3, Space::S24).extend(few(look)))
        .push(grid(look, 3, Space::S24).extend(states(look)))
        .into()
}
