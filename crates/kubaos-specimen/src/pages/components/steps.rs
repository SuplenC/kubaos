//! The components page's "Steps" section: the Step page's
//! (`design/mockups/src/pages/molecules/step.ts`) samples, with its words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Steps.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::list::list;
use kubaos_ui::component::step::Step;
use kubaos_ui::component::step::StepState;
use kubaos_ui::component::step::step;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Gap;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::stack;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::COLUMN;
use super::samples::roomy;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Steps",
    lede: Some(
        "One step of a flow: Kōbō's rail and first boot's checklist; failed; one line and two; each state resting, lit, pressed, selected and failed, and with the signs off; a subtitle short, long and translated; no symbol, other words, and a whole rail.",
    ),
    view,
};

/// A subtitle, short and long.
pub(super) const SUMMARY: (&str, &str) = (
    "Unlock with a finger.",
    "Unlock the disk, sudo and the lock screen with a finger on the laptop's reader, and keep the password for when it fails.",
);

const REBOOT: StepState = StepState::Action {
    label: "Reboot",
    glyph: Icon::RestartAlt,
};

/// Kōbō's rail, inside its 12 of padding.
fn rail_room() -> f32 {
    f32::from(Size::Rail.px() - 2 * Space::S12.px())
}

/// First boot's cards as steps: to do, done, waiting on a reboot, and waiting.
fn cards() -> [Step<Message>; 4] {
    [
        step("Fingerprint")
            .subtitle("Unlock with a finger on the laptop's reader.")
            .icon(Icon::Fingerprint)
            .state(StepState::Done),
        step("YubiKey")
            .subtitle("Touch the key to unlock the disk and sudo.")
            .icon(Icon::Key)
            .selected(true),
        step("Secure Boot")
            .subtitle("Enroll the key, then turn it on in the firmware.")
            .icon(Icon::Lock)
            .state(REBOOT),
        step("Snapshots")
            .subtitle("Roll back a bad update from the boot menu.")
            .icon(Icon::Schedule)
            .words("Waiting", Some(Icon::Schedule)),
    ]
}

/// Kōbō's screens as steps: done, the current one, and those to come.
fn screens() -> [Step<Message>; 5] {
    [
        step("Language").icon(Icon::Language).state(StepState::Done),
        step("Network").icon(Icon::Wifi).state(StepState::Done),
        step("Disk").icon(Icon::Storage).state(StepState::Current),
        step("Account").icon(Icon::Person),
        step("Install").icon(Icon::Download),
    ]
}

/// `steps` in Kōbō's rail: marks at their end, back to back.
fn rail<'a>(look: &Look, steps: impl IntoIterator<Item = Step<Message>>, pressable: bool) -> Element<'a, Message> {
    let steps = steps.into_iter().enumerate().map(|(index, each)| {
        each.rail()
            .mark()
            .on_press_maybe((pressable && index < 2).then_some(Message::Sample))
            .view(look)
    });
    within(rail_room(), stack(look, Gap::NONE).extend(steps))
}

/// `steps` in a list's well, each taking a press.
fn checklist<'a>(look: &Look, steps: impl IntoIterator<Item = Step<Message>>, room: f32) -> Element<'a, Message> {
    let steps = steps
        .into_iter()
        .map(|each| each.on_press_maybe(Some(Message::Sample)).view(look));
    within(room, list(look, steps, false))
}

/// One step in a room.
fn one<'a>(look: &Look, step: Step<Message>, room: f32) -> Element<'a, Message> {
    within(room, step.view(look))
}

/// A state of the page's states table: as it rests, or `lit`, `pressed`, `selected`, `error` or
/// `signs-off`.
fn pinned(look: &Look, step: Step<Message>, state: &str) -> (Step<Message>, Look) {
    let step = step.on_press_maybe(Some(Message::Sample));
    match state {
        "lit" => (step.focused(true), *look),
        "pressed" => (step.preview(Preview::Pressed), *look),
        "signs-off" => (step.focused(true), look.with_signs_off(true)),
        _ => (step, *look),
    }
}

/// The page's states table, each state of each row, then the rows with the signs off.
fn states<'a>(look: &Look) -> Vec<Element<'a, Message>> {
    let mut samples = Vec::new();
    for state in ["rest", "lit", "pressed", "selected", "error"] {
        let selected = state == "selected";
        let failed = state == "error";
        let rows = [
            step("YubiKey")
                .subtitle("Touch the key to unlock the disk.")
                .icon(Icon::Key)
                .state(if selected { StepState::Current } else { StepState::Todo }),
            step("Fingerprint")
                .subtitle("Unlock with a finger.")
                .icon(Icon::Fingerprint)
                .state(StepState::Done)
                .selected(selected),
            step("Secure Boot")
                .subtitle("Enroll the key, then turn it on.")
                .icon(Icon::Lock)
                .state(REBOOT)
                .selected(selected),
        ];
        for each in rows {
            let (each, shown) = pinned(look, each.failed(failed), state);
            samples.push(one(&shown, each, COLUMN));
        }
        let network = step("Network")
            .icon(Icon::Wifi)
            .state(StepState::Done)
            .selected(selected)
            .failed(failed)
            .rail()
            .mark();
        let (network, shown) = pinned(look, network, state);
        samples.push(one(&shown, network, rail_room()));
    }
    let signs_off = [
        step("YubiKey")
            .subtitle("Touch the key to unlock the disk.")
            .icon(Icon::Key),
        step("Fingerprint")
            .subtitle("Unlock with a finger.")
            .icon(Icon::Fingerprint)
            .state(StepState::Done),
        step("Secure Boot")
            .subtitle("Enroll the key, then turn it on.")
            .icon(Icon::Lock)
            .state(REBOOT),
    ];
    for each in signs_off {
        let (each, shown) = pinned(look, each, "signs-off");
        samples.push(one(&shown, each, COLUMN));
    }
    let network = step("Network").icon(Icon::Wifi).state(StepState::Done).rail().mark();
    let (network, shown) = pinned(look, network, "signs-off");
    samples.push(one(&shown, network, rail_room()));
    samples
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let mut samples = vec![
        rail(look, screens(), true),
        checklist(look, cards(), COLUMN),
        rail(look, screens(), false),
        rail(
            look,
            screens()
                .into_iter()
                .take(4)
                .map(|each| each.state(StepState::Done))
                .chain([step("Install")
                    .icon(Icon::Download)
                    .failed(true)
                    .state(StepState::Current)]),
            false,
        ),
        one(
            look,
            step("Language").icon(Icon::Language).state(StepState::Done),
            COLUMN,
        ),
        one(
            look,
            step("Fingerprint")
                .subtitle("Unlock with a finger on the laptop's reader.")
                .icon(Icon::Fingerprint),
            COLUMN,
        ),
    ];
    samples.extend(states(look));
    let long = translate(SUMMARY.1);
    for summary in [SUMMARY.0, SUMMARY.1, long.as_str()] {
        samples.push(one(
            look,
            step("Fingerprint").subtitle(summary).icon(Icon::Fingerprint),
            COLUMN,
        ));
    }
    samples.extend([
        one(look, step("Account"), COLUMN),
        checklist(
            look,
            [
                step("Snapshots")
                    .subtitle("Roll back a bad update.")
                    .icon(Icon::Schedule)
                    .words("Running", Some(Icon::ProgressActivity)),
                step("Fingerprint")
                    .subtitle("No reader on this machine.")
                    .icon(Icon::Fingerprint)
                    .words("Not here", None),
            ],
            COLUMN,
        ),
        one(
            look,
            step("Network")
                .icon(Icon::Wifi)
                .state(StepState::Done)
                .rail()
                .mark()
                .on_press_maybe(Some(Message::Sample)),
            rail_room(),
        ),
        checklist(look, cards().into_iter().take(2), COLUMN),
        rail(look, screens().into_iter().skip(2).take(2), false),
    ]);
    let [_, rest @ ..] = cards();
    let reflow = [step("Fingerprint")
        .subtitle(SUMMARY.0)
        .icon(Icon::Fingerprint)
        .state(StepState::Done)]
    .into_iter()
    .chain(rest);
    samples.push(checklist(look, reflow, roomy(look)));
    flow(look, Space::S24, samples)
}
