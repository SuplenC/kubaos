use iced::Element;
use iced::Point;
use iced::Size;
use iced::mouse;
use iced::widget;
use iced_test::simulator::Simulator;

use super::task;
use crate::Look;
use crate::Mode;
use crate::Scale;

/// Where the task lies, and a point clear of it below.
const ON: Point = Point::new(200.0, 20.0);
const OFF: Point = Point::new(200.0, 180.0);

/// What a press at `down` and a release at `up` on a pressable task send.
fn pressed(down: Point, up: Point) -> Vec<&'static str> {
    let look = Look::new(Mode::Dark, Scale::X1);
    let view = task("Fingerprint", "Unlock with a finger.")
        .on_press("open")
        .view(&look);
    let page: Element<'_, &'static str> = widget::container(view).width(400).into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(400.0, 200.0), page);
    ui.point_at(down);
    let _ = ui.simulate([
        iced::Event::Mouse(mouse::Event::CursorMoved { position: down }),
        iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
    ]);
    ui.point_at(up);
    let _ = ui.simulate([
        iced::Event::Mouse(mouse::Event::CursorMoved { position: up }),
        iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
    ui.into_messages().collect()
}

#[test]
fn a_click_on_a_task_sends_its_press() {
    assert_eq!(pressed(ON, ON), ["open"]);
}

#[test]
fn a_press_slid_off_a_task_sends_nothing() {
    assert!(pressed(ON, OFF).is_empty());
}

#[test]
fn a_release_over_a_task_after_a_press_elsewhere_sends_nothing() {
    assert!(pressed(OFF, ON).is_empty());
}
