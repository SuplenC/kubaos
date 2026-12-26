use iced::Element;
use iced::Point;
use iced::Size;
use iced::keyboard::Key;
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget;
use iced_test::simulator::Simulator;

use super::moved_by_key;
use super::order_list;
use crate::Look;
use crate::Mode;
use crate::Scale;
use crate::tokens::Space;
use crate::tokens::Type;

#[test]
fn alt_with_an_arrow_moves_a_place() {
    let up = Key::Named(Named::ArrowUp);
    let down = Key::Named(Named::ArrowDown);
    assert_eq!(moved_by_key(&up, Modifiers::ALT, 1, 3), Some(0));
    assert_eq!(moved_by_key(&down, Modifiers::ALT, 1, 3), Some(2));
}

#[test]
fn the_ends_and_other_keys_move_nothing() {
    let up = Key::Named(Named::ArrowUp);
    let down = Key::Named(Named::ArrowDown);
    assert_eq!(moved_by_key(&up, Modifiers::ALT, 0, 3), None);
    assert_eq!(moved_by_key(&down, Modifiers::ALT, 2, 3), None);
    assert_eq!(moved_by_key(&up, Modifiers::empty(), 1, 3), None);
    assert_eq!(moved_by_key(&Key::Named(Named::Enter), Modifiers::ALT, 1, 3), None);
}

/// What a drag of the first row's handle `rows` rows down sends, with the list in a scrollable
/// scrolled `scrolled` pixels past a spacer that tall, its two moves in one batch as iced hands
/// over a frame's pointer moves, each with the cursor where the frame leaves it.
fn dragged(scrolled: f32, rows: f32) -> Vec<(usize, usize)> {
    let look = Look::new(Mode::Dark, Scale::X1);
    let list = order_list([("Google", true), ("Bing", true), ("DuckDuckGo", false), ("Brave", true)])
        .on_move(|from, to| (from, to))
        .view(&look);
    let page: Element<'_, (usize, usize)> = widget::scrollable(
        widget::column![
            widget::Space::new().height(scrolled),
            list,
            widget::Space::new().height(240)
        ]
        .width(400),
    )
    .into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(400.0, 240.0), page);
    ui.point_at(Point::new(200.0, 120.0));
    let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
        delta: iced::mouse::ScrollDelta::Pixels { x: 0.0, y: -scrolled },
    })]);
    // The rows where they are laid out, scrolled up by as much on the screen.
    let first = ui.find("Google").expect("the first row").bounds();
    let second = ui.find("Bing").expect("the second row").bounds();
    let pitch = second.y - first.y;
    let handle = f32::from(Type::Body.icon().px());
    let on = Point::new(
        first.x - f32::from(Space::S12.px()) - handle / 2.0,
        first.center_y() - scrolled,
    );
    ui.point_at(on);
    let _ = ui.simulate([
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: on }),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
    ]);
    let to = Point::new(on.x, on.y + rows * pitch);
    ui.point_at(to);
    let _ = ui.simulate([
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: to }),
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: to }),
    ]);
    ui.into_messages().collect()
}

#[test]
fn a_drag_moves_a_row_in_an_unscrolled_list() {
    assert_eq!(dragged(0.0, 1.0), [(0, 1)]);
}

#[test]
fn a_drag_in_a_scrolled_list_moves_the_row_as_far_as_the_pointer() {
    assert_eq!(dragged(120.0, 2.0), [(0, 2)]);
}
