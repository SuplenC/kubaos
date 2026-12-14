//! The components page's "Icon tiles and badges" section.
//!
//! # Owns
//!
//! - Its samples, which `qml/specimen/sections/IconTiles.qml` draws with `KubaOS.Components`.
//!
//! # Not here
//!
//! - Where the section goes on the page: [`super::SECTIONS`]. The components: `kubaos-ui`.

use std::sync::LazyLock;

use iced::Element;
use iced::widget;
use iced::widget::svg;
use kubaos_ui::Look;
use kubaos_ui::Mode;
use kubaos_ui::component::badge::accent_badge;
use kubaos_ui::component::badge::badge;
use kubaos_ui::component::icon_tile::IconTile;
use kubaos_ui::component::icon_tile::TileSize;
use kubaos_ui::component::icon_tile::icon_tile;
use kubaos_ui::component::icon_tile::initial_tile;
use kubaos_ui::icon::Icon;
use kubaos_ui::layout::Gap;
use kubaos_ui::layout::row;
use kubaos_ui::layout::stack;
use kubaos_ui::text::text;
use kubaos_ui::tokens::IconSize;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use super::Section;
use super::samples::APP_ICON;
use super::samples::PICTURES;
use crate::specimen::Message;

pub const SECTION: Section = Section {
    title: "Icon tiles and badges",
    lede: Some(
        "Every row's icon on one tile, a symbol until a picture loads, so rows read the same size: small, regular and large, an app's icon, a photo, a critical one. Then badges, a count or a dot over an icon's corner, the accent's for something unread. Then the initial of an app that names no symbol, at each size. Last, app icons on every size: plates, which fill the tile whatever margin their file leaves, and shapes, which sit inside it; and the rows of one list, each tile one size.",
    ),
    view,
};

/// `glyph` 24 in a small control's box, `mark` over its top right corner.
fn badged<'a>(look: &Look, glyph: Icon, mark: Element<'a, Message>) -> Element<'a, Message> {
    let c = look.colors;
    let side = f32::from(Size::ControlSm.px());
    widget::Stack::with_children([
        widget::container(kubaos_ui::snap::centre(
            look.scale,
            kubaos_ui::icon::icon(look, glyph, IconSize::S24, c.on_surface_variant),
        ))
        .width(side)
        .height(side)
        .into(),
        widget::container(mark)
            .width(side)
            .height(side)
            .align_x(iced::alignment::Horizontal::Right)
            .into(),
    ])
    .into()
}

/// The apps whose initials the last row shows: a round capital, a square one, a lowercase one and
/// an ideograph, as the mockup's `IconTile` page names them.
const NAMES: [&str; 4] = ["Blender", "LM Studio", "k9s", "日本語入力"];

/// The icons of the mockups' `site/app-icons.ts`, one of each kind a theme ships, after KubaOS's
/// own: a plate in a wide margin, a disc, a glyph and a wide logo. Made once, as a handle made from
/// bytes is another icon each time.
static DRAWINGS: LazyLock<[svg::Handle; 4]> = LazyLock::new(|| {
    [
        include_bytes!("../../../../../design/mockups/src/assets/icon-tile/plate.svg").as_slice(),
        include_bytes!("../../../../../design/mockups/src/assets/icon-tile/disc.svg").as_slice(),
        include_bytes!("../../../../../design/mockups/src/assets/icon-tile/star.svg").as_slice(),
        include_bytes!("../../../../../design/mockups/src/assets/icon-tile/wide.svg").as_slice(),
    ]
    .map(svg::Handle::from_memory)
});

/// Every app icon on a tile of every size.
fn icons<'a>(look: &Look) -> Element<'a, Message> {
    let sized = |fill: &dyn Fn(IconTile) -> IconTile| {
        row(look, Space::S16)
            .center()
            .extend(TileSize::ALL.map(|size| fill(icon_tile(Icon::Terminal, size)).view(look)))
    };
    row(look, Space::S48)
        .center()
        .push(sized(&|tile| tile.picture(Some(APP_ICON.clone()))))
        .extend(
            DRAWINGS
                .iter()
                .map(|drawing| sized(&|tile| tile.drawing(Some(drawing.clone()))).into()),
        )
        .into()
}

/// A tile beside its words, as the row it sits in lays it out.
fn beside<'a>(look: &Look, tile: IconTile, name: &'a str, under: &'a str) -> Element<'a, Message> {
    let c = look.colors;
    let words = stack(look, Gap::NONE)
        .push(text(name, Type::BodyStrong, c.on_surface))
        .push(text(under, Type::Small, c.on_surface_variant));
    row(look, Space::S12).center().push(tile.view(look)).push(words).into()
}

/// One list's rows, each of another kind.
fn senders<'a>(look: &Look) -> Element<'a, Message> {
    let photo = PICTURES[usize::from(look.mode == Mode::Light)].clone();
    let tile = |glyph| icon_tile(glyph, TileSize::Md);
    stack(look, Space::S12)
        .extend(
            [
                (
                    tile(Icon::Terminal).picture(Some(APP_ICON.clone())),
                    "KubaOS",
                    "Updates are ready",
                ),
                (tile(Icon::Notifications).photo(Some(photo)), "Aiko", "Sent a photo"),
                (tile(Icon::Wifi).accent(), "Shinjuku-5G", "Connected · 5 GHz"),
                (tile(Icon::Keyboard), "English (US)", "A layout"),
                (tile(Icon::Warning).danger(), "Battery", "5% left: plug in now"),
            ]
            .map(|(tile, name, under)| beside(look, tile, name, under)),
        )
        .into()
}

fn view<'a>(look: &Look) -> Element<'a, Message> {
    let picture = PICTURES[usize::from(look.mode == Mode::Light)].clone();
    let initials = row(look, Space::S24).center().extend(
        TileSize::ALL
            .into_iter()
            .flat_map(|size| NAMES.map(|name| initial_tile(name, size).view(look))),
    );
    let tiles = row(look, Space::S24)
        .center()
        .push(icon_tile(Icon::Terminal, TileSize::Sm).view(look))
        .push(icon_tile(Icon::Terminal, TileSize::Md).view(look))
        .push(icon_tile(Icon::Terminal, TileSize::Lg).view(look))
        .push(
            icon_tile(Icon::Notifications, TileSize::Md)
                .photo(Some(picture))
                .view(look),
        )
        .push(icon_tile(Icon::Warning, TileSize::Md).danger().view(look))
        .push(badge(look, Some(3)))
        .push(badge(look, Some(128)))
        .push(badge(look, None))
        .push(accent_badge(look, None))
        .push(badged(look, Icon::Notifications, badge(look, Some(3))))
        .push(badged(look, Icon::SystemUpdateAlt, badge(look, None)));
    let networks = TileSize::ALL.map(|size| icon_tile(Icon::Wifi, size).view(look));
    let named = TileSize::ALL.map(|size| initial_tile("KubaOS", size).picture(Some(APP_ICON.clone())).view(look));
    let lists = row(look, Space::S48)
        .push(senders(look))
        .push(row(look, Space::S16).center().extend(networks))
        .push(row(look, Space::S16).center().extend(named))
        .push(icon_tile(Icon::Notifications, TileSize::Md).view(look));
    stack(look, Space::S16)
        .push(tiles)
        .push(initials)
        .push(icons(look))
        .push(lists)
        .into()
}
