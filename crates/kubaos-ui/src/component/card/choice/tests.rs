use iced::Element;
use iced::Point;
use iced::Size;
use iced::widget;
use iced_test::simulator::Simulator;

use super::Picks;
use super::choice_card;
use crate::Look;
use crate::Mode;
use crate::Scale;
use crate::tokens::Size as Sized;
use crate::tokens::Space;
use crate::tokens::Type;

/// The room the card is laid out in.
const ROOM: Size = Size::new(400.0, 200.0);

/// The messages a click at `at` on `view` sends.
fn clicked(view: Element<'_, &'static str>, at: Point) -> Vec<&'static str> {
    let page: Element<'_, &'static str> = widget::container(view).width(ROOM.width).into();
    let mut ui = Simulator::with_size(iced::Settings::default(), ROOM, page);
    ui.point_at(at);
    let _ = ui.simulate([
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: at }),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)),
    ]);
    ui.into_messages().collect()
}

/// The middle of a md card's mark: at the end of its title's first line, inside its padding.
fn on_the_mark() -> Point {
    let inset = f32::from(Space::S16.px());
    let side = f32::from(Sized::Check.px());
    let line = f32::from(Type::Subheading.line());
    Point::new(ROOM.width - inset - side / 2.0, inset + line / 2.0)
}

/// On the card's words, clear of its symbol and its mark.
fn on_the_words() -> Point {
    let inset = f32::from(Space::S16.px());
    Point::new(ROOM.width / 2.0, inset + f32::from(Type::Subheading.line()) / 2.0)
}

fn card(picks: Picks) -> super::ChoiceCard<&'static str> {
    choice_card("Install alongside")
        .subtitle("Keep Windows, shrink it by 120 GB.")
        .picks(picks)
        .on_pick("picked")
}

#[test]
fn a_press_on_a_cards_disc_picks_it() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let sent = clicked(card(Picks::One).view(&look), on_the_mark());

    assert_eq!(sent, ["picked"]);
}

#[test]
fn a_press_on_a_cards_box_picks_it() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let sent = clicked(card(Picks::Many).view(&look), on_the_mark());

    assert_eq!(sent, ["picked"]);
}

#[test]
fn a_press_on_a_cards_words_picks_it() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let sent = clicked(card(Picks::One).view(&look), on_the_words());

    assert_eq!(sent, ["picked"]);
}

#[test]
fn a_disabled_card_takes_no_press_on_its_mark() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let sent = clicked(card(Picks::One).disabled(true).view(&look), on_the_mark());

    assert!(sent.is_empty(), "{sent:?}");
}
