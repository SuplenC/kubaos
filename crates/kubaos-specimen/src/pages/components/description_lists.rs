//! The components page's "Description lists" section: the `DescriptionList` page's
//! (`design/mockups/src/pages/molecules/description-list.ts`) samples, with their words.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/DescriptionLists.qml` draws with
//!   `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::icon_button;
use kubaos_ui::component::description::Fact;
use kubaos_ui::component::description::description_list;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::COLUMN;
use super::samples::WIDE;
use super::samples::inset;
use super::samples::roomy;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Description lists",
    lede: Some(
        "Facts beside their labels, a quarter of the width, on one baseline; a path or an email gets a mono line of its own. With an action at a line's end, shown while its line has the pointer or the keyboard; words long and translated; and narrow.",
    ),
    view,
};

type Line = Fact<'static, Message>;

/// A value, a label, a machine's line and a value beside an action, each long.
pub(super) const LONG: [&str; 4] = [
    "Everything on the disk is erased, then KubaOS takes all of it and encrypts it with your passphrase and your YubiKey",
    "Where everything goes",
    "/dev/disk/by-id/nvme-Samsung_SSD_990_PRO_2TB_S73WNJ0W123456X-part2",
    "Lenovo ThinkPad X1 Carbon Gen 12 Aura Edition (21KC00BWPB) with Intel vPro",
];

const DISK: &str = "Samsung SSD 990 PRO, 2 TB";

fn account() -> Line {
    Fact::new("Account", "Kuba").detail("kuba@hoshi.local")
}

fn encryption() -> Line {
    Fact::new("Encryption", "On, with a passphrase and your YubiKey")
}

/// What Last chance says the install will do.
fn install() -> Vec<Line> {
    vec![
        Fact::new("Disk", DISK).detail("/dev/nvme0n1"),
        encryption(),
        account(),
        Fact::new("Version", "KubaOS 0.4").detail("0.4.0+20261101.5cb2a85"),
    ]
}

/// The system's facts, each with a button that copies it; the one named `lit` as with the
/// keyboard.
fn system(look: &Look, lit: &str) -> Vec<Line> {
    [
        ("Kernel", "6.17.0-5-generic", "Copy kernel"),
        ("Desktop", "Hyprland 0.52.1", "Copy desktop"),
        ("KubaOS", "Shinjuku 0.4.0", "Copy kubaos"),
        ("Session", "Wayland", "Copy session"),
    ]
    .into_iter()
    .map(|(name, value, copy)| {
        let fact = Fact::new(name, value);
        let fact = match name {
            "KubaOS" => fact.detail("on Ubuntu 26.04 · 42c4611"),
            _ => fact,
        };
        copied(look, fact, copy, name == lit)
    })
    .collect()
}

fn copied(look: &Look, fact: Line, copy: &'static str, lit: bool) -> Line {
    let copy = icon_button(Icon::ContentPaste, copy)
        .kind(Kind::Text)
        .size(ButtonSize::Sm)
        .on_press(Message::Sample)
        .focused(lit);
    fact.focused(lit).action(copy.view(look))
}

/// The facts the page shows with words of three lengths.
fn lengths(look: &Look) -> Vec<Vec<Line>> {
    let [value, label, detail, model] = LONG;
    let mut drawn = Vec::new();
    for words in ["On", value, translated(value)] {
        drawn.push(vec![Fact::new("Encryption", words), account()]);
    }
    for words in ["Disk", label, translated(label)] {
        drawn.push(vec![Fact::new(words, DISK), account()]);
    }
    for words in ["/dev/sda", detail, translated(detail)] {
        drawn.push(vec![Fact::new("Disk", DISK).detail(words)]);
    }
    for words in ["Lenovo ThinkPad", model, translated(model)] {
        let maker = copied(look, Fact::new("Maker and model", words), "Copy maker and model", true);
        drawn.push(vec![maker, system(look, "").remove(0)]);
    }
    drawn
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let mut kept = install();
    let version = kept.remove(3);
    let mut few = system(look, "");
    few.truncate(2);
    few.push(Fact::new("Serial number", "Hidden"));
    // Every action shown, as a pointer on each line in turn would show it.
    let shown = system(look, "").into_iter().map(|fact| fact.focused(true)).collect();
    let mut drawn = vec![
        install(),
        vec![encryption()],
        vec![kept.remove(0), version],
        system(look, ""),
        system(look, "Kernel"),
        system(look, "KubaOS"),
        few,
        shown,
    ];
    drawn.extend(lengths(look));
    let drawn = drawn
        .into_iter()
        .map(|facts| within(inset(COLUMN), description_list(look, facts)));
    let half = f32::from(Size::Panel.px()) / 2.0;
    let narrow = within(half, description_list(look, install()));
    let wide = [roomy(look), WIDE].map(|width| within(width, description_list(look, install())));
    flow(look, Space::S40, drawn.chain([narrow]).chain(wide))
}
