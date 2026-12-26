use iced::Point;
use iced::Rectangle;
use iced::Size;

use super::Across;
use super::Stand;
use crate::scale::Scale;
use crate::tokens::Space;

const WINDOW: Size = Size::new(800.0, 600.0);
const CARD: Size = Size::new(240.0, 100.0);

const CENTRED: Stand = Stand {
    above: true,
    across: Across::Centred,
    apart: Space::S8,
    margin: Some(Space::S12),
};

fn control(x: f32, y: f32) -> Rectangle {
    Rectangle::new(Point::new(x, y), Size::new(40.0, 40.0))
}

#[test]
fn a_popover_stands_eight_above_its_control_centred_on_it() {
    let at = CENTRED.place(control(380.0, 300.0), CARD, WINDOW, Scale::X1);

    assert_eq!(at, Point::new(280.0, 192.0));
}

#[test]
fn it_is_held_inside_the_window_by_its_margin() {
    let start = CENTRED.place(control(0.0, 300.0), CARD, WINDOW, Scale::X1);
    let end = CENTRED.place(control(760.0, 300.0), CARD, WINDOW, Scale::X1);

    assert_eq!((start, end), (Point::new(12.0, 192.0), Point::new(548.0, 192.0)));
}

#[test]
fn with_no_room_above_it_goes_below() {
    let at = CENTRED.place(control(380.0, 20.0), CARD, WINDOW, Scale::X1);

    assert_eq!(at, Point::new(280.0, 68.0));
}

#[test]
fn below_its_control_it_goes_above_with_no_room_there() {
    let below = Stand {
        above: false,
        ..CENTRED
    };

    let top = below.place(control(380.0, 20.0), CARD, WINDOW, Scale::X1);
    let foot = below.place(control(380.0, 540.0), CARD, WINDOW, Scale::X1);

    assert_eq!((top, foot), (Point::new(280.0, 68.0), Point::new(280.0, 432.0)));
}

#[test]
fn it_stands_on_whole_device_pixels() {
    let at = CENTRED.place(control(380.3, 300.3), CARD, WINDOW, Scale::X1_25);

    for edge in [at.x * 1.25, at.y * 1.25] {
        assert!((edge - edge.round()).abs() < 1e-3, "{at:?}");
    }
}

#[test]
fn a_menu_hung_from_its_words_stands_under_them_and_back_from_their_start() {
    let hung = Stand {
        above: false,
        across: Across::Start { back: 36.0 },
        apart: Space::S4,
        margin: None,
    };

    let at = hung.place(control(380.0, 20.0), CARD, WINDOW, Scale::X1);

    assert_eq!(at, Point::new(344.0, 64.0));
}
