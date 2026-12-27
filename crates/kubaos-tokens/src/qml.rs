//! The QML copies of the tokens, in `KubaOS.Components`: `Tokens.qml`, a singleton holding every
//! value by its name in `design/tokens.toml`, and `Symbols.qml`, the symbols' drawings.
//!
//! Names stay as the tokens spell them (`Tokens.size.control_md`, `Tokens.color.on_primary`): QML
//! reads a property named `onPrimary` as a signal handler, and one spelling in every toolkit is
//! easier to find than two.
//!
//! # Owns
//!
//! - The two files' text: the values, the fallback palettes, the live colour roles over them, and
//!   each symbol's SVG.
//!
//! # Not here
//!
//! - Drawing with them: the components of `KubaOS.Components`, and its `Look` singleton for alpha,
//!   nesting and device pixels.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use crate::contrast::Mode;
use crate::model::Derived;
use crate::model::Family;
use crate::model::Mark;
use crate::model::Rgb;
use crate::model::Tokens;
use crate::model::Tone;
use crate::model::Toward;
use crate::model::Weight;
use crate::rust::wrap;
use crate::target::BUILT_HEADER;
use crate::target::Kept;
use crate::target::Target;

/// Where the symbols' drawings are, relative to the repo's root.
const SYMBOLS: &str = "crates/kubaos-ui/assets/symbols";

/// A pill's radius: larger than any shape, which a `Rectangle` clamps to half its shorter side.
const PILL: u16 = 4096;

/// `qml/KubaOS/Components/Tokens.qml`.
#[derive(Debug)]
pub struct QmlTokens;

/// `qml/KubaOS/Components/Symbols.qml`.
#[derive(Debug)]
pub struct QmlSymbols;

impl Target for QmlTokens {
    fn path(&self) -> &'static str {
        "qml/KubaOS/Components/Tokens.qml"
    }

    fn kept(&self) -> Kept {
        Kept::Built
    }

    fn render(&self, tokens: &Tokens, _root: &Path) -> io::Result<String> {
        let mut out = Writer::default();
        header(&mut out);
        out.line("// The design tokens, every one by its name in `design/tokens.toml`: lengths, type styles,");
        out.line("// durations, curves, opacities, shadows and colour roles. The colour roles follow `mode`, and");
        out.line("// matugen's colours from the wallpaper once the host sets `matugen`.");
        out.line("QtObject {");
        out.line("    id: tokens");
        out.blank();
        out.line("    // `dark` or `light`: the fallback palette the roles start from.");
        out.line("    property string mode: \"dark\"");
        out.line("    // matugen's colours by matugen's names, as `colors.json` holds them; null for the fallback");
        out.line("    // alone.");
        out.line("    property var matugen: null");
        rules(&mut out, tokens);
        lights(&mut out, tokens);
        icon_tile(&mut out, tokens);
        lengths(&mut out, tokens);
        container(&mut out, tokens);
        types(&mut out, tokens);
        motion(&mut out, tokens);
        surfaces(&mut out, tokens);
        colors(&mut out, tokens);
        out.line("}");
        Ok(out.text)
    }
}

impl Target for QmlSymbols {
    fn path(&self) -> &'static str {
        "qml/KubaOS/Components/Symbols.qml"
    }

    fn kept(&self) -> Kept {
        Kept::Built
    }

    fn render(&self, tokens: &Tokens, root: &Path) -> io::Result<String> {
        let mut out = Writer::default();
        header(&mut out);
        out.line("// KubaOS Symbols' drawings, by the Material Symbols name each replaces: an SVG on a 24 unit");
        out.line("// grid whose `stroke-width=\"2\"` and every `currentColor` `Icon` replaces with the stroke for its");
        out.line("// size and scale and its colour.");
        out.line("QtObject {");
        out.line("    readonly property var svg: ({");
        let last = tokens.symbols.len().saturating_sub(1);
        for (index, name) in tokens.symbols.keys().enumerate() {
            let path = root.join(SYMBOLS).join(format!("{name}.svg"));
            let drawing = minify(&fs::read_to_string(&path)?);
            recolourable(&drawing)
                .map_err(|why| io::Error::new(io::ErrorKind::InvalidData, format!("{}: {why}", path.display())))?;
            let comma = if index == last { "" } else { "," };
            out.line(format!("            {name}: {drawing:?}{comma}"));
        }
        out.line("        })");
        out.line("}");
        Ok(out.text)
    }
}

/// The text `Icon` replaces in every drawing: the stroke for its size and scale, and its colour.
const STROKE: &str = "stroke-width=\"2\"";
const COLOUR: &str = "currentColor";

/// Whether `Icon` can restroke and recolour `svg`: it sets one stroke for the whole drawing, so
/// `STROKE` is there exactly once, and it recolours every `COLOUR`, a filled shape's too, so there
/// is at least one.
fn recolourable(svg: &str) -> Result<(), String> {
    let strokes = svg.matches(STROKE).count();
    if strokes != 1 {
        return Err(format!("has {strokes} `{STROKE}`, and `Icon` replaces exactly one"));
    }
    if !svg.contains(COLOUR) {
        return Err(format!("has no `{COLOUR}` for `Icon` to recolour"));
    }
    Ok(())
}

/// `svg` on one line: no comments, no Tabler class names, one space wherever there was any.
fn minify(svg: &str) -> String {
    let mut text = svg.to_owned();
    while let Some(start) = text.find("<!--") {
        let end = text[start..].find("-->").map_or(text.len(), |at| start + at + 3);
        text.replace_range(start..end, "");
    }
    while let Some(start) = text.find(" class=\"") {
        let value = start + " class=\"".len();
        let end = text[value..].find('"').map_or(text.len(), |at| value + at + 1);
        text.replace_range(start..end, "");
    }
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("> <", "><")
        .replace(" >", ">")
}

/// A file's text, built line by line.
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

    fn comment(&mut self, indent: &str, text: &str) {
        for line in wrap(text, 100 - indent.len() - 3) {
            self.line(format!("{indent}// {line}"));
        }
    }

    /// `name: { … }`, a group of read-only values.
    fn group(&mut self, indent: &str, comment: Option<&str>, name: &str, body: impl FnOnce(&mut Writer)) {
        self.blank();
        if let Some(comment) = comment {
            self.comment(indent, comment);
        }
        self.line(format!("{indent}readonly property QtObject {name}: QtObject {{"));
        body(self);
        self.line(format!("{indent}}}"));
    }
}

fn header(out: &mut Writer) {
    for line in BUILT_HEADER {
        out.line(format!("// {line}"));
    }
    out.blank();
    out.line("pragma Singleton");
    out.blank();
    out.line("import QtQuick");
    out.blank();
}

/// A number as QML writes it: `1`, `0.25`.
pub(crate) fn number(value: f32) -> String {
    let text = format!("{value:?}");
    text.strip_suffix(".0").map_or(text.clone(), str::to_owned)
}

fn rules(out: &mut Writer, tokens: &Tokens) {
    let rules = &tokens.rules;
    out.group("    ", None, "rules", |out| {
        out.comment(
            "        ",
            "Every spacing, size, radius, icon size, line height and shadow is a multiple of this, in logical pixels.",
        );
        out.line(format!("        readonly property int grid: {}", rules.grid));
        out.line("        // The only font sizes, in logical pixels.");
        let sizes: Vec<String> = rules.font_sizes.iter().map(u16::to_string).collect();
        out.line(format!(
            "        readonly property list<int> font_sizes: [{}]",
            sizes.join(", ")
        ));
        out.line("        // The display scales every length lands on whole device pixels at.");
        let scales: Vec<String> = rules.scales.iter().map(|&s| number(s)).collect();
        out.line(format!(
            "        readonly property list<real> scales: [{}]",
            scales.join(", ")
        ));
    });
    let stroke = &tokens.stroke;
    out.group("    ", None, "stroke", |out| {
        out.line("        // A hairline's width in device pixels, at every scale.");
        out.line(format!(
            "        readonly property int hairline_device_px: {}",
            stroke.hairline_device_px
        ));
        out.comment(
            "        ",
            "The spinner's, a field's caret's and a partial checkbox's stroke in logical pixels, drawn rounded half up to whole device pixels.",
        );
        out.line(format!("        readonly property int thin: {}", stroke.thin));
        out.comment(
            "        ",
            "A symbol's stroke on its 24 unit grid, drawn scaled to the symbol's size, then rounded half up to whole device pixels.",
        );
        out.line(format!("        readonly property int symbol: {}", stroke.symbol));
    });
    let focus = &tokens.focus;
    out.group(
        "    ",
        Some("The neon focus: the focused control's edge lit as a tube, its glow outside it."),
        "focus",
        |out| {
            out.comment(
                "        ",
                "The tube's width on the control's edge in logical pixels, drawn rounded half up to whole device pixels.",
            );
            out.line(format!("        readonly property real tube: {}", number(focus.tube)));
            out.line("        // The near glow's reach outside the tube in logical pixels, and its opacity at the tube.");
            out.line(format!("        readonly property int near: {}", focus.near));
            out.line(format!(
                "        readonly property real near_opacity: {}",
                number(focus.near_opacity)
            ));
            out.line("        // The far, faint glow's reach and its opacity at the tube.");
            out.line(format!("        readonly property int far: {}", focus.far));
            out.line(format!(
                "        readonly property real far_opacity: {}",
                number(focus.far_opacity)
            ));
            out.comment(
                "        ",
                "Content drawn in its tone, lit (a Text button's label and symbol): a faint near glow round its letters and strokes, its reach in logical pixels and its opacity at the content.",
            );
            out.line(format!("        readonly property int content_near: {}", focus.content_near));
            out.line(format!(
                "        readonly property real content_glow: {}",
                number(focus.content_glow)
            ));
            out.comment(
                "        ",
                "A lit label on a fill (a Filled button's, at night): a tiny glow round its letters, its reach in logical pixels and its opacity at the letters.",
            );
            out.line(format!("        readonly property int label_near: {}", focus.label_near));
            out.line(format!("        readonly property real label_glow: {}", number(focus.label_glow)));
            out.line("        // A focused control pressed by a key, at night: the lit glow this many times brighter.");
            out.line(format!(
                "        readonly property real pressed_glow: {}",
                number(focus.pressed_glow)
            ));
            out.comment(
                "        ",
                "The band a picture keeps round itself inside its own box where its neighbours leave no more room (a wallpaper thumbnail in its grid cell), in logical pixels. A scroll is not held to it: it reaches past its box as far as the far glow.",
            );
            out.line(format!("        readonly property int offset: {}", focus.offset));
        },
    );
}

/// What turns and strikes: the spinner and a neon tube.
fn lights(out: &mut Writer, tokens: &Tokens) {
    let spinner = &tokens.spinner;
    out.group(
        "    ",
        Some("The spinner: a lit arc running round its unlit ring, at a steady pace. It never breathes."),
        "spinner",
        |out| {
            out.line("        // One turn of the arc, in milliseconds.");
            out.line(format!("        readonly property int turn: {}", spinner.turn));
            out.line("        // The arc's length, as a share of the ring.");
            out.line(format!("        readonly property real arc: {}", number(spinner.arc)));
        },
    );
    lines_of_light(out, tokens);
    out.group("    ", None, "neon", |out| {
        out.line("        // A neon tube striking: its brightness, 0 to 1, through even steps over `medium`.");
        let steps: Vec<String> = tokens.neon.strike.iter().map(|&v| number(v)).collect();
        out.line(format!(
            "        readonly property list<real> strike: [{}]",
            steps.join(", ")
        ));
        mark(out, &tokens.neon.mark);
    });
    out.group(
        "    ",
        Some("The boot splash: its pictures at 2x on a screen this many device pixels tall or taller."),
        "boot",
        |out| {
            out.line(format!(
                "        readonly property int plymouth_2x_from: {}",
                tokens.boot.plymouth_2x_from
            ));
        },
    );
}

/// The クバ mark as the bar's Command menu button draws it: its small size.
fn mark(out: &mut Writer, mark: &Mark) {
    let comment =
        "The クバ mark at its small size, in its drawing's units: `units` square, the strokes `margin` inside it.";
    out.group("        ", Some(comment), "mark", |out| {
        let mut real = |comment: &str, name: &str, value: f32| {
            if !comment.is_empty() {
                out.comment("            ", comment);
            }
            out.line(format!("            readonly property real {name}: {}", number(value)));
        };
        real("", "units", mark.units);
        real("", "margin", mark.margin);
        real("A warm tube's width, and a cold one's of it.", "width", mark.small.width);
        real("", "cold_width", mark.cold_width);
        real("A lit tube's core, of the tube's width.", "core", mark.core);
        real(
            "Its glow before the blur, of the tube's width, and the blur's deviation.",
            "glow",
            mark.small.glow,
        );
        real("", "glow_blur", mark.small.glow_blur);
        real(
            "The glint along unlit glass, of the tube's width, and how far it lies left of the tube's middle and above it.",
            "glint",
            mark.small.glint,
        );
        real("", "glint_left", mark.small.glint_left);
        real("", "glint_up", mark.small.glint_up);
        out.line("            // `{ path, cold }`, in the order a hand writes them.");
        out.line("            readonly property var strokes: [");
        for stroke in &mark.strokes {
            let cold = stroke.tone == Tone::Cold;
            out.line(format!("                {{ path: {:?}, cold: {cold} }},", stroke.path));
        }
        out.line("            ]");
    });
}

/// The field's caret and the rails, each a line of neon.
fn lines_of_light(out: &mut Writer, tokens: &Tokens) {
    let caret = &tokens.caret;
    out.group("    ", Some("A field's caret."), "caret", |out| {
        out.line("        // Its height in logical pixels, centred down the field.");
        out.line(format!("        readonly property int height: {}", caret.height));
        out.comment(
            "        ",
            "The glow round it while you type: its reach in logical pixels and its opacity at the caret's edge.",
        );
        out.line(format!("        readonly property int near: {}", caret.near));
        out.line(format!("        readonly property real glow: {}", number(caret.glow)));
    });
    let tabs = &tokens.tabs;
    out.group("    ", Some("The rail of neon along the tabs' well."), "tabs", |out| {
        out.comment(
            "        ",
            "Its thickness at night and by day, in logical pixels, drawn rounded half up to whole device pixels.",
        );
        out.line(format!("        readonly property int rail: {}", tabs.rail));
        out.line(format!("        readonly property int rail_day: {}", tabs.rail_day));
    });
    let banner = &tokens.banner;
    out.group(
        "    ",
        Some("A banner's rail of neon, as the tabs' is given."),
        "banner",
        |out| {
            out.line(format!("        readonly property int rail: {}", banner.rail));
            out.line(format!("        readonly property int rail_day: {}", banner.rail_day));
        },
    );
}

/// The icon tile's measures for an app icon.
fn icon_tile(out: &mut Writer, tokens: &Tokens) {
    let icon_tile = &tokens.icon_tile;
    out.group(
        "    ",
        Some("An icon tile's app icon, measured once when it loads: a plate fills the tile, a shape sits inside it."),
        "icon_tile",
        |out| {
            out.line("        // The alpha above which a pixel is part of the drawing's box.");
            out.line(format!("        readonly property real ink: {}", number(icon_tile.ink)));
            out.line("        // The alpha above which a pixel counts as covering the box.");
            out.line(format!(
                "        readonly property real opaque: {}",
                number(icon_tile.opaque)
            ));
            out.line("        // The least share of its long side the box's short side has for a plate.");
            out.line(format!(
                "        readonly property real square: {}",
                number(icon_tile.square)
            ));
            out.line("        // The least share of the box its opaque pixels cover for a plate.");
            out.line(format!(
                "        readonly property real plate: {}",
                number(icon_tile.plate)
            ));
        },
    );
}

fn lengths(out: &mut Writer, tokens: &Tokens) {
    out.group(
        "    ",
        Some("The spacing scale: gaps, paddings and insets."),
        "space",
        |out| {
            for v in &tokens.space.values {
                out.line(format!("        readonly property int s{v}: {v}"));
            }
        },
    );
    let r = &tokens.radius;
    out.group(
        "    ",
        Some("Corner radii by role. A radius between them comes from `Look.nested`, never a number."),
        "radius",
        |out| {
            out.line("        // Marks inside controls: the checkbox, a keycap, focus details, inline tags.");
            out.line(format!("        readonly property int small: {}", r.small));
            out.line("        // A row inside a small or a content box, the box's corner less its padding.");
            out.line(format!("        readonly property int row: {}", r.row));
            out.line("        // Everything clicked or typed in, and the small floating things: popovers, menus, toasts.");
            out.line(format!("        readonly property int control: {}", r.control));
            out.line("        // A content box inside a window or a panel: a card, a list well, a scroll panel, a dialog.");
            out.line(format!("        readonly property int content: {}", r.content));
            out.line("        // The shell's big surfaces: panels, the window, the screen frame.");
            out.line(format!("        readonly property int surface: {}", r.surface));
            if r.full {
                out.comment(
                    "        ",
                    "Half the shape's shorter side, a pill or a circle: larger than any shape, which a Rectangle clamps.",
                );
                out.line(format!("        readonly property int full: {PILL}"));
            }
        },
    );
    out.group(
        "    ",
        Some("Icon sizes: the symbol's square box, its 24 unit grid scaled to it."),
        "icon",
        |out| {
            for v in &tokens.icon.sizes {
                out.line(format!("        readonly property int s{v}: {v}"));
            }
            out.line("        // A row's icon beside a title over a subtitle: it spans both lines.");
            out.line(format!(
                "        readonly property int two_line: {}",
                tokens.icon.two_line
            ));
        },
    );
    out.group("    ", Some("Fixed dimensions of components."), "size", |out| {
        for (name, value) in &tokens.size {
            out.line(format!("        readonly property int {name}: {value}"));
        }
    });
}

/// The container's padding by width, and the aspect ratios.
fn container(out: &mut Writer, tokens: &Tokens) {
    let container = &tokens.container;
    let list = |values: &[u16]| values.iter().map(u16::to_string).collect::<Vec<_>>().join(", ");
    out.group(
        "    ",
        Some(
            "A page's or a panel's padding by its width: each padding applies from its width up. Tailwind's container on its default breakpoints; `padding(width)` picks one.",
        ),
        "container",
        |out| {
            out.line(format!(
                "        readonly property list<int> from: [{}]",
                list(&container.from)
            ));
            out.line(format!(
                "        readonly property list<int> padding: [{}]",
                list(&container.padding)
            ));
        },
    );
    out.blank();
    out.line("    // The container's padding at `width`: the padding of the widest step `width` reaches.");
    out.line("    function containerPadding(width: real): int {");
    out.line("        let padding = tokens.container.padding[0];");
    out.line("        for (let i = 0; i < tokens.container.from.length; i++) {");
    out.line("            if (width >= tokens.container.from[i])");
    out.line("                padding = tokens.container.padding[i];");
    out.line("        }");
    out.line("        return padding;");
    out.line("    }");
    out.blank();
    out.line("    // The padding of a container as wide as `content` and its own padding: a panel that takes its");
    out.line("    // content's width. The widest step the padded width reaches, so the padding is the one");
    out.line("    // `containerPadding` gives the panel's own width.");
    out.line("    function containerPaddingAround(content: real): int {");
    out.line("        for (let i = tokens.container.from.length - 1; i > 0; i--) {");
    out.line("            if (content + tokens.container.padding[i] * 2 >= tokens.container.from[i])");
    out.line("                return tokens.container.padding[i];");
    out.line("        }");
    out.line("        return tokens.container.padding[0];");
    out.line("    }");
    out.group(
        "    ",
        Some(
            "Aspect ratios, width to height: a picture's box's before and after it loads, a surface's at its shortest or tallest.",
        ),
        "aspect",
        |out| {
            for (name, [w, h]) in &tokens.aspect {
                out.line(format!("        readonly property list<int> {name}: [{w}, {h}]"));
            }
        },
    );
}

fn weight_value(weight: Weight) -> u16 {
    match weight {
        Weight::Light => 300,
        Weight::Regular => 400,
        Weight::Medium => 500,
        Weight::Semibold => 600,
    }
}

fn weight_name(weight: Weight) -> &'static str {
    match weight {
        Weight::Light => "light",
        Weight::Regular => "regular",
        Weight::Medium => "medium",
        Weight::Semibold => "semibold",
    }
}

fn family_name(family: Family) -> &'static str {
    match family {
        Family::Sans => "sans",
        Family::Mono => "mono",
        Family::Jp => "jp",
    }
}

fn types(out: &mut Writer, tokens: &Tokens) {
    let families = &tokens.font.family;
    out.group("    ", Some("Type families, by the role they play."), "font", |out| {
        for family in Family::ALL {
            out.line(format!(
                "        readonly property string {}: {:?}",
                family_name(family),
                families.name(family)
            ));
        }
        out.line("        // A kana or kanji KubaOS can't know, an app's name's initial: the whole family the");
        out.line("        // system installs, where `jp` is cut to the words KubaOS writes itself.");
        out.line(format!(
            "        readonly property string jpNames: {:?}",
            families.jp_names
        ));
    });
    out.group(
        "    ",
        Some("Font weights on CSS's 100 to 900 scale, which `font.weight` takes."),
        "weight",
        |out| {
            for weight in Weight::ALL {
                out.line(format!(
                    "        readonly property int {}: {}",
                    weight_name(weight),
                    weight_value(weight)
                ));
            }
        },
    );
    // Largest first, so the file reads like the type scale.
    let mut styles: Vec<_> = tokens.types.iter().collect();
    styles.sort_by_key(|(name, style)| (std::cmp::Reverse(style.size), std::cmp::Reverse(style.line), *name));
    out.group(
        "    ",
        Some("Type styles: what a piece of text is drawn with. Pick one by what the text is."),
        "type",
        |out| {
            for (name, style) in styles {
                out.blank();
                out.comment("        ", &style.purpose);
                out.line(format!("        readonly property QtObject {name}: QtObject {{"));
                out.line(format!("            readonly property string name: {name:?}"));
                out.line(format!("            readonly property int size: {}", style.size));
                out.line(format!("            readonly property int line: {}", style.line));
                out.line(format!("            readonly property int icon: {}", style.icon));
                out.line(format!(
                    "            readonly property int weight: {}",
                    weight_value(style.weight)
                ));
                out.line(format!(
                    "            readonly property string family: {:?}",
                    families.name(style.family)
                ));
                out.line(format!("            readonly property bool tabular: {}", style.tabular));
                out.line("        }");
            }
        },
    );
}

fn motion(out: &mut Writer, tokens: &Tokens) {
    let mut durations: Vec<_> = tokens.duration.iter().collect();
    durations.sort_by_key(|(name, duration)| (duration.ms, *name));
    out.group(
        "    ",
        Some("Durations in milliseconds, at speed 1. Each animation takes the one for what it is."),
        "duration",
        |out| {
            for (name, duration) in durations {
                out.comment("        ", &duration.purpose);
                out.line(format!("        readonly property int {name}: {}", duration.ms));
            }
        },
    );
    out.group(
        "    ",
        Some("Easing curves as `Easing.BezierSpline` takes them: the CSS cubic bézier, then its end point."),
        "easing",
        |out| {
            for (name, easing) in &tokens.easing {
                let [x1, y1, x2, y2] = easing.curve;
                out.comment("        ", &easing.purpose);
                out.line(format!(
                    "        readonly property list<real> {name}: [{}, {}, {}, {}, 1, 1]",
                    number(x1),
                    number(y1),
                    number(x2),
                    number(y2)
                ));
            }
        },
    );
}

fn surfaces(out: &mut Writer, tokens: &Tokens) {
    out.group(
        "    ",
        Some("Opacities laid over a colour role, 0 to 1."),
        "opacity",
        |out| {
            for (name, value) in &tokens.opacity {
                out.line(format!("        readonly property real {name}: {}", number(*value)));
            }
        },
    );
    out.group(
        "    ",
        Some("Scale factors a surface is drawn at, round its middle, while it comes or goes."),
        "scale",
        |out| {
            for (name, value) in &tokens.scale {
                out.line(format!("        readonly property real {name}: {}", number(*value)));
            }
        },
    );
    out.group(
        "    ",
        Some(
            "Shadows: how far down and how blurred, in logical pixels, and the `shadow` role's opacity, which follows `mode` where light mode has its own.",
        ),
        "shadow",
        |out| {
            for (name, shadow) in &tokens.shadow {
                out.line(format!("        readonly property QtObject {name}: QtObject {{"));
                out.line(format!("            readonly property int y: {}", shadow.y));
                out.line(format!("            readonly property int blur: {}", shadow.blur));
                let opacity = match shadow.light_opacity {
                    Some(light) => format!(
                        "tokens.mode === \"light\" ? {} : {}",
                        number(light),
                        number(shadow.opacity)
                    ),
                    None => number(shadow.opacity),
                };
                out.line(format!("            readonly property real opacity: {opacity}"));
                out.line("        }");
            }
        },
    );
    elevation(out, tokens);
}

/// The ladder: its steps, how many container roles a raised part lifts at night, the rim's
/// opacity and each layer's, following `mode`, and each layer's offset and blur at step 0 with
/// what every step adds.
fn elevation(out: &mut Writer, tokens: &Tokens) {
    let elevation = &tokens.elevation;
    let by_mode = |night: f32, day: f32| format!("tokens.mode === \"light\" ? {} : {}", number(day), number(night));
    out.group(
        "    ",
        Some(
            "The ladder a part rises on inside its plane: steps 1 to `steps`, each casting a contact and an ambient layer of the `shadow` role, `y` and `blur` plus the step times `y_step` and `blur_step`, and the rim inside its edge; the opacities follow `mode`.",
        ),
        "elevation",
        |out| {
            out.line(format!("        readonly property int steps: {}", elevation.steps));
            out.line(format!(
                "        readonly property int lighter_at_night: {}",
                elevation.lighter_at_night
            ));
            out.line(format!(
                "        readonly property real rim: {}",
                by_mode(elevation.rim, elevation.light_rim)
            ));
            for (name, layer) in [("contact", &elevation.contact), ("ambient", &elevation.ambient)] {
                out.line(format!("        readonly property QtObject {name}: QtObject {{"));
                out.line(format!("            readonly property int y: {}", layer.y));
                out.line(format!("            readonly property int blur: {}", layer.blur));
                out.line(format!("            readonly property int y_step: {}", layer.y_step));
                out.line(format!("            readonly property int blur_step: {}", layer.blur_step));
                out.line(format!(
                    "            readonly property real opacity: {}",
                    by_mode(layer.opacity, layer.light_opacity)
                ));
                out.line("        }");
            }
        },
    );
}

fn colors(out: &mut Writer, tokens: &Tokens) {
    let colors = &tokens.color;
    out.group(
        "    ",
        Some(
            "The colour roles: matugen's colour from the wallpaper where the role has one and the host has set `matugen`, otherwise the fallback of `mode`.",
        ),
        "color",
        |out| {
            for (role, source) in &colors.source {
                if source.is_empty() {
                    out.line("        // Ours: the same whatever the wallpaper.");
                } else {
                    out.line(format!("        // matugen's `{source}`."));
                }
                out.line(format!("        readonly property color {role}: tokens.role({role:?})"));
            }
            for (role, derived) in &colors.derived {
                let Some((toward, t)) = derived.toward() else { continue };
                let function = match toward {
                    Toward::White => "towardWhite",
                    Toward::Black => "towardBlack",
                };
                out.line(format!(
                    "        // `{}` taken {} of the way to {}, whatever its colour.",
                    derived.tone(),
                    number(t),
                    toward.name()
                ));
                out.line(format!(
                    "        readonly property color {role}: tokens.{function}(tokens.color.{}, {})",
                    derived.tone(),
                    number(t)
                ));
            }
            for (role, derived) in &colors.derived {
                if !colors.is_live_recipe(role) {
                    continue;
                }
                let [dark, light] = [Mode::Dark, Mode::Light]
                    .map(|mode| step(role, derived.in_mode(mode), &colors.opacities, colors.fit_minimum(role, mode)));
                out.line(format!("        // `{role}` by its recipe in each mode, from the live roles."));
                if dark == light {
                    out.line(format!("        readonly property color {role}: {dark}"));
                } else {
                    out.line(format!(
                        "        readonly property color {role}: tokens.mode === \"light\" ? {light} : {dark}"
                    ));
                }
            }
        },
    );
    out.blank();
    out.line("    // The matugen colour each role is read from; empty for a role of our own.");
    out.line("    readonly property var source: ({");
    let last = colors.source.len().saturating_sub(1);
    for (index, (role, source)) in colors.source.iter().enumerate() {
        let comma = if index == last { "" } else { "," };
        out.line(format!("            {role}: {source:?}{comma}"));
    }
    out.line("        })");
    out.blank();
    out.line("    // The fallback palettes: matugen's output for the default wallpaper, in each mode.");
    out.line("    readonly property var palette: ({");
    palette(out, "dark", &colors.dark, ",");
    palette(out, "light", &colors.light, "");
    out.line("        })");
    out.blank();
    out.line("    // `name`'s colour: matugen's when it has one for the role, else the fallback of `mode`.");
    out.line("    function role(name: string): color {");
    out.line("        const from = tokens.source[name];");
    out.line("        const live = tokens.matugen && from ? tokens.matugen[from] : undefined;");
    out.line("        return live ?? tokens.palette[tokens.mode === \"light\" ? \"light\" : \"dark\"][name];");
    out.line("    }");
    out.blank();
    out.line("    // `c` taken `t` of the way to white, each 8-bit channel rounded half up, as the tokens compute it.");
    out.line("    function towardWhite(c: color, t: real): color {");
    out.line("        const mixed = v => {");
    out.line("            const byte = Math.round(v * 255);");
    out.line("            return Math.floor(byte + (255 - byte) * t + 0.5) / 255;");
    out.line("        };");
    out.line("        return Qt.rgba(mixed(c.r), mixed(c.g), mixed(c.b), 1);");
    out.line("    }");
    out.blank();
    lift(out);
    out.line("    // `c` taken `t` of the way to black, each 8-bit channel rounded half up, as the tokens compute it.");
    out.line("    function towardBlack(c: color, t: real): color {");
    out.line("        const mixed = v => Math.floor(Math.round(v * 255) * (1 - t) + 0.5) / 255;");
    out.line("        return Qt.rgba(mixed(c.r), mixed(c.g), mixed(c.b), 1);");
    out.line("    }");
}

/// `Tokens.lift`: a colour moved in OKLCH, as the tokens compute a recipe.
fn lift(out: &mut Writer) {
    out.line("    // `c` moved in OKLCH, as the tokens compute a recipe: its lightness set to `at` (unless it is");
    out.line("    // negative), multiplied by `lightness` and raised by `lighter`, and its chroma multiplied by");
    out.line("    // `chroma`, then fitted into sRGB by lowering the chroma alone, so its hue and lightness hold,");
    out.line("    // each 8-bit channel rounded half up. `kubaos-tokens`' `oklch` module, in JavaScript.");
    out.line("    function lift(c: color, at: real, lightness: real, lighter: real, chroma: real): color {");
    out.line("        const encoded = v => v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055;");
    out.line("        let [l, chromaNow, hue] = tokens.oklch(c);");
    out.line("        if (at >= 0)");
    out.line("            l = at;");
    out.line("        l = Math.min(1, Math.max(0, l * lightness + lighter));");
    out.line("        chromaNow = Math.max(0, chromaNow * chroma);");
    out.line("        const channels = c2 => {");
    out.line("            const [x, y] = [c2 * Math.cos(hue), c2 * Math.sin(hue)];");
    out.line("            const lo = Math.pow(l + 0.3963377774 * x + 0.2158037573 * y, 3);");
    out.line("            const me = Math.pow(l - 0.1055613458 * x - 0.0638541728 * y, 3);");
    out.line("            const sh = Math.pow(l - 0.0894841775 * x - 1.291485548 * y, 3);");
    out.line("            return [4.0767416621 * lo - 3.3077115913 * me + 0.2309699292 * sh,");
    out.line("                -1.2684380046 * lo + 2.6097574011 * me - 0.3413193965 * sh,");
    out.line("                -0.0041960863 * lo - 0.7034186147 * me + 1.707614701 * sh];");
    out.line("        };");
    out.line("        const inside = c2 => channels(c2).every(v => v >= -1e-9 && v <= 1 + 1e-9);");
    out.line("        if (!inside(chromaNow)) {");
    out.line("            let [fits, fails] = [0, chromaNow];");
    out.line("            for (let i = 0; i < 40; i++) {");
    out.line("                const middle = (fits + fails) / 2;");
    out.line("                if (inside(middle))");
    out.line("                    fits = middle;");
    out.line("                else");
    out.line("                    fails = middle;");
    out.line("            }");
    out.line("            chromaNow = fits;");
    out.line("        }");
    out.line("        const byte = v => Math.min(255, Math.max(0, Math.floor(encoded(Math.min(1, Math.max(0, v))) * 255 + 0.5))) / 255;");
    out.line("        const [red, green, blue] = channels(chromaNow).map(byte);");
    out.line("        return Qt.rgba(red, green, blue, 1);");
    out.line("    }");
    out.blank();
    out.line("    // `c`'s OKLCH lightness, chroma and hue in radians, from its 8-bit channels. A grey's hue is 0.");
    out.line("    function oklch(c: color): var {");
    out.line("        const linear = v => v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);");
    out.line("        const [r, g, b] = [c.r, c.g, c.b].map(v => linear(Math.round(v * 255) / 255));");
    out.line("        const long = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);");
    out.line("        const medium = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);");
    out.line("        const short = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);");
    out.line("        const l = 0.2104542553 * long + 0.793617785 * medium - 0.0040720468 * short;");
    out.line("        const a = 1.9779984951 * long - 2.428592205 * medium + 0.4505937099 * short;");
    out.line("        const bb = 0.0259040371 * long + 0.7827717662 * medium - 0.808675766 * short;");
    out.line("        const chroma = Math.hypot(a, bb);");
    out.line("        return [l, chroma, chroma < 1e-6 ? 0 : Math.atan2(bb, a)];");
    out.line("    }");
    out.blank();
    out.line("    // `c` at `alpha` over the opaque `under`, as it is seen, each 8-bit channel rounded half up.");
    out.line("    function over(c: color, under: color, alpha: real): color {");
    out.line("        const mixed = (top, bottom) => {");
    out.line("            const [t, b] = [Math.round(top * 255), Math.round(bottom * 255)];");
    out.line("            return Math.min(255, Math.max(0, Math.floor(b + (t - b) * alpha + 0.5))) / 255;");
    out.line("        };");
    out.line("        return Qt.rgba(mixed(c.r, under.r), mixed(c.g, under.g), mixed(c.b, under.b), 1);");
    out.line("    }");
    out.blank();
    out.line("    // `c` with its OKLCH lightness moved only as far as it takes to hold `minimum` as text on every");
    out.line("    // one of `backgrounds`: up when it starts lighter than them all, down otherwise, and the other");
    out.line("    // way when that way can't hold. `kubaos-tokens`' `fit_text`, in JavaScript.");
    out.line("    function fit(c: color, backgrounds: var, minimum: real): color {");
    out.line("        const luminance = x => {");
    out.line("            const channel = v => {");
    out.line("                const s = Math.round(v * 255) / 255;");
    out.line("                return s <= 0.04045 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);");
    out.line("            };");
    out.line("            return 0.2126 * channel(x.r) + 0.7152 * channel(x.g) + 0.0722 * channel(x.b);");
    out.line("        };");
    out.line("        const ratio = (x, y) => {");
    out.line("            const [lx, ly] = [luminance(x), luminance(y)];");
    out.line("            return (Math.max(lx, ly) + 0.05) / (Math.min(lx, ly) + 0.05);");
    out.line("        };");
    out.line("        const holds = x => backgrounds.every(bg => ratio(x, bg) >= minimum);");
    out.line("        if (holds(c))");
    out.line("            return c;");
    out.line("        const start = tokens.oklch(c)[0];");
    out.line("        const lighter = backgrounds.every(bg => tokens.oklch(bg)[0] <= start);");
    out.line("        const at = l => tokens.lift(c, l, 1, 0, 1);");
    out.line("        const first = lighter ? 1 : 0;");
    out.line("        const end = [first, 1 - first].find(e => holds(at(e)));");
    out.line("        if (end === undefined)");
    out.line("            return at(first);");
    out.line("        let [failing, holding] = [start, end];");
    out.line("        for (let i = 0; i < 40; i++) {");
    out.line("            const middle = (failing + holding) / 2;");
    out.line("            if (holds(at(middle)))");
    out.line("                holding = middle;");
    out.line("            else");
    out.line("                failing = middle;");
    out.line("        }");
    out.line("        return at(holding);");
    out.line("    }");
    out.blank();
}

/// A live recipe's colour in one mode, as a QML expression over the live roles.
fn step(role: &str, recipe: &Derived, opacities: &BTreeMap<String, f32>, minimum: f32) -> String {
    let (name, way) = match (&recipe.mix, recipe.way()) {
        (Some(mix), Some(way)) => (mix.as_str(), Some(way)),
        _ => (recipe.from.as_deref().unwrap_or(role), None),
    };
    let mut colour = format!("tokens.color.{name}");
    if let Some((toward, t)) = way {
        let function = match toward {
            Toward::White => "towardWhite",
            Toward::Black => "towardBlack",
        };
        colour = format!("tokens.{function}({colour}, {})", number(t));
    }
    if recipe.moves_oklch() {
        let at = recipe.at_lightness.map_or_else(|| "-1".to_owned(), number);
        colour = format!(
            "tokens.lift({colour}, {at}, {}, {}, {})",
            number(recipe.lightness.unwrap_or(1.0)),
            number(recipe.lighter.unwrap_or(0.0) - recipe.darker.unwrap_or(0.0)),
            number(recipe.chroma.unwrap_or(1.0)),
        );
    }
    if let (Some(under), Some(opacity)) = (&recipe.over, &recipe.opacity) {
        let alpha = opacities.get(opacity).copied().unwrap_or(1.0);
        colour = format!("tokens.over({colour}, tokens.color.{under}, {})", number(alpha));
    }
    if let Some(on) = &recipe.text_on {
        let backgrounds: Vec<String> = on.iter().map(|bg| format!("tokens.color.{bg}")).collect();
        colour = format!(
            "tokens.fit({colour}, [{}], {})",
            backgrounds.join(", "),
            number(minimum)
        );
    }
    colour
}

fn palette(out: &mut Writer, name: &str, roles: &BTreeMap<String, Rgb>, comma: &str) {
    out.line(format!("            {name}: {{"));
    let last = roles.len().saturating_sub(1);
    for (index, (role, rgb)) in roles.iter().enumerate() {
        let comma = if index == last { "" } else { "," };
        out.line(format!("                {role}: \"{rgb:?}\"{comma}"));
    }
    out.line(format!("            }}{comma}"));
}

#[cfg(test)]
mod tests;
