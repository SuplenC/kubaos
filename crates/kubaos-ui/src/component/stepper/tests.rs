use iced::Element;
use iced::Point;
use iced::Size;
use iced::mouse;
use iced::widget;
use iced_test::simulator::Simulator;

use super::bead::Place;
use super::stepper;
use super::steps_word;
use crate::Look;
use crate::Mode;
use crate::Scale;

#[test]
fn the_steps_before_the_current_one_are_done_and_the_rest_to_do() {
    assert_eq!(Place::of(0, 1), Place::Done);
    assert_eq!(Place::of(1, 1), Place::Current);
    assert_eq!(Place::of(2, 1), Place::Todo);
}

#[test]
fn a_stepper_names_how_many_steps_it_has() {
    assert_eq!(steps_word(3), "3-steps");
    assert_eq!(steps_word(5), "5-steps");
}

/// What a press at `down` and a release at `up` on a stepper at its second step send: its first,
/// done, step's label is where `find` finds "Disk".
fn pressed(down: impl Fn(Point) -> Point, up: impl Fn(Point) -> Point) -> Vec<usize> {
    let look = Look::new(Mode::Dark, Scale::X1);
    let view = stepper(["Disk", "Account", "Install"], 1)
        .on_back(|step| step)
        .view(&look);
    let page: Element<'_, usize> = widget::container(view).into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(600.0, 200.0), page);
    let done = ui.find("Disk").expect("the done step").bounds().center();
    let (down, up) = (down(done), up(done));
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

/// Well clear of the stepper, below it.
fn away(_: Point) -> Point {
    Point::new(300.0, 190.0)
}

#[test]
fn a_click_on_a_done_step_goes_back_to_it() {
    assert_eq!(pressed(|at| at, |at| at), [0]);
}

#[test]
fn a_press_on_a_done_step_goes_back_only_once_it_is_let_go_there() {
    assert!(pressed(|at| at, away).is_empty());
}

#[test]
fn a_release_on_a_done_step_after_a_press_elsewhere_goes_nowhere() {
    assert!(pressed(away, |at| at).is_empty());
}
