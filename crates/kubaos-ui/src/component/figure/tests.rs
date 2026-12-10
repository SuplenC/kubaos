use iced::Element;
use iced::Size;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::figure;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Mode;
use crate::tokens::Type;

fn width(words: &str) -> f32 {
    let look = Look::new(Mode::Dark, Scale::X1);
    let shown: Element<'_, ()> = figure(&look, words, Type::Headline, look.colors.on_surface);
    let probe = widget::container(shown).id("probe");
    let settings = iced::Settings {
        fonts: crate::text::FONTS.iter().map(|f| (*f).into()).collect(),
        default_font: crate::text::default_font(),
        ..iced::Settings::default()
    };
    let mut ui = Simulator::with_size(settings, Size::new(400.0, 400.0), probe);
    ui.find(selector::id("probe")).expect("probe").bounds().width
}

#[test]
fn a_figure_holds_its_width_as_its_digits_change_and_grows_with_its_shape() {
    assert!((width("1:11") - width("0:00")).abs() < 1e-4);
    assert!((width("4:59") - width("0:00")).abs() < 1e-4);
    assert!(width("1:00:00") > width("59:59"));
}
