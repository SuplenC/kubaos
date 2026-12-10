//! The components page's "Fields" section: the Field page's samples
//! (`design/mockups/src/pages/atoms/field.ts`), with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Fields.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::field::Action;
use kubaos_ui::component::field::Caret;
use kubaos_ui::component::field::ControlSize;
use kubaos_ui::component::field::Field;
use kubaos_ui::component::field::State;
use kubaos_ui::component::field::field;
use kubaos_ui::component::field::labelled;
use kubaos_ui::component::field::note;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::translated;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Fields",
    lede: Some(
        "One line of text to type into, each resting, focused, focused with the signs off, disabled and invalid; its two sizes; under its label with a note; words long and translated.",
    ),
    view,
};

/// A field's words on its page, long: a value, a placeholder and a label.
pub(super) const LONG: [&str; 3] = [
    "tuxedo-workstation-in-the-living-room",
    "Your full name, as it appears on your ID",
    "Name on the network",
];

type Sample = Field<'static, Message>;

/// What a row of the page's table holds.
#[derive(Clone, Copy)]
struct Row {
    name: &'static str,
    value: &'static str,
    placeholder: &'static str,
    icon: Option<Icon>,
    /// With the lock's fingerprint reader after its text.
    reader: bool,
    secret: bool,
    /// What is selected in it, with the caret at its end; the caret at the value's end otherwise.
    selected: Option<Caret>,
    /// Read-only: never invalid.
    locked: bool,
}

const ROWS: [Row; 10] = [
    Row { name: "Empty", ..PLAIN },
    Row {
        name: "Placeholder",
        placeholder: "Your name",
        ..PLAIN
    },
    Row {
        name: "Typed",
        value: "tuxedo",
        ..PLAIN
    },
    Row {
        name: "With an icon",
        value: "Shinj",
        placeholder: "Search",
        icon: Some(Icon::Search),
        ..PLAIN
    },
    Row {
        name: "A word selected",
        value: "Shinji Ikari",
        selected: Some(Caret { pos: 12, anchor: 7 }),
        ..PLAIN
    },
    Row {
        name: "Password",
        value: "hunter2",
        secret: true,
        ..PLAIN
    },
    Row {
        name: "With a trailing mark",
        value: "hunter2",
        icon: Some(Icon::Lock),
        reader: true,
        secret: true,
        ..PLAIN
    },
    Row {
        name: "A long value, scrolled",
        value: LONG[0],
        ..PLAIN
    },
    Row {
        name: "Invalid",
        value: "not-an-email",
        icon: Some(Icon::Mail),
        ..PLAIN
    },
    Row {
        name: "Read-only",
        value: "kuba",
        icon: Some(Icon::Lock),
        locked: true,
        ..PLAIN
    },
];

const PLAIN: Row = Row {
    name: "",
    value: "",
    placeholder: "",
    icon: None,
    reader: false,
    secret: false,
    selected: None,
    locked: false,
};

/// How many states the table shows: resting, focused, focused with the signs off, disabled and
/// invalid.
const STATES: usize = 5;

/// `row`'s field in the `state`th of the table's states, or nothing for one it is never in.
fn in_state(look: &Look, row: Row, state: usize) -> Option<Element<'static, Message>> {
    let own = match (row.name, row.locked) {
        ("Invalid", _) => State::Invalid,
        (_, true) => State::Locked,
        _ => State::Normal,
    };
    let mut sample = field(row.value, row.placeholder);
    if let Some(icon) = row.icon {
        sample = sample.icon(icon);
    }
    if row.reader {
        sample = sample.trailing(Icon::Fingerprint, look.colors.primary);
    }
    if row.secret {
        sample = sample.secret();
    }
    let caret = row.selected.unwrap_or_else(|| Caret::at(row.value.chars().count()));
    match state {
        0 => Some(sample.state(own).view(look)),
        1 => Some(sample.state(own).caret(caret).view(look)),
        2 => Some(sample.state(own).caret(caret).view(&look.with_signs_off(true))),
        3 => Some(sample.state(State::Disabled).view(look)),
        _ if row.locked => None,
        _ => Some(sample.state(State::Invalid).view(look)),
    }
}

/// `sample` in the room the page's fields fill.
pub(super) fn boxed<'a>(look: &Look, sample: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    widget::container(stack(look, Space::S8).width(Extent::Fill).push(sample))
        .width(Extent::Fixed(Size::Menu).length())
        .into()
}

/// `samples` under their `name`, each in the page's room.
pub(super) fn shelf<'a>(look: &Look, name: &'static str, samples: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let each = samples.into_iter().map(|sample| boxed(look, sample));
    stack(look, Space::S8)
        .push(text(name, Type::Label, look.colors.on_surface_variant))
        .push(flow(look, Space::S16, each))
        .into()
}

fn computer(value: &'static str) -> Sample {
    field(value, "").icon(Icon::Computer)
}

fn password<'a>(look: &Look) -> Element<'a, Message> {
    let show = button("Show")
        .kind(Kind::Text)
        .size(ButtonSize::Sm)
        .icon(Icon::Visibility)
        .on_press(Message::Sample);
    labelled(
        look,
        "Password",
        Some(Action::Button(show)),
        field("hunter2", "").secret().view(look),
        None,
    )
}

/// `sample` under `label`, with `message` in its note.
fn under<'a>(look: &Look, label: &'static str, sample: Sample, message: Option<&str>) -> Element<'a, Message> {
    let invalid = message == Some("Required.");
    let said = message.map(|message| note(look, message, invalid));
    labelled(look, label, None, sample.view(look), said)
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let mail = field("not-an-email", "").icon(Icon::Mail).state(State::Invalid);
    let kuba = field("kuba", "").icon(Icon::Lock).state(State::Locked);
    let proxy = field("proxy.example.com:3128", "")
        .icon(Icon::Lan)
        .state(State::Disabled);
    let tuxedo = || field("tuxedo", "");
    let end = |value: &str| Caret::at(value.chars().count());
    let column = under(look, "Hostname", computer("tuxedo"), Some("Optional."));
    let wide = widget::container(stack(look, Space::S8).push(column))
        .width(Extent::Fixed(Size::Column).length())
        .into();
    stack(look, Space::S32)
        .push(stack(look, Space::S16).extend(ROWS.map(|row| {
            let cells = (0..STATES).filter_map(|state| in_state(look, row, state)).collect();
            shelf(look, row.name, cells)
        })))
        .push(shelf(
            look,
            "Waiting to be typed in",
            vec![
                field("", "Search").view(look),
                field("", "Password")
                    .icon(Icon::Lock)
                    .trailing(Icon::Fingerprint, look.colors.primary)
                    .secret()
                    .view(look),
            ],
        ))
        .push(shelf(
            look,
            "Labelled",
            vec![
                under(look, "Full name", field("", "Your name"), None),
                under(look, "Full name", field("Shinji Ikari", ""), None),
                password(look),
                under(look, "Hostname", computer("tuxedo"), Some("Optional.")),
                under(look, "Email for git", mail, Some("Required.")),
                under(look, "User name", kuba, Some("Set when you installed; read-only here.")),
                under(look, "Proxy", proxy, Some("Turn the proxy on to set it.")),
            ],
        ))
        .push(shelf(
            look,
            "Small, beside a regular one",
            vec![
                tuxedo().icon(Icon::Search).view(look),
                tuxedo().icon(Icon::Search).size(ControlSize::Sm).view(look),
                tuxedo().size(ControlSize::Sm).view(look),
                field("", "Hold a key here").size(ControlSize::Sm).view(look),
            ],
        ))
        .push(shelf(
            look,
            "A value",
            ["tuxedo", LONG[0], translated(LONG[0])]
                .into_iter()
                .flat_map(|value| [computer(value).view(look), computer(value).caret(end(value)).view(look)])
                .collect(),
        ))
        .push(shelf(
            look,
            "A placeholder",
            ["Name", LONG[1], translated(LONG[1])]
                .map(|hint| field("", hint).view(look))
                .into(),
        ))
        .push(shelf(
            look,
            "A label",
            ["Hostname", LONG[2], translated(LONG[2])]
                .map(|label| under(look, label, tuxedo(), None))
                .into(),
        ))
        .push(
            stack(look, Space::S8)
                .push(text("Filling a column", Type::Label, look.colors.on_surface_variant))
                .push(flow(look, Space::S16, [wide])),
        )
        .into()
}
