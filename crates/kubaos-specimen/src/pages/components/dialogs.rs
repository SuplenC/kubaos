//! The components page's "Dialogs" section: the Dialog and Scrim mockup page's samples, with its
//! words, each over its scrim in a room as the page draws it, so the mockup check finds a twin for
//! each.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Dialogs.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use std::sync::LazyLock;
use std::time::Duration;

use iced::Element;
use iced::Length;
use iced::widget;
use iced::widget::svg;
use kubaos_ui::Look;
use kubaos_ui::component::button::Button;
use kubaos_ui::component::button::button;
use kubaos_ui::component::button_bar::ButtonBar;
use kubaos_ui::component::button_bar::button_bar;
use kubaos_ui::component::dialog::Caller;
use kubaos_ui::component::dialog::Dialog;
use kubaos_ui::component::dialog::Kind;
use kubaos_ui::component::dialog::Timeout;
use kubaos_ui::component::dialog::Tone;
use kubaos_ui::component::dialog::caller;
use kubaos_ui::component::dialog::dialog;
use kubaos_ui::component::dialog::nobody;
use kubaos_ui::component::dialog::prompt;
use kubaos_ui::component::dialog::scrim;
use kubaos_ui::component::field::Caret;
use kubaos_ui::component::field::State;
use kubaos_ui::component::field::field;
use kubaos_ui::component::field::labelled;
use kubaos_ui::component::field::note;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::APP_ICON;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Dialogs",
    lede: Some(
        "A question over a dimmed screen, raised to step 3, with the keyboard kept inside until it is answered.",
    ),
    view,
};

const BODY: &str = "Everything open closes. I'll be back in a few seconds.";
const BODY_LONG: &str = "Everything open closes, and anything you haven't saved is lost. The updates install while the \
                         screen is dark, and I'll be back in about a minute.";
/// How far into its turn a still spinner is, as the page's Progress section draws them.
const SPUN: f32 = 0.7;
const TITLE_LONG: &str = "Restart now to finish installing the updates you downloaded?";

/// The icons the page's callers show, the files the mockup page shows them from: KubaOS's mark,
/// Kōbō's too, and Steam's. Made once, as a handle made from bytes is drawn anew each time.
static MARK: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(include_bytes!("../../../../kubaos-kobo/assets/logo/kubaos-mark.svg").as_slice())
});
static STEAM: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(include_bytes!("../../../../../design/mockups/src/assets/apps/steam.svg").as_slice())
});

/// KubaOS, or Kōbō, under KubaOS's mark.
fn marked(name: &str) -> Caller {
    caller(name).drawing(Some(MARK.clone()))
}

/// Rights asked for by no app polkit names: KubaOS, under the shield.
pub(super) fn polkit() -> Caller {
    caller("KubaOS").glyph(Icon::AdminPanelSettings)
}

/// The Files samples' middles scrolled part of the way, by id, and how far, 0 to 1: the page shows
/// the long dialog at its start, half way down and at its end. The page is scrolled to these as it
/// is laid out ([`crate::shot`]).
pub const SCROLLED: [(&str, f32); 2] = [("dialogs-long-half", 0.5), ("dialogs-long-end", 1.0)];

fn files() -> Caller {
    caller("Files").glyph(Icon::Folder)
}

fn sample(label: &str) -> Button<'_, Message> {
    button(label).on_press(Message::Sample)
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let photos: Vec<String> = (1..=40).map(|n| format!("holiday-{n:02}.jpg")).collect();
    let column = stack(look, Space::S24)
        .push(still(look, question("Restart now?", BODY, "Restart")))
        .push(still(
            look,
            question("Restart now?", "Everything open closes.", "Restart"),
        ))
        .push(capped(look, long(photos.clone())))
        .push(capped(look, long(photos.clone()).middle_id(SCROLLED[0].0)))
        .push(capped(look, long(photos).middle_id(SCROLLED[1].0)))
        .push(still(look, danger()))
        .push(still(look, password(look, false, false)))
        .push(still(look, password(look, true, false)))
        .push(still(look, password(look, false, true)))
        .push(still(look, busy()))
        .push(still(
            look,
            news(
                caller("backup.sh"),
                "Backup",
                "Backup finished: 12,480 files, 38.2 GB, in 4 min 12 s.",
            ),
        ))
        .push(still(
            look,
            news(
                caller("Lutris"),
                "Lutris",
                "Wine 9.0 is not installed. The game may not start.",
            )
            .kind(Kind::Warning),
        ))
        .push(still(
            look,
            news(
                caller("Steam").drawing(Some(STEAM.clone())),
                "Steam - Fatal Error",
                "Steam requires the 32-bit graphics driver, which is missing or broken.",
            )
            .kind(Kind::Error),
        ))
        .push(still(look, called(caller("update.sh"))))
        .push(still(look, called(caller("KubaOS").picture(Some(APP_ICON.clone())))))
        .push(still(
            look,
            called(caller("update.sh")).timeout(Timeout::new(Duration::from_secs(30), Duration::from_secs(12))),
        ))
        .push(still(
            look,
            news(
                nobody(),
                "",
                "Wine could not find a Gecko package, which is needed for applications embedding HTML. Install it?",
            )
            .kind(Kind::Warning),
        ))
        .push(still(
            look,
            news(
                caller("backup.sh"),
                "Backup",
                "nvme0n1   2.0 TB   41% used\nsda       4.0 TB   87% used",
            )
            .no_wrap(),
        ))
        .push(still(
            look,
            news(
                caller("backup.sh"),
                "Backup",
                "Installed <b>14 updates</b>, <i>one needs a restart</i>. Notes at \
                 <a href=\"https://kubaos.dev/notes\">kubaos.dev/notes</a> &amp; in the log.",
            )
            .markup(),
        ))
        .push(still(look, question(TITLE_LONG, BODY, "Restart")))
        .push(still(look, question("Restart now?", BODY_LONG, "Restart")))
        .push(still(
            look,
            question("Restart now?", BODY_LONG, "Restart and install the updates"),
        ));
    column.into()
}

/// `dialog` over its scrim in a room as wide and tall as it is with `space.s32` round it.
fn still<'a>(look: &Look, dialog: Dialog<'a, Message>) -> Element<'a, Message> {
    let room = f32::from(Size::Dialog.px() + 2 * Space::S32.px());
    widget::container(scrim(look, dialog.view(look)).hugging())
        .width(Length::Fixed(room))
        .into()
}

/// `dialog` over its scrim in a room an app's least height tall, which caps it.
fn capped<'a>(look: &Look, dialog: Dialog<'a, Message>) -> Element<'a, Message> {
    let room = f32::from(Size::Dialog.px() + 2 * Space::S32.px());
    widget::container(scrim(look, dialog.view(look)))
        .width(Length::Fixed(room))
        .height(Length::Fixed(f32::from(Size::AppMinHeight.px())))
        .into()
}

/// A restart: Cancel, and the lead `lead` with Shut down beside it.
fn question<'a>(title: &'a str, body: &'a str, lead: &'a str) -> Dialog<'a, Message> {
    dialog(marked("KubaOS"), title, body).buttons(
        button_bar(sample(lead).icon(Icon::RestartAlt).focused(true))
            .protagonist(sample("Shut down").icon(Icon::PowerSettingsNew))
            .antagonist(sample("Cancel")),
    )
}

fn danger<'a>() -> Dialog<'a, Message> {
    dialog(
        marked("Kōbō"),
        "Last chance",
        "Everything on Samsung SSD 990 PRO (nvme0n1, 2 TB) gets erased. There's no undo.",
    )
    .tone(Tone::Danger)
    .buttons(button_bar(sample("Erase and install").icon(Icon::Warning)).antagonist(sample("Cancel").focused(true)))
}

/// Kōbō's power menu once Power off is picked: at work.
fn busy<'a>() -> Dialog<'a, Message> {
    dialog(
        marked("Kōbō"),
        "Power off or restart?",
        "Nothing has been written to any disk yet.",
    )
    .buttons(
        button_bar(sample("Power off").icon(Icon::PowerSettingsNew))
            .protagonist(sample("Restart").icon(Icon::RestartAlt))
            .antagonist(sample("Cancel")),
    )
    .busy("Powering off…", SPUN)
}

/// Forty files to delete: more than an app's least window shows, so its middle scrolls.
fn long<'a>(photos: Vec<String>) -> Dialog<'a, Message> {
    dialog(files(), "Delete 40 files?", "These go for good, not to the bin:")
        .tone(Tone::Danger)
        .lists(photos)
        .buttons(button_bar(sample("Delete 40 files").icon(Icon::Warning)).antagonist(sample("Cancel").focused(true)))
}

/// The password prompt: wrong once when `wrong`, its action waiting when `waiting`.
pub(super) fn password<'a>(look: &Look, wrong: bool, waiting: bool) -> Dialog<'a, Message> {
    let value = if wrong { "hunter" } else { "" };
    let typed = field(value, "")
        .icon(Icon::Key)
        .secret()
        .caret(Caret::at(value.chars().count()));
    let typed = if wrong { typed.state(State::Invalid) } else { typed };
    let said = wrong.then(|| note(look, "That didn't work. Fat fingers? Try again.", true));
    let lead = if waiting {
        button("Authenticate")
    } else {
        sample("Authenticate")
    };
    prompt(
        polkit(),
        "Authentication required",
        "Installing btop needs your password.",
        labelled(look, "Password for Kuba", None, typed.view(look), said),
    )
    .buttons(cancel_or(lead))
}

/// Another program's news: OK alone.
fn news<'a>(asks: Caller, title: &'a str, body: &'a str) -> Dialog<'a, Message> {
    dialog(asks, title, body).buttons(button_bar(sample("OK").focused(true)))
}

/// Another program's question: the app's tile and name over its title.
fn called<'a>(asks: Caller) -> Dialog<'a, Message> {
    dialog(asks, "Restart", "Updates are installed. Restart now?").buttons(cancel_or(sample("Restart").focused(true)))
}

/// `lead` with Cancel before it.
pub(super) fn cancel_or(lead: Button<'_, Message>) -> ButtonBar<'_, Message> {
    button_bar(lead).antagonist(sample("Cancel"))
}
