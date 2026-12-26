use std::time::Duration;

use iced::Element;
use iced::Length;
use iced::Rectangle;
use iced::Size;
use iced::advanced::image;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::Scrim;
use super::backdrop;
use super::card;
use super::covering;
use crate::component::dialog::Shown;
use crate::layout::Gap;
use crate::layout::gives_way;
use crate::layout::stack;
use crate::look::Look;
use crate::motion::Motion;
use crate::scale::Scale;
use crate::tokens::Mode;
use crate::tokens::Space;

fn look() -> Look {
    Look::new(Mode::Dark, Scale::X1)
}

fn block(id: &'static str, width: f32, height: f32) -> Element<'static, ()> {
    widget::container(widget::Space::new())
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .id(id)
        .into()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// A sign over words, on a screen `height` tall, and whether each is there.
fn signed(height: f32) -> (Option<Rectangle>, Rectangle) {
    let look = &look();
    let column = stack(look, Gap::NONE)
        .push(gives_way(look, block("sign", 200.0, 100.0), Space::S20))
        .push(block("words", 200.0, 200.0));
    let view = backdrop(look, Scrim::Band, column);
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(800.0, height), view);
    let sign = ui.find(selector::id("sign")).ok().map(|found| found.bounds());
    let words = ui.find(selector::id("words")).expect("the words").bounds();
    (sign, words)
}

#[test]
fn the_thing_is_centred_with_the_odd_pixel_after_it() {
    for scrim in [Scrim::Band, Scrim::Dim] {
        let view = backdrop(&look(), scrim, block("thing", 101.0, 51.0));
        let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(400.0, 300.0), view);

        let thing = ui.find(selector::id("thing")).expect("the thing").bounds();

        assert!(close(thing.x, 149.0) && close(thing.y, 124.0), "{scrim:?}: {thing:?}");
    }
}

#[test]
fn a_part_gives_way_where_the_room_is_short_and_the_words_stay_centred() {
    let (sign, words) = signed(400.0);
    let sign = sign.expect("the sign, on a screen that holds it");
    assert!(close(sign.y, 40.0) && close(words.y, 160.0), "{sign:?} {words:?}");

    // The column is 320 tall and wants 32 above and below it.
    assert!(signed(384.0).0.is_some());
    let (sign, words) = signed(383.0);
    assert!(sign.is_none(), "{sign:?}");
    assert!(close(words.y, 91.0), "{words:?}");
}

#[test]
fn the_questions_card_keeps_its_margins_and_its_widest() {
    let narrow = card(Size::new(1000.0, 700.0), Scale::X1);
    assert_eq!(
        narrow,
        Rectangle {
            x: 16.0,
            y: 16.0,
            width: 968.0,
            height: 672.0
        }
    );
    let wide = card(Size::new(1921.0, 1080.0), Scale::X1);
    assert_eq!(
        wide,
        Rectangle {
            x: 242.0,
            y: 32.0,
            width: 1436.0,
            height: 1036.0
        }
    );
}

#[test]
fn a_picture_covers_the_screen_and_grows_round_its_bottom_edge() {
    let screen = Rectangle {
        x: 10.0,
        y: 20.0,
        width: 400.0,
        height: 400.0,
    };
    let picture = Size::new(200, 100);

    let rest = covering(picture, screen, 1.0);
    let pushed = covering(picture, screen, 1.5);

    assert_eq!(
        rest,
        Rectangle {
            x: -190.0,
            y: 20.0,
            width: 800.0,
            height: 400.0
        }
    );
    assert!(close(pushed.center_x(), 210.0) && close(pushed.y + pushed.height, 420.0));
    assert!(close(pushed.width, 1200.0));
}

#[test]
fn words_rise_into_place_and_on_as_they_lift_over_scene() {
    let look = &look();
    let scene = look.motion.duration(crate::tokens::Duration::Scene);

    assert!(close(
        Scrim::Band.rise(look, Shown::Opening(Duration::ZERO)),
        f32::from(Space::S24.px())
    ));
    assert!(close(Scrim::Band.rise(look, Shown::Open), 0.0));
    assert!(close(
        Scrim::Band.rise(look, Shown::Closing(scene)),
        -f32::from(Space::S24.px())
    ));
    assert!(close(Scrim::Band.opacity(look, Shown::Closing(scene)), 0.0));
    assert!(Scrim::Band.moving(look, Shown::Opening(scene / 2)));
    assert!(Scrim::Band.gone(look, Shown::Closing(scene)));
    assert!(!Scrim::Band.gone(look, Shown::Closing(scene / 2)));
}

#[test]
fn with_reduced_motion_it_fades_without_a_rise() {
    let look = look();
    let look = &look.with_motion(Motion::default().reduced());

    for shown in [
        Shown::Opening(Duration::ZERO),
        Shown::Closing(Duration::from_millis(50)),
    ] {
        assert!(close(Scrim::Band.rise(look, shown), 0.0), "{shown:?}");
    }
    assert!(Scrim::Band.gone(
        look,
        Shown::Closing(look.motion.duration(crate::tokens::Duration::Short))
    ));
}

#[test]
fn a_press_is_the_backdrops_until_it_lifts() {
    for (shown, through) in [(Shown::Open, 0), (Shown::Closing(Duration::ZERO), 1)] {
        let under = widget::button(widget::Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .on_press(());
        let over = backdrop(&look(), Scrim::Dim, block("thing", 10.0, 10.0)).shown(shown);
        let view: Element<'_, ()> = widget::stack![under, over].into();
        let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(400.0, 300.0), view);

        ui.point_at(iced::Point::new(20.0, 20.0));
        ui.simulate(iced_test::simulator::click());

        assert_eq!(ui.into_messages().count(), through, "{shown:?}");
    }
}

#[test]
fn a_picture_only_arrives_once_there_is_one() {
    let view = backdrop(&look(), Scrim::Band, block("thing", 10.0, 10.0));
    assert!(view.picture.is_none());

    let handle = image::Handle::from_rgba(1, 1, vec![0; 4]);
    let arriving = view.picture(Some(handle), Duration::ZERO);
    assert!(arriving.picture.is_some_and(|(_, shown)| close(shown, 0.0)));
}
