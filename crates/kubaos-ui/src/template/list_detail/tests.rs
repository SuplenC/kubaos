use iced::Element;
use iced::Length;
use iced::Rectangle;
use iced::Size;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::ListDetail;
use super::list_detail;
use super::side_width;
use crate::component::list::scrolling_list;
use crate::layout::header;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Mode;
use crate::tokens::Space;

const WIDTH: f32 = 1200.0;
const ROW: f32 = 44.0;
const FOOTER: f32 = 40.0;

fn look() -> Look {
    Look::new(Mode::Dark, Scale::X1)
}

fn settings() -> iced::Settings {
    iced::Settings {
        fonts: crate::text::FONTS.iter().map(|f| (*f).into()).collect(),
        default_font: crate::text::default_font(),
        ..iced::Settings::default()
    }
}

fn block(id: impl Into<widget::Id>, height: Length) -> Element<'static, ()> {
    widget::container(widget::Space::new())
        .width(Length::Fill)
        .height(height)
        .id(id)
        .into()
}

/// Six rows, a footer and one key beside a detail that fills its room.
fn six_rows(look: &Look) -> ListDetail<'static, ()> {
    let rows = ["row 1", "row 2", "row 3", "row 4", "row 5", "row 6"];
    let rows = rows.map(|row| block(row, Length::Fixed(ROW)));
    list_detail(
        look,
        WIDTH,
        header(look, "", "Setup"),
        scrolling_list(rows, false),
        block("detail", Length::Fill),
    )
    .footer(block("footer", Length::Fixed(FOOTER)))
    .keys([("Enter", "Open")])
}

fn shown(template: ListDetail<'static, ()>, height: f32) -> Simulator<'static, ()> {
    Simulator::with_size(settings(), Size::new(WIDTH, height), template)
}

fn bounds(ui: &mut Simulator<'static, ()>, id: &'static str) -> Rectangle {
    ui.find(selector::id(id)).expect(id).bounds()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The tallest window, by whole pixels, whose keys have gone.
fn without_keys() -> f32 {
    let keys = |height| shown(six_rows(&look()), height).find("Open").is_ok();
    let (mut without, mut with) = (300.0_f32, 812.0_f32);
    assert!(!keys(without) && keys(with), "the keys go between the two");
    while with - without > 1.0 {
        let middle = f32::midpoint(without, with);
        if keys(middle) {
            with = middle;
        } else {
            without = middle;
        }
    }
    without
}

#[test]
fn the_side_is_a_third_of_the_window_up_to_a_column() {
    let look = look();

    assert!(near(side_width(&look, 900.0), 300.0));
    assert!(near(side_width(&look, 3000.0), side_width(&look, 6000.0)));
}

#[test]
fn the_detail_takes_the_room_beside_the_side() {
    let detail = bounds(&mut shown(six_rows(&look()), 800.0), "detail");

    assert!(near(detail.x, side_width(&look(), WIDTH)), "{detail:?}");
    assert!(near(detail.x + detail.width, WIDTH), "{detail:?}");
    assert!(near(detail.height, 800.0), "{detail:?}");
}

#[test]
fn the_list_takes_the_room_left_so_what_is_under_it_stays_at_the_foot() {
    let footer = |height| bounds(&mut shown(six_rows(&look()), height), "footer").y;

    assert!(near(footer(900.0) - footer(800.0), 100.0));
}

#[test]
fn the_keys_go_before_the_list_is_shorter_than_three_rows() {
    let height = without_keys();
    let mut ui = shown(six_rows(&look()), height);

    let third = bounds(&mut ui, "row 3");
    let footer = bounds(&mut ui, "footer");

    assert!(third.y + third.height < footer.y, "{third:?} {footer:?}");
    let foot = f32::from(Space::S24.px());
    assert!(near(footer.y + footer.height + foot, height), "{footer:?}");
}

#[test]
fn with_no_keys_left_to_go_the_list_keeps_its_three_rows_and_the_side_scrolls() {
    let least = |height| {
        let mut ui = shown(six_rows(&look()), height);
        bounds(&mut ui, "footer").y - bounds(&mut ui, "row 1").y
    };
    let height = without_keys();

    let (short, shorter) = (least(height - 60.0), least(height - 80.0));

    assert!(near(short, shorter), "{short} {shorter}");
    assert!(short > ROW * 3.0, "{short}");
}

#[test]
fn what_loads_stands_in_the_lists_place() {
    let loading = six_rows(&look()).loading(block("loading", Length::Fill));
    let mut ui = shown(loading, 800.0);

    let loading = bounds(&mut ui, "loading");

    assert!(ui.find(selector::id("row 1")).is_err());
    assert!(loading.y + loading.height <= bounds(&mut ui, "footer").y);
}

#[test]
fn the_detail_rises_into_place_and_only_fades_with_reduced_motion() {
    let look = look();
    let reduced = look.with_motion(look.motion.reduced());
    let at = |look: &Look, arrived| bounds(&mut shown(six_rows(look).arrived(arrived), 800.0), "detail");

    let below = at(&look, 0.0);
    assert!(near(below.y, f32::from(Space::S16.px())), "{below:?}");
    assert!(near(at(&look, 1.0).y, 0.0));
    assert!(near(at(&reduced, 0.0).y, 0.0));
    assert!(near(below.height, 800.0), "it keeps its height: {below:?}");
}
