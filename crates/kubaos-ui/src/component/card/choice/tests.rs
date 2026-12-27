use iced::Element;
use iced::Pixels;
use iced::Point;
use iced::Size;
use iced::advanced::renderer;
use iced::advanced::renderer::Headless;
use iced::widget;
use iced_runtime::UserInterface;
use iced_runtime::user_interface;
use iced_test::simulator::Simulator;

use super::ChoiceSize;
use super::Picks;
use super::choice_card;
use crate::Look;
use crate::Mode;
use crate::Scale;
use crate::tokens::Opacity;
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

/// The pixels of `view`, laid out in `ROOM` on black and drawn by the software renderer, a row of
/// RGB at a time.
fn drawn(view: Element<'_, &'static str>) -> Vec<[u8; 3]> {
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        iced::Font::DEFAULT,
        Pixels(14.0),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer");
    let page: Element<'_, &'static str> = widget::container(view).width(ROOM.width).into();
    let mut ui = UserInterface::build(page, ROOM, user_interface::Cache::default(), &mut renderer);
    ui.draw(
        &mut renderer,
        &iced::Theme::Dark,
        &renderer::Style {
            text_color: iced::Color::WHITE,
        },
        iced::mouse::Cursor::Unavailable,
    );
    let size = Size::new(ROOM.width as u32, ROOM.height as u32);
    let rgba = renderer.screenshot(size, 1.0, iced::Color::BLACK);
    rgba.chunks_exact(4)
        .map(|pixel| [pixel[0], pixel[1], pixel[2]])
        .collect()
}

fn rgb(colour: iced::Color) -> [f32; 3] {
    [colour.r * 255.0, colour.g * 255.0, colour.b * 255.0]
}

#[test]
fn a_disabled_lg_cards_tile_symbol_is_grey() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let c = look.colors;
    let card = card(Picks::One).size(ChoiceSize::Lg).picked(true).disabled(true);
    let pixels = drawn(card.view(&look));
    let fill = rgb(c.surface_container_highest);
    let grey = Opacity::DisabledContent.value();
    let ink = rgb(c.on_surface).map(|channel| channel * grey);
    let expected: Vec<f32> = fill
        .iter()
        .zip(ink)
        .map(|(fill, ink)| fill * (1.0 - grey) + ink)
        .collect();

    // The tile stands at the card's padding, `space.s16` in, 48 square; its symbol's fullest
    // pixel is the one farthest from its fill.
    let inset = f32::from(Space::S16.px()) as usize;
    let side = 48;
    let away = |pixel: &[u8; 3]| -> f32 {
        pixel
            .iter()
            .zip(fill)
            .map(|(&got, fill)| (f32::from(got) - fill).abs())
            .sum()
    };
    let fullest = (inset..inset + side)
        .flat_map(|y| (inset..inset + side).map(move |x| (x, y)))
        .map(|(x, y)| pixels[y * ROOM.width as usize + x])
        .max_by(|a, b| away(a).total_cmp(&away(b)))
        .expect("a tile");

    for (got, want) in fullest.iter().zip(&expected) {
        assert!(
            (f32::from(*got) - want).abs() <= 3.0,
            "the symbol is {fullest:?}, grey is {expected:?}"
        );
    }
}
