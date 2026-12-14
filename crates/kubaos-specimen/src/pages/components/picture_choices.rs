//! The components page's "Picture choices" section: the `PictureChoice` mockup page's samples, with
//! its words, in the rooms it draws them in, so the mockup check finds a twin for each.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/PictureChoices.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The component: `kubaos-ui`.

use iced::Element;
use kubaos_ui::Look;
use kubaos_ui::Mode;
use kubaos_ui::component::button::Preview;
use kubaos_ui::component::media::Aspect;
use kubaos_ui::component::media::Picture;
use kubaos_ui::component::picture::NamePlace;
use kubaos_ui::component::picture::PictureChoice;
use kubaos_ui::component::picture::picture_choice;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::flow;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;

use super::Section;
use super::samples::PICTURES;
use super::samples::translate;
use super::samples::within;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Picture choices",
    lede: Some(
        "Pictures to pick, each as large as its tile. Not picked and picked, the name under the picture and over its foot: resting, focused, focused with the signs off, hovered, pressed, disabled, and with the picture on its way. Then the rest of a set, one whose picture can't be read, and a name long and translated.",
    ),
    view,
};

/// A picture's name, short and long.
pub(super) const NAME: (&str, &str) = (
    "Shinjuku",
    "Shinjuku, night: the alley behind the station after the rain",
);

/// What a tile shows whatever its state.
#[derive(Debug, Clone)]
struct Shown {
    name: String,
    place: NamePlace,
    picked: bool,
    video: bool,
}

/// `name` under its picture, not picked.
fn under(name: impl Into<String>) -> Shown {
    Shown {
        name: name.into(),
        place: NamePlace::Under,
        picked: false,
        video: false,
    }
}

/// `name` over its picture's foot, not picked.
fn over(name: impl Into<String>) -> Shown {
    Shown {
        place: NamePlace::Over,
        ..under(name)
    }
}

impl Shown {
    fn picked(self) -> Shown {
        Shown { picked: true, ..self }
    }

    fn video(self) -> Shown {
        Shown { video: true, ..self }
    }

    /// Its tile: the shell's picker applies one, Current on it, and Kōbō's grid picks several.
    fn tile<'a>(&self, picture: Picture) -> PictureChoice<'a, Message> {
        let mark = match self.place {
            NamePlace::Under => "Current",
            NamePlace::Over => "Picked",
        };
        let tile = picture_choice(picture, Aspect::Wallpaper, self.name.clone())
            .name(self.place)
            .picked(self.picked)
            .mark(Icon::Check, mark)
            .on_press(Message::Sample);
        if self.video {
            tile.badge(Icon::PlayArrow, "Video")
        } else {
            tile
        }
    }
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let photo = || Picture::Loaded(PICTURES[usize::from(look.mode == Mode::Light)].clone());
    let dark = look.with_signs_off(true);
    let room = f32::from(Size::ThumbnailWidth.px());
    let states = [
        under("Golden Gai"),
        under("Shinjuku, night").picked(),
        over("Omoide Yokocho").video(),
        over("Shinjuku, night").picked(),
    ]
    .into_iter()
    .flat_map(|shown| {
        [
            shown.tile(photo()).view(look),
            shown.tile(photo()).focused(true).view(look),
            shown.tile(photo()).focused(true).view(&dark),
            shown.tile(photo()).preview(Preview::Hovered).view(look),
            shown.tile(photo()).preview(Preview::Pressed).view(look),
            shown.tile(photo()).disabled(true).view(look),
            shown.tile(Picture::Loading).view(look),
        ]
    });
    let set = [
        under("Omoide Yokocho").video().tile(photo()),
        under("Kabukicho, rain").tile(photo()),
        under("Ebisu").tile(Picture::Loading),
        under("Shimokita").tile(photo()).disabled(true),
        over("Golden Gai").tile(photo()),
        over("Omoide Yokocho").video().picked().tile(photo()),
        over("Ebisu").tile(Picture::Broken),
    ];
    let names = [NAME.0.to_owned(), NAME.1.to_owned(), translate(NAME.1)];
    let names = names
        .iter()
        .map(|name| under(name).picked())
        .chain(names.iter().map(over))
        .map(|shown| shown.tile(photo()));
    flow(
        look,
        Space::S24,
        states
            .chain(set.into_iter().chain(names).map(|tile| tile.view(look)))
            .map(|tile| within(room, tile)),
    )
}
