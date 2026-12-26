//! Drawing a slider, and following the pointer on it.
//!
//! The pill is one widget that draws its icon, its label and its marks itself, and tells the
//! geometry check of the icon and the label it shows, as the QML slider does.

use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Pixels;
use iced::Point;
use iced::Rectangle;
use iced::Renderer;
use iced::Size as IcedSize;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::svg;
use iced::advanced::text;
use iced::advanced::text::Paragraph as _;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::alignment;
use iced::widget;

use super::Direction;
use super::KNOB_NUDGE;
use super::Label;
use super::MOST_MARKED;
use super::NUDGE;
use super::Preview;
use super::Size;
use super::Slider;
use super::Track;
use super::Value;
use super::percent;
use super::stick;
use crate::color;
use crate::component::hint::Held;
use crate::component::hint::Opens;
use crate::component::hint::placed_hint;
use crate::control::Fade;
use crate::focus::Neon;
use crate::focus::Tone;
use crate::icon::symbol;
use crate::look::Look;
use crate::motion::Motion;
use crate::motion::Tween;
use crate::probe::Role;
use crate::text::font;
use crate::text::line_height;
use crate::text::paragraph;
use crate::text::tabular::Tabular;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size as SizeToken;
use crate::tokens::Space;
use crate::tokens::Type;

type Paragraph = <Renderer as text::Renderer>::Paragraph;

pub(super) struct Pill<'a, M> {
    slider: Slider<'a, M>,
    look: Look,
    /// Its icon's hints where the icon is a button: for a press going down the stops, then up
    /// them; one alone for a toggle.
    hints: Vec<Element<'a, M>>,
}

impl<'a, M: Clone + 'a> Pill<'a, M> {
    pub(super) fn new(look: &Look, slider: Slider<'a, M>) -> Self {
        let ways: &[Direction] = match (slider.icon_presses(), slider.stepped()) {
            (false, _) => &[],
            (true, false) => &[Direction::Down],
            (true, true) => &[Direction::Down, Direction::Up],
        };
        let side = slider.size.height();
        let shown = slider.icon_focused || slider.icon_preview.is_some();
        let hints = ways
            .iter()
            .map(|&way| {
                let circle = widget::Space::new().width(side).height(side);
                placed_hint(look, circle, slider.icon_hint(way), shown, Held::Start, Opens::Below)
            })
            .collect();
        Pill {
            slider,
            look: *look,
            hints,
        }
    }
}

/// What the pill keeps between frames.
struct State {
    /// The fraction under the pointer while a press on the track holds it.
    drag: Option<f32>,
    /// The stop the app was last told of as a drag passes them.
    told: Value,
    /// The fraction the fill shows when no drag holds it: it eases to a new value, and settles on
    /// a stop after a drag.
    shown: Tween,
    /// The anchor dot's scale, popping in from nothing when the value comes to rest on a mark.
    anchor: Tween,
    /// The mark the value last rested on, so a new one pops.
    resting: Option<f32>,
    /// Which way the icon steps a slider with stops next.
    direction: Direction,
    /// Sideways turns of the wheel short of a whole notch.
    turned: f32,
    hovered: bool,
    over_icon: bool,
    pressing_icon: bool,
    fades: Fades,
    /// Each label it may show, shaped: one, or every stop's name; and the style they are in.
    labels: Vec<(String, Words)>,
    style: Type,
    /// The widest the number reads, and its width.
    widest: (String, f32),
}

/// How far each of a slider's states shows, 0 to 1, fading as it changes.
struct Fades {
    hover: Fade,
    press: Fade,
    icon_hover: Fade,
    icon_press: Fade,
    icon_lit: Fade,
    /// Its second state.
    toggled: Fade,
    /// A compact slider's number, under the pointer.
    number: Fade,
}

impl Fades {
    fn at(targets: &Targets, now: Instant) -> Fades {
        Fades {
            hover: Fade::new(targets.hover, Duration::Short, now),
            press: Fade::new(targets.press, Duration::Micro, now),
            icon_hover: Fade::new(targets.icon_hover, Duration::Short, now),
            icon_press: Fade::new(targets.icon_press, Duration::Micro, now),
            icon_lit: Fade::new(targets.icon_lit, Duration::Short, now),
            toggled: Fade::new(targets.toggled, Duration::Short, now),
            number: Fade::new(targets.number, Duration::Micro, now),
        }
    }

    fn to(&mut self, targets: &Targets, motion: Motion, now: Instant) {
        self.hover.to(targets.hover, motion, now);
        self.press.to(targets.press, motion, now);
        self.icon_hover.to(targets.icon_hover, motion, now);
        self.icon_press.to(targets.icon_press, motion, now);
        self.icon_lit.to(targets.icon_lit, motion, now);
        self.toggled.to(targets.toggled, motion, now);
        self.number.to(targets.number, motion, now);
    }

    fn moving(&self, motion: Motion, now: Instant) -> bool {
        [
            &self.hover,
            &self.press,
            &self.icon_hover,
            &self.icon_press,
            &self.icon_lit,
            &self.toggled,
            &self.number,
        ]
        .into_iter()
        .any(|fade| fade.moving(motion, now))
    }
}

/// Where each of [`Fades`] is going.
#[derive(Default)]
struct Targets {
    hover: f32,
    press: f32,
    icon_hover: f32,
    icon_press: f32,
    icon_lit: f32,
    toggled: f32,
    number: f32,
}

/// 1 for a state it is in, 0 for one it isn't.
fn full(on: bool) -> f32 {
    f32::from(u8::from(on))
}

/// A label shaped on one line: a name, or a number with its figures tabular.
enum Words {
    Plain(Paragraph),
    Tabular(Tabular),
}

impl Words {
    fn new(content: &str, style: Type) -> Words {
        if style.tabular() {
            Words::Tabular(Tabular::new(content, style))
        } else {
            Words::Plain(shaped(content, style))
        }
    }

    fn width(&self) -> f32 {
        match self {
            Words::Plain(paragraph) => paragraph.min_width(),
            Words::Tabular(line) => line.width(),
        }
    }

    fn draw(&self, renderer: &mut Renderer, at: Point, colour: Color, clip: Rectangle) {
        use iced::advanced::text::Renderer as _;

        match self {
            Words::Plain(paragraph) => renderer.fill_paragraph(paragraph, at, colour, clip),
            Words::Tabular(line) => line.draw(renderer, at, colour, clip),
        }
    }
}

/// A label `content` in `style`, shaped on one line.
fn shaped(content: &str, style: Type) -> Paragraph {
    paragraph(text::Text {
        content,
        bounds: IcedSize::INFINITE,
        size: Pixels(f32::from(style.size())),
        line_height: line_height(style),
        font: font(style),
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Auto,
        wrapping: text::Wrapping::None,
    })
}

impl<M: Clone> Pill<'_, M> {
    fn stepped(&self) -> bool {
        self.slider.stepped()
    }

    fn enabled(&self) -> bool {
        self.slider.enabled()
    }

    /// Whether its label is a number: tabular, as wide as its widest, and shown by a compact
    /// slider only under the pointer. A knob's words are always shown.
    fn numeric(&self) -> bool {
        !self.slider.knob && !self.slider.toggled() && matches!(self.slider.label, Label::Number(_))
    }

    fn style(&self) -> Type {
        if self.numeric() || self.slider.knob {
            Type::LabelNumber
        } else {
            Type::Label
        }
    }

    /// The labels it may show, in order: a stop's name is the one at its index.
    fn label_texts(&self) -> Vec<String> {
        if let Some(toggle) = self.slider.toggle.as_ref().filter(|toggle| toggle.on) {
            return vec![toggle.words.clone()];
        }
        match &self.slider.label {
            Label::Number(None) => vec![percent(self.slider.value.fraction())],
            Label::Number(Some(text)) | Label::Words(text) => vec![text.clone()],
            Label::Stops(names) => names.clone(),
        }
    }

    /// Which of its icon's hints names its next press.
    fn hint(&self, state: &State) -> Option<usize> {
        match (self.hints.len(), state.direction) {
            (0, _) => None,
            (2, Direction::Up) => Some(1),
            _ => Some(0),
        }
    }

    /// The sticky point's pull, as a fraction of a track `width` wide.
    fn hold(&self, width: f32) -> f32 {
        f32::from(SizeToken::SliderHold.px()) / (width - self.slider.size.height()).max(1.0)
    }

    /// The fraction under the pointer at `x` on a track `width` wide, held on the sticky point
    /// while near it.
    fn fraction_at(&self, width: f32, x: f32) -> f32 {
        let fraction = Track::new(self.slider.size, width, width, self.slider.knob).fraction_at(x);
        match self.slider.sticky {
            Some(point) => stick(fraction, point, self.hold(width)),
            None => fraction,
        }
    }

    /// The mark the value rests on at `now`: a slider with stops at rest on its stop, or a sticky
    /// point the value holds at.
    fn resting(&self, state: &State, now: Instant) -> Option<f32> {
        if self.stepped() {
            return (state.drag.is_none() && !state.shown.moving(now)).then(|| self.slider.value.fraction());
        }
        // Held there by the pointer, or set there and the fill arrived: never ahead of the fill.
        let at = match state.drag {
            Some(fraction) => fraction,
            None if state.shown.moving(now) => return None,
            None => self.slider.value.fraction(),
        };
        self.slider.sticky.filter(|point| (at - point).abs() < 1e-4)
    }

    /// Where each of its states is going.
    fn targets(&self, state: &State) -> Targets {
        let slider = &self.slider;
        let toggled = full(slider.toggled());
        let number = full(
            slider.size == Size::Regular
                || state.hovered
                || state.drag.is_some()
                || slider.focused
                || slider.preview.is_some(),
        );
        if !self.enabled() {
            return Targets {
                toggled,
                number,
                ..Targets::default()
            };
        }
        let pressed = state.drag.is_some() || slider.preview == Some(Preview::Pressed);
        let buttoned = slider.icon_presses();
        // While the pointer is on its icon's button, the button answers and the slider rests.
        let hovered = slider.preview.is_some() || (state.hovered && !(buttoned && state.over_icon));
        let keyed = slider.icon_keyed && slider.focused;
        let icon_pressed = slider.icon_preview == Some(Preview::Pressed) || state.pressing_icon || keyed;
        Targets {
            hover: full(hovered || pressed),
            press: full(pressed),
            icon_hover: full(buttoned && (state.over_icon || icon_pressed || slider.icon_preview.is_some())),
            icon_press: full(buttoned && icon_pressed),
            icon_lit: full(buttoned && (slider.icon_focused || keyed)),
            toggled,
            number,
        }
    }

    /// Pops the anchor in when the value has come to rest on a new mark, and fades its states
    /// toward where they are going.
    fn refresh(&self, state: &mut State, now: Instant) {
        let motion = self.look.motion;
        let resting = self.resting(state, now);
        if resting != state.resting {
            if motion.is_reduced() {
                state.anchor = Tween::new(1.0, Duration::Short, Easing::Pop);
            } else {
                state.anchor = Tween::new(0.0, Duration::Short, Easing::Pop);
                state.anchor.to(1.0, now);
            }
            state.resting = resting;
        }
        let targets = self.targets(state);
        state.fades.to(&targets, motion, now);
    }

    /// Eases the fill to `fraction`, or with reduced motion puts it there.
    fn ease(&self, state: &mut State, fraction: f32, now: Instant) {
        if self.look.motion.is_reduced() {
            state.shown = Tween::new(fraction, Duration::Short, self.easing());
        } else {
            state.shown.to(fraction, now);
        }
    }

    fn moving(&self, state: &State, now: Instant) -> bool {
        state.shown.moving(now) || state.anchor.moving(now) || state.fades.moving(self.look.motion, now)
    }

    /// Whether `at`, a point in the pill, is on the icon's circle.
    fn on_icon(&self, at: Point) -> bool {
        let radius = self.slider.size.height() / 2.0;
        (at.x - radius).hypot(at.y - radius) <= radius
    }

    fn easing(&self) -> Easing {
        if self.stepped() {
            Easing::StandardDecel
        } else {
            Easing::Standard
        }
    }

    /// What one frame draws with, worked out once.
    fn paint<'s>(&self, state: &'s State, now: Instant, bounds: Rectangle) -> Paint<'s> {
        let c = &self.look.colors;
        let scale = self.look.scale;
        let motion = self.look.motion;
        let dim = if self.enabled() {
            1.0
        } else {
            Opacity::DisabledContent.value()
        };
        let fraction = state.drag.unwrap_or_else(|| state.shown.value(now));
        let last = state.labels.len().saturating_sub(1);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "Rounded and clamped to 0..=last, a handful of stops."
        )]
        let index = ((fraction * last as f32).round() as usize).min(last);
        let label = state.labels.get(index);
        let natural = label.map_or(0.0, |(_, words)| words.width());
        let widest = if self.numeric() {
            natural.max(state.widest.1)
        } else {
            natural
        };
        let pad = f32::from(Space::S12.px());
        let label_left = bounds.width - pad - widest;
        let track = Track::new(self.slider.size, bounds.width, label_left, self.slider.knob);
        let fill_end = scale
            .snap(track.centre(fraction) + bounds.height / 2.0)
            .min(bounds.width);
        let toggled = state.fades.toggled.value(motion, now);
        let tone = color::mix(c.primary, c.secondary, toggled);
        let on_tone = color::mix(c.on_primary, c.on_secondary, toggled);
        // Room for the label between the icon and the far end: without it, none is drawn.
        let cramped = label_left < bounds.height + f32::from(Space::S4.px());
        let shown = if cramped || label.is_none_or(|(text, _)| text.is_empty()) {
            0.0
        } else if self.numeric() {
            state.fades.number.value(motion, now).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let line = f32::from(self.style().line());
        let width = scale.snap_up(natural);
        Paint {
            fraction,
            track,
            fill_end,
            tone,
            fill: color::alpha(
                self.lifted(
                    tone,
                    state.fades.hover.value(motion, now),
                    state.fades.press.value(motion, now),
                ),
                dim,
            ),
            on_fill: color::alpha(on_tone, dim),
            on_track: color::alpha(c.on_surface, dim),
            dim,
            label,
            natural,
            label_at: Rectangle {
                x: bounds.width - pad - width,
                y: scale.snap((bounds.height - line) / 2.0),
                width,
                height: line,
            },
            label_shown: shown,
        }
    }

    /// `tone` brightened toward the palette's bright end as far as it is hovered and pressed.
    fn lifted(&self, tone: Color, hover: f32, press: f32) -> Color {
        let lift = (hover * Opacity::Hover.value()).max(press * Opacity::Held.value());
        color::mix(tone, self.look.bright(), lift)
    }

    /// Where the icon is, from the slider's top left.
    fn icon_at(&self) -> Rectangle {
        let side = f32::from(Type::Label.icon().px());
        let inset = self.look.scale.snap((self.slider.size.height() - side) / 2.0);
        Rectangle::new(Point::new(inset, inset), IcedSize::new(side, side))
    }

    fn draw_track(&self, renderer: &mut Renderer, bounds: Rectangle, paint: &Paint<'_>) {
        use iced::advanced::Renderer as _;

        let pill = Border::default().rounded(bounds.height / 2.0);
        let mut filled = |bounds: Rectangle, colour: Color| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: pill,
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(colour),
            );
        };
        let track = self.look.colors.surface_container_highest;
        filled(bounds, color::alpha(track, Opacity::Track.value() * paint.dim));
        if !self.slider.knob {
            let fill = Rectangle {
                width: paint.fill_end,
                ..bounds
            };
            filled(fill, paint.fill);
        }
    }

    /// The steps on either side of the fill, each in its side's colour, and the anchor of the mark
    /// the value rests on; on a knob, over it.
    fn draw_marks(&self, renderer: &mut Renderer, state: &State, now: Instant, bounds: Rectangle, paint: &Paint<'_>) {
        let points: Vec<f32> = match self.slider.value {
            Value::Stop { count, .. } if count > MOST_MARKED => Vec::new(),
            Value::Stop { count, .. } if count > 1 => {
                let last = f32::from(count - 1);
                (0..count).map(|stop| f32::from(stop) / last).collect()
            }
            Value::Stop { .. } | Value::Continuous(_) => self.slider.sticky.into_iter().collect(),
        };
        let track = &paint.track;
        for mark in track.marks(&points, paint.fraction, self.resting(state, now)) {
            let (side, colour) = if mark.anchor {
                (track.anchor * state.anchor.value(now).max(0.0), paint.on_fill)
            } else if mark.on_fill {
                (track.stop, color::alpha(paint.on_fill, Opacity::Subdued.value()))
            } else {
                (track.stop, color::alpha(self.look.colors.on_surface_variant, paint.dim))
            };
            let at = Point::new(bounds.x + mark.x, bounds.y + bounds.height / 2.0);
            if self.slider.knob && mark.anchor {
                continue;
            }
            dot(renderer, at, side, colour);
        }
    }

    /// The knob over the icon and the words, with the anchor of the mark it rests on.
    fn draw_knob(
        &self,
        renderer: &mut Renderer,
        state: &State,
        now: Instant,
        bounds: Rectangle,
        paint: &Paint<'_>,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;

        let side = paint.track.knob_side();
        let left = self.look.scale.snap(paint.track.centre(paint.fraction) - side / 2.0);
        let centre = bounds.y + bounds.height / 2.0;
        let resting = self.resting(state, now);
        renderer.with_layer(*viewport, |renderer| {
            dot(
                renderer,
                Point::new(bounds.x + left + side / 2.0, centre),
                side,
                paint.fill,
            );
            if let Some(rest) = resting {
                let anchor = paint.track.anchor * state.anchor.value(now).max(0.0);
                let at = Point::new(bounds.x + paint.track.centre(rest), centre);
                dot(renderer, at, anchor, paint.on_fill);
            }
        });
    }

    /// The icon in the circle the slider starts with, on the fill, or a knob's track; the circle
    /// lit and lifted as far as it is a button under the pointer or held.
    fn draw_icon(
        &self,
        renderer: &mut Renderer,
        state: &State,
        now: Instant,
        bounds: Rectangle,
        paint: &Paint<'_>,
        viewport: &Rectangle,
    ) {
        use iced::advanced::svg::Renderer as _;

        let motion = self.look.motion;
        let (hover, press) = (
            state.fades.icon_hover.value(motion, now),
            state.fades.icon_press.value(motion, now),
        );
        let lit = state.fades.icon_lit.value(motion, now);
        let circle = Rectangle::new(bounds.position(), IcedSize::new(bounds.height, bounds.height));
        let shown = lit.max(hover);
        if shown > 0.0 {
            let fill = color::alpha(self.lifted(paint.tone, hover, press), shown * paint.dim);
            dot(renderer, circle.center(), circle.width, fill);
        }
        let ink = if self.slider.knob {
            paint.on_track
        } else {
            paint.on_fill
        };
        let icon = Type::Label.icon();
        renderer.draw_svg(
            svg::Svg::new(symbol(self.slider.glyph_at(paint.fraction), icon, self.look.scale))
                .color(Color { a: 1.0, ..ink })
                .opacity(ink.a),
            self.icon_at() + Vector::new(bounds.x, bounds.y),
            *viewport,
        );
        if lit > 0.0 {
            Neon::tube(&self.look, Radius::Full, Tone::Accent).draw(renderer, circle, lit, press, viewport);
        }
    }

    /// The label at the far end: in the track's content colour over the track and the fill's over
    /// the fill, split where the fill ends.
    fn draw_label(&self, renderer: &mut Renderer, bounds: Rectangle, paint: &Paint<'_>, viewport: &Rectangle) {
        let Some((_, words)) = paint.label else {
            return;
        };
        if paint.label_shown <= 0.0 {
            return;
        }
        let at = bounds.position() + Vector::new(paint.label_at.x, paint.label_at.y);
        let split = if self.slider.knob { 0.0 } else { paint.fill_end };
        let over_track = Rectangle {
            x: bounds.x + split,
            width: (bounds.width - split).max(0.0),
            ..bounds
        };
        let over_fill = Rectangle { width: split, ..bounds };
        for (clip, colour) in [(over_track, paint.on_track), (over_fill, paint.on_fill)] {
            if let Some(clip) = clip.intersection(viewport) {
                words.draw(renderer, at, color::alpha(colour, paint.label_shown), clip);
            }
        }
    }

    /// Tells the app where a drag has the value: a continuous one as it moves, or on a live slider
    /// with stops each stop it passes.
    fn tell(&self, state: &mut State, fraction: f32, shell: &mut Shell<'_, M>) {
        let Some(on_change) = &self.slider.on_change else {
            return;
        };
        let at = self.slider.value.at(fraction);
        if self.stepped() {
            if !self.slider.live || at == state.told {
                return;
            }
            state.told = at;
        }
        shell.publish(on_change(at));
    }

    /// Lets go of a drag at `fraction`: one with stops settles on the nearest.
    fn settle(&self, state: &mut State, fraction: f32, now: Instant, shell: &mut Shell<'_, M>) {
        state.shown = Tween::new(fraction, Duration::Short, self.easing());
        if !self.stepped() {
            return;
        }
        let settled = self.slider.value.at(fraction);
        self.ease(state, settled.fraction(), now);
        if let Some(on_change) = &self.slider.on_change
            && !(self.slider.live && settled == state.told)
        {
            shell.publish(on_change(settled));
        }
    }

    /// A press on the icon: the next stop, or the app's own.
    fn press_icon(&self, state: &mut State, shell: &mut Shell<'_, M>) {
        if self.stepped() {
            let (next, direction) = self.slider.value.turn(state.direction);
            state.direction = direction;
            if let Some(on_change) = &self.slider.on_change {
                shell.publish(on_change(next));
            }
        } else if let Some(message) = &self.slider.on_icon {
            shell.publish(message.clone());
        }
    }

    /// A sideways turn of the wheel by `notches`, right positive.
    fn turn(&self, state: &mut State, notches: f32, shell: &mut Shell<'_, M>) {
        state.turned += notches;
        let nudge = if self.slider.knob { KNOB_NUDGE } else { NUDGE };
        let mut value = self.slider.value;
        while state.turned.abs() >= 1.0 {
            value = value.step_by(state.turned > 0.0, nudge);
            state.turned -= state.turned.signum();
        }
        if value != self.slider.value
            && let Some(on_change) = &self.slider.on_change
        {
            shell.publish(on_change(value));
        }
    }
}

/// How far a touchpad glides sideways for one notch of the wheel, in logical pixels, as the
/// browsers count a line.
const NOTCH: f32 = 100.0;

/// A filled circle `side` wide round `centre`.
fn dot(renderer: &mut Renderer, centre: Point, side: f32, colour: Color) {
    use iced::advanced::Renderer as _;

    renderer.fill_quad(
        renderer::Quad {
            bounds: Rectangle::new(
                Point::new(centre.x - side / 2.0, centre.y - side / 2.0),
                IcedSize::new(side, side),
            ),
            border: Border::default().rounded(side / 2.0),
            ..renderer::Quad::default()
        },
        Background::Color(colour),
    );
}

/// What a frame of the pill draws with.
struct Paint<'s> {
    /// The fraction the fill shows.
    fraction: f32,
    track: Track,
    /// Where the fill ends, on a device pixel.
    fill_end: f32,
    /// The fill's colour at rest.
    tone: Color,
    fill: Color,
    /// The content colour over the fill.
    on_fill: Color,
    /// The content colour over the track.
    on_track: Color,
    /// The disabled dimming, 1 when enabled.
    dim: f32,
    label: Option<&'s (String, Words)>,
    /// The label's own width.
    natural: f32,
    /// The label's box, from the slider's top left.
    label_at: Rectangle,
    /// How far the label shows, 0 to 1.
    label_shown: f32,
}

impl<M: Clone> Widget<M, Theme, Renderer> for Pill<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let now = Instant::now();
        let fraction = self.slider.value.fraction();
        let mut state = State {
            drag: None,
            told: self.slider.value,
            shown: Tween::new(fraction, Duration::Short, self.easing()),
            anchor: Tween::new(1.0, Duration::Short, Easing::Pop),
            resting: None,
            direction: Direction::default(),
            turned: 0.0,
            hovered: false,
            over_icon: false,
            pressing_icon: false,
            fades: Fades::at(&Targets::default(), now),
            labels: Vec::new(),
            style: self.style(),
            widest: (String::new(), 0.0),
        };
        state.resting = self.resting(&state, now);
        state.fades = Fades::at(&self.targets(&state), now);
        tree::State::new(state)
    }

    fn children(&self) -> Vec<Tree> {
        self.hints.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let now = Instant::now();
        let state = tree.state.downcast_mut::<State>();
        if state.drag.is_none() {
            self.ease(state, self.slider.value.fraction(), now);
        }
        self.refresh(state, now);
        tree.diff_children(&self.hints);
    }

    fn size(&self) -> IcedSize<Length> {
        IcedSize::new(Length::Fill, Length::Fixed(self.slider.size.height()))
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let style = self.style();
        let height = self.slider.size.height();
        let state = tree.state.downcast_mut::<State>();
        let texts = self.label_texts();
        let same = state.style == style && state.labels.iter().map(|(text, _)| text).eq(&texts);
        if !same {
            state.labels = texts
                .into_iter()
                .map(|text| {
                    let words = Words::new(&text, style);
                    (text, words)
                })
                .collect();
        }
        if !same || state.widest.0 != self.slider.widest {
            let width = Words::new(&self.slider.widest, style).width();
            state.widest = (self.slider.widest.clone(), width);
        }
        state.style = style;
        let circle = layout::Limits::new(IcedSize::ZERO, IcedSize::new(height, height));
        let hints = self
            .hints
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(hint, tree)| hint.as_widget_mut().layout(tree, renderer, &circle))
            .collect();
        let size = limits.resolve(Length::Fill, Length::Fixed(height), IcedSize::ZERO);
        layout::Node::with_children(size, hints)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let paint = self.paint(state, Instant::now(), bounds);
        let mut label = paint
            .label
            .filter(|_| paint.label_shown > 0.0)
            .map(|(content, _)| Role::Text {
                content: content.clone(),
                natural: kubaos_geometry::Size {
                    width: paint.natural,
                    height: paint.label_at.height,
                },
            });
        let mut icon = Role::Icon {
            name: self.slider.glyph_at(paint.fraction).name().to_owned(),
        };
        let from = Vector::new(bounds.x, bounds.y);
        let hint = self.hint(state);
        let knob = self.slider.knob;
        let (label_at, icon_at) = (paint.label_at + from, self.icon_at() + from);
        // The icon sits in the circle the slider starts with, not in the whole slider.
        let circle = Rectangle::new(bounds.position(), IcedSize::new(bounds.height, bounds.height));
        let mut icon = |operation: &mut dyn Operation| {
            operation.custom(None, circle, &mut Role::Box);
            operation.traverse(&mut |operation| operation.custom(None, icon_at, &mut icon));
        };
        operation.traverse(&mut |operation| {
            if knob {
                icon(operation);
            }
            if let Some(label) = &mut label {
                operation.custom(None, label_at, label);
            }
            if !knob {
                icon(operation);
            }
            if let Some(at) = hint
                && let Some(layout) = layout.children().nth(at)
            {
                self.hints[at]
                    .as_widget_mut()
                    .operate(&mut tree.children[at], layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let now = Instant::now();
        let state = tree.state.downcast_mut::<State>();
        if let Some(at) = self.hint(state)
            && let Some(layout) = layout.children().nth(at)
        {
            self.hints[at].as_widget_mut().update(
                &mut tree.children[at],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        match event {
            Event::Window(iced::window::Event::RedrawRequested(at)) => {
                self.refresh(state, *at);
                if self.moving(state, *at) {
                    shell.request_redraw();
                }
                return;
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let over = cursor.is_over(bounds);
                let over_icon = over && self.on_icon(Point::new(position.x - bounds.x, position.y - bounds.y));
                if over != state.hovered || over_icon != state.over_icon {
                    state.hovered = over;
                    state.over_icon = over_icon;
                    shell.request_redraw();
                }
                if state.drag.is_some() {
                    let fraction = self.fraction_at(bounds.width, position.x - bounds.x);
                    state.drag = Some(fraction);
                    self.tell(state, fraction, shell);
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if self.enabled() => {
                let Some(at) = cursor.position_in(bounds) else {
                    return;
                };
                if self.slider.icon_presses() && self.on_icon(at) {
                    state.pressing_icon = true;
                } else {
                    let fraction = self.fraction_at(bounds.width, at.x);
                    state.drag = Some(fraction);
                    state.told = self.slider.value;
                    self.tell(state, fraction, shell);
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if std::mem::take(&mut state.pressing_icon) {
                    if cursor.position_in(bounds).is_some_and(|at| self.on_icon(at)) {
                        self.press_icon(state, shell);
                    }
                    shell.request_redraw();
                }
                if let Some(fraction) = state.drag.take() {
                    self.settle(state, fraction, now, shell);
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if self.enabled() && cursor.is_over(bounds) => {
                let (across, down) = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => (x, y),
                    mouse::ScrollDelta::Pixels { x, y } => (x / NOTCH, y / NOTCH),
                };
                // A turn mostly up or down is the page's, scrolling past the slider.
                if across.abs() <= down.abs() {
                    return;
                }
                self.turn(state, -across, shell);
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                state.hovered = false;
                state.over_icon = false;
                shell.request_redraw();
            }
            _ => return,
        }
        self.refresh(state, now);
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let now = Instant::now();
        let bounds = layout.bounds();
        let paint = self.paint(state, now, bounds);
        self.draw_track(renderer, bounds, &paint);
        self.draw_marks(renderer, state, now, bounds, &paint);
        self.draw_icon(renderer, state, now, bounds, &paint, viewport);
        self.draw_label(renderer, bounds, &paint, viewport);
        if self.slider.knob {
            self.draw_knob(renderer, state, now, bounds, &paint, viewport);
        }
        // The hint's control draws nothing itself, but learns here what cuts its bubble.
        if let Some(at) = self.hint(state)
            && let Some(layout) = layout.children().nth(at)
        {
            self.hints[at]
                .as_widget()
                .draw(&tree.children[at], renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let at = self.hint(tree.state.downcast_ref::<State>())?;
        let layout = layout.children().nth(at)?;
        self.hints[at]
            .as_widget_mut()
            .overlay(&mut tree.children[at], layout, renderer, viewport, translation)
    }
}
