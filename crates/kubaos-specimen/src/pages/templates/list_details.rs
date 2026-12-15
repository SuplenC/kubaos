//! The templates page's `ListDetail`: the setup windows the `ListDetail` page
//! (`design/mockups/src/pages/templates/list-detail.ts`) draws, with their words.
//!
//! # Owns
//!
//! - First boot's sample cards, and the windows they are shown in.
//!
//! # Not here
//!
//! - The template: [`kubaos_ui::template::list_detail`]. The Command menu's samples, the shell's
//!   build of it: `qml/specimen/shell/ListDetails.qml`.

use iced::Element;
use iced::widget;
use kubaos_ui::Look;
use kubaos_ui::component::banner::BannerTone;
use kubaos_ui::component::banner::banner;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::component::chip::chip;
use kubaos_ui::component::list::scrolling_list;
use kubaos_ui::component::step::StepState;
use kubaos_ui::component::step::step;
use kubaos_ui::icon::Icon;
use kubaos_ui::icon::icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::fill;
use kubaos_ui::layout::header;
use kubaos_ui::layout::page_clear;
use kubaos_ui::layout::row;
use kubaos_ui::layout::scroll;
use kubaos_ui::layout::stack;
use kubaos_ui::template::list_detail::list_detail;
use kubaos_ui::text::text;
use kubaos_ui::tokens::IconSize;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use crate::specimen::Message;

/// One card: its step in the list, and its page.
struct Card {
    title: &'static str,
    summary: &'static str,
    icon: Icon,
    state: StepState,
    /// Other words on the step's chip.
    words: Option<(&'static str, Option<Icon>)>,
    chip: (ChipKind, &'static str, Option<Icon>),
    explain: &'static [Part],
    secondary: Option<&'static str>,
    primary: Option<&'static str>,
    skip: &'static str,
}

/// What a card's page says, part by part.
enum Part {
    Words(&'static str),
    Warning(&'static str, &'static str),
}

/// First boot's cards, as the mockup's `CARDS`.
const CARDS: [Card; 6] = [
    Card {
        title: "Fingerprint",
        summary: "Unlock with a finger on the laptop's reader.",
        icon: Icon::Fingerprint,
        state: StepState::Done,
        words: None,
        chip: (ChipKind::Accent, "Done", Some(Icon::Check)),
        explain: &[
            Part::Words("Two fingers are enrolled: the right index and the right thumb."),
            Part::Words(
                "The disk, sudo and the lock screen take either. The password still works when the reader doesn't.",
            ),
        ],
        secondary: None,
        primary: Some("Enroll another"),
        skip: "Next",
    },
    Card {
        title: "YubiKey",
        summary: "Touch the key to unlock the disk and sudo.",
        icon: Icon::Key,
        state: StepState::Todo,
        words: None,
        chip: (ChipKind::Neutral, "To do", None),
        explain: &[
            Part::Words("Plug the key in and touch it when it blinks."),
            Part::Warning(
                "Keep a second key",
                "Lose the only one and the password is all that's left.",
            ),
        ],
        secondary: Some("Not now"),
        primary: Some("Set it up"),
        skip: "Skip",
    },
    Card {
        title: "Secure Boot",
        summary: "Enroll the key, then turn it on in the firmware.",
        icon: Icon::Lock,
        state: StepState::Action {
            label: "Reboot",
            glyph: Icon::RestartAlt,
        },
        words: None,
        chip: (ChipKind::Filled, "Reboot", Some(Icon::RestartAlt)),
        explain: &[
            Part::Words("The key is enrolled. On the next boot a blue screen asks for the one-time password below."),
            Part::Words("Type it, pick Continue, and turn Secure Boot on in the firmware's settings."),
        ],
        secondary: None,
        primary: Some("Reboot now"),
        skip: "Next",
    },
    Card {
        title: "Snapshots",
        summary: "Roll back a bad update from the boot menu.",
        icon: Icon::Schedule,
        state: StepState::Todo,
        words: Some(("Waiting", Some(Icon::Schedule))),
        chip: (ChipKind::Neutral, "Waiting", Some(Icon::Schedule)),
        explain: &[Part::Words(
            "Waiting on the first update: there's nothing to roll back to yet.",
        )],
        secondary: None,
        primary: None,
        skip: "Skip",
    },
    Card {
        title: "Bitwarden",
        summary: "Your passwords, unlocked with the login.",
        icon: Icon::Lock,
        state: StepState::Todo,
        words: None,
        chip: (ChipKind::Neutral, "To do", None),
        explain: &[Part::Words("Sign in once; after that the login unlocks it.")],
        secondary: None,
        primary: Some("Sign in"),
        skip: "Skip",
    },
    Card {
        title: "Git",
        summary: "Sign your commits with the YubiKey.",
        icon: Icon::Code,
        state: StepState::Todo,
        words: None,
        chip: (ChipKind::Neutral, "To do", None),
        explain: &[Part::Words("Needs the YubiKey first.")],
        secondary: None,
        primary: Some("Set it up"),
        skip: "Skip",
    },
];

const KEYS: [(&str, &str); 4] = [
    ("↑ ↓", "pick a card"),
    ("Tab", "next control"),
    ("Enter", "open, press"),
    ("Esc", "back to the cards"),
];

/// A window's width and height.
type Window = (Size, Size);

const WINDOW: Window = (Size::AppWidth, Size::AppHeight);
const LEAST: Window = (Size::AppMinWidth, Size::AppMinHeight);

pub fn view<'a>(look: &Look) -> Element<'a, Message> {
    stack(look, Space::S32)
        .push(setup(look, WINDOW, 0, true))
        .push(setup(look, LEAST, 0, true))
        .push(setup(look, LEAST, 1, true))
        .push(setup(look, LEAST, 2, true))
        .push(setup(look, LEAST, 0, false))
        .into()
}

/// The setup in a window `window` big, its card `selected` picked, the machine `online` or not.
fn setup<'a>(look: &Look, window: Window, selected: usize, online: bool) -> Element<'a, Message> {
    let (width, height) = (f32::from(window.0.px()), f32::from(window.1.px()));
    let steps = CARDS
        .iter()
        .enumerate()
        .map(|(index, card)| card.step(look, index == selected));
    let side = header(look, "初期設定", "First boot").subtitle(
        "The things the install couldn't do without you or the hardware. Each one checks itself, so done stays done.",
    );
    let template = list_detail(
        look,
        width,
        side,
        scrolling_list(steps, false),
        CARDS[selected].page(look),
    )
    .status(status(look, online))
    .footer(
        button("Done for now")
            .kind(Kind::Tonal)
            .icon(Icon::CheckCircle)
            .on_press(Message::Sample)
            .view(look),
    )
    .keys(KEYS);
    widget::container(template).width(width).height(height).into()
}

/// Whether the machine is online: offline, what needs the internet is a line under the chip.
fn status<'a>(look: &Look, online: bool) -> Element<'a, Message> {
    if online {
        return chip(ChipKind::Neutral, "Online").icon(Icon::Wifi).view(look);
    }
    stack(look, Space::S4)
        .width(Extent::Fill)
        .push(chip(ChipKind::Neutral, "Offline").icon(Icon::WifiOff).view(look))
        .push(text(
            "Drivers, fprintd and Bitwarden need the internet.",
            Type::Small,
            look.colors.on_surface_variant,
        ))
        .into()
}

impl Card {
    fn step<'a>(&self, look: &Look, selected: bool) -> Element<'a, Message> {
        let step = step(self.title)
            .subtitle(self.summary)
            .icon(self.icon)
            .state(self.state)
            .selected(selected)
            .on_press_maybe(Some(Message::Sample));
        match self.words {
            Some((label, glyph)) => step.words(label, glyph),
            None => step,
        }
        .view(look)
    }

    /// Its page: its head, its words in a scroll, and its actions.
    fn page<'a>(&self, look: &Look) -> Element<'a, Message> {
        let c = look.colors;
        let (kind, label, glyph) = self.chip;
        let title = row(look, Space::S12)
            .center()
            .push(text(self.title, Type::Title, c.on_surface))
            .push(chip(kind, label).icon_maybe(glyph).view(look));
        let head = row(look, Space::S16)
            .center()
            .push(icon(look, self.icon, IconSize::S48, c.primary))
            .push(stack(look, Space::S4).width(Extent::Fill).push(title).push(text(
                self.summary,
                Type::Body,
                c.on_surface_variant,
            )));
        // The room the scroll's thumb runs in, then the words' own, as the mockup keeps both.
        let clear = Inset::NONE.right(Space::S16);
        let words = widget::container(
            stack(look, Space::S16)
                .width(Extent::Fill)
                .padding(clear)
                .extend(self.explain.iter().map(|part| part.view(look))),
        )
        .padding(clear.padding());
        let mut actions = row(look, Space::S12).center().hangs().push(
            button(self.skip)
                .kind(Kind::Text)
                .trailing_icon(Icon::ArrowForward)
                .on_press(Message::Sample)
                .view(look),
        );
        actions = actions.push(fill());
        if let Some(label) = self.secondary {
            actions = actions.push(button(label).kind(Kind::Tonal).on_press(Message::Sample).view(look));
        }
        if let Some(label) = self.primary {
            actions = actions.push(button(label).on_press(Message::Sample).view(look));
        }
        let apart = Space::S24;
        page_clear(
            stack(look, apart)
                .height(Extent::Fill)
                .push(head)
                .push(
                    scroll(look, words)
                        .height(Extent::Fill)
                        .room_above(apart)
                        .room_below(apart),
                )
                .push(actions),
        )
    }
}

impl Part {
    fn view<'a>(&self, look: &Look) -> Element<'a, Message> {
        match self {
            Part::Words(words) => text(*words, Type::Body, look.colors.on_surface_variant),
            Part::Warning(title, body) => banner(BannerTone::Warning, Icon::Warning, *title, *body).view(look),
        }
    }
}
