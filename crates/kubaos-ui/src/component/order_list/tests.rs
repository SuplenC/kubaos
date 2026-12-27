use iced::Element;
use iced::Point;
use iced::Size;
use iced::advanced::clipboard;
use iced::advanced::mouse;
use iced::advanced::renderer::Headless;
use iced::keyboard::Key;
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget;
use iced_runtime::UserInterface;
use iced_runtime::user_interface::Cache;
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

/// The moves a list sent: each row's place before and after.
type Moves = Vec<(usize, usize)>;

/// What the list sends for `events`, the pointer at `at`.
fn step(
    ui: &mut UserInterface<'_, (usize, usize), iced::Theme, iced::Renderer>,
    renderer: &mut iced::Renderer,
    at: Point,
    events: &[iced::Event],
) -> Moves {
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

/// A step of a drag of the first row's handle: the pointer moved this many rows down from where
/// it pressed, or the list drawn again in this order, as the owner hands it back.
enum Do {
    Pointer(f32),
    View(&'static [&'static str]),
}

const FIRST: &[&str] = &["Google", "Bing", "DuckDuckGo", "Brave"];
const TAKEN: &[&str] = &["Bing", "Google", "DuckDuckGo", "Brave"];
/// The first row put two places down, where it was asked to go three.
const CLAMPED: &[&str] = &["Bing", "DuckDuckGo", "Google", "Brave"];

/// What the list sends at each of the `script`'s pointer moves, the first row's handle pressed
/// first.
fn scripted(script: &[Do]) -> Vec<Moves> {
    let look = Look::new(Mode::Dark, Scale::X1);
    let size = Size::new(400.0, 400.0);
    let (on, pitch) = {
        let mut ui = Simulator::with_size(iced::Settings::default(), size, engines(&look, FIRST));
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
    let moved = |at: Point| iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: at });
    let mut ui = UserInterface::build(engines(&look, FIRST), size, Cache::default(), &mut renderer);
    let _ = step(
        &mut ui,
        &mut renderer,
        on,
        &[
            moved(on),
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        ],
    );
    let mut sent = Vec::new();
    for each in script {
        match each {
            Do::Pointer(rows) => {
                let at = Point::new(on.x, on.y + pitch * rows);
                sent.push(step(&mut ui, &mut renderer, at, &[moved(at)]));
            }
            Do::View(order) => {
                let cache = ui.into_cache();
                ui = UserInterface::build(engines(&look, order), size, cache, &mut renderer);
            }
        }
    }
    sent
}

#[test]
fn a_move_taken_measures_the_next_from_the_rows_new_place() {
    let sent = scripted(&[Do::Pointer(1.0), Do::View(TAKEN), Do::Pointer(2.0)]);
    assert_eq!(sent, [vec![(0, 1)], vec![(1, 2)]]);
}

#[test]
fn a_move_refused_leaves_the_drag_alive_from_where_the_row_still_is() {
    let sent = scripted(&[Do::Pointer(1.0), Do::View(FIRST), Do::Pointer(2.0)]);
    assert_eq!(sent, [vec![(0, 1)], vec![(0, 2)]]);
}

#[test]
fn a_move_refused_is_not_asked_again_while_the_pointer_stays_on_its_row() {
    let sent = scripted(&[Do::Pointer(1.0), Do::View(FIRST), Do::Pointer(1.1), Do::Pointer(1.2)]);
    assert_eq!(sent, [vec![(0, 1)], vec![], vec![]]);
}

#[test]
fn a_view_before_a_slow_owners_answer_asks_nothing_more_and_the_row_lands_once() {
    let sent = scripted(&[
        Do::Pointer(1.0),
        Do::View(FIRST),
        Do::Pointer(1.1),
        Do::View(TAKEN),
        Do::Pointer(1.2),
        Do::Pointer(2.0),
    ]);
    assert_eq!(sent, [vec![(0, 1)], vec![], vec![], vec![(1, 2)]]);
}

#[test]
fn a_row_the_owner_puts_elsewhere_than_asked_is_dragged_on_from_where_it_stands() {
    let sent = scripted(&[Do::Pointer(3.0), Do::View(CLAMPED), Do::Pointer(1.0)]);
    assert_eq!(sent, [vec![(0, 3)], vec![(2, 1)]]);
}

#[test]
fn an_answer_landing_after_the_pointer_went_back_is_dragged_on_from_where_the_row_stands() {
    let sent = scripted(&[Do::Pointer(1.0), Do::Pointer(0.0), Do::View(TAKEN), Do::Pointer(0.1)]);
    assert_eq!(sent, [vec![(0, 1)], vec![], vec![(1, 0)]]);
}

#[test]
fn a_second_row_crossed_before_the_list_is_drawn_again_asks_nothing() {
    let sent = scripted(&[Do::Pointer(1.0), Do::Pointer(2.0)]);
    assert_eq!(sent, [vec![(0, 1)], vec![]]);
}
