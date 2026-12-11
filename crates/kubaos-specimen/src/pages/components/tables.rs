//! The components page's "Tables" section: the Table page's
//! (`design/mockups/src/pages/molecules/table.ts`) samples, with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Tables.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::table::Column;
use kubaos_ui::component::table::TableRow;
use kubaos_ui::component::table::table;
use kubaos_ui::component::table::table_row;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::COLUMN;
use super::samples::PANEL;
use super::samples::roomy;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Tables",
    lede: Some(
        "Readings in columns, a line of text with 4 above and below a row: numbers line up at their column's right edge. The keyboard on one; names long and translated; the widest readings; then a row resting, hovered, pressed, lit, lit and pressed, and lit with the signs off, unpicked and picked.",
    ),
    view,
};

/// A process's name, long.
pub(super) const LONG: &str = "firefox -contentproc -isForBrowser -prefsLen 31744";

type Process = [&'static str; 3];

const PROCESSES: [Process; 6] = [
    ["firefox", "12.4%", "2104 MB"],
    ["Hyprland", "3.1%", "310 MB"],
    ["quickshell", "1.8%", "182 MB"],
    ["kitty", "0.6%", "96 MB"],
    ["pipewire", "0.4%", "24 MB"],
    ["systemd", "0.0%", "12 MB"],
];

/// The busiest process's readings at their widest.
const WIDEST: Process = ["stress-ng", "100.0%", "1023 MB"];

/// A name between two readings' widths, the readings a share each.
fn columns() -> [Column<'static>; 3] {
    [
        Column::new("Name", 2),
        Column::new("CPU", 1).numeric(),
        Column::new("Memory", 1).numeric(),
    ]
}

/// A table of `rows`, Hyprland picked as the page has it.
fn processes<'a>(
    look: &Look,
    rows: &[Process],
    state: impl Fn(usize, TableRow<Message>) -> TableRow<Message>,
) -> Element<'a, Message> {
    let columns = columns();
    let rows = rows.iter().enumerate().map(|(index, cells)| {
        let row = table_row(cells.map(str::to_owned).to_vec())
            .selected(cells[0] == PROCESSES[1][0])
            .on_press(Message::Sample);
        state(index, row).view(look, &columns)
    });
    table(look, &columns, rows.collect::<Vec<_>>())
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let dark = look.with_signs_off(true);
    let plain = |look: &Look, rows: &[Process]| processes(look, rows, |_, row| row);
    let lit = |at: usize| move |index: usize, row: TableRow<Message>| row.focused(index == at);
    let mut drawn = vec![
        plain(look, &PROCESSES),
        processes(look, &PROCESSES, lit(3)),
        plain(look, &[[LONG, "0.6%", "96 MB"], PROCESSES[0]]),
        plain(look, &[[translated(LONG), "0.6%", "96 MB"], PROCESSES[0]]),
        plain(look, &[[PROCESSES[3][0], "0.6%", "96 MB"], PROCESSES[0]]),
        plain(look, &[WIDEST, PROCESSES[3]]),
        processes(look, &PROCESSES[..3], lit(0)),
    ];
    for process in [PROCESSES[0], PROCESSES[1]] {
        drawn.push(plain(look, &[process]));
        drawn.push(processes(look, &[process], |_, row| row.preview(Preview::Hovered)));
        drawn.push(processes(look, &[process], |_, row| row.preview(Preview::Pressed)));
        drawn.push(processes(look, &[process], lit(0)));
        drawn.push(processes(look, &[process], |_, row| row.focused(true).pressed(true)));
        drawn.push(processes(&dark, &[process], lit(0)));
    }
    let drawn = drawn.into_iter().map(|each| within(PANEL, each));
    let half = within(f32::from(Size::Panel.px()) / 2.0, plain(look, &PROCESSES[..3]));
    let wide = within(COLUMN, plain(look, &PROCESSES));
    let roomy = within(roomy(look), plain(look, &PROCESSES[..3]));
    flow(look, Space::S24, drawn.chain([half, wide, roomy]))
}
