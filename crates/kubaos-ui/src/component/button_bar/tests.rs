use iced::Element;
use iced::Length;
use iced::Pixels;
use iced::Renderer;
use iced::Size;
use iced::advanced::renderer::Headless;
use iced::widget;
use iced_runtime::UserInterface;
use iced_runtime::user_interface;
use kubaos_geometry::Axis;
use kubaos_geometry::Node;
use kubaos_geometry::Role;

use super::ButtonBar;
use super::button_bar;
use crate::component::button::ButtonColour;
use crate::component::button::ButtonSize;
use crate::component::button::Kind;
use crate::component::button::button;
use crate::component::dialog::Tone;
use crate::look::Look;
use crate::probe::Collect;
use crate::scale::Scale;
use crate::tokens;
use crate::tokens::Mode;

fn look() -> Look {
    Look::new(Mode::Dark, Scale::X1)
}

/// The bar `bar` draws in a room `width` wide, as the geometry check reads it: the `ButtonBar`.
fn laid(bar: ButtonBar<'_, ()>, width: f32) -> Node {
    crate::text::load_fonts();
    let mut renderer = iced::futures::executor::block_on(<Renderer as Headless>::new(
        crate::text::default_font(),
        Pixels(f32::from(tokens::Type::Body.size())),
        Some("tiny-skia"),
    ))
    .expect("the tiny-skia renderer");
    let room: Element<'_, ()> = widget::container(bar.view(&look()))
        .width(Length::Fixed(width))
        .padding(64)
        .into();
    let mut ui = UserInterface::build(
        room,
        Size::new(width + 128.0, 800.0),
        user_interface::Cache::default(),
        &mut renderer,
    );
    let mut collect = Collect::new();
    ui.operate(&renderer, &mut collect);
    let tree = collect.into_tree().expect("the view reports boxes");
    find(&tree).expect("a ButtonBar").clone()
}

fn find(node: &Node) -> Option<&Node> {
    if matches!(&node.role, Role::Component { name, .. } if name == "ButtonBar") {
        return Some(node);
    }
    node.children.iter().find_map(find)
}

/// The bar's line: the layout holding its buttons.
fn line(bar: &Node) -> &Node {
    &bar.children[0]
}

/// The kind and size words of each button on the line, in the order the check reads them.
fn buttons(bar: &Node) -> Vec<String> {
    line(bar)
        .children
        .iter()
        .filter_map(|child| match &child.role {
            Role::Component { name, variant, .. } if name == "Button" => Some(variant.clone()),
            _ => None,
        })
        .collect()
}

fn variant(bar: &Node) -> &str {
    match &bar.role {
        Role::Component { variant, .. } => variant,
        _ => "",
    }
}

fn restart_or_shut_down() -> ButtonBar<'static, ()> {
    button_bar(button("Restart").on_press(()))
        .protagonist(button("Shut down").on_press(()))
        .antagonist(button("Cancel").on_press(()))
}

/// The page's "Both groups full": three of each.
fn full() -> ButtonBar<'static, ()> {
    button_bar(button("Save").on_press(()))
        .protagonist(button("Save as").on_press(()))
        .protagonist(button("Copy and close").on_press(()))
        .antagonist(button("Close").on_press(()))
        .antagonist(button("Close and forget").on_press(()))
        .antagonist(button("Delete").colour(ButtonColour::Error).on_press(()))
}

#[test]
fn the_lead_antagonist_starts_the_bar_and_the_lead_protagonist_ends_it() {
    let bar = laid(restart_or_shut_down(), 436.0);

    assert_eq!(buttons(&bar), ["Text Md", "Tonal Md", "Filled Md"]);
    let kids = &line(&bar).children;
    assert!(
        matches!(kids[1].role, Role::Spacer { fill: true }),
        "{:?}",
        kids[1].role
    );
    let end = kids[3].bounds.x + kids[3].bounds.width;
    assert!((end - (bar.bounds.x + bar.bounds.width)).abs() < 1e-3, "{bar:?}");
}

#[test]
fn a_danger_bar_leads_with_a_danger_button() {
    let bar = laid(
        button_bar(button("Erase and install").on_press(()))
            .antagonist(button("Cancel").on_press(()))
            .tone(Tone::Danger),
        436.0,
    );

    assert_eq!(buttons(&bar), ["Text Md", "Danger Md"]);
}

#[test]
fn a_protagonist_takes_the_kind_its_surface_names() {
    let bar = laid(
        button_bar(button("Pick another disk").on_press(())).lead_as(Kind::Tonal),
        436.0,
    );

    assert_eq!(buttons(&bar), ["Tonal Md"]);
}

#[test]
fn a_text_button_at_the_start_hangs_its_padding_outside_the_bar() {
    for (size, hang) in [(ButtonSize::Md, 12.0), (ButtonSize::Sm, 12.0)] {
        let bar = laid(restart_or_shut_down().size(size), 436.0);

        let cancel = &line(&bar).children[0];
        assert!((bar.bounds.x - cancel.bounds.x - hang).abs() < 1e-3, "{size:?} {bar:?}");
    }
}

#[test]
fn a_bar_that_doesnt_hang_keeps_its_start_on_the_edge() {
    let bar = laid(restart_or_shut_down().no_hang(), 436.0);

    assert!((line(&bar).children[0].bounds.x - bar.bounds.x).abs() < 1e-3, "{bar:?}");
}

#[test]
fn an_inset_bar_reaches_its_button_padding_past_its_box() {
    let hung = laid(restart_or_shut_down(), 436.0);
    let inset = laid(restart_or_shut_down().inset(), 436.0);

    let line = line(&inset);
    assert!((inset.bounds.x - line.bounds.x - 16.0).abs() < 1e-3, "{inset:?}");
    assert!(
        (line.bounds.width - inset.bounds.width - 32.0).abs() < 1e-3,
        "{inset:?}"
    );
    assert!((line.children[0].bounds.x - line.bounds.x).abs() < 1e-3, "{inset:?}");
    let cancel = |bar: &Node| self::line(bar).children[0].bounds.width;
    assert!((cancel(&inset) - cancel(&hung) - 8.0).abs() < 1e-3, "{inset:?}");
}

#[test]
fn buttons_that_dont_fit_stack_the_lead_protagonist_on_top() {
    let bar = laid(full(), 436.0);

    assert_eq!(variant(&bar), "stacked");
    assert!(matches!(line(&bar).role, Role::Layout { axis: Axis::Y, .. }));
    assert_eq!(
        buttons(&bar),
        ["Filled Md", "Tonal Md", "Tonal Md", "Text Md", "Text Md", "Text Md"]
    );
    for button in &line(&bar).children {
        assert!((button.bounds.width - bar.bounds.width).abs() < 1e-3, "{bar:?}");
    }
}

#[test]
fn a_stacked_bar_goes_back_to_one_line_once_its_buttons_fit() {
    let bar = laid(full(), 800.0);

    assert_eq!(variant(&bar), "");
    assert!(matches!(line(&bar).role, Role::Layout { axis: Axis::X, .. }));
}

#[test]
fn a_hugging_bar_is_as_wide_as_its_buttons_with_the_groups_two_gaps_apart() {
    let bar = laid(restart_or_shut_down().hug(), 800.0);

    let kids = &line(&bar).children;
    let cancel = &kids[0].bounds;
    let shut_down = &kids[2].bounds;
    assert!((shut_down.x - (cancel.x + cancel.width) - 16.0).abs() < 1e-3, "{bar:?}");
    let end = kids[3].bounds.x + kids[3].bounds.width;
    assert!((end - (bar.bounds.x + bar.bounds.width)).abs() < 1e-3, "{bar:?}");
    assert!(bar.bounds.width < 800.0, "{bar:?}");
}

#[test]
fn a_hugging_bar_never_stacks() {
    let bar = laid(full().hug(), 436.0);

    assert_eq!(variant(&bar), "");
    assert!(matches!(line(&bar).role, Role::Layout { axis: Axis::X, .. }));
}
