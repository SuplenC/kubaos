use iced::Element;
use iced::Rectangle;
use iced::Size;
use iced::widget;
use iced_test::selector;
use iced_test::simulator::Simulator;

use super::StepState;
use super::in_column;
use super::step;
use crate::icon::Icon;
use crate::look::Look;
use crate::scale::Scale;
use crate::tokens::Mode;
use crate::tokens::Size as SizeToken;
use crate::tokens::Type;

fn settings() -> iced::Settings {
    iced::Settings {
        fonts: crate::text::FONTS.iter().map(|f| (*f).into()).collect(),
        default_font: crate::text::default_font(),
        ..iced::Settings::default()
    }
}

/// The bounds of `element`, laid out in a column 320 wide.
fn bounds(element: Element<'_, ()>) -> Rectangle {
    let probe = widget::container(element).width(320.0).id("probe");
    let mut ui = Simulator::with_size(settings(), Size::new(800.0, 800.0), probe);
    ui.find(selector::id("probe")).expect("probe").bounds()
}

#[test]
fn a_step_is_a_list_rows_height_whatever_its_state() {
    let reboot = StepState::Action {
        label: "Reboot",
        glyph: Icon::RestartAlt,
    };
    for scale in Scale::SUPPORTED {
        let look = Look::new(Mode::Dark, scale);
        for state in [StepState::Todo, StepState::Current, StepState::Done, reboot] {
            let one = bounds(step("Git").icon(Icon::Code).state(state).view(&look));
            let two = bounds(
                step("Git")
                    .subtitle("Not set up yet.")
                    .icon(Icon::Code)
                    .state(state)
                    .view(&look),
            );

            assert!(
                (one.height - f32::from(SizeToken::Row.px())).abs() < 1e-4,
                "{scale:?} {state:?}: {one:?}"
            );
            assert!(
                (two.height - f32::from(SizeToken::RowTwoLine.px())).abs() < 1e-4,
                "{scale:?} {state:?}: {two:?}"
            );
        }
    }
}

#[test]
fn a_long_subtitle_wraps_and_the_step_grows_a_line_at_a_time() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let short = bounds(step::<()>("TUXEDO drivers").subtitle("Not installed.").view(&look));

    let long = bounds(
        step::<()>("TUXEDO drivers")
            .subtitle(
                "Keyboard backlight, fans and power limits need TUXEDO's drivers, built on this machine and signed \
                 with a key made here.",
            )
            .view(&look),
    );

    let line = f32::from(Type::Small.line());
    let grown = long.height - short.height;
    assert!(
        grown >= line - 1e-4 && (grown / line).fract().abs() < 1e-4,
        "{short:?} {long:?}"
    );
}

/// The bounds of the words `a` and of the words `b` in `element`, laid out in a column `width`
/// wide.
fn words(element: Element<'_, ()>, width: f32, a: &'static str, b: &'static str) -> (Rectangle, Rectangle) {
    let mut ui = Simulator::with_size(
        settings(),
        Size::new(800.0, 800.0),
        widget::container(element).width(width),
    );
    (ui.find(a).expect(a).bounds(), ui.find(b).expect(b).bounds())
}

#[test]
fn a_chip_goes_under_the_words_where_the_row_cannot_hold_both() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let view = || {
        step::<()>("Fingerprint")
            .subtitle("Unlock with a finger.")
            .icon(Icon::Code)
            .view(&look)
    };

    let (title, chip) = words(view(), 320.0, "Fingerprint", "To do");
    assert!(chip.x > title.x + title.width, "beside: {title:?} {chip:?}");

    let (title, chip) = words(view(), 140.0, "Fingerprint", "To do");
    assert!(chip.y > title.y + title.height, "under: {title:?} {chip:?}");
}

#[test]
fn steps_in_a_column_keep_their_chips_in_one_place() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let steps = |long| {
        in_column(widget::column![
            step::<()>("Git").subtitle("Sign your commits.").view(&look),
            step::<()>(long).subtitle("Unlock.").state(StepState::Done).view(&look),
        ])
    };

    let (git, chip) = words(steps("Key"), 180.0, "Git", "To do");
    assert!(chip.x > git.x + git.width, "every step has the room: {git:?} {chip:?}");

    let (git, chip) = words(steps("Fingerprints"), 180.0, "Git", "To do");
    assert!(chip.y > git.y + git.height, "the other step has not: {git:?} {chip:?}");
}

#[test]
fn a_running_bead_hums_down_to_its_opacity_and_back() {
    use std::time::Duration as Elapsed;

    use super::bead::hummed;
    use crate::motion::Motion;
    use crate::tokens::Duration;
    use crate::tokens::Opacity;

    let motion = Motion::default();
    let half = Elapsed::from_millis(u64::from(Duration::Hum.ms()));
    assert!((hummed(motion, Elapsed::ZERO) - 1.0).abs() < 1e-6);
    assert!((hummed(motion, half) - Opacity::Hum.value()).abs() < 1e-6);
    assert!((hummed(motion, half * 2) - 1.0).abs() < 1e-6);
}

/// The widgets `element` is made of, by their kinds, depth first.
fn shape(element: &Element<'_, ()>) -> Vec<(usize, iced::advanced::widget::tree::Tag)> {
    fn walk(
        tree: &iced::advanced::widget::Tree,
        depth: usize,
        out: &mut Vec<(usize, iced::advanced::widget::tree::Tag)>,
    ) {
        out.push((depth, tree.tag));
        for child in &tree.children {
            walk(child, depth + 1, out);
        }
    }
    let mut out = Vec::new();
    walk(&iced::advanced::widget::Tree::new(element), 0, &mut out);
    out
}

#[test]
fn a_rail_step_is_the_same_widgets_humming_or_not_and_pressable_or_not() {
    let look = Look::new(Mode::Dark, Scale::X1);
    let rail = |state: StepState, running: bool, pressable: bool| -> Element<'_, ()> {
        step("Install")
            .icon(Icon::Download)
            .state(state)
            .running(running)
            .mark()
            .rail()
            .on_press_maybe(pressable.then_some(()))
            .view(&look)
    };

    let todo = shape(&rail(StepState::Todo, false, false));
    assert_eq!(
        todo,
        shape(&rail(StepState::Current, true, false)),
        "the install starting to hum"
    );
    assert_eq!(
        todo,
        shape(&rail(StepState::Todo, false, true)),
        "a step left behind, now pressable"
    );
}
