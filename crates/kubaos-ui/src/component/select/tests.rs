use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Rectangle;
use iced::Size;
use iced::keyboard::Key;
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::mouse;
use iced::widget;
use iced::widget::Id;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::Act;
use super::List;
use super::choice;
use super::picker::grows_up;
use super::select;
use crate::Look;
use crate::Scale;
use crate::tokens::Mode;

const COUNTRIES: [&str; 4] = ["None", "Germany", "Italy", "Poland"];

const MANY: [&str; 14] = [
    "None",
    "Austria",
    "Belgium",
    "Czechia",
    "Denmark",
    "Finland",
    "France",
    "Germany",
    "Greece",
    "Italy",
    "Netherlands",
    "Poland",
    "Portugal",
    "Spain",
];

fn open(at: usize) -> List {
    let mut list = List::default();
    list.act(Act::Open(at));
    list
}

/// What `key` does to `list`, of the countries with Poland picked.
fn pressed(list: &List, key: &Key, modifiers: Modifiers) -> Option<Act> {
    list.key(key, modifiers, false, &COUNTRIES, Some(3))
}

fn named(list: &List, key: Named) -> Option<Act> {
    pressed(list, &Key::Named(key), Modifiers::empty())
}

fn typed(list: &List, key: &str) -> Option<Act> {
    pressed(list, &Key::Character(key.into()), Modifiers::empty())
}

#[test]
fn a_shut_select_opens_on_its_pick_by_enter_space_and_the_arrows() {
    let list = List::default();

    for key in [Named::Enter, Named::Space, Named::ArrowDown, Named::ArrowUp] {
        assert_eq!(named(&list, key), Some(Act::Open(3)), "{key:?}");
    }
    assert_eq!(named(&list, Named::Home), None);
    assert_eq!(typed(&list, "g"), None);
}

#[test]
fn the_highlight_stops_at_either_end() {
    assert_eq!(named(&open(3), Named::ArrowDown), Some(Act::Highlight(3)));
    assert_eq!(named(&open(0), Named::ArrowUp), Some(Act::Highlight(0)));
    assert_eq!(named(&open(1), Named::Home), Some(Act::Highlight(0)));
    assert_eq!(named(&open(1), Named::End), Some(Act::Highlight(3)));
}

#[test]
fn a_letter_goes_to_the_next_option_starting_with_it_round_from_the_end() {
    let list = open(8);
    let to = |letter: &str| {
        let key = Key::Character(letter.into());
        list.key(&key, Modifiers::empty(), false, &MANY, None)
    };

    assert_eq!(to("p"), Some(Act::Highlight(11)));
    assert_eq!(to("G"), Some(Act::Highlight(7)));
    assert_eq!(to("x"), None);
}

#[test]
fn enter_picks_once_however_long_it_is_held() {
    let list = open(2);
    let enter = Key::Named(Named::Enter);

    let first = list.key(&enter, Modifiers::empty(), false, &COUNTRIES, Some(3));
    let held = list.key(&enter, Modifiers::empty(), true, &COUNTRIES, Some(3));

    assert_eq!((first, held), (Some(Act::Pick(2)), None));
}

#[test]
fn escape_and_tab_close_it_with_nothing_picked() {
    let mut list = open(2);

    let closes = [named(&list, Named::Escape), named(&list, Named::Tab)];
    let picked = list.act(Act::Close);

    assert_eq!(closes, [Some(Act::Close); 2]);
    assert_eq!(picked, None);
    assert!(!list.is_open());
}

#[test]
fn a_list_folding_away_picks_nothing_more() {
    let mut list = open(0);

    let picks = [list.act(Act::Pick(2)), list.act(Act::Pick(1))];

    assert_eq!(picks, [Some(2), None]);
}

#[test]
fn a_list_grows_up_only_where_there_is_more_room_over_it() {
    let room = Rectangle::with_size(Size::new(400.0, 300.0));
    let at = |y: f32| Rectangle::new(Point::new(0.0, y), Size::new(240.0, 40.0));

    assert!(!grows_up(at(20.0), 136.0, room));
    assert!(grows_up(at(200.0), 136.0, room));
    assert!(!grows_up(at(20.0), 400.0, room));
}

/// What a select of the countries in a window, its list as `list`, says when `events` play with
/// the pointer at `at`.
fn said(list: &List, at: Point, events: impl IntoIterator<Item = Event>) -> Vec<Act> {
    let look = Look::new(Mode::Dark, Scale::X1);
    let view = select(COUNTRIES.map(choice), Some(3))
        .list(list)
        .on_act(|act| act)
        .view(&look);
    let page: Element<'_, Act> = widget::column![view].height(Length::Fill).into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(240.0, 400.0), page);

    ui.point_at(at);
    let _ = ui.simulate(events);
    ui.into_messages().collect()
}

fn click() -> [Event; 2] {
    [
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]
}

/// The middle of the second row of an open list.
const GERMANY: Point = Point::new(120.0, 92.0);

const VALUE: Point = Point::new(120.0, 20.0);

#[test]
fn a_press_on_the_value_opens_it_and_shuts_it() {
    assert_eq!(said(&List::default(), VALUE, click()), [Act::Open(3)]);
    assert_eq!(said(&open(3), VALUE, click()), [Act::Close]);
}

#[test]
fn a_press_on_an_option_picks_it_and_one_outside_closes_the_list() {
    assert_eq!(said(&open(3), GERMANY, click()), [Act::Pick(1)]);
    assert_eq!(said(&open(3), Point::new(120.0, 350.0), click()), [Act::Close]);
}

#[test]
fn only_a_pointer_that_moves_takes_the_highlight() {
    let moved = Event::Mouse(mouse::Event::CursorMoved { position: GERMANY });

    assert_eq!(said(&open(3), GERMANY, [moved]), [Act::Point(1)]);
    assert_eq!(said(&open(3), GERMANY, []), []);
}

#[test]
fn a_shut_select_says_nothing_under_the_pointer() {
    let moved = Event::Mouse(mouse::Event::CursorMoved { position: GERMANY });

    assert_eq!(said(&List::default(), GERMANY, [moved]), []);
}

#[test]
fn a_disabled_select_does_nothing() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let view: Element<'_, Act> = select(COUNTRIES.map(choice), Some(3)).view(&look);
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(240.0, 100.0), view);

    ui.point_at(VALUE);
    let _ = ui.simulate(click());

    assert_eq!(ui.into_messages().count(), 0);
}

/// The height of `view` in a room 240 wide.
fn height(view: Element<'_, Act>) -> f32 {
    let view: Element<'_, Act> = widget::column![widget::container(view).id(Id::new("select"))].into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(240.0, 800.0), view);
    ui.find(selector::id("select")).expect("the select").bounds().height
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "Layout puts boxes on whole device pixels, so the sizes are exact: any difference is the bug."
)]
fn an_open_select_takes_no_more_room_than_a_shut_one_and_a_sample_takes_its_list_s() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let made = || select::<Act>(MANY.map(choice), Some(11)).on_act(|act| act);

    assert_eq!(height(made().view(&look)), 40.0);
    assert_eq!(height(made().list(&open(11)).view(&look)), 40.0);
    // The value row, eight rows of 32 and 4 at either end.
    assert_eq!(height(made().drawn_open(11).view(&look)), 304.0);
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "Layout puts boxes on whole device pixels, so the sizes are exact: any difference is the bug."
)]
fn a_row_whose_description_wraps_is_a_three_line_row_tall() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let codecs = [
        choice("LDAC").description("The best sound; drops out sooner far from the PC"),
        choice("AAC").description("Very good sound, steady"),
    ];

    let sample = select::<Act>(codecs, Some(0)).on_act(|act| act).drawn_open(0);

    // The value row, rows of 72 and 56 and 4 at either end.
    assert_eq!(height(sample.view(&look)), 176.0);
}
