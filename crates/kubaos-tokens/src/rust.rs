//! The Rust module of `kubaos-ui`, written into its `OUT_DIR` and included by
//! `crates/kubaos-ui/src/tokens.rs`: every token as a closed enum
//! or a constant, so a value off the scale can't be written in an iced app.
//!
//! # Owns
//!
//! - The module's text: the enums, their values and docs, the two fallback palettes.
//!
//! # Not here
//!
//! - Turning the tokens into iced values (colours, fonts, pixels at a scale): `kubaos-ui`.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use crate::contrast::Mode;
use crate::model::Colors;
use crate::model::Derived;
use crate::model::Family;
use crate::model::Layer;
use crate::model::Rgb;
use crate::model::Tokens;
use crate::model::Toward;
use crate::model::TypeStyle;
use crate::model::Weight;
use crate::target::Kept;
use crate::target::OUT_DIR_HEADER;
use crate::target::Target;

/// `crates/kubaos-ui/src/tokens.rs`.
#[derive(Debug)]
pub struct RustModule;

impl Target for RustModule {
    fn path(&self) -> &'static str {
        "crates/kubaos-ui/src/tokens.rs"
    }

    fn kept(&self) -> Kept {
        Kept::OutDir
    }

    fn render(&self, tokens: &Tokens, _root: &Path) -> io::Result<String> {
        let mut out = Writer::default();
        header(&mut out);
        rules(&mut out, tokens);
        lengths(&mut out, tokens);
        container(&mut out, tokens);
        types(&mut out, tokens);
        motion(&mut out, tokens);
        surfaces(&mut out, tokens);
        colors(&mut out, tokens);
        contrast(&mut out, tokens);
        symbols(&mut out, tokens);
        Ok(out.text)
    }
}

/// The module's text, built line by line.
#[derive(Default)]
struct Writer {
    text: String,
}

impl Writer {
    fn line(&mut self, line: impl AsRef<str>) {
        self.text.push_str(line.as_ref());
        self.text.push('\n');
    }

    fn blank(&mut self) {
        self.text.push('\n');
    }

    fn doc(&mut self, indent: &str, doc: &str) {
        for line in wrap(doc, 100 - indent.len() - 4) {
            self.line(format!("{indent}/// {line}"));
        }
    }
}

/// `text` in lines of at most `width` characters, broken at spaces.
pub(crate) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// `body_large` as `BodyLarge`.
pub(crate) fn camel(name: &str) -> String {
    name.split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_ascii_uppercase().to_string() + chars.as_str())
                .unwrap_or_default()
        })
        .collect()
}

fn header(out: &mut Writer) {
    for line in OUT_DIR_HEADER {
        out.line(format!("// {line}"));
    }
}

fn rules(out: &mut Writer, tokens: &Tokens) {
    let rules = &tokens.rules;
    out.blank();
    out.line("/// Every spacing, size, radius, icon size, line height and shadow is a multiple of this, in");
    out.line("/// logical pixels.");
    out.line(format!("pub const GRID: u16 = {};", rules.grid));
    out.blank();
    out.line("/// The only font sizes, in logical pixels.");
    out.line(format!(
        "pub const FONT_SIZES: [u16; {}] = [{}];",
        rules.font_sizes.len(),
        join(&rules.font_sizes)
    ));
    out.blank();
    out.line("/// The display scales every length lands on whole device pixels at.");
    out.line(format!(
        "pub const SCALES: [f32; {}] = [{}];",
        rules.scales.len(),
        rules
            .scales
            .iter()
            .map(|s| format!("{s:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out.blank();
    out.line("/// A hairline's width in device pixels, at every scale.");
    out.line(format!(
        "pub const HAIRLINE_DEVICE_PX: u16 = {};",
        tokens.stroke.hairline_device_px
    ));
    out.blank();
    out.line("/// The stroke of the spinner, a field's caret and a partial checkbox's dash, in logical pixels,");
    out.line("/// drawn rounded half up to whole device pixels.");
    out.line(format!("pub const STROKE_THIN: u16 = {};", tokens.stroke.thin));
    out.blank();
    out.line("/// A symbol's stroke on its 24 unit grid; drawn scaled to the symbol's size, then rounded half up to");
    out.line("/// whole device pixels.");
    out.line(format!("pub const SYMBOL_STROKE: u16 = {};", tokens.stroke.symbol));
    let focus = &tokens.focus;
    out.blank();
    out.line("/// The focus tube's width on its control's edge, in logical pixels, drawn rounded half up to whole");
    out.line("/// device pixels.");
    out.line(format!("pub const FOCUS_TUBE: f32 = {:?};", focus.tube));
    out.blank();
    out.line("/// The focus tube's near glow: its reach outside the tube in logical pixels, and its opacity at the");
    out.line("/// tube.");
    out.line(format!("pub const FOCUS_NEAR: u16 = {};", focus.near));
    out.line(format!("pub const FOCUS_NEAR_OPACITY: f32 = {:?};", focus.near_opacity));
    out.blank();
    out.line("/// The focus tube's far, faint glow: its reach and its opacity at the tube.");
    out.line(format!("pub const FOCUS_FAR: u16 = {};", focus.far));
    out.line(format!("pub const FOCUS_FAR_OPACITY: f32 = {:?};", focus.far_opacity));
    out.blank();
    out.line("/// Content drawn in its tone, lit (a Text button's label and symbol): a faint near glow round its");
    out.line("/// letters and strokes, its reach in logical pixels and its opacity at the content.");
    out.line(format!("pub const FOCUS_CONTENT_NEAR: u16 = {};", focus.content_near));
    out.line(format!("pub const FOCUS_CONTENT_GLOW: f32 = {:?};", focus.content_glow));
    out.blank();
    out.line("/// A lit label on a fill (a Filled button's, at night): a tiny glow round its letters, its reach in");
    out.line("/// logical pixels and its opacity at the letters.");
    out.line(format!("pub const FOCUS_LABEL_NEAR: u16 = {};", focus.label_near));
    out.line(format!("pub const FOCUS_LABEL_GLOW: f32 = {:?};", focus.label_glow));
    out.blank();
    out.line("/// A focused control pressed by a key, at night: the lit glow this many times brighter.");
    out.line(format!("pub const FOCUS_PRESSED_GLOW: f32 = {:?};", focus.pressed_glow));
    out.blank();
    out.line("/// The band a picture keeps round itself inside its own box where its neighbours leave no more");
    out.line("/// room (a wallpaper thumbnail in its grid cell), in logical pixels. A scroll is not held to it:");
    out.line("/// it reaches past its box as far as the far glow.");
    out.line(format!("pub const FOCUS_OFFSET: u16 = {};", focus.offset));
    let tabs = &tokens.tabs;
    out.blank();
    out.line("/// The tabs' and a collapsible's rail of neon: its thickness at night and by day, in logical pixels,");
    out.line("/// drawn rounded half up to whole device pixels.");
    out.line(format!("pub const TABS_RAIL: u16 = {};", tabs.rail));
    out.line(format!("pub const TABS_RAIL_DAY: u16 = {};", tabs.rail_day));
    let banner = &tokens.banner;
    out.blank();
    out.line("/// A banner's and an error block's rail of neon, as the tabs' is given.");
    out.line(format!("pub const BANNER_RAIL: u16 = {};", banner.rail));
    out.line(format!("pub const BANNER_RAIL_DAY: u16 = {};", banner.rail_day));
    let spinner = &tokens.spinner;
    out.blank();
    out.line("/// The spinner: one turn of its lit arc in milliseconds, at a steady pace, and the arc's share of");
    out.line("/// the ring. It never breathes: a tube is lit or not.");
    out.line(format!("pub const SPINNER_TURN: u16 = {};", spinner.turn));
    out.line(format!("pub const SPINNER_ARC: f32 = {:?};", spinner.arc));
    lines_of_light(out, tokens);
    let icon_tile = &tokens.icon_tile;
    out.blank();
    out.line("/// An icon tile's app icon, measured once when it loads: its drawing's box is its pixels more");
    out.line("/// opaque than `ICON_TILE_INK`; it is a plate, filling the tile, when the box's short side is at");
    out.line("/// least `ICON_TILE_SQUARE` of its long one and its pixels more opaque than `ICON_TILE_OPAQUE`");
    out.line("/// cover at least `ICON_TILE_PLATE` of it, and a shape fitted inside the tile otherwise.");
    out.line(format!("pub const ICON_TILE_INK: f32 = {:?};", icon_tile.ink));
    out.line(format!("pub const ICON_TILE_OPAQUE: f32 = {:?};", icon_tile.opaque));
    out.line(format!("pub const ICON_TILE_SQUARE: f32 = {:?};", icon_tile.square));
    out.line(format!("pub const ICON_TILE_PLATE: f32 = {:?};", icon_tile.plate));
    out.blank();
    out.line("/// A neon tube striking: its brightness, 0 to 1, through even steps over `medium`.");
    out.line(format!(
        "pub const NEON_STRIKE: [f32; {}] = [{}];",
        tokens.neon.strike.len(),
        tokens
            .neon
            .strike
            .iter()
            .map(|v| format!("{v:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
}

/// The field's caret and the tabs' rail, each a line of neon.
fn lines_of_light(out: &mut Writer, tokens: &Tokens) {
    let caret = &tokens.caret;
    out.blank();
    out.line("/// A field's caret: its height in logical pixels, centred down the field.");
    out.line(format!("pub const CARET_HEIGHT: u16 = {};", caret.height));
    out.blank();
    out.line("/// The glow round a field's caret while you type: its reach in logical pixels and its opacity at");
    out.line("/// the caret's edge.");
    out.line(format!("pub const CARET_NEAR: u16 = {};", caret.near));
    out.line(format!("pub const CARET_GLOW: f32 = {:?};", caret.glow));
    let tabs = &tokens.tabs;
    out.blank();
    out.line("/// The rail of neon along the tabs' well, at night and by day, in logical pixels, drawn rounded");
    out.line("/// half up to whole device pixels.");
    out.line(format!("pub const TABS_RAIL: u16 = {};", tabs.rail));
    out.line(format!("pub const TABS_RAIL_DAY: u16 = {};", tabs.rail_day));
}

fn join(values: &[u16]) -> String {
    values.iter().map(u16::to_string).collect::<Vec<_>>().join(", ")
}

/// A closed enum with one `const fn` reading each variant's value.
struct Scale<'a> {
    doc: &'a str,
    name: &'a str,
    /// Variant name, its doc, its value as Rust.
    variants: Vec<(String, Option<String>, String)>,
    getter_doc: &'a str,
    getter: &'a str,
    ty: &'a str,
}

fn scale(out: &mut Writer, scale: &Scale<'_>) {
    out.blank();
    out.doc("", scale.doc);
    out.line("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
    out.line(format!("pub enum {} {{", scale.name));
    for (variant, doc, _) in &scale.variants {
        if let Some(doc) = doc {
            out.doc("    ", doc);
        }
        out.line(format!("    {variant},"));
    }
    out.line("}");
    out.blank();
    out.line(format!("impl {} {{", scale.name));
    out.line(format!("    /// Every {}.", camel_words(scale.name)));
    out.line(format!(
        "    pub const ALL: [{}; {}] = [",
        scale.name,
        scale.variants.len()
    ));
    for (variant, _, _) in &scale.variants {
        out.line(format!("        {}::{variant},", scale.name));
    }
    out.line("    ];");
    out.blank();
    out.doc("    ", scale.getter_doc);
    out.line(format!("    pub const fn {}(self) -> {} {{", scale.getter, scale.ty));
    out.line("        match self {");
    for (variant, _, value) in &scale.variants {
        out.line(format!("            {}::{variant} => {value},", scale.name));
    }
    out.line("        }");
    out.line("    }");
    out.line("}");
}

/// `IconSize` as `icon size`, for docs.
fn camel_words(name: &str) -> String {
    let mut words = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            words.push(' ');
        }
        words.push(c.to_ascii_lowercase());
    }
    words
}

fn lengths(out: &mut Writer, tokens: &Tokens) {
    scale(
        out,
        &Scale {
            doc: "A step of the spacing scale: gaps, paddings and insets.",
            name: "Space",
            variants: tokens
                .space
                .values
                .iter()
                .map(|v| (format!("S{v}"), None, v.to_string()))
                .collect(),
            getter_doc: "The step in logical pixels.",
            getter: "px",
            ty: "u16",
        },
    );
    let r = &tokens.radius;
    let mut radii: Vec<(String, Option<String>, String)> = vec![
        (
            "Small".into(),
            Some("Marks inside controls: the checkbox, a keycap, focus details, inline tags.".into()),
            format!("Some({})", r.small),
        ),
        (
            "Row".into(),
            Some("A row inside a small or a content box, the box's corner less its padding.".into()),
            format!("Some({})", r.row),
        ),
        (
            "Control".into(),
            Some("Everything clicked or typed in, and the small floating things: popovers, menus, toasts.".into()),
            format!("Some({})", r.control),
        ),
        (
            "Content".into(),
            Some("A content box inside a window or a panel: a card, a list well, a scroll panel, a dialog.".into()),
            format!("Some({})", r.content),
        ),
        (
            "Surface".into(),
            Some("The shell's big surfaces: panels, the window, the screen frame.".into()),
            format!("Some({})", r.surface),
        ),
    ];
    if tokens.radius.full {
        radii.push((
            "Full".into(),
            Some("Half the shape's shorter side: a pill, or a circle.".into()),
            "None".into(),
        ));
    }
    scale(
        out,
        &Scale {
            doc: "A corner radius, by the role of the shape it rounds. A radius between them is derived by nesting, never picked.",
            name: "Radius",
            variants: radii,
            getter_doc: "The radius in logical pixels, or `None` for [`Radius::Full`], which depends on the shape.",
            getter: "px",
            ty: "Option<u16>",
        },
    );
    scale(
        out,
        &Scale {
            doc: "An icon's size: the glyph's em box, which its ink sits inside with the font's own margin.",
            name: "IconSize",
            variants: tokens
                .icon
                .sizes
                .iter()
                .map(|v| (format!("S{v}"), None, v.to_string()))
                .collect(),
            getter_doc: "The size in logical pixels.",
            getter: "px",
            ty: "u16",
        },
    );
    out.blank();
    out.line("/// A row's icon beside a title over a subtitle: it spans both lines.");
    out.line(format!(
        "pub const TWO_LINE_ICON: IconSize = IconSize::S{};",
        tokens.icon.two_line
    ));
    scale(
        out,
        &Scale {
            doc: "A fixed dimension of a component.",
            name: "Size",
            variants: tokens
                .size
                .iter()
                .map(|(name, value)| (camel(name), None, value.to_string()))
                .collect(),
            getter_doc: "The dimension in logical pixels.",
            getter: "px",
            ty: "u16",
        },
    );
    size_off_grid(out, tokens);
}

/// `Size::off_grid`: the sizes `rules.off_grid` lets leave the grid.
fn size_off_grid(out: &mut Writer, tokens: &Tokens) {
    let off_grid: Vec<String> = tokens
        .rules
        .off_grid
        .iter()
        .filter_map(|token| token.strip_prefix("size."))
        .map(|name| format!("Size::{}", camel(name)))
        .collect();
    out.blank();
    out.line("impl Size {");
    out.line(
        "    /// Whether it may leave the grid: a mark centred on a moving point, a blur, or a measure set by eye.",
    );
    out.line("    pub const fn off_grid(self) -> bool {");
    if off_grid.is_empty() {
        out.line("        false");
    } else {
        matches_any(out, &off_grid);
    }
    out.line("    }");
    out.line("}");
}

/// `matches!(self, A | B)` in a `const fn`'s body, laid out as rustfmt lays it once it passes the
/// line width: the variants one to a line.
fn matches_any(out: &mut Writer, variants: &[String]) {
    let one_line = format!("        matches!(self, {})", variants.join(" | "));
    if one_line.chars().count() <= 120 {
        out.line(one_line);
        return;
    }
    out.line("        matches!(");
    out.line("            self,");
    for (index, variant) in variants.iter().enumerate() {
        if index == 0 {
            out.line(format!("            {variant}"));
        } else {
            out.line(format!("                | {variant}"));
        }
    }
    out.line("        )");
}

fn container(out: &mut Writer, tokens: &Tokens) {
    let steps = &tokens.container;
    out.blank();
    out.line("/// A page's or a panel's padding by its width: `(from, padding)`, each padding applying from its");
    out.line("/// width up, in logical pixels. Tailwind's container on its default breakpoints.");
    out.line(format!(
        "pub const CONTAINER: [(u16, Space); {}] = [{}];",
        steps.from.len(),
        steps
            .from
            .iter()
            .zip(&steps.padding)
            .map(|(from, padding)| format!("({from}, Space::S{padding})"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    scale(
        out,
        &Scale {
            doc: "An aspect ratio, a picture's box's before and after it loads or a surface's at its shortest or tallest.",
            name: "Aspect",
            variants: tokens
                .aspect
                .iter()
                .map(|(name, [w, h])| (camel(name), None, format!("[{w}, {h}]")))
                .collect(),
            getter_doc: "Width to height.",
            getter: "ratio",
            ty: "[u16; 2]",
        },
    );
}

fn contrast(out: &mut Writer, tokens: &Tokens) {
    out.blank();
    out.line("/// A colour role, by name, for the contrast pairs.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
    out.line("pub enum Role {");
    for role in tokens.color.source.keys() {
        out.line(format!("    {},", camel(role)));
    }
    out.line("}");
    out.blank();
    out.line("impl Role {");
    out.line("    /// The role's colour in `palette`.");
    out.line("    pub const fn of<C: Copy>(self, palette: &Palette<C>) -> C {");
    out.line("        match self {");
    for role in tokens.color.source.keys() {
        out.line(format!("            Role::{} => palette.{role},", camel(role)));
    }
    out.line("        }");
    out.line("    }");
    out.blank();
    out.line("    /// The role's name in `design/tokens.toml`.");
    out.line("    pub const fn name(self) -> &'static str {");
    out.line("        match self {");
    for role in tokens.color.source.keys() {
        out.line(format!("            Role::{} => {role:?},", camel(role)));
    }
    out.line("        }");
    out.line("    }");
    out.line("}");
    out.blank();
    out.line("/// The contrast a pair needs, by what the foreground is (WCAG 2.1 AA).");
    out.line("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
    out.line("pub enum Need {");
    out.line("    /// Body text and labels: 4.5:1.");
    out.line("    Text,");
    out.line("    /// Text of 24 px and up, or 19 px semibold and up: 3:1.");
    out.line("    LargeText,");
    out.line("    /// Icons, outlines and controls that carry meaning: 3:1.");
    out.line("    Graphic,");
    out.line("}");
    out.blank();
    out.line("/// A foreground role drawn on a background role, at an opacity or opaque.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq)]");
    out.line("pub struct ContrastPair {");
    out.line("    /// The role drawn on top: text, an icon, an outline.");
    out.line("    pub fg: Role,");
    out.line("    /// The role it is drawn on.");
    out.line("    pub bg: Role,");
    out.line("    /// The contrast it needs.");
    out.line("    pub need: Need,");
    out.line("    /// The opacity the foreground is drawn at, or opaque.");
    out.line("    pub opacity: Option<Opacity>,");
    out.line("    /// Where the pair is drawn.");
    out.line("    pub purpose: &'static str,");
    out.line("}");
    out.blank();
    out.line("/// Every foreground role the front ends draw on a background role, and the contrast it needs.");
    out.line("/// The pairs of the state model's derived roles aren't built here yet.");
    let pairs: Vec<_> = tokens
        .contrast
        .pairs
        .iter()
        .filter(|pair| {
            [&pair.fg, &pair.bg]
                .iter()
                .all(|role| tokens.color.source.contains_key(*role))
        })
        .collect();
    out.line(format!("pub const CONTRAST: [ContrastPair; {}] = [", pairs.len()));
    for pair in pairs {
        let need = match pair.need {
            crate::model::Need::Text => "Text",
            crate::model::Need::LargeText => "LargeText",
            crate::model::Need::Graphic => "Graphic",
        };
        let opacity = pair
            .opacity
            .as_ref()
            .map_or_else(|| "None".to_string(), |o| format!("Some(Opacity::{})", camel(o)));
        out.line("    ContrastPair {");
        out.line(format!("        fg: Role::{},", camel(&pair.fg)));
        out.line(format!("        bg: Role::{},", camel(&pair.bg)));
        out.line(format!("        need: Need::{need},"));
        out.line(format!("        opacity: {opacity},"));
        out.line(format!("        purpose: {:?},", pair.purpose));
        out.line("    },");
    }
    out.line("];");
}

fn types(out: &mut Writer, tokens: &Tokens) {
    let families = &tokens.font.family;
    scale(
        out,
        &Scale {
            doc: "A type family, by the role it plays.",
            name: "Family",
            variants: Family::ALL
                .iter()
                .map(|&family| {
                    (
                        family_variant(family).into(),
                        None,
                        format!("{:?}", families.name(family)),
                    )
                })
                .collect(),
            getter_doc: "The family's name, as its font files spell it.",
            getter: "name",
            ty: "&'static str",
        },
    );
    scale(
        out,
        &Scale {
            doc: "A font weight.",
            name: "Weight",
            variants: Weight::ALL
                .iter()
                .map(|&weight| {
                    let (variant, value) = match weight {
                        Weight::Light => ("Light", 300),
                        Weight::Regular => ("Regular", 400),
                        Weight::Medium => ("Medium", 500),
                        Weight::Semibold => ("Semibold", 600),
                    };
                    (variant.into(), None, value.to_string())
                })
                .collect(),
            getter_doc: "The weight on CSS's 100 to 900 scale.",
            getter: "value",
            ty: "u16",
        },
    );

    // Largest first, so the enum reads like the type scale.
    let mut styles: Vec<_> = tokens.types.iter().collect();
    styles.sort_by_key(|(name, style)| (std::cmp::Reverse(style.size), std::cmp::Reverse(style.line), *name));
    let variant = |name: &String| camel(name);
    out.blank();
    out.line("/// A type style: what a piece of text is drawn with.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
    out.line("pub enum Type {");
    for (name, style) in &styles {
        out.doc("    ", &style.purpose);
        out.line(format!("    {},", variant(name)));
    }
    out.line("}");
    out.blank();
    out.line("impl Type {");
    out.line("    /// Every type style, largest first.");
    out.line(format!("    pub const ALL: [Type; {}] = [", styles.len()));
    for (name, _) in &styles {
        out.line(format!("        Type::{},", variant(name)));
    }
    out.line("    ];");
    let getters: [(&str, &str, &str); 6] = [
        ("The font size in logical pixels.", "size", "u16"),
        ("The line height in logical pixels.", "line", "u16"),
        (
            "The icon that sits beside the style on its line: a component takes its icon's size from here.",
            "icon",
            "IconSize",
        ),
        ("The weight.", "weight", "Weight"),
        ("The family.", "family", "Family"),
        ("The style's name, as the tokens spell it.", "name", "&'static str"),
    ];
    for (doc, getter, ty) in getters {
        out.blank();
        out.doc("    ", doc);
        out.line(format!("    pub const fn {getter}(self) -> {ty} {{"));
        out.line("        match self {");
        for (name, style) in &styles {
            let value = match getter {
                "size" => style.size.to_string(),
                "line" => style.line.to_string(),
                "icon" => format!("IconSize::S{}", style.icon),
                "weight" => format!("Weight::{}", weight_variant(style.weight)),
                "family" => format!("Family::{}", family_variant(style.family)),
                _ => format!("{name:?}"),
            };
            out.line(format!("            Type::{} => {value},", variant(name)));
        }
        out.line("        }");
        out.line("    }");
    }
    tabular(out, &styles);
    out.line("}");
}

/// `Type::tabular`: whether a style's figures are all one width.
fn tabular(out: &mut Writer, styles: &[(&String, &TypeStyle)]) {
    out.blank();
    out.doc(
        "    ",
        "Whether its figures are tabular (OpenType `tnum`), all one width. iced's own text has no font features and \
         draws them proportional; a component showing a number that changes in place shapes it itself.",
    );
    out.line("    pub const fn tabular(self) -> bool {");
    let tabular: Vec<String> = styles
        .iter()
        .filter(|(_, style)| style.tabular)
        .map(|(name, _)| format!("Type::{}", camel(name)))
        .collect();
    if tabular.is_empty() {
        out.line("        false");
    } else {
        matches_any(out, &tabular);
    }
    out.line("    }");
}

fn family_variant(family: Family) -> &'static str {
    match family {
        Family::Sans => "Sans",
        Family::Mono => "Mono",
        Family::Jp => "Jp",
    }
}

fn weight_variant(weight: Weight) -> &'static str {
    match weight {
        Weight::Light => "Light",
        Weight::Regular => "Regular",
        Weight::Medium => "Medium",
        Weight::Semibold => "Semibold",
    }
}

fn motion(out: &mut Writer, tokens: &Tokens) {
    let mut durations: Vec<_> = tokens.duration.iter().collect();
    durations.sort_by_key(|(name, duration)| (duration.ms, *name));
    scale(
        out,
        &Scale {
            doc: "How long an animation runs. Each picks the duration for what it is, never by feel; the \
                  speed setting scales them all.",
            name: "Duration",
            variants: durations
                .into_iter()
                .map(|(name, d)| (camel(name), Some(d.purpose.clone()), d.ms.to_string()))
                .collect(),
            getter_doc: "The duration in milliseconds, at speed 1.",
            getter: "ms",
            ty: "u32",
        },
    );
    scale(
        out,
        &Scale {
            doc: "An easing curve.",
            name: "Easing",
            variants: tokens
                .easing
                .iter()
                .map(|(name, e)| {
                    let [x1, y1, x2, y2] = e.curve;
                    (
                        camel(name),
                        Some(e.purpose.clone()),
                        format!("[{x1:?}, {y1:?}, {x2:?}, {y2:?}]"),
                    )
                })
                .collect(),
            getter_doc: "The curve as a CSS cubic bézier: x1, y1, x2, y2.",
            getter: "curve",
            ty: "[f32; 4]",
        },
    );
}

fn surfaces(out: &mut Writer, tokens: &Tokens) {
    scale(
        out,
        &Scale {
            doc: "An opacity laid over a colour role.",
            name: "Opacity",
            variants: tokens
                .opacity
                .iter()
                .map(|(name, value)| (camel(name), None, format!("{value:?}")))
                .collect(),
            getter_doc: "The opacity, 0 to 1.",
            getter: "value",
            ty: "f32",
        },
    );
    scale(
        out,
        &Scale {
            doc: "A scale factor a surface is drawn at, round its middle, while it comes or goes.",
            name: "ScaleFactor",
            variants: tokens
                .scale
                .iter()
                .map(|(name, value)| (camel(name), None, format!("{value:?}")))
                .collect(),
            getter_doc: "The share of the surface's size, above 0.",
            getter: "value",
            ty: "f32",
        },
    );
    out.blank();
    out.line("impl Opacity {");
    out.line("    /// The opacity's name in `design/tokens.toml`.");
    out.line("    pub const fn name(self) -> &'static str {");
    out.line("        match self {");
    for name in tokens.opacity.keys() {
        out.line(format!("            Opacity::{} => {name:?},", camel(name)));
    }
    out.line("        }");
    out.line("    }");
    out.line("}");
    out.blank();
    out.line("/// A shadow: offset down and blur in logical pixels, and its opacity.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
    out.line("pub enum Shadow {");
    for name in tokens.shadow.keys() {
        out.line(format!("    {},", camel(name)));
    }
    out.line("}");
    out.blank();
    out.line("impl Shadow {");
    let getters: [(&str, &str, &str); 4] = [
        ("How far down the shadow falls, in logical pixels.", "y", "u16"),
        ("The blur radius in logical pixels.", "blur", "u16"),
        ("The opacity, 0 to 1.", "opacity", "f32"),
        (
            "The opacity in light mode, 0 to 1: `opacity` unless light mode has its own.",
            "light_opacity",
            "f32",
        ),
    ];
    for (i, (doc, getter, ty)) in getters.into_iter().enumerate() {
        if i > 0 {
            out.blank();
        }
        out.line(format!("    /// {doc}"));
        out.line(format!("    pub const fn {getter}(self) -> {ty} {{"));
        out.line("        match self {");
        for (name, shadow) in &tokens.shadow {
            let value = match getter {
                "y" => shadow.y.to_string(),
                "blur" => shadow.blur.to_string(),
                "opacity" => format!("{:?}", shadow.opacity),
                _ => format!("{:?}", shadow.light_opacity.unwrap_or(shadow.opacity)),
            };
            out.line(format!("            Shadow::{} => {value},", camel(name)));
        }
        out.line("        }");
        out.line("    }");
    }
    out.line("}");
    elevation(out, tokens);
}

/// A getter of [`ElevationLayer`]: its doc, its signature, its type and its value for a layer.
type Getter = (&'static str, &'static str, &'static str, fn(&Layer) -> String);

/// `base` plus `per` for every step, as Rust, without the terms that add or multiply nothing,
/// which clippy refuses.
fn grown(base: u16, per: u16) -> String {
    match (base, per) {
        (base, 0) => base.to_string(),
        (0, 1) => "step".to_string(),
        (0, per) => format!("step * {per}"),
        (base, 1) => format!("{base} + step"),
        (base, per) => format!("{base} + step * {per}"),
    }
}

/// The ladder: its steps, the night's lift, the rim and the two layers each step casts.
fn elevation(out: &mut Writer, tokens: &Tokens) {
    let elevation = &tokens.elevation;
    out.blank();
    out.line("/// The steps a part rises to over its plane's surface, step 0.");
    out.line(format!("pub const ELEVATION_STEPS: u16 = {};", elevation.steps));
    out.blank();
    out.line("/// How many container roles above its day one a raised part sits at night.");
    out.line(format!(
        "pub const ELEVATION_LIGHTER_AT_NIGHT: u16 = {};",
        elevation.lighter_at_night
    ));
    out.blank();
    out.line("/// The rim's opacity of the colour of a raised part's words, at night.");
    out.line(format!("pub const ELEVATION_RIM: f32 = {:?};", elevation.rim));
    out.blank();
    out.line("/// The rim's opacity by day.");
    out.line(format!(
        "pub const ELEVATION_LIGHT_RIM: f32 = {:?};",
        elevation.light_rim
    ));
    out.blank();
    out.line("/// One of the two layers of the `shadow` role every step of the ladder casts.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
    out.line("pub enum ElevationLayer {");
    out.line("    /// Tight, the same at every step: it keeps the edge crisp.");
    out.line("    Contact,");
    out.line("    /// Falling further and softer with each step.");
    out.line("    Ambient,");
    out.line("}");
    out.blank();
    out.line("impl ElevationLayer {");
    let layers = [("Contact", &elevation.contact), ("Ambient", &elevation.ambient)];
    let getters: [Getter; 4] = [
        (
            "How far down the layer falls at `step`, in logical pixels.",
            "y(self, step: u16)",
            "u16",
            |layer| grown(layer.y, layer.y_step),
        ),
        (
            "The layer's blur radius at `step`, in logical pixels.",
            "blur(self, step: u16)",
            "u16",
            |layer| grown(layer.blur, layer.blur_step),
        ),
        ("The opacity at night, 0 to 1.", "opacity(self)", "f32", |layer| {
            format!("{:?}", layer.opacity)
        }),
        ("The opacity by day, 0 to 1.", "light_opacity(self)", "f32", |layer| {
            format!("{:?}", layer.light_opacity)
        }),
    ];
    for (i, (doc, signature, ty, value)) in getters.into_iter().enumerate() {
        if i > 0 {
            out.blank();
        }
        out.line(format!("    /// {doc}"));
        out.line(format!("    pub const fn {signature} -> {ty} {{"));
        out.line("        match self {");
        for (name, layer) in layers {
            out.line(format!("            ElevationLayer::{name} => {},", value(layer)));
        }
        out.line("        }");
        out.line("    }");
    }
    out.line("}");
}

fn colors(out: &mut Writer, tokens: &Tokens) {
    let colors = &tokens.color;
    out.blank();
    out.line("/// An opaque colour.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
    out.line("pub struct Rgb {");
    out.line("    pub r: u8,");
    out.line("    pub g: u8,");
    out.line("    pub b: u8,");
    out.line("}");
    out.blank();
    out.line("/// Light or dark.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
    out.line("pub enum Mode {");
    out.line("    Light,");
    out.line("    Dark,");
    out.line("}");
    out.blank();
    out.line("/// Every colour role. At runtime matugen derives them from the wallpaper; [`DARK`] and [`LIGHT`]");
    out.line("/// are the fallback, from the default wallpaper.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq)]");
    out.line("pub struct Palette<C = Rgb> {");
    for (role, source) in &colors.source {
        if source.is_empty() {
            out.line("    /// Ours: the same whatever the wallpaper.");
        } else {
            out.line(format!("    /// matugen's `{source}`."));
        }
        out.line(format!("    pub {role}: C,"));
    }
    out.line("}");
    out.blank();
    out.line("impl<C: Copy> Palette<C> {");
    out.line("    /// The same roles, each colour passed through `f`.");
    out.line("    pub fn map<D>(self, f: impl Fn(C) -> D) -> Palette<D> {");
    out.line("        Palette {");
    for role in colors.source.keys() {
        out.line(format!("            {role}: f(self.{role}),"));
    }
    out.line("        }");
    out.line("    }");
    out.line("}");
    palette(out, "DARK", "The dark fallback palette.", &colors.dark);
    palette(out, "LIGHT", "The light fallback palette.", &colors.light);
    out.blank();
    out.line("/// The fallback palette of `mode`.");
    out.line("pub const fn palette(mode: Mode) -> Palette {");
    out.line("    match mode {");
    out.line("        Mode::Light => LIGHT,");
    out.line("        Mode::Dark => DARK,");
    out.line("    }");
    out.line("}");
    out.blank();
    out.line("/// A role computed from another role of whichever palette is drawn, so it follows the wallpaper:");
    out.line("/// `tone` taken `white` of the way to white.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq)]");
    out.line("pub struct Derived {");
    out.line("    pub tone: Role,");
    out.line("    pub white: f32,");
    out.line("}");
    out.blank();
    out.line("/// A role computed from another role of whichever palette is drawn, so it follows the wallpaper:");
    out.line("/// `tone` taken `black` of the way to black.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq)]");
    out.line("pub struct Darkened {");
    out.line("    pub tone: Role,");
    out.line("    pub black: f32,");
    out.line("}");
    out.blank();
    for (role, derived) in &colors.derived {
        let Some((toward, t)) = derived.toward() else { continue };
        let (kind, field) = match toward {
            Toward::White => ("Derived", "white"),
            Toward::Black => ("Darkened", "black"),
        };
        out.blank();
        out.line(format!("/// `{}` taken {t:?} of the way to {field}.", derived.tone()));
        out.line(format!(
            "pub const {}: {kind} = {kind} {{ tone: Role::{}, {field}: {t:?} }};",
            role.to_uppercase(),
            camel(derived.tone()),
        ));
    }
    recipes(out, tokens);
}

/// The derived roles each toolkit computes from the live palette by their recipes
/// ([`crate::model::Colors::is_live_recipe`]), as `Recipe` constants.
fn recipes(out: &mut Writer, tokens: &Tokens) {
    let colors = &tokens.color;
    recipe_types(out);
    out.blank();
    out.line("/// Every role given by a [`Recipe`], by its name in `design/tokens.toml`.");
    out.line("pub const RECIPES: &[(&str, &Recipe)] = &[");
    for role in colors.derived.keys().filter(|role| colors.is_live_recipe(role)) {
        out.line(format!("    ({role:?}, &{}),", role.to_uppercase()));
    }
    out.line("];");
    for (role, derived) in &colors.derived {
        if !colors.is_live_recipe(role) {
            continue;
        }
        out.blank();
        out.line(format!("/// `{role}` by its recipe in each mode."));
        out.line(format!("pub const {}: Recipe = Recipe {{", role.to_uppercase()));
        for mode in [Mode::Dark, Mode::Light] {
            let recipe = derived.in_mode(mode);
            let (name, white, black) = match (&recipe.mix, recipe.way()) {
                (Some(mix), Some((Toward::White, t))) => (mix, t, 0.0),
                (Some(mix), Some((Toward::Black, t))) => (mix, 0.0, t),
                _ => (recipe.from.as_ref().unwrap_or(role), 0.0, 0.0),
            };
            let base = base_of(colors, name);
            let at = recipe
                .at_lightness
                .map_or_else(|| "None".to_owned(), |at| format!("Some({at:?})"));
            out.line(format!(
                "    {}: Step {{",
                if mode == Mode::Dark { "dark" } else { "light" }
            ));
            out.line(format!("        base: {base},"));
            out.line(format!("        white: {white:?},"));
            out.line(format!("        black: {black:?},"));
            out.line(format!("        oklch: {},", recipe.moves_oklch()));
            out.line(format!("        at_lightness: {at},"));
            out.line(format!("        lightness: {:?},", recipe.lightness.unwrap_or(1.0)));
            out.line(format!("        lighter: {:?},", recipe.lighter.unwrap_or(0.0)));
            out.line(format!("        darker: {:?},", recipe.darker.unwrap_or(0.0)));
            out.line(format!("        chroma: {:?},", recipe.chroma.unwrap_or(1.0)));
            let over = match (&recipe.over, &recipe.opacity) {
                (Some(under), Some(opacity)) => format!(
                    "Some(Over {{ under: {}, opacity: {:?} }})",
                    base_of(colors, under),
                    colors.opacities.get(opacity).copied().unwrap_or(1.0)
                ),
                _ => "None".to_owned(),
            };
            out.line(format!("        over: {over},"));
            match &recipe.text_on {
                Some(on) => {
                    out.line("        text_on: &[");
                    for bg in on {
                        out.line(format!("            {},", base_of(colors, bg)));
                    }
                    out.line("        ],");
                }
                None => out.line("        text_on: &[],"),
            }
            out.line(format!("        minimum: {:?},", colors.fit_minimum(role, mode)));
            out.line("    },");
        }
        out.line("};");
    }
}

/// The types the recipes are written in: `Base`, `Over`, `Step` and `Recipe`.
fn recipe_types(out: &mut Writer) {
    out.blank();
    out.line("/// Where a [`Step`] starts.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq)]");
    out.line("pub enum Base {");
    out.line("    /// A palette role.");
    out.line("    Role(Role),");
    out.line("    /// A role taken toward white.");
    out.line("    Derived(Derived),");
    out.line("    /// A role taken toward black.");
    out.line("    Darkened(Darkened),");
    out.line("    /// Another recipe's role.");
    out.line("    Recipe(&'static Recipe),");
    out.line("}");
    out.blank();
    out.line("/// A role a recipe lays its colour over, and the opacity it lays it at.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq)]");
    out.line("pub struct Over {");
    out.line("    pub under: Base,");
    out.line("    pub opacity: f32,");
    out.line("}");
    out.blank();
    out.line("/// A derived role's recipe in one mode: its base taken `white` of the way to white and `black`");
    out.line("/// of the way to black in sRGB; then, when `oklch`, its OKLCH lightness set to `at_lightness`,");
    out.line("/// multiplied by `lightness`, raised by `lighter` and lowered by `darker`, and its chroma");
    out.line("/// multiplied by `chroma`, fitted back into sRGB by lowering the chroma alone; then laid `over`");
    out.line("/// another role as it is seen there; last, its lightness moved only as far as it takes to hold");
    out.line("/// `minimum` as text on every role of `text_on`.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq)]");
    out.line("pub struct Step {");
    out.line("    pub base: Base,");
    out.line("    pub white: f32,");
    out.line("    pub black: f32,");
    out.line("    pub oklch: bool,");
    out.line("    pub at_lightness: Option<f32>,");
    out.line("    pub lightness: f32,");
    out.line("    pub lighter: f32,");
    out.line("    pub darker: f32,");
    out.line("    pub chroma: f32,");
    out.line("    pub over: Option<Over>,");
    out.line("    pub text_on: &'static [Base],");
    out.line("    pub minimum: f32,");
    out.line("}");
    out.blank();
    out.line("/// A role computed from whichever palette is drawn by its recipe in each mode, so it follows the");
    out.line("/// wallpaper.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq)]");
    out.line("pub struct Recipe {");
    out.line("    pub dark: Step,");
    out.line("    pub light: Step,");
    out.line("}");
}

/// Where a recipe reads `name` from, as a `Base`: the palette, another recipe, or a mix.
fn base_of(colors: &Colors, name: &str) -> String {
    if colors.source.contains_key(name) {
        format!("Base::Role(Role::{})", camel(name))
    } else if colors.is_live_recipe(name) {
        format!("Base::Recipe(&{})", name.to_uppercase())
    } else {
        match colors.derived.get(name).and_then(Derived::toward) {
            Some((Toward::Black, _)) => format!("Base::Darkened({})", name.to_uppercase()),
            _ => format!("Base::Derived({})", name.to_uppercase()),
        }
    }
}

fn palette(out: &mut Writer, name: &str, doc: &str, roles: &BTreeMap<String, Rgb>) {
    out.blank();
    out.line(format!("/// {doc}"));
    out.line(format!("pub const {name}: Palette = Palette {{"));
    for (role, rgb) in roles {
        out.line(format!(
            "    {role}: Rgb {{ r: 0x{:02x}, g: 0x{:02x}, b: 0x{:02x} }},",
            rgb.r, rgb.g, rgb.b
        ));
    }
    out.line("};");
}

fn symbols(out: &mut Writer, tokens: &Tokens) {
    out.blank();
    out.line("/// A symbol of KubaOS Symbols, by the Material Symbols name it replaces. Its drawing is an SVG on a");
    out.line("/// 24 unit grid with a 2 unit stroke, in `assets/symbols/`.");
    out.line("#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]");
    out.line("pub enum Icon {");
    for (name, symbol) in &tokens.symbols {
        match (&symbol.tabler, &symbol.drawn) {
            (Some(tabler), _) => out.line(format!("    /// Tabler's `{tabler}`.")),
            (None, Some(drawn)) => out.doc("    ", &format!("Ours: {drawn}.")),
            (None, None) => {}
        }
        out.line(format!("    {},", camel(name)));
    }
    out.line("}");
    out.blank();
    // The module is included from `OUT_DIR`, which a relative path in `include_str!` would be from.
    out.line("/// The drawing of the symbol `$name`, from `kubaos-ui`'s `assets/symbols`.");
    out.line("macro_rules! drawing {");
    out.line("    ($name:literal) => {");
    out.line("        include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/assets/symbols/\", $name, \".svg\"))");
    out.line("    };");
    out.line("}");
    out.blank();
    out.line("impl Icon {");
    out.line("    /// Every symbol.");
    out.line(format!("    pub const ALL: [Icon; {}] = [", tokens.symbols.len()));
    for name in tokens.symbols.keys() {
        out.line(format!("        Icon::{},", camel(name)));
    }
    out.line("    ];");
    out.blank();
    out.line("    /// The symbol's name, the Material Symbols name it replaces.");
    out.line("    pub const fn name(self) -> &'static str {");
    out.line("        match self {");
    for name in tokens.symbols.keys() {
        out.line(format!("            Icon::{} => {name:?},", camel(name)));
    }
    out.line("        }");
    out.line("    }");
    out.blank();
    out.line("    /// The Tabler icon it is, or `None` for one of ours.");
    out.line("    pub const fn tabler(self) -> Option<&'static str> {");
    out.line("        match self {");
    for (name, symbol) in &tokens.symbols {
        let value = symbol
            .tabler
            .as_ref()
            .map_or_else(|| "None".to_string(), |t| format!("Some({t:?})"));
        out.line(format!("            Icon::{} => {value},", camel(name)));
    }
    out.line("        }");
    out.line("    }");
    out.blank();
    out.line("    /// The drawing, an SVG whose stroke width is `SYMBOL_STROKE`.");
    out.line("    pub const fn svg(self) -> &'static str {");
    out.line("        match self {");
    for name in tokens.symbols.keys() {
        out.line(format!("            Icon::{} => drawing!(\"{name}\"),", camel(name)));
    }
    out.line("        }");
    out.line("    }");
    out.line("}");
}

#[cfg(test)]
mod tests;
