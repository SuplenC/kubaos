use std::borrow::Cow;

use iced::advanced::graphics::text::font_system;

use super::fonts;

#[test]
fn the_fonts_the_specimen_gives_its_window_are_the_ones_the_library_loaded() {
    kubaos_ui::text::load_fonts();
    #[expect(
        clippy::disallowed_methods,
        reason = "the test loads the fonts as a window's settings do, behind the library's back"
    )]
    let mut system = font_system().write().expect("font system lock poisoned");
    let before = system.version();

    for font in fonts().take(kubaos_ui::text::FONTS.len()) {
        system.load_font(Cow::Borrowed(font));
    }

    assert_eq!(system.version(), before);
}
