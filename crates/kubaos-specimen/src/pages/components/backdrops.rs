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
use kubaos_ui::component::keycap::key_hints;
use kubaos_ui::component::pill::Item;
use kubaos_ui::component::pill::pill;
use kubaos_ui::component::progress::spinner;
use kubaos_ui::elevation;
use kubaos_ui::elevation::Pixels;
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
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::dialogs::password;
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
pub(super) const LONG: [&str; 3] = [HERO[1], LEDE[1], DONE[1]];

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

/// What a screen shows: at rest, waiting on the machine, or after something went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Moment {
    Rest,
    Loading,
    Error,
}

/// `backdrop` filling a sample's screen.
fn screen<'a>(backdrop: Backdrop<'a, Message>) -> Element<'a, Message> {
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

/// The end of the desktop's bar: the system monitor, the bell and the status.
fn bar<'a>(look: &Look) -> Element<'a, Message> {
    let memory = Item::paired(Item::symbol(Icon::Memory), Item::words("34%"));
    let bell = pill([Item::symbol(Icon::Notifications)]).lone();
    let groups = [pill([memory]), bell, pill(status())].map(|group| group.on_press(Message::Sample).view(look));
    let row = row(look, Space::S8)
        .center()
        .padding(Inset::all(Space::S4))
        .push(fill())
        .extend(groups);
    within(SCREEN.width, row)
}

/// Polkit's prompt over the desktop it asks on, the desktop dimmed under it.
fn polkit<'a>(look: &Look, moment: Moment) -> Element<'a, Message> {
    let asked = password(look, moment == Moment::Error, moment == Moment::Loading);
    let desktop = widget::image(WALLPAPER.clone())
        .content_fit(iced::ContentFit::Cover)
        .width(SCREEN.width)
        .height(SCREEN.height);
    widget::stack![desktop, bar(look), screen(backdrop(look, Scrim::Dim, asked.view(look)))].into()
}

/// The questions' glass, the room StepRailPage fills.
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
    let prompts = [Moment::Rest, Moment::Loading, Moment::Error].map(|moment| polkit(look, moment));
    flow(look, Space::S32, prompts.into_iter().chain(screens.map(screen)))
}
