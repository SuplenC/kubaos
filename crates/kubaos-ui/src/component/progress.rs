//! Progress: a bar for work that knows how far it is, a spinner for work that doesn't, and a panel
//! that follows one job to its end.

use std::f32::consts::PI;
use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
use iced::Radians;
use iced::Rectangle;
use iced::Renderer;
use iced::Shadow;
use iced::Size as IcedSize;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::renderer;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::alignment::Horizontal;
use iced::mouse;
use iced::widget;
use iced::widget::canvas;
use iced::widget::canvas::Path;
use iced::widget::canvas::Stroke;

use crate::color;
use crate::focus::ContentGlow;
use crate::focus::Tone;
use crate::focus::stroke_glow;
use crate::icon;
use crate::icon::Icon;
use crate::icon::icon;
use crate::layout::Extent;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::look::radius;
use crate::motion::Tween;
use crate::probe;
use crate::probe::Align;
use crate::probe::Axis;
use crate::probe::Fixed;
use crate::probe::Tag;
use crate::scale::Scale;
use crate::snap::centre_x;
use crate::text::aligned;
use crate::text::centred::centred;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::IconSize;
use crate::tokens::Mode;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Shadow as ShadowToken;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// A bar filled to `fraction` (0 to 1), the fill glowing in its own colour at night while the
/// signs are on. The fill follows the
/// work over [`Duration::Short`] on [`Easing::Linear`], so it moves with the work instead of
/// jumping; a bar that shows up already part full starts there.
pub fn bar<'a, M: 'a>(look: &Look, fraction: f32) -> Element<'a, M> {
    drawn(look, fraction, true, Fill::Accent)
}

/// [`bar`] on a danger banner's red: the fill in the error colour on a pale track, so the work
/// that destroys something reads as red all the way.
pub fn danger_bar<'a, M: 'a>(look: &Look, fraction: f32) -> Element<'a, M> {
    drawn(look, fraction, true, Fill::Danger)
}

/// [`bar`] for a fraction the app already times against the clock (how long a held button has been
/// held): drawn where it is given, with no easing of its own to trail behind it.
pub fn timed_bar<'a, M: 'a>(look: &Look, fraction: f32) -> Element<'a, M> {
    drawn(look, fraction, false, Fill::Accent)
}

/// [`timed_bar`] on a danger banner's red: how long the button that erases a disk has been held.
pub fn danger_timed_bar<'a, M: 'a>(look: &Look, fraction: f32) -> Element<'a, M> {
    drawn(look, fraction, false, Fill::Danger)
}

/// `bar` under a caption over its end, a symbol and its words (how long is left): the caption's
/// line is `space.s8` above the bar and as wide as it, and keeps a line's height with nothing on
/// it, so the bar never moves as the caption comes and goes.
pub fn captioned<'a, M: 'a>(
    look: &Look,
    bar: impl Into<Element<'a, M>>,
    caption: Option<(Icon, String)>,
) -> Element<'a, M> {
    let muted = look.colors.on_surface_variant;
    let line: Element<'a, M> = if let Some((glyph, words)) = caption {
        row(look, Space::S8)
            .center()
            .push(icon(look, glyph, Type::Small.icon(), muted))
            .push(aligned(words, Type::Small, muted, Horizontal::Right, Length::Shrink))
            .into()
    } else {
        widget::Space::new()
            .height(Length::Fixed(f32::from(Type::Small.line())))
            .into()
    };
    let line = widget::container(line).width(Length::Fill).align_x(Horizontal::Right);
    stack(look, Space::S8).width(Extent::Fill).push(line).push(bar).into()
}

/// Where a job a [`progress_panel`] follows stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JobState {
    /// Going on, as far as it is, 0 to 1, once it can tell.
    Running(Option<f32>),
    Succeeded,
    Failed,
}

/// A job followed to its end, in a column [`Size::Column`] wide at most, centred in its room: its
/// state as one big symbol, a spinner `seconds` into its turn while it can't tell how far it is;
/// its `title`; its bar once it can; and a line with its state and the `message` it last said, if
/// it has said one.
pub fn progress_panel<'a, M: 'a>(
    look: &Look,
    title: impl Into<String>,
    state: JobState,
    message: &str,
    seconds: f32,
) -> Element<'a, M> {
    let c = look.colors;
    let (glyph, colour, variant) = match state {
        JobState::Running(_) => (Icon::HourglassTop, c.primary, "running"),
        JobState::Succeeded => (Icon::CheckCircle, c.primary, "succeeded"),
        JobState::Failed => (Icon::Error, c.error, "failed"),
    };
    let lead = if state == JobState::Running(None) {
        spinner(look, IconSize::S48, seconds, Tone::Accent)
    } else {
        icon(look, glyph, IconSize::S48, colour)
    };
    let fraction = match state {
        JobState::Running(fraction) => fraction,
        JobState::Succeeded => Some(1.0),
        JobState::Failed => None,
    };
    let said = match state {
        JobState::Running(Some(fraction)) => format!("{:.0}%", fraction * 100.0),
        JobState::Running(None) => "Running".to_owned(),
        JobState::Succeeded => "Done".to_owned(),
        JobState::Failed => "Failed".to_owned(),
    };
    let line = if message.is_empty() {
        said
    } else {
        format!("{said} · {message}")
    };
    let ink = if state == JobState::Failed {
        c.error
    } else {
        c.on_surface_variant
    };
    let column = stack(look, Space::S16)
        .center()
        .push(lead)
        .push(centred(look, title, Type::Headline, c.on_surface))
        .extend(fraction.map(|fraction| bar(look, fraction)))
        .push(centred(look, line, Type::Body, ink));
    let column = widget::container(column).max_width(f32::from(Size::Column.px()));
    let view = centre_x(look.scale, column);
    probe::component("ProgressPanel", [variant, "", ""], Fixed::NONE, view)
}

/// What a bar's fill says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fill {
    /// The accent: work going well.
    Accent,
    /// The error colour, on a danger banner's container: work that destroys something.
    Danger,
}

fn drawn<'a, M: 'a>(look: &Look, fraction: f32, follows: bool, kind: Fill) -> Element<'a, M> {
    let c = look.colors;
    let (fill, track) = match kind {
        Fill::Accent => (
            c.primary,
            color::alpha(c.surface_container_highest, Opacity::Track.value()),
        ),
        Fill::Danger => (c.error, color::alpha(c.on_error_container, Opacity::Tint.value())),
    };
    let fill = Bar {
        fraction: fraction.clamp(0.0, 1.0),
        follows,
        fill,
        track,
        glow: color::alpha(fill, ShadowToken::Glow.opacity() * look.signs()),
        scale: look.scale,
    };
    // The fill's row, as the geometry check has always seen it: the shell's bar reports the same.
    let parts = probe::probe(
        Tag::Layout {
            axis: Axis::X,
            gap: 0.0,
            align: Align::Start,
        },
        Element::new(fill),
    );
    let variant = if kind == Fill::Danger { "danger" } else { "" };
    probe::component("ProgressBar", [variant, "", ""], Fixed::HEIGHT, parts)
}

struct Bar {
    fraction: f32,
    /// Whether the fill eases to a new fraction, or is drawn where it is given.
    follows: bool,
    fill: Color,
    track: Color,
    /// The fill's own colour, as bright as the signs burn.
    glow: Color,
    scale: Scale,
}

/// How far the fill shows, on its way to the work's fraction.
struct Shown(Tween);

/// `shown` on its way to `fraction` from `now`, or there at once when the bar doesn't follow.
fn move_to(shown: &mut Tween, fraction: f32, follows: bool, now: Instant) {
    if follows {
        shown.to(fraction, now);
    } else {
        *shown = Tween::new(fraction, Duration::Short, Easing::Linear);
    }
}

impl<M> Widget<M, Theme, Renderer> for Bar {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Shown>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Shown(Tween::new(self.fraction, Duration::Short, Easing::Linear)))
    }

    fn diff(&self, tree: &mut Tree) {
        move_to(
            &mut tree.state.downcast_mut::<Shown>().0,
            self.fraction,
            self.follows,
            Instant::now(),
        );
    }

    fn size(&self) -> IcedSize<Length> {
        IcedSize::new(Length::Fill, Length::Fixed(f32::from(Size::Progress.px())))
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fill,
            Length::Fixed(f32::from(Size::Progress.px())),
            IcedSize::ZERO,
        ))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event
            && tree.state.downcast_ref::<Shown>().0.moving(*now)
        {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let pill = Border::default().rounded(radius(Radius::Full));
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: pill,
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(self.track),
        );
        let shown = tree
            .state
            .downcast_ref::<Shown>()
            .0
            .value(Instant::now())
            .clamp(0.0, 1.0);
        let width = self.scale.snap_up(bounds.width * shown).min(bounds.width);
        if width <= 0.0 {
            return;
        }
        renderer.fill_quad(
            renderer::Quad {
                bounds: Rectangle { width, ..bounds },
                border: pill,
                shadow: Shadow {
                    color: self.glow,
                    offset: Vector::new(0.0, f32::from(ShadowToken::Glow.y())),
                    blur_radius: f32::from(ShadowToken::Glow.blur()),
                },
                snap: true,
            },
            Background::Color(self.fill),
        );
    }
}

/// A spinner `size` across, `seconds` into its turn, in `tone`: a lit stretch of neon running round
/// an unlit ring. The ring is the tone at [`Opacity::SpinnerTrack`]; the arc,
/// [`tokens::SPINNER_ARC`] of the ring with round ends, is the tone's core at night with the
/// content glow round it, and the tone by day with none, as any lit line. It turns once every
/// [`tokens::SPINNER_TURN`] at one length, never breathing, and keeps turning with reduced motion:
/// a spinner standing still reads as a hang.
pub fn spinner<'a, M: 'a>(look: &Look, size: IconSize, seconds: f32, tone: Tone) -> Element<'a, M> {
    let variant = [icon::size_word(size), "", ""];
    let px = f32::from(size.px());
    let night = look.mode == Mode::Dark;
    let view: Element<'a, M> = canvas(Spinner {
        turns: seconds * 1000.0 / f32::from(tokens::SPINNER_TURN),
        ring: color::alpha(tone.tube(look), Opacity::SpinnerTrack.value()),
        arc: if night { tone.core(look) } else { tone.tube(look) },
        glow: if night {
            stroke_glow(look.scale, ContentGlow::Content)
        } else {
            Vec::new()
        },
        tube: tone.tube(look),
        width: look.scale.thin(),
    })
    .width(px)
    .height(px)
    .into();
    probe::component("Spinner", variant, Fixed::BOTH, view)
}

struct Spinner {
    /// How many turns the arc has run.
    turns: f32,
    ring: Color,
    arc: Color,
    /// The glow round the arc, as bands out from its stroke: each one's reach and opacity.
    glow: Vec<(f32, f32)>,
    /// The glow's colour.
    tube: Color,
    width: f32,
}

impl<M> canvas::Program<M> for Spinner {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let r = bounds.width.min(bounds.height) / 2.0 - self.width;
        let centre = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        frame.stroke(
            &Path::circle(centre, r),
            Stroke::default().with_width(self.width).with_color(self.ring),
        );
        let start = self.turns.fract() * 2.0 * PI;
        let arc = Path::new(|b| {
            b.arc(canvas::path::Arc {
                center: centre,
                radius: r,
                start_angle: Radians(start),
                end_angle: Radians(start + tokens::SPINNER_ARC * 2.0 * PI),
            });
        });
        for &(reach, opacity) in &self.glow {
            frame.stroke(
                &arc,
                Stroke::default()
                    .with_width(self.width + 2.0 * reach)
                    .with_color(color::alpha(self.tube, opacity))
                    .with_line_cap(canvas::LineCap::Round),
            );
        }
        frame.stroke(
            &arc,
            Stroke::default()
                .with_width(self.width)
                .with_color(self.arc)
                .with_line_cap(canvas::LineCap::Round),
        );
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests;
