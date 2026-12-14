use iced::Element;
use iced::Rectangle;
use iced::Size;
use iced::keyboard::Key;
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::Column;
use super::reached;
use super::table;
use super::table_row;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Mode;
use crate::tokens::Size as SizeToken;
use crate::tokens::Space;

fn settings() -> iced::Settings {
    iced::Settings {
        fonts: crate::text::FONTS.iter().map(|f| (*f).into()).collect(),
        default_font: crate::text::default_font(),
        ..iced::Settings::default()
    }
}

fn bounds(element: Element<'_, ()>) -> Rectangle {
    let probe = widget::container(element).width(320.0).id("probe");
    let mut ui = Simulator::with_size(settings(), Size::new(800.0, 800.0), probe);
    ui.find(selector::id("probe")).expect("probe").bounds()
}

#[test]
fn a_row_is_compact_and_as_tall_picked_or_not_whatever_its_words() {
    let columns = [Column::new("Name", 4), Column::new("CPU", 1).numeric()];
    for scale in Scale::SUPPORTED {
        let look = Look::new(Mode::Dark, scale);
        let row = |name: &str, selected: bool| {
            bounds(
                table_row(vec![name.to_owned(), "38.4%".to_owned()])
                    .selected(selected)
                    .on_press(())
                    .view(&look, &columns),
            )
        };

        let resting = row("firefox", false);

        assert!(
            (resting.height - f32::from(SizeToken::RowCompact.px())).abs() < 1e-4,
            "{scale:?}: {resting:?}"
        );
        assert_eq!(
            resting,
            row("a process with a name far too long for its column", true),
            "{scale:?}"
        );
    }
}

#[test]
fn the_keys_move_the_keyboard_a_row_wrapping_round_and_to_either_end() {
    let named = |key: Named| Key::Named(key);
    let letter = |key: &str| Key::Character(key.into());
    let none = Modifiers::empty();

    assert_eq!(reached(&named(Named::ArrowDown), none, 2, 3), Some(0));
    assert_eq!(reached(&named(Named::ArrowUp), none, 0, 3), Some(2));
    assert_eq!(reached(&letter("j"), none, 0, 3), Some(1));
    assert_eq!(reached(&letter("k"), none, 1, 3), Some(0));
    assert_eq!(reached(&letter("n"), Modifiers::CTRL, 0, 3), Some(1));
    assert_eq!(reached(&letter("p"), Modifiers::CTRL, 1, 3), Some(0));
    assert_eq!(reached(&named(Named::Home), none, 2, 3), Some(0));
    assert_eq!(reached(&named(Named::End), none, 0, 3), Some(2));
    assert_eq!(reached(&letter("n"), none, 0, 3), None);
    assert_eq!(reached(&named(Named::ArrowDown), none, 0, 0), None);
}

/// Where `words` are in a table of one row of `cells`, in a window `room` wide.
fn cell_bounds(look: &Look, room: f32, cells: [&str; 3], words: &str) -> Rectangle {
    let columns = [
        Column::new("Name", 2),
        Column::new("CPU", 1).numeric(),
        Column::new("Memory", 1).numeric(),
    ];
    let row = table_row(cells.map(str::to_owned).to_vec()).on_press(());
    let mut ui = Simulator::with_size(settings(), Size::new(room, 800.0), table(look, &columns, [row]));
    ui.find(words).expect("the cell's words").bounds()
}

#[test]
fn numbers_never_run_into_each_other_however_little_room_a_table_has() {
    let cells = ["a process with a long name", "100.0%", "210400 MB"];
    for scale in Scale::SUPPORTED {
        let look = Look::new(Mode::Dark, scale);

        let cpu = cell_bounds(&look, 120.0, cells, cells[1]);
        let memory = cell_bounds(&look, 120.0, cells, cells[2]);

        let gap = f32::from(Space::S12.px());
        assert!(
            memory.x - (cpu.x + cpu.width) >= gap - 1e-3,
            "{scale:?}: {cpu:?} {memory:?}"
        );
    }
}

#[test]
fn a_table_with_the_room_fills_it() {
    let cells = ["firefox", "12.4%", "2104 MB"];
    for scale in Scale::SUPPORTED {
        let look = Look::new(Mode::Dark, scale);

        let memory = cell_bounds(&look, 400.0, cells, cells[2]);

        let end = 400.0 - f32::from(Space::S12.px());
        assert!((memory.x + memory.width - end).abs() < 1e-3, "{scale:?}: {memory:?}");
    }
}
