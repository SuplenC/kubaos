#![expect(clippy::float_cmp, reason = "Whole logical pixels, exact in a float.")]

use iced::Point;
use iced::Rectangle;
use iced::Size;

use super::Echo;
use super::above;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Motion;
use crate::scale::Scale;
use crate::tokens::Mode;
use crate::tokens::Radius;

const CARD: Rectangle = Rectangle {
    x: 100.0,
    y: 44.0,
    width: 392.0,
    height: 500.0,
};

fn echo(start: f32, end: f32) -> Echo {
    Echo {
        look: Look::new(Mode::Dark, Scale::X1),
        along: start..end,
    }
}

#[test]
fn the_echo_lies_on_the_cards_top_edge_under_its_item() {
    let line = echo(150.0, 210.0).line(CARD).expect("room between the corners");

    assert_eq!(line.position(), Point::new(250.0, 44.0));
    assert_eq!(line.size(), Size::new(60.0, 2.0));
}

#[test]
fn the_echo_stays_out_of_the_cards_rounded_corners() {
    let corner = radius(Radius::Surface);

    let line = echo(-20.0, 400.0).line(CARD).expect("room between the corners");

    assert_eq!(line.x, CARD.x + corner);
    assert_eq!(line.width, CARD.width - 2.0 * corner);
}

#[test]
fn an_item_past_the_cards_corner_leaves_no_echo() {
    assert_eq!(echo(380.0, 410.0).line(CARD), None);
}

#[test]
fn a_card_settles_into_place_as_it_opens_and_stands_still_with_reduce_motion() {
    let look = Look::new(Mode::Dark, Scale::X1);

    assert_eq!(above(&look, 0.0), 8.0);
    assert_eq!(above(&look, 0.5), 4.0);
    assert_eq!(above(&look, 1.0), 0.0);

    let reduced = Look {
        motion: Motion::default().reduced(),
        ..look
    };
    assert_eq!(above(&reduced, 0.0), 0.0);
}
