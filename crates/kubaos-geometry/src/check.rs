//! The rules, applied to frames.
//!
//! Lengths are compared in device pixels, where the rules are about whole pixels. Two lengths are
//! the same when they differ by under [`EPSILON`] of a device pixel: float error on a page some
//! thousands of pixels tall, never a visible difference.

use std::collections::BTreeMap;

use crate::Align;
use crate::Axis;
use crate::Finding;
use crate::Fixed;
use crate::Frame;
use crate::Node;
use crate::Rect;
use crate::Role;
use crate::Rule;
use crate::Rules;

/// The largest difference, in device pixels, that still counts as none.
const EPSILON: f32 = 1e-2;

/// How many of a place's own float steps off a whole device pixel it may be, or off the gap from
/// the place before it, where they come to more than [`EPSILON`]: tens of thousands of pixels down
/// a page, where each sum that led there rounds by that much.
const STEPS: f32 = 4.0;

/// How far off centre an icon may sit, in device pixels: centring an odd number of spare device
/// pixels leaves half of one on a side.
const HALF_PIXEL: f32 = 0.5;

/// The components whose content sits the container padding in: [`Rule::ContainerPadding`].
const CONTAINERS: [&str; 2] = ["Page", "Container"];

/// Every broken rule in `frames`, frame by frame, then the rules across frames ([`Rule::Identical`]
/// and [`Rule::ModeInvariant`]).
pub fn check(frames: &[Frame], rules: &Rules) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut instances = Vec::new();
    for frame in frames {
        let mut walk = Walk {
            frame,
            rules,
            findings: &mut findings,
            instances: &mut instances,
        };
        walk.node(&frame.root, &mut Vec::new(), &mut Vec::new());
    }
    identical(&instances, &mut findings);
    mode_invariant(frames, &mut findings);
    findings
}

/// How far off a length at `device`, a place in device pixels, may be and still count as the same.
pub fn float_error(device: f32) -> f32 {
    EPSILON.max(device.abs() * f32::EPSILON * STEPS)
}

/// One component, for [`Rule::Identical`].
struct Instance {
    frame: String,
    scale: f32,
    path: String,
    name: String,
    variant: String,
    fixed: Fixed,
    bounds: Rect,
    /// Where its icons and label sit inside it, in device pixels.
    parts: Vec<Part>,
}

/// An icon or the first text of a component, placed relative to the component's box.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Part {
    what: &'static str,
    /// From the component's left edge, when the component fixes its width.
    x: Option<i64>,
    /// From the component's top edge, when the component fixes its height.
    y: Option<i64>,
    width: Option<i64>,
    height: i64,
    /// A text's middle from the component's left edge, doubled so a half pixel is whole, when the
    /// component fixes its width: a text centred across sits there whatever its words' width.
    middle: Option<i64>,
}

struct Walk<'a> {
    frame: &'a Frame,
    rules: &'a Rules,
    findings: &'a mut Vec<Finding>,
    instances: &'a mut Vec<Instance>,
}

/// A box around the node being checked, as a finding names it.
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each is a fact of its own about the box, read by a rule of its own, any of them on together."
)]
struct Ancestor {
    label: String,
    bounds: Rect,
    /// Whether its content scrolls in it, down.
    scrolls: bool,
    /// Whether its content scrolls in it sideways too.
    across: bool,
    /// Whether it starts a space of its own ([`starts_space`]): what is inside is held to it and
    /// the boxes inside it, never to the boxes around it.
    space: bool,
    /// Whether it is a picture of UI, drawn scaled.
    picture: bool,
}

/// Whether `node` starts a space of its own: a picture, laid out at its own size and drawn
/// scaled, whose layout the room it is drawn in doesn't hold; a layer floating over the page,
/// which its control's box doesn't hold; or a part that hangs past the part it is placed over.
fn starts_space(node: &Node) -> bool {
    node.marks.picture.is_some() || node.marks.floats || node.marks.overhangs
}

/// The children a layout places one after another: those in its flow, not those placed over it.
fn in_flow(node: &Node) -> Vec<&Node> {
    node.children.iter().filter(|child| !child.marks.over).collect()
}

impl Walk<'_> {
    fn node(&mut self, node: &Node, path: &mut Vec<String>, ancestors: &mut Vec<Ancestor>) {
        // A picture is scaled as one and its inside isn't snapped, so two copies round their parts
        // to different pixels: only the picture's own box is held to the grid and to its twins.
        let pictured = ancestors.iter().any(|ancestor| ancestor.picture);
        if !pictured {
            self.device_grid(node, path);
        }
        self.scale_grid(node, path);
        self.fits(node, path, ancestors);
        match &node.role {
            Role::Layout { axis, gap, align } => self.layout(node, *axis, *gap, *align, path),
            Role::Grid { columns, gap, align } => self.grid(node, *columns, *gap, *align, path),
            Role::Component { name, .. } if CONTAINERS.contains(&name.as_str()) => {
                self.container_padding(node, path);
                if !pictured {
                    self.instance(node, path);
                }
            }
            Role::Component { .. } if !pictured => self.instance(node, path),
            _ => {}
        }
        self.icons_centred(node, path);
        self.descend(node, path, ancestors);
    }

    fn instance(&mut self, node: &Node, path: &[String]) {
        if let Role::Component { name, variant, fixed } = &node.role {
            self.instances.push(Instance {
                frame: self.frame.name(),
                scale: self.frame.scale,
                path: path_text(path, &node.role),
                name: name.clone(),
                variant: variant.clone(),
                fixed: *fixed,
                bounds: node.bounds,
                parts: parts(node, *fixed, self.frame.scale),
            });
        }
    }

    /// A page's or a container's content: as far in as the container padding for its width at its
    /// left, and no nearer its right edge than that. The padding is the sides' alone; above and
    /// below, the content keeps its own spacing. Plain boxes the size of the container are looked
    /// through, since a toolkit may wrap the content in one.
    fn container_padding(&mut self, node: &Node, path: &[String]) {
        let mut inner = node;
        while let [only] = inner.children.as_slice()
            && only.role == Role::Box
            && only.bounds == node.bounds
        {
            inner = only;
        }
        let Some(left) = inner.children.iter().map(|child| child.bounds.x).reduce(f32::min) else {
            return;
        };
        let right = inner
            .children
            .iter()
            .map(|child| child.bounds.right())
            .fold(left, f32::max);
        let b = node.bounds;
        let padding = self.rules.container_padding(b.width);
        let mut off = Vec::new();
        if !self.same(left - b.x, padding) {
            off.push(format!("left {}", left - b.x));
        }
        if self.device(padding - (b.right() - right)) >= EPSILON {
            off.push(format!("right {}", b.right() - right));
        }
        if !off.is_empty() {
            let message = format!(
                "{b} insets its content {}; {} wide, its padding is {padding}",
                off.join(", "),
                b.width
            );
            self.report(Rule::ContainerPadding, path, &node.role, message);
        }
    }

    fn descend(&mut self, node: &Node, path: &mut Vec<String>, ancestors: &mut Vec<Ancestor>) {
        let label = node.role.label();
        ancestors.push(Ancestor {
            label: label.clone(),
            bounds: node.bounds,
            scrolls: matches!(node.role, Role::Scroll { .. }),
            across: matches!(node.role, Role::Scroll { .. }) && node.marks.across,
            space: starts_space(node),
            picture: node.marks.picture.is_some(),
        });
        for (index, child) in node.children.iter().enumerate() {
            let segment = !matches!(node.role, Role::Box);
            if segment {
                path.push(format!("{label}[{index}]"));
            }
            self.node(child, path, ancestors);
            if segment {
                path.pop();
            }
        }
        ancestors.pop();
    }

    fn report(&mut self, rule: Rule, path: &[String], at: &Role, message: String) {
        self.findings.push(Finding {
            frame: self.frame.name(),
            rule,
            path: path_text(path, at),
            message,
        });
    }

    fn device(&self, logical: f32) -> f32 {
        logical * self.frame.scale
    }

    fn whole(&self, logical: f32) -> bool {
        let device = self.device(logical);
        (device - device.round()).abs() < float_error(device)
    }

    /// Whether `next` starts `gap` after `end`.
    fn apart(&self, end: f32, next: f32, gap: f32) -> bool {
        self.device(next - end - gap).abs() < float_error(self.device(next))
    }

    fn same(&self, a: f32, b: f32) -> bool {
        (self.device(a) - self.device(b)).abs() < EPSILON
    }

    fn on_grid(&self, logical: f32) -> bool {
        let units = logical / self.rules.grid;
        (units - units.round()).abs() * self.rules.grid * self.frame.scale < EPSILON
    }

    /// Every edge on a whole device pixel. A text's far edges are where its letters end, which the
    /// box it sits in rounds, so only where it starts counts. A spacer draws nothing, so it has no
    /// edges to land. A box inside a picture isn't asked (`node`).
    fn device_grid(&mut self, node: &Node, path: &[String]) {
        if matches!(node.role, Role::Spacer { .. }) {
            return;
        }
        let b = node.bounds;
        let mut edges = vec![("left", b.x), ("top", b.y)];
        if !matches!(node.role, Role::Text { .. }) {
            edges.extend([("right", b.right()), ("bottom", b.bottom())]);
        }
        let off: Vec<String> = edges
            .into_iter()
            .filter(|&(_, v)| !self.whole(v))
            .map(|(edge, v)| format!("{edge} {}", self.device(v)))
            .collect();
        if !off.is_empty() {
            let message = format!("{} has edges between device pixels: {}", b, off.join(", "));
            self.report(Rule::DeviceGrid, path, &node.role, message);
        }
    }

    fn scale_grid(&mut self, node: &Node, path: &[String]) {
        let b = node.bounds;
        let grid = self.rules.grid;
        let message = match &node.role {
            Role::Component { fixed, .. } => {
                let mut off = Vec::new();
                if fixed.width && !self.on_grid(b.width) {
                    off.push(format!("width {}", b.width));
                }
                if fixed.height && !self.on_grid(b.height) {
                    off.push(format!("height {}", b.height));
                }
                (!off.is_empty()).then(|| format!("fixed {} isn't a multiple of {grid}", off.join(" and ")))
            }
            Role::Layout { gap, .. } | Role::Grid { gap, .. } => (*gap != 0.0
                && !self.rules.spacing.iter().any(|&s| self.same(s, *gap)))
            .then(|| format!("gap {gap} isn't on the spacing scale {:?}", self.rules.spacing)),
            Role::Icon { .. } if !self.same(b.width, b.height) => {
                Some(format!("icon box {}×{} isn't square", b.width, b.height))
            }
            Role::Icon { .. } if !self.on_grid(b.width) => {
                Some(format!("icon size {} isn't a multiple of {grid}", b.width))
            }
            Role::Spacer { fill: false } if !self.on_grid(b.width) || !self.on_grid(b.height) => {
                Some(format!("gap {}×{} isn't a multiple of {grid}", b.width, b.height))
            }
            _ => None,
        };
        if let Some(message) = message {
            self.report(Rule::ScaleGrid, path, &node.role, message);
        }
    }

    /// Text that fits its box, and text and icons inside every box around them.
    fn fits(&mut self, node: &Node, path: &[String], ancestors: &[Ancestor]) {
        let b = node.bounds;
        // Words that vary are cut with an ellipsis where they don't fit: their width isn't a clip.
        if let Role::Text { natural, .. } = &node.role
            && ((!node.marks.variable && self.device(natural.width - b.width) >= EPSILON)
                || self.device(natural.height - b.height) >= EPSILON)
        {
            let message = format!(
                "the text needs {}×{} and its box is {}×{}",
                natural.width, natural.height, b.width, b.height
            );
            self.report(Rule::ClippedText, path, &node.role, message);
            return;
        }
        if !matches!(node.role, Role::Text { .. } | Role::Icon { .. }) || starts_space(node) {
            return;
        }
        // A space of its own holds what is in it; the boxes around it don't.
        let held = ancestors
            .iter()
            .rposition(|ancestor| ancestor.space)
            .map_or(ancestors, |start| &ancestors[start..]);
        // From the nearest scroll out, the content may run above or below the boxes around it:
        // that is scrolling, not clipping. A scroll scrolls down; across it still clips, unless it
        // scrolls sideways too.
        let (mut scrolled, mut scrolled_across) = (false, false);
        let outside = held.iter().rev().find_map(|ancestor| {
            let a = ancestor.bounds;
            let out = |over: f32, edge: f32| self.device(over) >= float_error(self.device(edge));
            let across = out(a.x - b.x, a.x) || out(b.right() - a.right(), a.right());
            let down = out(a.y - b.y, a.y) || out(b.bottom() - a.bottom(), a.bottom());
            scrolled |= ancestor.scrolls;
            scrolled_across |= ancestor.across;
            let clipped = (across && !scrolled_across) || (down && !scrolled);
            clipped.then_some((&ancestor.label, a))
        });
        if let Some((label, a)) = outside {
            let message = format!("{b} sticks out of its {label}, {a}");
            self.report(Rule::ClippedText, path, &node.role, message);
        }
    }

    fn layout(&mut self, node: &Node, axis: Axis, gap: f32, align: Align, path: &[String]) {
        let flow = in_flow(node);
        for pair in flow.windows(2) {
            let (prev, next) = (pair[0].bounds, pair[1].bounds);
            let between = next.start(axis) - prev.end(axis);
            if !self.apart(prev.end(axis), next.start(axis), gap) {
                let message = format!(
                    "{} and the sibling after it are {between} apart; the layout's gap is {gap}",
                    pair[0].role.label()
                );
                self.report(Rule::SiblingGap, path, &node.role, message);
            }
        }
        let cross = match axis {
            Axis::X => Axis::Y,
            Axis::Y => Axis::X,
        };
        let placed: Vec<&Node> = flow
            .into_iter()
            .filter(|c| !matches!(c.role, Role::Spacer { .. }))
            .collect();
        self.lined_up(&placed, cross, align, path, &node.role, "the layout");
    }

    fn grid(&mut self, node: &Node, columns: u16, gap: f32, align: Align, path: &[String]) {
        let columns = usize::from(columns.max(1));
        let flow = in_flow(node);
        let rows: Vec<&[&Node]> = flow.chunks(columns).collect();
        for column in 0..columns {
            let cells: Vec<&Node> = rows.iter().filter_map(|row| row.get(column).copied()).collect();
            self.lined_up(
                &cells,
                Axis::X,
                Align::Start,
                path,
                &node.role,
                &format!("column {column}"),
            );
        }
        for (index, row) in rows.iter().enumerate() {
            let cells: Vec<&Node> = row.to_vec();
            self.lined_up(&cells, Axis::Y, align, path, &node.role, &format!("row {index}"));
        }
        for (index, pair) in rows.windows(2).enumerate() {
            let bottom = pair[0].iter().map(|c| c.bounds.bottom()).fold(f32::MIN, f32::max);
            let top = pair[1].iter().map(|c| c.bounds.y).fold(f32::MAX, f32::min);
            if !self.apart(bottom, top, gap) {
                let message = format!(
                    "rows {index} and {} are {} apart; the grid's gap is {gap}",
                    index + 1,
                    top - bottom
                );
                self.report(Rule::SiblingGap, path, &node.role, message);
            }
        }
    }

    /// `nodes` sharing a start, centre or end on `axis`, as `align` says. Centres may differ by
    /// half a device pixel, where centring on whole pixels had an odd one to share.
    fn lined_up(&mut self, nodes: &[&Node], axis: Axis, align: Align, path: &[String], role: &Role, what: &str) {
        let Some(first) = nodes.first() else {
            return;
        };
        let at = |n: &Node| match align {
            Align::Start => n.bounds.start(axis),
            Align::Centre => n.bounds.centre(axis),
            Align::End => n.bounds.end(axis),
        };
        let slack = match align {
            Align::Centre => HALF_PIXEL + EPSILON,
            Align::Start | Align::End => EPSILON,
        };
        let edge = match (axis, align) {
            (Axis::X, Align::Start) => "left edge",
            (Axis::X | Axis::Y, Align::Centre) => "centre",
            (Axis::X, Align::End) => "right edge",
            (Axis::Y, Align::Start) => "top",
            (Axis::Y, Align::End) => "bottom",
        };
        for (index, node) in nodes.iter().enumerate().skip(1) {
            if self.device((at(node) - at(first)).abs()) > slack {
                let message = format!(
                    "{}, child {index} of {what}, has its {edge} at {}; the first has it at {}",
                    node.role.label(),
                    at(node),
                    at(first)
                );
                self.report(Rule::Alignment, path, role, message);
            }
        }
    }

    /// An icon alone in its box sits in the middle of it both ways; an icon in a centred layout
    /// sits on the layout's centre line.
    fn icons_centred(&mut self, node: &Node, path: &[String]) {
        let placed: Vec<&Node> = node
            .children
            .iter()
            .filter(|c| !matches!(c.role, Role::Spacer { .. }))
            .collect();
        let axes: &[Axis] = match node.role {
            Role::Box | Role::Component { .. } if placed.len() == 1 => &[Axis::X, Axis::Y],
            Role::Layout {
                axis: Axis::X,
                align: Align::Centre,
                ..
            } => &[Axis::Y],
            Role::Layout {
                axis: Axis::Y,
                align: Align::Centre,
                ..
            } => &[Axis::X],
            _ => &[],
        };
        for icon in placed.iter().filter(|c| matches!(c.role, Role::Icon { .. })) {
            for &axis in axes {
                let off = icon.bounds.centre(axis) - node.bounds.centre(axis);
                if self.device(off.abs()) > HALF_PIXEL + EPSILON {
                    let message = format!(
                        "{} is {off} off the centre of {} {} across {axis:?}",
                        icon.role.label(),
                        node.role.label(),
                        node.bounds
                    );
                    self.report(Rule::IconCentre, path, &node.role, message);
                }
            }
        }
    }
}

/// The shortest line of any type style, in logical pixels, so in device pixels at any scale it is
/// no shorter.
const SMALLEST_LINE: i64 = 16;

/// Whether two frames are at one scale. Scales are the few the tokens list, never computed.
fn same_scale(a: f32, b: f32) -> bool {
    (a - b).abs() < f32::EPSILON
}

fn path_text(path: &[String], role: &Role) -> String {
    let mut segments = path.to_vec();
    segments.push(role.label());
    segments.join(" > ")
}

/// A component's icons and first text, placed relative to it in device pixels. Nested components
/// are theirs to check.
fn parts(node: &Node, fixed: Fixed, scale: f32) -> Vec<Part> {
    let device = |v: f32| (v * scale).round() as i64;
    let b = node.bounds;
    // Along a measure the component doesn't fix, where a part sits is its content's doing (an icon
    // centred beside two lines or three), so only the fixed measures place parts.
    let x_of = |r: Rect| fixed.width.then(|| device(r.x - b.x));
    let y_of = |r: Rect| fixed.height.then(|| device(r.y - b.y));
    let mut found = Vec::new();
    let mut text_seen = false;
    let mut pending: Vec<&Node> = node.children.iter().rev().collect();
    while let Some(n) = pending.pop() {
        match n.role {
            Role::Component { .. } => continue,
            Role::Icon { .. } => found.push(Part {
                what: "icon",
                x: x_of(n.bounds),
                y: y_of(n.bounds),
                width: Some(device(n.bounds.width)),
                height: device(n.bounds.height),
                middle: None,
            }),
            // A text with no words (an initial of an empty name) draws nothing to place.
            Role::Text { ref content, .. } if !text_seen && !content.is_empty() => {
                text_seen = true;
                found.push(Part {
                    what: "text",
                    x: x_of(n.bounds),
                    y: y_of(n.bounds),
                    width: None,
                    height: device(n.bounds.height),
                    middle: fixed
                        .width
                        .then(|| 2 * device(n.bounds.x - b.x) + device(n.bounds.width)),
                });
            }
            _ => {}
        }
        pending.extend(n.children.iter().rev());
    }
    found
}

/// Every instance of a component and variant the same: its fixed measures the same at every scale,
/// and its icons and label in the same place at each scale.
fn identical(instances: &[Instance], findings: &mut Vec<Finding>) {
    let mut groups: BTreeMap<(&str, &str), Vec<&Instance>> = BTreeMap::new();
    for instance in instances {
        groups
            .entry((instance.name.as_str(), instance.variant.as_str()))
            .or_default()
            .push(instance);
    }
    for group in groups.values() {
        let first = group[0];
        for instance in &group[1..] {
            let mut differences = Vec::new();
            if instance.fixed != first.fixed {
                differences.push("declares other fixed measures".to_owned());
            }
            if first.fixed.width && (instance.bounds.width - first.bounds.width).abs() * instance.scale >= EPSILON {
                differences.push(format!("is {} wide, not {}", instance.bounds.width, first.bounds.width));
            }
            if first.fixed.height && (instance.bounds.height - first.bounds.height).abs() * instance.scale >= EPSILON {
                differences.push(format!(
                    "is {} tall, not {}",
                    instance.bounds.height, first.bounds.height
                ));
            }
            let reference = group
                .iter()
                .find(|other| same_scale(other.scale, instance.scale))
                .unwrap_or(&first);
            // A card or a page holds whatever the app puts in it, so its parts are the content's.
            if !first.fixed.holds && !same_parts(&instance.parts, &reference.parts, centred_label(&first.variant)) {
                differences.push(format!(
                    "places its parts at {}, where {} has {}",
                    describe(&instance.parts),
                    reference.path,
                    describe(&reference.parts)
                ));
            }
            if !differences.is_empty() {
                findings.push(Finding {
                    frame: instance.frame.clone(),
                    rule: Rule::Identical,
                    path: instance.path.clone(),
                    message: format!(
                        "this {} {}; the first, in {} at {}, doesn't",
                        first.name,
                        differences.join(", "),
                        first.frame,
                        first.path
                    ),
                });
            }
        }
    }
}

/// Parts as a finding shows them, in device pixels: `icon 25×25 at (13, 13), text 30 tall at y 10`.
fn describe(parts: &[Part]) -> String {
    let at = |x: Option<i64>, y: Option<i64>| match (x, y) {
        (Some(x), Some(y)) => format!(" at ({x}, {y})"),
        (Some(x), None) => format!(" at x {x}"),
        (None, Some(y)) => format!(" at y {y}"),
        (None, None) => String::new(),
    };
    let shown: Vec<String> = parts
        .iter()
        .map(|p| match p.width {
            Some(width) => format!("{} {width}×{}{}", p.what, p.height, at(p.x, p.y)),
            None => format!("{} {} tall{}", p.what, p.height, at(p.x, p.y)),
        })
        .collect();
    if shown.is_empty() {
        "none".to_owned()
    } else {
        format!("{} (device px)", shown.join(", "))
    }
}

/// Whether a variant's label is centred across whatever its width: an icon tile's initial or its
/// count, the only such labels, named by the variant words `initials` and `count`.
fn centred_label(variant: &str) -> bool {
    variant.split(' ').any(|word| matches!(word, "initials" | "count"))
}

/// Whether two texts sit alike: at one x, or, in a component whose label is `centred` across, with
/// their middles within half a device pixel, as an icon tile's initial is, whatever the
/// letter.
fn same_text(a: &Part, b: &Part, centred: bool) -> bool {
    let middles = || centred && a.middle.zip(b.middle).is_some_and(|(m, n)| (m - n).abs() <= 1);
    (a.x == b.x || middles()) && a.y == b.y && lines_alike(a.height, b.height)
}

/// Whether two texts `a` and `b` device pixels tall are set on one line height: how many lines a
/// note's words wrap onto is its content's to decide, how tall each is isn't. A line both heights
/// are whole numbers of is at least the smallest type's.
fn lines_alike(a: i64, b: i64) -> bool {
    let (mut line, mut rest) = (a, b);
    while rest != 0 {
        (line, rest) = (rest, line % rest);
    }
    a == b || line >= SMALLEST_LINE
}

/// Whether two instances place their parts alike. What an instance shows is its content's to
/// decide (a ticked checkbox has a tick, an empty one none), so labels are compared when both have
/// one, and icons when both have as many.
fn same_parts(a: &[Part], b: &[Part], centred: bool) -> bool {
    let of = |parts: &[Part], what: &str| parts.iter().filter(|p| p.what == what).cloned().collect::<Vec<_>>();
    let (text_a, text_b) = (of(a, "text"), of(b, "text"));
    let (icons_a, icons_b) = (of(a, "icon"), of(b, "icon"));
    let texts_alike =
        text_a.is_empty() || text_b.is_empty() || text_a.iter().zip(&text_b).all(|(a, b)| same_text(a, b, centred));
    let icons_alike = icons_a.len() != icons_b.len() || icons_a == icons_b;
    texts_alike && icons_alike
}

/// A frame's boxes in order, each with its role's label. A text's words and an icon's symbol are
/// content, which a mode may change (a contrast ratio, a switch naming the other mode), so they
/// are left out, and with them the width the words take; where the text sits still counts. A box
/// drawn in one mode only is left out, with what it holds.
fn flatten(node: &Node, into: &mut Vec<(String, Rect)>) {
    if node.marks.only.is_some() {
        return;
    }
    let (label, bounds) = match node.role {
        Role::Text { .. } => (
            "Text".to_owned(),
            Rect {
                width: 0.0,
                ..node.bounds
            },
        ),
        Role::Icon { .. } => ("Icon".to_owned(), node.bounds),
        _ => (node.role.label(), node.bounds),
    };
    into.push((label, bounds));
    for child in &node.children {
        flatten(child, into);
    }
}

/// Each page's light frame with the same boxes as its dark one at the same scale: changing modes
/// changes colours, never geometry.
fn mode_invariant(frames: &[Frame], findings: &mut Vec<Finding>) {
    for frame in frames {
        drawn_in_its_mode(frame, &frame.root, &mut Vec::new(), findings);
    }
    for (index, frame) in frames.iter().enumerate() {
        let Some(other) = frames[..index]
            .iter()
            .find(|o| o.page == frame.page && same_scale(o.scale, frame.scale) && o.mode != frame.mode)
        else {
            continue;
        };
        let (mut a, mut b) = (Vec::new(), Vec::new());
        flatten(&other.root, &mut a);
        flatten(&frame.root, &mut b);
        let first_difference = a.iter().zip(&b).position(|(x, y)| x != y);
        let message = match first_difference {
            Some(at) => format!(
                "box {at} is {} {} here and {} {} in {}",
                b[at].0,
                b[at].1,
                a[at].0,
                a[at].1,
                other.name()
            ),
            None if a.len() != b.len() => {
                format!("{} boxes here and {} in {}", b.len(), a.len(), other.name())
            }
            None => continue,
        };
        findings.push(Finding {
            frame: frame.name(),
            rule: Rule::ModeInvariant,
            path: frame.page.clone(),
            message,
        });
    }
}

/// Every box of `node` that says it is drawn in one mode only, held to being drawn in that mode: a
/// declaration a mode outgrew is stale, and fails.
fn drawn_in_its_mode(frame: &Frame, node: &Node, path: &mut Vec<String>, findings: &mut Vec<Finding>) {
    if let Some(only) = &node.marks.only
        && *only != frame.mode
    {
        findings.push(Finding {
            frame: frame.name(),
            rule: Rule::ModeInvariant,
            path: path_text(path, &node.role),
            message: format!(
                "{} says it is drawn in {only} only, and is drawn in {}",
                node.role.label(),
                frame.mode
            ),
        });
    }
    let segment = !matches!(node.role, Role::Box);
    for (index, child) in node.children.iter().enumerate() {
        if segment {
            path.push(format!("{}[{index}]", node.role.label()));
        }
        drawn_in_its_mode(frame, child, path, findings);
        if segment {
            path.pop();
        }
    }
}

#[cfg(test)]
mod tests;
