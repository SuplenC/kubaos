//! The components page's "Backdrops" section: the Backdrop mockup page's samples, with its words,
//! on screens as tall as its own and just wider than Kōbō's column, so two stand side by side.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/Backdrops.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The template: `kubaos_ui::layout`.

use std::sync::LazyLock;
use std::time::Duration;

use iced::Element;
use iced::Rectangle;
use iced::widget;
use iced::widget::image;
use iced::widget::svg;
use kubaos_ui::Look;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::dialog::Dialog;
use kubaos_ui::component::dialog::prompt;
use kubaos_ui::component::field::Caret;
use kubaos_ui::component::field::State;
use kubaos_ui::component::field::field;
use kubaos_ui::component::field::labelled;
use kubaos_ui::component::field::note;
use kubaos_ui::component::keycap::key_hints;
use kubaos_ui::component::pill::Item;
use kubaos_ui::component::pill::pill;
use kubaos_ui::component::progress::spinner;
use kubaos_ui::elevation;
use kubaos_ui::elevation::Pixels;
use kubaos_ui::elevation::glass;
use kubaos_ui::focus::Tone;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Backdrop;
use kubaos_ui::layout::Gap;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::Scrim;
use kubaos_ui::layout::Stack;
use kubaos_ui::layout::backdrop;
use kubaos_ui::layout::card;
use kubaos_ui::layout::fill;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::gap;
use kubaos_ui::layout::gives_way;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::snap::placed;
use kubaos_ui::snap::snap;
use kubaos_ui::text::centred;
use kubaos_ui::text::text;
use kubaos_ui::tokens;
use kubaos_ui::tokens::IconSize;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::dialogs::cancel_or;
use super::dialogs::password;
use super::dialogs::polkit;
use super::pills::status;
use super::samples::COLUMN;
use super::samples::translated;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Backdrops",
    lede: Some(
        "A whole screen's moment: polkit's prompt over a dimmed desktop, Kōbō's welcome and its done screen on the band behind their words, the questions' glass over the picture blurred; waiting and after an error; words long and translated; with no picture yet, and with the picture come toward you and gone half dark.",
    ),
    view,
};

/// A sample's screen: the column with room beside it, and an app's default height, so Kōbō's sign
/// shows. One a row, as wide as the mockups', they would make the page so long that a box far down
/// it is no longer on a whole device pixel in `f32`.
const SCREEN: iced::Size = iced::Size::new(COLUMN + Space::S32.px() as f32, Size::AppHeight.px() as f32);

const HERO: [&str; 2] = [
    "Let's fix this shit.",
    "Let's fix this shit, once and for all, properly this time.",
];
const LEDE: [&str; 2] = [
    "Whatever's on here, it's had its chance.",
    "Whatever's on here, it's had its chance. Kuba's own Linux: a fast, keyboard-driven desktop for writing Rust all day without the OS getting in the way. I update when you say so, I never nag, and if you break me there's always a way back.",
];
const DONE: [&str; 2] = [
    "Fixed. You're welcome.",
    "Fixed, finally. You're very welcome, by the way.",
];
const FINISHED: &str = "That's it. Done in 4 min 12 s. Pull the stick and reboot. Type the disk passphrase at boot and you're on the desktop as kuba.";

/// The samples' long words, shown translated too.
pub(super) const LONG: [&str; 4] = [HERO[1], LEDE[1], DONE[1], MESSAGE[1]];

/// The Polkit page's prompts, on a screen a bar and a prompt stand clear of each other on. Its
/// width is the other samples'.
const PROMPTED: iced::Size = iced::Size::new(SCREEN.width, Size::AppMinHeight.px() as f32);
/// The Polkit page's narrow screen: a prompt with `space.s64` beside it.
const NARROW: iced::Size = iced::Size::new(Size::Dialog.px() as f32 + 2.0 * Space::S64.px() as f32, PROMPTED.height);
/// PAM's message, as the Polkit page asks it, short and long.
const ASKED: &str = "Authentication is needed to run `/usr/bin/apt-get install btop' as the super user";
const MESSAGE: [&str; 2] = [
    "Authentication is needed to mount the disk.",
    "Authentication is needed to run `/usr/bin/apt-get install btop' as the super user, so the package manager can write to the system's folders and leave a record of what it changed.",
];

/// Kōbō's wallpaper, decoded once: a handle made from bytes is decoded again wherever it is made.
static WALLPAPER: LazyLock<image::Handle> = LazyLock::new(|| {
    image::Handle::from_bytes(include_bytes!("../../../../kubaos-kobo/assets/wallpaper.jpg").as_slice())
});
static SIGN: LazyLock<image::Handle> = LazyLock::new(|| {
    image::Handle::from_bytes(include_bytes!("../../../../kubaos-kobo/assets/logo/kubaos-sign-1024.png").as_slice())
});
/// The sign's own proportion, its width over its height.
const SIGN_ASPECT: f32 = 1024.0 / 335.0;

/// The wallpaper out of focus, and its stretch under the questions' glass on a sample's screen.
struct Blurred {
    picture: image::Handle,
    glass: elevation::Backdrop,
}

static BLURRED: LazyLock<Blurred> = LazyLock::new(|| {
    let bytes = include_bytes!("../../../../kubaos-kobo/assets/wallpaper-blur.jpg");
    let pixels = ::image::load_from_memory(bytes)
        .expect("the specimen's own picture decodes")
        .into_rgba8();
    let picture = Pixels {
        width: pixels.width(),
        height: pixels.height(),
        rgba: pixels.as_raw(),
    };
    // The card's edges are whole logical pixels, so they are the same at every scale.
    let glass = elevation::Backdrop::cover(
        picture,
        Rectangle::with_size(SCREEN),
        card(SCREEN, kubaos_ui::Scale::X1),
    );
    Blurred {
        picture: image::Handle::from_rgba(pixels.width(), pixels.height(), pixels.into_raw()),
        glass,
    }
});

/// The wallpaper as the glass over the desktop's sees it: under the bar, as tall as it is, and
/// under the prompts, on a screen of each size.
struct Desk {
    size: iced::Size,
    bar: elevation::Backdrop,
    prompt: elevation::Backdrop,
}

static DESKS: LazyLock<[Desk; 3]> = LazyLock::new(|| {
    let pixels = ::image::load_from_memory(include_bytes!("../../../../kubaos-kobo/assets/wallpaper.jpg"))
        .expect("the specimen's own picture decodes")
        .into_rgba8();
    [SCREEN, PROMPTED, NARROW].map(|size| {
        let picture = Pixels {
            width: pixels.width(),
            height: pixels.height(),
            rgba: pixels.as_raw(),
        };
        let screen = Rectangle::with_size(size);
        let bar = Rectangle { height: BAR, ..screen };
        Desk {
            size,
            bar: elevation::Backdrop::cover(picture, screen, bar),
            prompt: elevation::Backdrop::cover(picture, screen, screen),
        }
    })
});

/// The bar's band.
const BAR: f32 = Size::Bar.px() as f32;

/// What a screen shows: at rest, waiting on the machine, or after something went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Moment {
    Rest,
    Loading,
    Error,
}

/// `backdrop` filling a sample's screen.
fn screen(backdrop: Backdrop<'_, Message>) -> Element<'_, Message> {
    widget::container(backdrop)
        .width(SCREEN.width)
        .height(SCREEN.height)
        .into()
}

/// `column` on the band over the wallpaper, there since long ago.
fn banded<'a>(look: &Look, column: Stack<'a, Message>) -> Backdrop<'a, Message> {
    backdrop(look, Scrim::Band, within(COLUMN, column)).picture(Some(WALLPAPER.clone()), Duration::MAX)
}

fn large<'a>(look: &Look, label: &'a str, icon: Icon) -> Element<'a, Message> {
    button(label)
        .size(ButtonSize::Lg)
        .icon(icon)
        .on_press(Message::Sample)
        .view(look)
}

/// The welcome's action, and the line beside it.
fn action<'a>(look: &Look, moment: Moment) -> Element<'a, Message> {
    let c = look.colors;
    let go = button("Let's go")
        .size(ButtonSize::Lg)
        .trailing_icon(Icon::ArrowForward);
    let line = row(look, Space::S20).center();
    // Held 0.7 of a turn in, as the mockups' shots hold theirs.
    let held = 0.7 * f32::from(tokens::SPINNER_TURN) / 1000.0;
    match moment {
        Moment::Rest => go.on_press(Message::Sample).view(look),
        Moment::Loading => line
            .push(go.view(look))
            .push(
                row(look, Space::S8)
                    .center()
                    .push(spinner(look, IconSize::S20, held, Tone::Accent))
                    .push(text("Poking at the hardware…", Type::Body, c.on_surface_variant)),
            )
            .into(),
        Moment::Error => line
            .push(large(look, "Try again", Icon::RestartAlt))
            .push(text("Couldn't read this machine.", Type::Body, c.error))
            .into(),
    }
}

fn welcome<'a>(look: &Look, moment: Moment, hero: &str, lede: &str) -> Stack<'a, Message> {
    let c = look.colors;
    let sign = widget::image(SIGN.clone())
        .width(COLUMN)
        .height(look.scale.snap(COLUMN / SIGN_ASPECT));
    let does = if moment == Moment::Error { "try again" } else { "start" };
    stack(look, Gap::NONE)
        .center()
        .push(text("ようこそ", Type::Accent, c.primary))
        .push(gap(Space::S8))
        .push(gives_way(look, sign, Space::S20))
        .push(centred(look, hero, Type::Hero, c.on_surface))
        .push(gap(Space::S16))
        .push(centred(look, lede, Type::BodyLarge, c.on_surface_variant))
        .push(gap(Space::S40))
        .push(action(look, moment))
        .push(gap(Space::S16))
        .push(key_hints(look, &[("Enter", does)]))
}

fn done<'a>(look: &Look, headline: &str) -> Stack<'a, Message> {
    let c = look.colors;
    let side = f32::from(Size::NeonMark.px());
    let mark =
        svg::Handle::from_memory(include_bytes!("../../../../kubaos-kobo/assets/logo/kubaos-mark.svg").as_slice());
    let buttons = row(look, Space::S8)
        .center()
        .push(large(look, "Reboot", Icon::PowerSettingsNew))
        .push(
            button("Stay in the live system")
                .kind(Kind::Text)
                .size(ButtonSize::Lg)
                .on_press(Message::Sample)
                .view(look),
        );
    stack(look, Gap::NONE)
        .center()
        .push(gives_way(look, widget::svg(mark).width(side).height(side), Space::S24))
        .push(centred(look, headline, Type::Hero, c.on_surface))
        .push(gap(Space::S16))
        .push(centred(look, FINISHED, Type::BodyLarge, c.on_surface_variant))
        .push(gap(Space::S40))
        .push(buttons)
        .push(gap(Space::S16))
        .push(key_hints(look, &[("Enter", "reboot"), ("Tab", "move")]))
}

/// The end of the desktop's bar, on its band of glass over `behind`: the system monitor, the bell
/// and the status.
fn bar<'a>(look: &Look, behind: &elevation::Backdrop) -> Element<'a, Message> {
    let memory = Item::paired(Item::symbol(Icon::Memory), Item::words("34%"));
    let bell = pill([Item::symbol(Icon::Notifications)]).lone();
    let groups = [pill([memory]), bell, pill(status())].map(|group| group.on_press(Message::Sample).view(look));
    let row = row(look, Space::S8)
        .center()
        .padding(Inset::all(Space::S4))
        .push(fill())
        .extend(groups);
    let band = widget::container(row).height(BAR);
    glass(look, Radius::Content, band).flush().over(behind).into()
}

/// What a prompt of the Polkit page shows.
#[derive(Debug, Clone, Copy)]
struct Asking {
    message: &'static str,
    /// What PAM asks for; anything but a password names whom it is for under the message.
    label: &'static str,
    /// Whether a security key with a fingerprint sensor answers too.
    reader: bool,
    /// What went wrong, or PAM's cue.
    said: Option<Said>,
    /// PAM asks for nothing yet.
    waiting: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Said {
    Wrong,
    Unknown,
    Cue(&'static str),
    /// PAM's cue again after a wrong password, the field still invalid.
    Again(&'static str),
}

impl Asking {
    const PASSWORD: Asking = Asking {
        message: ASKED,
        label: "Password for Jakub Wasilczyk",
        reader: true,
        said: None,
        waiting: false,
    };
    const NO_READER: Asking = Asking {
        reader: false,
        ..Asking::PASSWORD
    };

    /// The Polkit page's, in its order.
    fn all() -> [Asking; 14] {
        let password = Asking::PASSWORD;
        let without = Asking::NO_READER;
        let as_whom =
            "Authentication is needed to run `/usr/bin/apt-get install btop' as the super user\nAs Jakub Wasilczyk";
        let cue = |words| Asking {
            said: Some(Said::Cue(words)),
            waiting: true,
            ..password
        };
        let wrong = Some(Said::Wrong);
        let [short, long] = MESSAGE;
        [
            password,
            Asking {
                message: as_whom,
                label: "Verification code",
                ..password
            },
            without,
            Asking {
                said: Some(Said::Unknown),
                ..password
            },
            cue("Touch the fingerprint sensor"),
            Asking {
                said: Some(Said::Again("Touch the fingerprint sensor")),
                ..cue("")
            },
            Asking {
                message: as_whom,
                label: "PIN",
                ..cue("Touch the key to confirm the PIN")
            },
            Asking {
                waiting: true,
                ..password
            },
            Asking {
                waiting: true,
                ..without
            },
            Asking {
                said: wrong,
                ..password
            },
            Asking { said: wrong, ..without },
            Asking {
                message: short,
                ..password
            },
            Asking {
                message: long,
                ..password
            },
            Asking {
                message: translated(long),
                ..password
            },
        ]
    }

    fn view<'a>(self, look: &Look) -> Dialog<'a, Message> {
        let c = look.colors;
        let unknown = self.said == Some(Said::Unknown);
        let typed = field("", if unknown { "Finger not recognised" } else { "" })
            .icon(Icon::Key)
            .secret()
            .caret(Caret::at(0));
        let typed = if self.reader {
            typed.trailing(Icon::Fingerprint, if unknown { c.error } else { c.primary })
        } else {
            typed
        };
        let typed = if matches!(self.said, Some(Said::Wrong | Said::Again(_))) {
            typed.state(State::Invalid)
        } else {
            typed
        };
        let said = match self.said {
            Some(Said::Wrong) => Some(note(look, "That didn't work. Fat fingers? Try again.", true)),
            Some(Said::Cue(words) | Said::Again(words)) => Some(note(look, words, false)),
            Some(Said::Unknown) | None => None,
        };
        let lead = button("Authenticate");
        let lead = if self.waiting {
            lead
        } else {
            lead.on_press(Message::Sample)
        };
        prompt(
            polkit(),
            "Authentication required",
            self.message,
            labelled(look, self.label, None, typed.view(look), said),
        )
        .buttons(cancel_or(lead))
    }
}

/// `asked` over the desktop it asks on, the desktop dimmed under it.
fn over_desk<'a>(look: &Look, desk: &Desk, asked: Dialog<'a, Message>) -> Element<'a, Message> {
    let iced::Size { width, height } = desk.size;
    let desktop = widget::image(WALLPAPER.clone())
        .content_fit(iced::ContentFit::Cover)
        .width(width)
        .height(height);
    let over = backdrop(look, Scrim::Dim, asked.view(look)).blurred(Some(&desk.prompt));
    let over = widget::container(over).width(width).height(height);
    let bar = within(width, bar(look, &desk.bar));
    widget::stack![desktop, bar, over].into()
}

/// The questions' glass, the room `StepRailPage` fills.
fn questions<'a>(look: &Look) -> Backdrop<'a, Message> {
    let room = text(
        "StepRailPage, on its own page",
        Type::Small,
        look.colors.on_surface_variant,
    );
    let room = widget::container(snap(look.scale, room)).center(iced::Length::Fill);
    backdrop(look, Scrim::Glass, placed(look.scale, room))
        .picture(Some(BLURRED.picture.clone()), Duration::MAX)
        .blurred(Some(&BLURRED.glass))
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let [hero, long_hero] = HERO;
    let [short_lede, lede] = LEDE;
    let started = |moment, hero: &str, lede: &str| banded(look, welcome(look, moment, hero, lede));
    let unpictured = backdrop(
        look,
        Scrim::Band,
        within(COLUMN, welcome(look, Moment::Rest, hero, lede)),
    );
    let screens = [
        started(Moment::Rest, hero, lede),
        started(Moment::Loading, hero, lede),
        started(Moment::Error, hero, lede),
        started(Moment::Rest, long_hero, lede),
        started(Moment::Rest, translated(long_hero), lede),
        started(Moment::Rest, hero, short_lede),
        started(Moment::Rest, hero, translated(lede)),
        banded(look, done(look, DONE[0])),
        banded(look, done(look, DONE[1])),
        banded(look, done(look, translated(DONE[1]))),
        questions(look),
        unpictured,
        started(Moment::Rest, hero, lede).pushed(1.0).darkened(0.5),
    ];
    let [tall, short, narrow] = &*DESKS;
    let prompts = [Moment::Rest, Moment::Loading, Moment::Error].map(|moment| {
        let asked = password(look, moment == Moment::Error, moment == Moment::Loading);
        over_desk(look, tall, asked)
    });
    let asking = Asking::all().map(|asking| over_desk(look, short, asking.view(look)));
    flow(
        look,
        Space::S32,
        prompts
            .into_iter()
            .chain(screens.map(screen))
            .chain(asking)
            .chain([over_desk(look, narrow, Asking::PASSWORD.view(look))]),
    )
}
