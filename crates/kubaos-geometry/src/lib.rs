//! KubaOS's geometry check: the boxes of a rendered page, from any toolkit, held to the design
//! language's grid (`docs/DESIGN.md`, "Checks").
//!
//! A toolkit lays a page out at a scale and describes it as a [`Frame`]: a tree of [`Node`]s, each
//! a box in logical pixels and the [`Role`] it plays (a row of the layout, a component, a text, an
//! icon). [`check`] reads only that tree, so iced (through `kubaos-ui`'s probes) and QML (through a
//! dump of its item tree as JSON) are judged by the same rules:
//!
//! ```text
//! kubaos-ui probes ──┐
//!                    ├─▶ Frame (JSON) ─▶ check ─▶ Finding, one per broken rule and box
//! QML item dump ─────┘
//! ```
//!
//! # Owns
//!
//! - The frame's shape ([`Frame`], [`Node`], [`Role`]), the rules ([`Rule`], [`Rules`]) and
//!   checking frames against them ([`check`]).
//! - Holding one page from two toolkits to the same boxes ([`parity`]).
//!
//! # Not here
//!
//! - Laying a page out and describing it: `kubaos-ui`'s `probe` module for iced, and
//!   `kubaos-specimen check` for the specimen's pages.

mod check;
pub mod parity;

use std::fmt;

use serde::Deserialize;
use serde::Serialize;

pub use self::check::check;

/// One page laid out at one scale and mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    /// The page's name; frames of one page in two modes must have the same boxes.
    pub page: String,
    /// `dark` or `light`.
    pub mode: String,
    /// Device pixels per logical pixel.
    pub scale: f32,
    pub root: Node,
}

impl Frame {
    /// The frame's name in a finding: `components-dark-1.25x`.
    pub fn name(&self) -> String {
        format!("{}-{}-{}x", self.page, self.mode, self.scale)
    }
}

/// A box on the page, in logical pixels from the page's top left.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    #[serde(flatten)]
    pub role: Role,
    pub bounds: Rect,
    /// What the box is beyond its role: how it is drawn, and what its probe declares.
    #[serde(flatten)]
    pub marks: Marks,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

impl Node {
    /// A node with no children yet and no marks.
    #[must_use]
    pub fn new(role: Role, bounds: Rect) -> Node {
        Node {
            role,
            bounds,
            marks: Marks::default(),
            children: Vec::new(),
        }
    }
}

/// What a box is beyond its role, each left out of a frame when it doesn't apply. The toolkits'
/// own layouts report none; a mockup's frame reports how each box is drawn (`picture`), and its
/// probes declare the rest by name, each a rule's exception for that box alone
/// (`docs/DESIGN.md`, "The geometry check").
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each is a mark of its own that a frame's JSON spells as a flag, any of them on together."
)]
pub struct Marks {
    /// A picture of UI: the box and everything in it drawn scaled by this ratio, as a gallery's
    /// small copy of a screen or windows stepped back behind a lock. Its boxes are reported at the
    /// size they are laid out at, from its own top left on a whole device pixel, and its texts and
    /// icons are held to the boxes from it inward: the room it is drawn in holds the picture,
    /// not its layout. Only its own box is held to the device grid and to its other instances,
    /// since its inside is scaled as one and not snapped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<f32>,
    /// Placed over its parent, out of its flow (CSS `position: absolute`): not one of its layout's
    /// children, so the layout's gaps and lines leave it out.
    #[serde(default, skip_serializing_if = "is_false")]
    pub over: bool,
    /// A layer of its own over the page, anchored to a control but not inside it: a hint's bubble,
    /// a tooltip, an open list. Its texts and icons are held to the boxes from it inward, not to
    /// its control's.
    #[serde(default, skip_serializing_if = "is_false")]
    pub floats: bool,
    /// On a scroll: its content scrolls sideways as well as down, so content past its left or
    /// right is scrolled out of view, not clipped: a screen wider than the page, in a pane the site
    /// lets scroll.
    #[serde(default, skip_serializing_if = "is_false")]
    pub across: bool,
    /// On a text: its words are content that varies (a window's title, a notification's body, a
    /// network's name), cut with an ellipsis where they don't fit, so needing more width than its
    /// box is how it is drawn, not a clip. Its height and its place are held as any text's.
    #[serde(default, skip_serializing_if = "is_false")]
    pub variable: bool,
    /// Hangs past the part it is placed over by design, as a count badge over its icon's corner:
    /// it and what it holds are held to the boxes from it inward.
    #[serde(default, skip_serializing_if = "is_false")]
    pub overhangs: bool,
    /// Drawn in this mode only (`dark` or `light`), as a sample of a look only night has: left out
    /// when a page's modes are compared, and a finding where it is drawn in the other mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<String>,
    /// On a component: it is drawn ahead of its twin in the libraries, which haven't caught up
    /// yet, for this reason (`"menu.md: a menu's popover is 4 inside"`). Its differences from its
    /// twin are listed, not counted; once it matches its twin, the declaration is stale and fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ahead: Option<String>,
}

/// What a box is, as much as the toolkit knows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "snake_case")]
pub enum Role {
    /// A box that claims nothing: a toolkit's own container. Its edges are checked, its children's
    /// placement is not.
    Box,
    /// A box its content scrolls in. Content that runs past it is scrolled out of view, not
    /// clipped, so the text and icons inside are held to the boxes inside it only. A page's or a
    /// panel's scroll, which has no edge of its own, says how far past its box it reaches; a
    /// scroll held to its box (a list's, in its well) says nothing.
    Scroll {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reach: Option<Reach>,
    },
    /// Children one after another along `axis`, `gap` apart, lined up across it by `align`: the
    /// spec's Row and Stack, QML's `RowLayout` and `ColumnLayout`.
    Layout { axis: Axis, gap: f32, align: Align },
    /// Children in `columns` columns, row by row, `gap` apart both ways: the spec's Grid and Split.
    Grid { columns: u16, gap: f32, align: Align },
    /// A component of the spec, by its shared name (`Button`, `IconButton`, `ListRow`) and variant
    /// (`Filled Md`). Every instance of one name and variant has the same `fixed` measures.
    Component {
        name: String,
        variant: String,
        fixed: Fixed,
    },
    /// Text whose laid-out size is `natural`; it is clipped when that doesn't fit the box.
    Text { content: String, natural: Size },
    /// A symbol, by name, in a square box of its size.
    Icon { name: String },
    /// Empty room: a gap, or a fill that pushes what follows to the far end.
    Spacer { fill: bool },
}

impl Role {
    /// The role as a path segment in a finding.
    fn label(&self) -> String {
        match self {
            Role::Box => "Box".to_owned(),
            Role::Scroll { .. } => "Scroll".to_owned(),
            Role::Layout { axis: Axis::X, .. } => "Row".to_owned(),
            Role::Layout { axis: Axis::Y, .. } => "Stack".to_owned(),
            Role::Grid { .. } => "Grid".to_owned(),
            Role::Component { name, variant, .. } if variant.is_empty() => name.clone(),
            Role::Component { name, variant, .. } => format!("{name}({variant})"),
            Role::Text { content, .. } => format!("Text {:?}", ellipsis(content)),
            Role::Icon { name } => format!("Icon {name}"),
            Role::Spacer { fill: true } => "Fill".to_owned(),
            Role::Spacer { fill: false } => "Gap".to_owned(),
        }
    }
}

/// The first few words of a text, for a finding.
fn ellipsis(content: &str) -> String {
    const SHOWN: usize = 24;
    if content.chars().count() <= SHOWN {
        content.to_owned()
    } else {
        format!("{}…", content.chars().take(SHOWN).collect::<String>())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    X,
    Y,
}

/// How children line up across a layout's axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Start,
    Centre,
    End,
}

/// Which of a component's measures are its own, the same in every instance, rather than its
/// content's or its parent's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Fixed {
    pub width: bool,
    pub height: bool,
    /// It holds whatever the app puts in it (a card, a page), so where its parts sit is the
    /// content's, not its own.
    #[serde(default, skip_serializing_if = "is_false")]
    pub holds: bool,
}

/// For serde: a flag left out of a frame when it is off.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "Serde's skip_serializing_if passes a reference."
)]
fn is_false(flag: &bool) -> bool {
    !*flag
}

impl Fixed {
    pub const BOTH: Fixed = Fixed {
        width: true,
        height: true,
        holds: false,
    };
    pub const HEIGHT: Fixed = Fixed {
        width: false,
        height: true,
        holds: false,
    };
    pub const NONE: Fixed = Fixed {
        width: false,
        height: false,
        holds: false,
    };
    /// No measure of its own, and whatever the app puts in it: a card, a page.
    pub const HOLDS: Fixed = Fixed {
        width: false,
        height: false,
        holds: true,
    };
}

/// How far past its box a page's scroll reaches into the room around it, in logical pixels: above,
/// below, and on its left. On its right iced reaches less than QML, past content that leaves a
/// gutter for its thumb, so the right is not part of what it says.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Reach {
    pub above: f32,
    pub below: f32,
    pub left: f32,
}

/// A rectangle in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    fn right(self) -> f32 {
        self.x + self.width
    }

    fn bottom(self) -> f32 {
        self.y + self.height
    }

    fn start(self, axis: Axis) -> f32 {
        match axis {
            Axis::X => self.x,
            Axis::Y => self.y,
        }
    }

    fn end(self, axis: Axis) -> f32 {
        match axis {
            Axis::X => self.right(),
            Axis::Y => self.bottom(),
        }
    }

    fn length(self, axis: Axis) -> f32 {
        match axis {
            Axis::X => self.width,
            Axis::Y => self.height,
        }
    }

    fn centre(self, axis: Axis) -> f32 {
        self.start(axis) + self.length(axis) / 2.0
    }
}

impl fmt::Display for Rect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}×{} at ({}, {})", self.width, self.height, self.x, self.y)
    }
}

/// A width and height in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

/// The design language's measures the boxes are held to: `design/tokens.toml`'s, passed in by the
/// caller so this crate reads no file.
#[derive(Debug, Clone, PartialEq)]
pub struct Rules {
    /// Every fixed size, gap and icon is a multiple of this, in logical pixels.
    pub grid: f32,
    /// The gaps a layout may use, besides none.
    pub spacing: Vec<f32>,
    /// A page's or a container's padding by its width: `(from, padding)` in logical pixels, each
    /// padding applying from its width up, smallest width first.
    pub container: Vec<(f32, f32)>,
}

impl Rules {
    /// The container padding at `width`: the padding of the widest step `width` reaches.
    pub fn container_padding(&self, width: f32) -> f32 {
        self.container
            .iter()
            .rev()
            .find(|&&(from, _)| width >= from)
            .or(self.container.first())
            .map_or(0.0, |&(_, padding)| padding)
    }
}

/// A rule of the geometry check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rule {
    /// Every edge on a whole device pixel.
    DeviceGrid,
    /// Fixed sizes, gaps and icons on the 4 px grid and the spacing scale.
    ScaleGrid,
    /// Siblings exactly their layout's gap apart.
    SiblingGap,
    /// Siblings lined up across their layout, and grid cells in their columns and rows.
    Alignment,
    /// Every instance of a component and variant the same size, with its icons and label in the
    /// same place. One inside a picture is held to none, since a picture's inside is scaled as one
    /// and not snapped.
    Identical,
    /// Text that fits its box, and boxes that stay inside their parents.
    ClippedText,
    /// An icon centred in its slot, to the nearest device pixel.
    IconCentre,
    /// A page's or a container's content inset by exactly the container padding for its width,
    /// and never into it.
    ContainerPadding,
    /// A page's light and dark frames with the same boxes.
    ModeInvariant,
}

impl Rule {
    pub const ALL: [Rule; 9] = [
        Rule::DeviceGrid,
        Rule::ScaleGrid,
        Rule::SiblingGap,
        Rule::Alignment,
        Rule::Identical,
        Rule::ClippedText,
        Rule::IconCentre,
        Rule::ContainerPadding,
        Rule::ModeInvariant,
    ];

    /// The rule's name in findings and docs.
    pub fn name(self) -> &'static str {
        match self {
            Rule::DeviceGrid => "device-grid",
            Rule::ScaleGrid => "scale-grid",
            Rule::SiblingGap => "sibling-gap",
            Rule::Alignment => "alignment",
            Rule::Identical => "identical",
            Rule::ClippedText => "clipped-text",
            Rule::IconCentre => "icon-centre",
            Rule::ContainerPadding => "container-padding",
            Rule::ModeInvariant => "mode-invariant",
        }
    }
}

/// A box that breaks a rule.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// The frame's name ([`Frame::name`]).
    pub frame: String,
    pub rule: Rule,
    /// Where the box is: its ancestors' roles, outermost first, with each one's place among its
    /// siblings.
    pub path: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}: {}\n    at {}",
            self.frame,
            self.rule.name(),
            self.message,
            self.path
        )
    }
}
