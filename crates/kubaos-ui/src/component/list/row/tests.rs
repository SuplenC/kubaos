use iced::Element;
use iced::Pixels;
use iced::Size;
use iced::advanced::renderer;
use iced::advanced::renderer::Headless;
use iced_runtime::UserInterface;
use iced_runtime::user_interface;

use super::ListRow;
use super::list_row;
use crate::component::button::Preview;
use crate::icon::Icon;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Mode;

fn variant(row: &super::ListRow<'_, ()>) -> String {
    row.variant().join(" ")
}

#[test]
fn a_rows_variant_says_its_lines_and_its_lead() {
    assert_eq!(variant(&list_row("Polish")).trim(), "one-line");
    assert_eq!(
        variant(&list_row("Kissa").subtitle("Open").icon(Icon::Wifi)).trim(),
        "two-line icon"
    );
}

#[test]
fn a_tall_rows_variant_says_its_title_stands_alone() {
    let row = list_row("Files").tile(Icon::Folder).tall().tight();

    assert_eq!(variant(&row), "two-line tile title-alone");
}

#[test]
fn a_row_with_a_tip_says_so_in_its_variant() {
    let row = list_row("Start on login")
        .subtitle("Files")
        .tile(Icon::RocketLaunch)
        .tip("Press [Ctrl] [K] on an app.");

    assert_eq!(variant(&row), "two-line tile tip");
}

/// The colours of a row 400 wide on black at each of `points`, drawn by the software renderer.
fn colours<const N: usize>(row: ListRow<'_, ()>, points: [(usize, usize); N]) -> [[u8; 3]; N] {
    let look = Look::new(Mode::Dark, Scale::X1);
    let view: Element<'_, ()> = row.view(&look);
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        iced::Font::DEFAULT,
        Pixels(14.0),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer");
    let mut ui = UserInterface::build(
        view,
        Size::new(400.0, 60.0),
        user_interface::Cache::default(),
        &mut renderer,
    );
    ui.draw(
        &mut renderer,
        &iced::Theme::Dark,
        &renderer::Style {
            text_color: iced::Color::WHITE,
        },
        iced::mouse::Cursor::Unavailable,
    );
    let rgba = renderer.screenshot(Size::new(400, 60), 1.0, iced::Color::BLACK);
    points.map(|(x, y)| {
        let at = (y * 400 + x) * 4;
        [rgba[at], rgba[at + 1], rgba[at + 2]]
    })
}

#[test]
fn the_state_layer_lies_under_a_rows_content_at_rest_and_lit() {
    // Inside the tile's corner, clear of its symbol, and on the row past its words.
    let points = [(22, 28), (300, 28)];
    let row = |selected: bool| list_row("Files").subtitle("Open").tile(Icon::Folder).selected(selected);

    for selected in [false, true] {
        let [tile, bare] = colours(row(selected).on_press(()), points);
        let [hovered_tile, hovered_bare] = colours(row(selected).on_press(()).preview(Preview::Hovered), points);

        assert_ne!(tile, bare, "the first point is on the tile, selected: {selected}");
        assert_eq!(hovered_tile, tile, "selected: {selected}");
        assert_ne!(hovered_bare, bare, "selected: {selected}");
    }
}
