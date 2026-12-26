use iced::Element;
use iced::Length;
use iced::Rectangle;
use iced::Size;
use iced::advanced::renderer::Headless;
use iced::widget;
use iced_runtime::UserInterface;
use iced_runtime::user_interface::Cache;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::Clear;
use super::scroll;
use super::thumb::Place;
use super::thumb::Rail;
use crate::Look;
use crate::Mode;
use crate::Scale;
use crate::layout::Gap;
use crate::tokens;
use crate::tokens::Space;

const GLOW: f32 = tokens::FOCUS_FAR as f32;

/// The box the content scrolls in, and the content's own box, in a column under a band 20 tall.
fn laid_out(scroll: super::Scroll<'_, ()>) -> (Rectangle, Rectangle, Rectangle) {
    let above = widget::container(widget::Space::new().width(Length::Fill).height(20.0)).id(widget::Id::new("above"));
    let view: Element<'_, ()> = widget::column![above, scroll.id(widget::Id::new("scroll"))].into();
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(400.0, 300.0), view);

    let above = ui.find(selector::id("above")).expect("above").bounds();
    let scrolled = ui.find(selector::id("scroll")).expect("scroll").bounds();
    let inside = ui.find(selector::id("inside")).expect("inside").bounds();
    (above, scrolled, inside)
}

fn inside<'a>() -> Element<'a, ()> {
    widget::container(widget::Space::new().width(Length::Fill).height(40.0))
        .id(widget::Id::new("inside"))
        .into()
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "Layout puts boxes on whole device pixels, so the sizes are exact: any difference is the bug."
)]
fn a_pages_scroll_lines_its_content_up_with_what_is_around_it() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let (above, _, inside) = laid_out(scroll(&look, inside()));

    assert_eq!((inside.x, inside.width), (above.x, above.width));
    assert_eq!(inside.y, above.y + above.height);
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "Layout puts boxes on whole device pixels, so the sizes are exact: any difference is the bug."
)]
fn a_pages_scroll_reaches_past_its_box_as_far_as_a_glow_does() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let (_, scrolled, inside) = laid_out(scroll(&look, inside()));

    assert_eq!(inside.x - scrolled.x, GLOW, "left");
    assert_eq!(inside.y - scrolled.y, GLOW, "top");
    assert_eq!(
        scrolled.y + scrolled.height - (inside.y + inside.height),
        GLOW,
        "bottom"
    );
    assert_eq!(scrolled.x + scrolled.width - (inside.x + inside.width), GLOW, "right");
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "Layout puts boxes on whole device pixels, so the sizes are exact: any difference is the bug."
)]
fn a_pages_scroll_reaches_a_glow_into_a_room_smaller_than_one() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let (_, scrolled, inside) = laid_out(scroll(&look, inside()).room_above(Space::S12).room_below(Space::S16));

    assert_eq!(inside.y - scrolled.y, GLOW, "top");
    assert_eq!(
        scrolled.y + scrolled.height - (inside.y + inside.height),
        GLOW,
        "bottom"
    );
    assert_eq!(inside.x - scrolled.x, GLOW, "left");
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "Layout puts boxes on whole device pixels, so the sizes are exact: any difference is the bug."
)]
fn a_pages_scroll_reaches_all_the_room_up_to_its_neighbour_when_that_is_more_than_a_glow() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let (_, scrolled, inside) = laid_out(scroll(&look, inside()).room_above(Space::S32));

    assert_eq!(inside.y - scrolled.y, f32::from(Space::S32.px()));
}

#[test]
fn a_pages_scroll_of_a_set_height_tells_its_parent_that_height_whatever_it_reaches() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let log = f32::from(crate::tokens::Size::Log.px());

    let scrolled: Element<'_, ()> = scroll(&look, inside())
        .height(crate::layout::Extent::Fixed(crate::tokens::Size::Log))
        .room_above(Space::S12)
        .into();

    assert_eq!(scrolled.as_widget().size().height, Length::Fixed(log));
}

/// Content scrolled `top` down, 300 of its 400 showing, in a box 260 tall.
fn place(top: f32) -> Place {
    Place {
        top,
        shown: 300.0,
        height: 400.0,
    }
}

const TRACK: Rectangle = Rectangle {
    x: 10.0,
    y: 50.0,
    width: 200.0,
    height: 260.0,
};

#[test]
#[expect(clippy::float_cmp, reason = "The thumb lands on whole pixels.")]
fn the_thumb_runs_along_the_box_from_its_top_to_its_foot() {
    let [first, last] = [0.0, 100.0].map(|top| place(top).thumb(TRACK, Rail::PAGE).expect("a thumb"));

    assert_eq!((first.y, first.height), (50.0, 195.0));
    assert_eq!(last.y + last.height, 310.0);
    assert_eq!(first.x + first.width, 210.0);
}

#[test]
fn content_that_fits_shows_no_thumb() {
    let fits = Place {
        height: 300.0,
        ..place(0.0)
    };

    assert_eq!(fits.thumb(TRACK, Rail::PAGE), None);
}

#[test]
#[expect(clippy::float_cmp, reason = "A whole share of whole numbers.")]
fn dragging_the_thumb_the_whole_way_scrolls_the_whole_content() {
    let at = place(0.0);

    assert_eq!(at.dragged(TRACK, Rail::PAGE, 0.0, 65.0), 100.0);
    assert_eq!(at.dragged(TRACK, Rail::PAGE, 0.0, 500.0), 100.0);
    assert_eq!(at.dragged(TRACK, Rail::PAGE, 50.0, -500.0), 0.0);
}

#[test]
fn its_fades_show_while_there_is_more_that_way() {
    let ends = [0.0, 50.0, 100.0].map(|top| (place(top).scrolled(), place(top).more()));

    assert_eq!(ends, [(false, true), (true, true), (true, false)]);
}

/// What a scroll tells an operation of the room its fades take.
struct ReadClear(Option<Clear>);

impl iced::advanced::widget::Operation for ReadClear {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&widget::Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(clear) = state.downcast_ref::<Clear>() {
            self.0 = Some(clear.clone());
        }
    }
}

#[test]
fn a_control_scrolled_into_view_stops_clear_of_the_fades() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let view: Element<'_, ()> = scroll(&look, inside()).room_above(Space::S32).foot_fade().into();
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        iced::Font::DEFAULT,
        iced::Pixels(14.0),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer");
    let mut ui = UserInterface::build(view, Size::new(400.0, 300.0), Cache::default(), &mut renderer);
    let mut read = ReadClear(None);

    ui.operate(&renderer, &mut read);

    let wanted = Clear {
        id: None,
        above: 48.0,
        below: 36.0,
    };
    assert_eq!(read.0, Some(wanted));
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "Layout puts boxes on whole device pixels, so the sizes are exact: any difference is the bug."
)]
fn a_scroll_with_no_room_below_it_ends_at_its_content() {
    let look = Look::new(Mode::Dark, Scale::X1);

    let (_, scrolled, inside) = laid_out(scroll(&look, inside()).room_below(Gap::NONE));

    assert_eq!(scrolled.y + scrolled.height, inside.y + inside.height);
}
