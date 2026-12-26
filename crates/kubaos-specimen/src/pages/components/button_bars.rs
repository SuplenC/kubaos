//! The components page's "Button bars" section: the Button bar mockup page's samples, with its
//! words, in the rooms it draws them in (a dialog's and a panel's), so the mockup check finds a
//! twin for each; last, one of each set in as a dialog sets it, which the page draws inside its
//! dialogs.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/ButtonBars.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The component: `kubaos-ui`.

use iced::Element;
use iced::Length;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonColour;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::button;
use kubaos_ui::component::button_bar::ButtonBar;
use kubaos_ui::component::button_bar::button_bar;
use kubaos_ui::component::dialog::Tone;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::container_padding;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Button bars",
    lede: Some("The row that ends a surface: antagonists at the start, protagonists at the end, each led by one."),
    view,
};

/// The room a dialog gives its bar: its width less its padding on both sides.
fn dialog_room() -> f32 {
    f32::from(Size::Dialog.px() - 2 * Space::S32.px())
}

/// The room a panel's body gives it: the panel's width less the container's padding on both sides.
fn panel_room() -> f32 {
    let panel = f32::from(Size::Panel.px());
    panel - 2.0 * f32::from(container_padding(panel).px())
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let room = |width: f32, bar: ButtonBar<'a, Message>| -> Element<'a, Message> {
        widget::container(bar.view(look)).width(Length::Fixed(width)).into()
    };
    let dialog = dialog_room();
    let panel = panel_room();
    let wide = stack(look, Space::S24)
        .push(room(dialog, alone()))
        .push(room(dialog, one()))
        .push(room(dialog, two("Restart")))
        .push(room(dialog, saves()))
        .push(room(dialog, closes()))
        .push(room(dialog, full()))
        .push(room(dialog, danger()))
        .push(room(dialog, two("Restart and install the updates")))
        .push(room(dialog, two("Réštárt áñd íñštáll thé üpdátéš Réštárt áñd íñštáll")))
        .push(room(dialog, one().inset()))
        .push(room(dialog, two("Restart").hug()));
    let narrow = stack(look, Space::S24)
        .push(room(panel, small()))
        .push(room(panel, danger()))
        .push(room(panel, two("Restart and install the updates")));
    row(look, Space::S48).push(wide).push(narrow).into()
}

/// One protagonist: nothing to back out of, a lone OK.
fn alone<'a>() -> ButtonBar<'a, Message> {
    button_bar(button("Done").on_press(Message::Sample))
}

/// One of each.
fn one<'a>() -> ButtonBar<'a, Message> {
    button_bar(button("Authenticate").on_press(Message::Sample)).antagonist(button("Cancel").on_press(Message::Sample))
}

/// Cancel and two protagonists, the lead saying `lead`.
fn two(lead: &str) -> ButtonBar<'_, Message> {
    button_bar(button(lead).icon(Icon::RestartAlt).on_press(Message::Sample))
        .protagonist(
            button("Shut down")
                .icon(Icon::PowerSettingsNew)
                .on_press(Message::Sample),
        )
        .antagonist(button("Cancel").on_press(Message::Sample))
}

/// Three protagonists.
fn saves<'a>() -> ButtonBar<'a, Message> {
    button_bar(button("Save").on_press(Message::Sample))
        .protagonist(button("Save as").on_press(Message::Sample))
        .protagonist(button("Copy and close").on_press(Message::Sample))
}

/// Three antagonists, one destroying.
fn closes<'a>() -> ButtonBar<'a, Message> {
    button_bar(button("Save").on_press(Message::Sample))
        .antagonist(button("Close").on_press(Message::Sample))
        .antagonist(button("Close and forget").on_press(Message::Sample))
        .antagonist(button("Delete").colour(ButtonColour::Error).on_press(Message::Sample))
}

/// Both groups full: too many for one line, so they stack.
fn full<'a>() -> ButtonBar<'a, Message> {
    closes()
        .protagonist(button("Save as").on_press(Message::Sample))
        .protagonist(button("Copy and close").on_press(Message::Sample))
}

/// A Danger lead naming what it destroys.
fn danger<'a>() -> ButtonBar<'a, Message> {
    button_bar(
        button("Erase and install")
            .icon(Icon::Warning)
            .on_press(Message::Sample),
    )
    .antagonist(button("Cancel").on_press(Message::Sample))
    .tone(Tone::Danger)
}

/// Small, as a form in a panel's well ends.
fn small<'a>() -> ButtonBar<'a, Message> {
    button_bar(button("Connect").on_press(Message::Sample))
        .antagonist(button("Cancel").on_press(Message::Sample))
        .size(ButtonSize::Sm)
}
