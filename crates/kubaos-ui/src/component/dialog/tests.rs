use std::time::Duration;

use iced::Length;
use iced::Point;
use iced::Settings;
use iced::Size;
use iced::widget;
use iced_test::simulator;
use iced_test::simulator::Simulator;

use super::Kind;
use super::Said;
use super::Timeout;
use super::besides_name;
use super::caller;
use super::dialog;
use super::least;
use super::lift;
use super::nobody;
use super::tallest;
use crate::component::button::button;
use crate::component::button_bar::button_bar;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Mode;

#[test]
fn a_title_that_starts_with_the_app_name_loses_it() {
    assert_eq!(besides_name("Steam - Fatal Error", "Steam"), "Fatal Error");
    assert_eq!(besides_name("steam: Fatal Error", "Steam"), "Fatal Error");
    assert_eq!(besides_name("Steam — Fatal Error", "Steam"), "Fatal Error");
}

#[test]
fn a_title_that_is_the_app_name_says_nothing_besides() {
    assert_eq!(besides_name("Lutris", "Lutris"), "");
    assert_eq!(besides_name(" lutris ", "Lutris"), "");
}

#[test]
fn a_title_that_only_begins_like_the_app_name_is_kept_whole() {
    assert_eq!(besides_name("Steamworks", "Steam"), "Steamworks");
    assert_eq!(besides_name("Restart now?", "KubaOS"), "Restart now?");
}

#[test]
fn a_dialog_nobody_known_asks_is_headed_by_its_title_else_its_kind() {
    let said = |title, kind| Said::new(&nobody(), title, kind).who;
    assert_eq!(said("Backup", Kind::Info), "Backup");
    assert_eq!(said("", Kind::Info), "Information");
    assert_eq!(said("", Kind::Warning), "Warning");
    assert!(Said::new(&nobody(), "Backup", Kind::Info).besides.is_none());
    assert_eq!(Said::new(&caller("Steam"), "Error", Kind::Error).who, "Steam");
}

#[test]
fn a_dialog_that_answers_itself_counts_whole_seconds_down_to_its_end() {
    let after = |ms| Timeout::new(Duration::from_secs(30), Duration::from_millis(ms));
    assert_eq!(after(0).seconds(), 30);
    assert_eq!(after(11_500).seconds(), 19);
    assert_eq!(after(12_000).seconds(), 18);
    assert!((after(12_000).fraction() - 0.6).abs() < 1e-6);
    assert!(!after(29_999).over());
    assert!(after(30_000).over());
    assert!(after(31_000).over());
    assert!(after(31_000).fraction().abs() < f32::EPSILON);
}

#[test]
fn a_dialog_is_never_shorter_than_five_to_two_of_its_width() {
    assert!((least(500.0) - 200.0).abs() < f32::EPSILON);
}

#[test]
fn a_dialog_is_never_taller_than_four_to_five_of_its_width_or_its_room_less_48_each_side() {
    assert!((tallest(500.0, 2000.0, Scale::X1) - 625.0).abs() < f32::EPSILON);
    assert!((tallest(500.0, 480.0, Scale::X1) - 384.0).abs() < f32::EPSILON);
}

#[test]
fn a_two_line_head_lifts_by_half_what_its_lines_reach_past_the_tile() {
    assert!(lift() >= 0.0);
}

/// A simulator over "Power off?" with a Cancel that says "cancel".
fn power_off(busy: bool) -> Simulator<'static, &'static str> {
    let look = Look::new(Mode::Dark, Scale::X1);
    let menu = dialog(
        caller("Kōbō"),
        "Power off?",
        "Nothing has been written to any disk yet.",
    )
    .buttons(button_bar(button("Power off").on_press("power off")).antagonist(button("Cancel").on_press("cancel")));
    let menu = if busy { menu.busy("Powering off…", 0.0) } else { menu };
    Simulator::with_size(
        Settings::default(),
        Size::new(800.0, 600.0),
        widget::container(menu.view(&look)).center(Length::Fill),
    )
}

/// The middle of what says `words`.
fn middle(ui: &mut Simulator<'_, &'static str>, words: &'static str) -> Point {
    ui.find(words).expect("the words are shown").bounds().center()
}

fn pressed_at(mut ui: Simulator<'_, &'static str>, at: Point) -> Vec<&'static str> {
    ui.point_at(at);
    let _ = ui.simulate(simulator::click());
    ui.into_messages().collect()
}

#[test]
fn a_busy_dialog_keeps_its_size_and_takes_no_press_where_its_buttons_were() {
    let mut asking = power_off(false);
    let mut busy = power_off(true);

    assert_eq!(middle(&mut asking, "Kōbō"), middle(&mut busy, "Kōbō"));
    assert!(busy.find("Cancel").is_err(), "its buttons are gone");
    let cancel = middle(&mut asking, "Cancel");
    let doing = middle(&mut busy, "Powering off…");
    assert!((cancel.y - doing.y).abs() <= 1.0, "{cancel:?} {doing:?}");
    assert_eq!(pressed_at(asking, cancel), ["cancel"]);
    assert!(pressed_at(busy, cancel).is_empty());
}
