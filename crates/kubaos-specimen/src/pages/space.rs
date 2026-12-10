//! The space page: the spacing scale, radii, icon and component sizes, hairlines, strokes, the
//! focus tube, concentric corners and the grid's device-pixel columns.

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Length;
use iced::widget;
use iced::widget::container;
use kubaos_ui::Look;
use kubaos_ui::color;
use kubaos_ui::component::button::ButtonSize;
use kubaos_ui::component::button::Kind;
use kubaos_ui::component::button::button;
use kubaos_ui::component::card::card;
use kubaos_ui::component::chip::ChipKind;
use kubaos_ui::component::chip::chip;
use kubaos_ui::component::list::list_row;
use kubaos_ui::component::list::scrolling_list;
use kubaos_ui::component::menu::glass_popover;
use kubaos_ui::component::menu::menu;
use kubaos_ui::component::menu::menu_item;
use kubaos_ui::elevation::Snapshot;
use kubaos_ui::elevation::glass;
use kubaos_ui::focus::Tone;
use kubaos_ui::focus::focus_ring;
use kubaos_ui::grid::columns;
use kubaos_ui::icon::Icon;
use kubaos_ui::icon::icon;
use kubaos_ui::layout::Extent;
use kubaos_ui::layout::Inset;
use kubaos_ui::layout::flow;
use kubaos_ui::layout::grid;
use kubaos_ui::layout::row;
use kubaos_ui::layout::section;
use kubaos_ui::layout::split;
use kubaos_ui::layout::stack;
use kubaos_ui::look::Corner;
use kubaos_ui::look::nested;
use kubaos_ui::look::radius;
use kubaos_ui::snap::snap;
use kubaos_ui::text::text;
use kubaos_ui::tokens;
use kubaos_ui::tokens::IconSize;
use kubaos_ui::tokens::Opacity;
use kubaos_ui::tokens::Radius;
use kubaos_ui::tokens::Size;
use kubaos_ui::tokens::Space;
use kubaos_ui::tokens::Type;

use crate::specimen::Message;

/// The concentric sample's corners: a surface (24) holds 16 eight in, which holds 12 four in.
const IN_SURFACE: Corner = nested(Radius::Surface.corner(), Space::S8);
const IN_INNER: Corner = nested(IN_SURFACE, Space::S4);

/// A plain filled box, `width` by `height` logical pixels.
fn block<'a>(width: Length, height: f32, fill: Color, corner: Radius) -> widget::Container<'a, Message> {
    widget::container(widget::Space::new())
        .width(width)
        .height(height)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(fill)),
            border: Border::default().rounded(radius(corner)),
            ..container::Style::default()
        })
}

/// A token's name and value, in the left column of a scale.
fn name<'a>(look: &Look, label: String, value: String) -> Element<'a, Message> {
    let c = look.colors;
    row(look, Space::S8)
        .center()
        .push(text(label, Type::BodyStrong, c.on_surface))
        .push(text(value, Type::Mono, c.on_surface_variant))
        .into()
}

/// The page, `behind` the snapshot of the window its glass over the window's own content blurs.
pub fn view<'a>(look: &Look, behind: Option<&Snapshot>) -> Element<'a, Message> {
    stack(look, Space::S48)
        .push(section(
            look,
            "The glass, over a surface and over the window",
            Some("The same shell card on the glass: over a plain surface, and over the window's own parts, blurred and saturated from a snapshot of the window taken as it opens."),
            glass_over(look, behind),
        ))
        .push(section(look, "Spacing", Some("Gaps, paddings and insets."), spacing(look)))
        .push(section(
            look,
            "Radii",
            Some("Three roles and full: small marks, controls, surfaces. Any other radius comes from nesting."),
            radii(look),
        ))
        .push(section(look, "Icon sizes", Some("The em box; the glyph's ink sits inside its own margin."), icons(look)))
        .push(section(look, "Component sizes", None, sizes(look)))
        .push(section(
            look,
            "Hairlines, strokes and the focus tube",
            Some("A hairline is one device pixel; the thin stroke is 2 rounded to whole device pixels; the focus tube is the control's own edge, its glow outside, and neither takes layout space."),
            strokes(look),
        ))
        .push(section(
            look,
            "Concentric corners",
            Some("24 with 8 inside is 16; 16 with 4 inside is 12. The focus tube takes the control's own corner."),
            nesting(look),
        ))
        .push(section(
            look,
            "Columns",
            Some("A grid splits its width in device pixels: columns differ by one device pixel at most and every edge is sharp."),
            columns_demo(look),
        ))
        .push(section(
            look,
            "Scroll and flow",
            Some("A list taller than its well scrolls in it, the 4 px thumb in the well's padding; a title too long for its row ends in an ellipsis. Chips flow onto a new line where the next doesn't fit."),
            scroll_demo(look),
        ))
        .into()
}

/// A shell card on the glass, as the Elevation page's desktop has it under the bar: a heading over
/// a card a thumbnail wide.
fn shell_card<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let body = stack(look, Space::S4)
        .width(Extent::Fill)
        .push(text("Projects", Type::BodyStrong, c.on_surface))
        .push(text("12 folders · 3.4 GB", Type::Small, c.on_surface_variant));
    let held = card(look, stack(look, Space::S16).width(Extent::Fill).push(body));
    widget::container(
        stack(look, Space::S16)
            .width(Extent::Fill)
            .push(text("Recent", Type::Subheading, c.on_surface))
            .push(widget::container(held).width(Extent::Fixed(Size::ThumbnailWidth).length())),
    )
    .padding(Inset::all(Space::S16).padding())
    .width(Extent::Fixed(Size::Panel).length())
    .into()
}

/// A window's worth of the specimen's parts, as the Elevation page's desktop has its Files window
/// under the shell's card: a title, a card, an open menu and a button.
fn window_parts<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let item = |label: &'static str| menu_item(label).on_press(Message::Sample).view(look);
    let open = glass_popover(
        Some(Extent::Fixed(Size::Rail)),
        Inset::all(Space::S4),
        menu([item("Open"), item("Rename"), item("Move to trash")]),
    )
    .view(look);
    let parts = stack(look, Space::S16)
        .push(text("Files", Type::BodyStrong, c.on_surface))
        .push(
            row(look, Space::S16)
                .push(card(
                    look,
                    text("12 folders · 3.4 GB", Type::Small, c.on_surface_variant),
                ))
                .push(open),
        )
        .push(
            button("Sort")
                .kind(Kind::Tonal)
                .size(ButtonSize::Sm)
                .on_press(Message::Sample)
                .view(look),
        );
    let fill = c.surface_container;
    widget::container(parts)
        .padding(Inset::all(Space::S16).padding())
        .style(move |_theme| container::Style {
            background: Some(Background::Color(fill)),
            border: Border::default().rounded(radius(Radius::Surface)),
            ..container::Style::default()
        })
        .into()
}

/// The shell card on the glass over a plain surface, and laid over the window's own parts, where
/// it blurs `behind`, the window's snapshot, and waits, drawn nowhere, until it is taken.
fn glass_over<'a>(look: &Look, behind: Option<&Snapshot>) -> Element<'a, Message> {
    let plain = glass(look, Radius::Surface, shell_card(look));
    let over = glass(look, Radius::Surface, shell_card(look)).over_window(behind);
    let laid = widget::container(over).padding(Inset::NONE.top(Space::S48).left(Space::S64).padding());
    row(look, Space::S24)
        .push(plain)
        .push(widget::stack([window_parts(look), laid.into()]))
        .into()
}

fn scroll_demo<'a>(look: &Look) -> Element<'a, Message> {
    let titles = [
        "English (US)",
        "FRITZ!Box 7590 XL Gästenetz OG, on the second floor, behind the kitchen",
        "Italian",
        "German",
        "Japanese",
        "Polish",
        "French",
        "Spanish",
    ];
    let rows = titles
        .iter()
        .map(|&title| list_row(title).detail("ab").on_press(Message::Sample).view(look))
        .collect::<Vec<_>>();
    let chips = [
        "English (US)",
        "Italian",
        "German",
        "Japanese",
        "Polish",
        "French",
        "Spanish",
        "Portuguese (Brazil)",
    ]
    .map(|label| chip::<Message>(ChipKind::Neutral, label).view(look));
    grid(look, 2, Space::S24)
        .push(scrolling_list(rows, false).height(Extent::Fixed(Size::Log)).view(look))
        .push(flow(look, Space::S8, chips))
        .into()
}

fn spacing<'a>(look: &Look) -> Element<'a, Message> {
    let fill = look.colors.primary;
    let mut table = split(look, &[1, 3], Space::S8).center();
    for space in Space::ALL {
        table = table
            .push(name(look, format!("{space:?}"), format!("{} px", space.px())))
            .push(block(
                Length::Fixed(f32::from(space.px())),
                f32::from(Space::S16.px()),
                fill,
                Radius::Small,
            ));
    }
    table.into()
}

fn radii<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let side = f32::from(Space::S64.px());
    let fill = color::alpha(c.primary, Opacity::Tint.value());
    grid(look, 7, Space::S24)
        .extend(Radius::ALL.map(|corner| {
            let label = corner.px().map_or_else(|| "full".to_string(), |px| px.to_string());
            stack(look, Space::S8)
                .push(block(Length::Fixed(side), side, fill, corner))
                .push(text(format!("{corner:?} · {label}"), Type::Mono, c.on_surface_variant))
                .into()
        }))
        .into()
}

fn icons<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let edge = look.outline_soft();
    let hairline = look.hairline();
    row(look, Space::S32)
        .bottom()
        .extend(IconSize::ALL.map(|size| {
            let boxed =
                widget::container(icon(look, Icon::Wifi, size, c.on_surface)).style(move |_theme| container::Style {
                    border: Border {
                        color: edge,
                        width: hairline,
                        radius: 0.0.into(),
                    },
                    ..container::Style::default()
                });
            stack(look, Space::S8)
                .push(boxed)
                .push(text(format!("{}", size.px()), Type::Mono, c.on_surface_variant))
                .into()
        }))
        .into()
}

fn sizes<'a>(look: &Look) -> Element<'a, Message> {
    let fill = color::alpha(look.colors.primary, Opacity::Tint.value());
    let mut table = split(look, &[1, 3], Space::S8).center();
    for size in Size::ALL {
        table = table
            .push(name(look, format!("{size:?}"), format!("{} px", size.px())))
            // A size wider than its column, an app's window, fills the column; its name says how wide.
            .push(block(Length::Fill, f32::from(Space::S16.px()), fill, Radius::Small).max_width(f32::from(size.px())));
    }
    table.into()
}

fn strokes<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let scale = look.scale;
    let hairline = look.hairline();
    let thin = scale.thin();
    let line = |thickness: f32, fill: Color| {
        widget::container(widget::Space::new())
            .width(Length::Fill)
            .height(thickness)
            .style(move |_theme| container::Style::default().background(fill))
    };
    let target = widget::container(snap(look.scale, text("Focused", Type::Body, c.on_surface)))
        .padding(Inset::xy(Space::S16, Space::S8).padding())
        .style(move |_theme| container::Style {
            background: Some(Background::Color(c.surface_container_high)),
            border: Border::default().rounded(radius(Radius::Control)),
            ..container::Style::default()
        });
    let rings = row(look, Space::S32)
        .push(focus_ring(look, target, Radius::Control, true, Tone::Accent))
        .push(focus_ring(
            look,
            widget::container(text("Picked card", Type::Body, c.on_surface))
                .padding(Inset::xy(Space::S16, Space::S8).padding())
                .style(move |_theme| container::Style {
                    background: Some(Background::Color(c.secondary_container)),
                    border: Border::default().rounded(radius(Radius::Surface)),
                    ..container::Style::default()
                }),
            Radius::Surface,
            true,
            Tone::Cold,
        ));
    split(look, &[1, 3], Space::S24)
        .center()
        .push(name(
            look,
            "Hairline".into(),
            format!("{} device px = {:.3} logical", tokens::HAIRLINE_DEVICE_PX, hairline),
        ))
        .push(line(hairline, c.outline))
        .push(name(
            look,
            "Thin stroke".into(),
            format!("{} device px = {:.3} logical", scale.to_device(thin), thin),
        ))
        .push(line(thin, c.primary))
        .push(name(
            look,
            "Focus tube".into(),
            format!(
                "{} device px, glow {} + {}",
                scale.to_device(scale.stroke(tokens::FOCUS_TUBE)),
                tokens::FOCUS_NEAR,
                tokens::FOCUS_FAR
            ),
        ))
        .push(widget::container(rings).padding(Inset::all(Space::S20).padding()))
        .into()
}

fn nesting<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let shape = |content: Element<'a, Message>, corner: Corner, inset: Space, fill: Color| -> Element<'a, Message> {
        let content = snap(look.scale, content);
        widget::container(content)
            .padding(Inset::all(inset).padding())
            .style(move |_theme| container::Style {
                background: Some(Background::Color(fill)),
                border: Border::default().rounded(radius(corner)),
                ..container::Style::default()
            })
            .into()
    };
    let (r16, r12) = (IN_SURFACE, IN_INNER);
    let core = widget::container(snap(look.scale, text("12", Type::Mono, c.on_primary)))
        .padding(Inset::xy(Space::S32, Space::S12).padding())
        .style(move |_theme| container::Style {
            background: Some(Background::Color(c.primary)),
            border: Border::default().rounded(radius(r12)),
            ..container::Style::default()
        });
    let middle = shape(core.into(), r16, Space::S4, c.surface_container_highest);
    let outer = shape(middle, Radius::Surface.corner(), Space::S8, c.surface_container_high);
    row(look, Space::S32)
        .center()
        .push(outer)
        .push(text(
            format!(
                "Surface {} → nested 8 in: {} → nested 4 in: {}",
                radius(Radius::Surface),
                radius(r16),
                radius(r12)
            ),
            Type::Mono,
            c.on_surface_variant,
        ))
        .into()
}

fn columns_demo<'a>(look: &Look) -> Element<'a, Message> {
    let c = look.colors;
    let fill = color::alpha(c.primary, Opacity::Tint.value());
    let cells = (1..=6).map(|i| -> Element<'a, Message> {
        widget::container(text(format!("{i}"), Type::Mono, c.on_surface))
            .padding(Inset::all(Space::S8).padding())
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(Background::Color(fill)),
                border: Border::default().rounded(radius(Radius::Small)),
                ..container::Style::default()
            })
            .into()
    });
    // What the columns come to in device pixels at this scale, for the page's width of 1200.
    let widths: Vec<String> = columns(1200.0, 7, Space::S16, look.scale)
        .iter()
        .map(|span| format!("{}", look.scale.to_device(span.width)))
        .collect();
    stack(look, Space::S12)
        .push(grid(look, 7, Space::S16).extend(cells.chain(std::iter::once(Element::from(widget::Space::new())))))
        .push(text(
            format!(
                "Seven columns of 1200 at {}×: {} device px",
                look.scale.factor(),
                widths.join(", ")
            ),
            Type::Mono,
            c.on_surface_variant,
        ))
        .into()
}
