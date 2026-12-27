//! What more than one section of the components page draws: the sample buttons, their states and
//! size names, which the button tables share, and the picture the media and
//! icon tile samples load.
//!
//! # Owns
//!
//! - The shared samples, as `qml/specimen/sections/samples.js` holds them for the QML page.
//!
//! # Not here
//!
//! - The sections that draw them: their modules beside this one.

use std::sync::LazyLock;

use iced::Element;
use iced::widget;
use iced::widget::image;
use kubaos_ui::Look;
use kubaos_ui::Mode;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::icon::Icon;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::chips::chip_words;
use super::toggles::CHECKBOX_WORDS;
use super::toggles::RADIO_WORDS;
use crate::specimen::Message;

/// What each kind shows on the Button page (`SAMPLES` in
/// `design/mockups/src/pages/atoms/button.ts`): its words, short and long, its symbol, and whether
/// the symbol trails the words.
#[derive(Debug, Clone, Copy)]
pub(super) struct Words {
    pub short: &'static str,
    pub long: &'static str,
    pub icon: Icon,
    pub trailing: bool,
}

/// What a button of `kind` shows on the Button page.
pub(super) fn words(kind: Kind) -> Words {
    let (short, long, icon) = match kind {
        Kind::Filled => ("Continue", "Continue to the disks", Icon::ArrowForward),
        Kind::Tonal => ("Save log", "Save the installation log", Icon::Save),
        Kind::Text => ("Back", "Back to the keyboard layout", Icon::ArrowBack),
        Kind::Danger => ("Erase disk", "Erase the disk and install", Icon::Warning),
        Kind::Success => ("Finish", "Finish and restart the computer", Icon::Check),
        Kind::Warning => ("Restart now", "Restart now and lose the open windows", Icon::Warning),
    };
    Words {
        short,
        long,
        icon,
        trailing: kind == Kind::Filled,
    }
}

/// A column's width, and a panel's body: its width less its padding.
pub(super) const COLUMN: f32 = Size::Column.px() as f32;
pub(super) const PANEL: f32 = inset(Size::Panel.px() as f32);

/// All the room the mockups' stage has across.
pub(super) const WIDE: f32 = 2.0 * COLUMN + Space::S32.px() as f32;
/// The inside of the mockups' window, a width of their page's own.
const ROOMY: f32 = 1070.4;

/// The room in the mockups' window, down to a whole device pixel.
pub(super) fn roomy(look: &Look) -> f32 {
    let factor = look.scale.factor();
    (ROOMY * factor).floor() / factor
}

/// `width` less a card's padding at either side.
pub(super) const fn inset(width: f32) -> f32 {
    width - 2.0 * Space::S16.px() as f32
}

/// How much longer than English a translation runs, as the mockups' stand-in shows it.
const TRANSLATION: f64 = 1.4;

/// Every long sample's words the specimen shows translated, with its stand-in translation, made
/// once so a button can borrow it.
static TRANSLATIONS: LazyLock<Vec<(&'static str, String)>> = LazyLock::new(|| {
    Kind::ALL
        .iter()
        .map(|&kind| words(kind).long)
        .chain([
            "Share the whole left screen",
            "Draw a region to share",
            "Delete the downloaded files",
            "Print Screen",
            "Open it in a new window beside this one",
        ])
        .chain(Kind::ALL.iter().map(|&kind| super::icon_buttons::sample_words(kind).2))
        .chain([super::hints::NAME.1, super::marquees::LONG, super::pills::LONG])
        .chain(ChipKind::ALL.map(|kind| chip_words(kind).1))
        .chain([super::tabs::WORDS.1])
        .chain(super::sliders::LONG)
        .chain(super::fields::LONG)
        .chain(super::notes::LONG)
        .chain([CHECKBOX_WORDS.1, RADIO_WORDS.1])
        .chain(super::menus::LONG)
        .chain([super::selects::LONG])
        .chain(super::tooltips::LONG)
        .chain(super::prompts::LONG)
        .chain([super::page_scroll::LONG])
        .chain([super::tables::LONG, super::logs::LONG])
        .chain(super::description_lists::LONG)
        .chain(super::meters::LONG)
        .chain(super::progress::LONG)
        .chain(super::progress_panels::LONG)
        .chain(super::empty_states::LONG)
        .chain(super::errors::LONG)
        .chain(super::lists::LONG)
        .chain(super::scrolling_lists::LONG)
        .chain(super::headers::LONG)
        .chain([super::stacks::LONG])
        .chain(super::layouts::LONG)
        .chain(super::backdrops::LONG)
        .chain([super::media::CAPTION.1, super::picture_choices::NAME.1])
        .map(|long| (long, translate(long)))
        .collect()
});

/// `english` as the mockups' stand-in translation (`translated` in
/// `design/mockups/src/lib/content.ts`): its letters accented, and its words run on until it is 40%
/// longer.
pub(super) fn translate(english: &str) -> String {
    let accent = |words: &str| -> String {
        words
            .chars()
            .map(|ch| match ch {
                'a' => 'á',
                'e' => 'é',
                'i' => 'í',
                'o' => 'ö',
                'u' => 'ü',
                'c' => 'ç',
                'n' => 'ñ',
                's' => 'š',
                'y' => 'ý',
                'z' => 'ž',
                'A' => 'Á',
                'E' => 'É',
                'I' => 'Í',
                'O' => 'Ö',
                'U' => 'Ü',
                'C' => 'Ç',
                'N' => 'Ñ',
                'S' => 'Š',
                'Y' => 'Ý',
                'Z' => 'Ž',
                other => other,
            })
            .collect()
    };
    let words: Vec<&str> = english.split(' ').collect();
    let mut out = accent(english);
    #[expect(
        clippy::cast_precision_loss,
        reason = "A sample's length, far under where an f64 counts it wrong."
    )]
    let wanted = english.encode_utf16().count() as f64 * TRANSLATION;
    for word in words.iter().cycle() {
        #[expect(
            clippy::cast_precision_loss,
            reason = "A sample's length, far under where an f64 counts it wrong."
        )]
        if out.chars().count() as f64 >= wanted {
            break;
        }
        out.push(' ');
        out.push_str(&accent(word));
    }
    out
}

/// `long`'s stand-in translation, as the Button and Chip pages show it.
///
/// # Panics
///
/// When `long` is none of the samples' long words: a specimen built wrong, at once on its page.
pub(super) fn translated(long: &str) -> &'static str {
    TRANSLATIONS
        .iter()
        .find(|(english, _)| *english == long)
        .map(|(_, translated)| translated.as_str())
        .expect("a sample's long words")
}

/// `content` in a room `width` wide, as a mockup page draws a sample.
pub(super) fn within<'a>(width: f32, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    widget::container(content).width(width).into()
}

/// A button size's name over its table, lowercase as sizes are written, then its height.
pub(super) fn size_name(size: ButtonSize) -> String {
    let height = match size {
        ButtonSize::Sm => Size::ControlSm,
        ButtonSize::Md => Size::ControlMd,
        ButtonSize::Lg => Size::ControlLg,
    };
    format!("{} · {}", size.name().to_lowercase(), height.px())
}

/// KubaOS's own icon, the file the mockups show it from, made once as [`PICTURES`] is.
pub(super) static APP_ICON: LazyLock<image::Handle> = LazyLock::new(|| {
    image::Handle::from_bytes(include_bytes!("../../../../../branding/png/kubaos-icon-128.png").as_slice())
});

/// The picture the media samples load, in each mode: the accent fading into the cold accent, made
/// once, since a handle made from pixels is uploaded again whenever it is made.
pub(super) static PICTURES: LazyLock<[image::Handle; 2]> = LazyLock::new(|| [Mode::Dark, Mode::Light].map(gradient));

/// 16 by 10 pixels from `mode`'s accent on the left to its cold accent on the right.
fn gradient(mode: Mode) -> image::Handle {
    let palette = kubaos_ui::tokens::palette(mode);
    let (from, to) = (palette.primary, palette.cold);
    let (width, height) = (16_u32, 10_u32);
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..height {
        for x in 0..width {
            let t = x as f32 / (width - 1) as f32;
            let blend = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
            pixels.extend([blend(from.r, to.r), blend(from.g, to.g), blend(from.b, to.b), u8::MAX]);
        }
    }
    image::Handle::from_rgba(width, height, pixels)
}
