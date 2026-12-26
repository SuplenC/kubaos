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

#[test]
fn a_drag_past_the_end_sends_one_move_to_the_last_place() {
    assert_eq!(dragged(0.0, 5.0), [(0, 3)]);
}

/// The engines in `order`, each move sent as its places.
fn engines<'a>(look: &Look, order: &[&'static str]) -> Element<'a, (usize, usize)> {
    widget::column![
        order_list(order.iter().map(|name| (*name, true)))
            .on_move(|from, to| (from, to))
            .view(look)
    ]
    .width(400)
    .into()
}

/// The first row's handle dragged a row down, the owner answering with `answer`, then a row
/// further: what each step sends.
fn answered(answer: &[&'static str]) -> (Vec<(usize, usize)>, Vec<(usize, usize)>) {
    use iced::advanced::clipboard;
    use iced::advanced::mouse;
    use iced::advanced::renderer::Headless;
    use iced_runtime::UserInterface;
    use iced_runtime::user_interface::Cache;

    const FIRST: [&str; 4] = ["Google", "Bing", "DuckDuckGo", "Brave"];
    let look = Look::new(Mode::Dark, Scale::X1);
    let size = Size::new(400.0, 400.0);
    let (on, pitch) = {
        let mut ui = Simulator::with_size(iced::Settings::default(), size, engines(&look, &FIRST));
        let first = ui.find("Google").expect("the first row").bounds();
        let second = ui.find("Bing").expect("the second row").bounds();
        let handle = f32::from(Type::Body.icon().px());
        let on = Point::new(first.x - f32::from(Space::S12.px()) - handle / 2.0, first.center_y());
        (on, second.y - first.y)
    };
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        iced::Font::DEFAULT,
        iced::Pixels(14.0),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer");
    // What the list sends for `events`, the pointer at `at`.
    fn step(
        ui: &mut UserInterface<'_, (usize, usize), iced::Theme, iced::Renderer>,
        renderer: &mut iced::Renderer,
        at: Point,
        events: &[iced::Event],
    ) -> Vec<(usize, usize)> {
        let mut sent = Vec::new();
        let _ = ui.update(
            events,
            mouse::Cursor::Available(at),
            renderer,
            &mut clipboard::Null,
            &mut sent,
        );
        sent
    }
    let moved = |at: Point| iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: at });
    let mut ui = UserInterface::build(engines(&look, &FIRST), size, Cache::default(), &mut renderer);
    let _ = step(
        &mut ui,
        &mut renderer,
        on,
        &[
            moved(on),
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        ],
    );
    let down = Point::new(on.x, on.y + pitch);
    let first = step(&mut ui, &mut renderer, down, &[moved(down)]);
    let cache = ui.into_cache();
    let mut ui = UserInterface::build(engines(&look, answer), size, cache, &mut renderer);
    let further = Point::new(on.x, on.y + pitch * 2.0);
    let second = step(&mut ui, &mut renderer, further, &[moved(further)]);
    (first, second)
}

#[test]
fn a_move_taken_measures_the_next_from_the_rows_new_place() {
    assert_eq!(
        answered(&["Bing", "Google", "DuckDuckGo", "Brave"]),
        (vec![(0, 1)], vec![(1, 2)])
    );
}

#[test]
fn a_move_refused_leaves_the_drag_alive_from_where_the_row_still_is() {
    assert_eq!(
        answered(&["Google", "Bing", "DuckDuckGo", "Brave"]),
        (vec![(0, 1)], vec![(0, 2)])
    );
}
