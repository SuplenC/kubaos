//! Checkboxes and radio buttons: a box or a disc, then its label, all one press target.
//!
//! Their states are the state model's ([`crate::control`]), with the line on the box. Unpicked,
//! nothing is filled with the accent: the box is the highest container with an `outline` hairline,
//! and its line is the tube. Picked, the box is filled with the accent, unlit at night, its mark
//! the fill's label, and its line is the core inside the fill's edge. Picking one fades its fill
//! and mark in as its outline fades out.
//!
//! # Owns
//!
//! - [`checkbox`] and [`radio`], built up with [`Check`], and their [`Tick`].
//!
//! # Not here
//!
//! - How a control rests, lights and presses: [`crate::control`]. The line and the glow:
//!   [`crate::focus`].

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Rectangle;
use iced::Renderer;
use iced::advanced::Renderer as _;
use iced::advanced::renderer;
use iced::widget;
use iced::widget::text::Fragment;
use iced::widget::text::IntoFragment;

use crate::color;
use crate::component::button::Preview;
use crate::control::Control;
use crate::control::Face;
use crate::control::Ink;
use crate::control::Moment;
use crate::control::control;
use crate::fade::Timing;
use crate::fade::fading;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::icon::Icon;
use crate::icon::inked;
use crate::layout::row;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::centre;
use crate::text::text;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::IconSize;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// How much of something is picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tick {
    Empty,
    /// Some of a group: a dash.
    Partial,
    Full,
}

impl Tick {
    /// `picked` out of `total`. An empty group reads as unpicked, not as fully picked.
    pub fn of(picked: u32, total: u32) -> Tick {
        match picked {
            0 => Tick::Empty,
            n if n >= total => Tick::Full,
            _ => Tick::Partial,
        }
    }
}

/// What a box shows when it is picked: a checkbox's tick or dash, or a radio's dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Tick(Tick),
    Dot(bool),
}

impl Mark {
    fn picked(self) -> bool {
        match self {
            Mark::Tick(tick) => tick != Tick::Empty,
            Mark::Dot(picked) => picked,
        }
    }

    fn corner(self) -> Radius {
        match self {
            Mark::Tick(_) => Radius::Small,
            Mark::Dot(_) => Radius::Full,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Mark::Tick(_) => "Checkbox",
            Mark::Dot(_) => "Radio",
        }
    }
}

/// A checkbox or a radio, built up then drawn with [`Check::view`].
#[derive(Debug)]
pub struct Check<'a, M> {
    label: Fragment<'a>,
    mark: Mark,
    on_press: Option<M>,
    focused: bool,
    pressed: bool,
    preview: Option<Preview>,
}

/// A checkbox reading `label`, showing `tick`, disabled until it gets [`Check::on_press`]. For
/// several independent picks that apply together.
#[must_use]
pub fn checkbox<'a, M>(label: impl IntoFragment<'a>, tick: Tick) -> Check<'a, M> {
    Check::new(label, Mark::Tick(tick))
}

/// A radio button reading `label`, `picked` or not: one of a group of which exactly one is picked.
#[must_use]
pub fn radio<'a, M>(label: impl IntoFragment<'a>, picked: bool) -> Check<'a, M> {
    Check::new(label, Mark::Dot(picked))
}

impl<'a, M> Check<'a, M> {
    fn new(label: impl IntoFragment<'a>, mark: Mark) -> Check<'a, M> {
        Check {
            label: label.into_fragment(),
            mark,
            on_press: None,
            focused: false,
            pressed: false,
            preview: None,
        }
    }
}

impl<'a, M: Clone + 'a> Check<'a, M> {
    /// What Space, Enter or a click on it sends: a checkbox toggled, a radio picked.
    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        self.on_press_maybe(Some(message))
    }

    /// [`Check::on_press`] when there is a message; disabled otherwise.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        Check {
            on_press: message,
            ..self
        }
    }

    /// Whether the keyboard is on it.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Check { focused, ..self }
    }

    /// Whether Space or Enter holds it down while it is focused: its glow swells and an empty
    /// box's tube runs to its core.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        Check { pressed, ..self }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Check {
            preview: Some(preview),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let recipe = |r: &tokens::Recipe| color::recipe(&c, look.mode, r);
        let enabled = self.on_press.is_some();
        let lit = self.focused && enabled;
        let picked = self.mark.picked();
        let corner = self.mark.corner();
        let side = f32::from(Size::Check.px());
        // The tick is the box's content, in the mark's colour as the control gives it; the dash and
        // the dot are drawn with the box.
        let tick: Element<'a, M> = if self.mark == Mark::Tick(Tick::Full) {
            centre(look.scale, inked(look, Icon::Check, IconSize::S16))
        } else {
            widget::Space::new().into()
        };
        let ringed = focus_ring(
            look,
            widget::container(tick).width(side).height(side),
            corner,
            lit,
            Tone::Accent,
        )
        .filled(picked)
        .line(recipe(&tokens::PRIMARY_FILL_LINE), recipe(&tokens::PRIMARY_FILL_GLASS))
        .hot()
        .pressed(self.pressed && lit);
        let words = if enabled {
            c.on_surface
        } else {
            color::alpha(c.on_surface, Opacity::DisabledContent.value())
        };
        let content = row(look, Space::S12)
            .center()
            .push(ringed)
            .push(text(self.label, Type::Body, words));
        let mark = Ink {
            rest: recipe(&tokens::ON_PRIMARY_FILL),
            lit: recipe(&tokens::ON_PRIMARY_FILL_LIT),
            lit_off: recipe(&tokens::ON_PRIMARY_FILL),
        };
        let unpicked = Ink::steady(Color::TRANSPARENT);
        let pressable = control(look, content, corner, mark)
            .face(Shape::new(look, self.mark))
            .checked(picked)
            .off_ink(unpicked)
            .focused(lit)
            .key_pressed(self.pressed && lit)
            .on_press_maybe(self.on_press)
            .pin(self.preview.map(Preview::pin));
        probe::component(self.mark.name(), ["", "", ""], Fixed::HEIGHT, pressable)
    }
}

/// A checkbox's box on its own, `ticked` or not, for a part that is the control: a list's row. Its
/// tick comes and goes at once, as a checkbox's does.
pub(crate) fn box_alone<'a, M: Clone + 'a>(look: &Look, ticked: bool, enabled: bool) -> Element<'a, M> {
    alone(look, Mark::Tick(tick_of(ticked)), enabled, Shows::Cut).into()
}

/// A checkbox's box on its own for a part that is the control, a choice card, its tick fading with
/// the box as it is `ticked` or not.
pub(crate) fn box_fading<'a, M: Clone + 'a>(look: &Look, ticked: bool, enabled: bool) -> Control<'a, M> {
    alone(look, Mark::Tick(tick_of(ticked)), enabled, Shows::Fades)
}

/// A radio's disc on its own, `picked` or not, for a part that is the control: a choice card.
pub(crate) fn disc_alone<'a, M: Clone + 'a>(look: &Look, picked: bool, enabled: bool) -> Control<'a, M> {
    alone(look, Mark::Dot(picked), enabled, Shows::Cut)
}

fn tick_of(ticked: bool) -> Tick {
    if ticked { Tick::Full } else { Tick::Empty }
}

/// How a lone box's tick comes and goes.
#[derive(Clone, Copy)]
enum Shows {
    /// There only while ticked.
    Cut,
    /// Fading in and out over the box's own fade, and said nowhere once gone, as a clear part is.
    Fades,
}

/// `mark`'s box or disc on its own, fading as it is picked, with its tick as `shows` says: the
/// control is the part round it.
fn alone<'a, M: Clone + 'a>(look: &Look, mark: Mark, enabled: bool, shows: Shows) -> Control<'a, M> {
    let recipe = |r: &tokens::Recipe| color::recipe(&look.colors, look.mode, r);
    let side = f32::from(Size::Check.px());
    let picked = mark.picked();
    let ticked = mark == Mark::Tick(Tick::Full);
    let mark_ink = Ink {
        rest: recipe(&tokens::ON_PRIMARY_FILL),
        lit: recipe(&tokens::ON_PRIMARY_FILL_LIT),
        lit_off: recipe(&tokens::ON_PRIMARY_FILL),
    };
    let (tick, off_ink): (Element<'a, M>, Ink) = match shows {
        Shows::Cut if ticked => (
            centre(look.scale, inked(look, Icon::Check, IconSize::S16)),
            Ink::steady(Color::TRANSPARENT),
        ),
        Shows::Cut => (widget::Space::new().into(), Ink::steady(Color::TRANSPARENT)),
        // The fade is the tick's opacity, so its ink stays as it is rather than fading twice.
        Shows::Fades => {
            let fade = (Duration::Short, Easing::Standard);
            let timing = Timing {
                comes: fade,
                goes: fade,
            };
            let tick = centre(look.scale, inked(look, Icon::Check, IconSize::S16));
            (fading(look, tick, ticked, timing).into(), mark_ink)
        }
    };
    let content = widget::container(tick).width(side).height(side);
    control(look, content, mark.corner(), mark_ink)
        .face(Shape::new(look, mark))
        .checked(picked)
        .off_ink(off_ink)
        .enabled(enabled)
}

/// The box or the disc at the control's start, with a checkbox's dash or a radio's dot.
struct Shape {
    look: Look,
    mark: Mark,
}

impl Shape {
    fn new(look: &Look, mark: Mark) -> Shape {
        Shape { look: *look, mark }
    }
}

impl Face for Shape {
    fn draw(&self, renderer: &mut Renderer, bounds: Rectangle, moment: Moment) {
        let c = &self.look.colors;
        let scale = self.look.scale;
        let recipe = |r: &tokens::Recipe| color::recipe(c, self.look.mode, r);
        let side = f32::from(Size::Check.px());
        let at = Rectangle {
            x: bounds.x,
            y: bounds.y + scale.centre(bounds.height - side),
            width: side,
            height: side,
        };
        let shape = radius(self.mark.corner());
        let mut quad = |bounds: Rectangle, border: Border, colour: Color| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border,
                    snap: true,
                    ..renderer::Quad::default()
                },
                Background::Color(colour),
            );
        };
        let t = moment.checked;
        if moment.enabled {
            let picked = color::mix(
                recipe(&tokens::PRIMARY_FILL),
                recipe(&tokens::PRIMARY_FILL_PRESSED),
                moment.rise,
            );
            let rounded = Border::default().rounded(shape);
            quad(at, rounded, color::mix(c.surface_container_highest, picked, t));
            // Unpicked, the box is already the top of the container ladder: the state layer lies
            // on it.
            let layer = color::alpha(c.on_surface, Opacity::Press.value() * moment.rise * (1.0 - t));
            quad(at, rounded, layer);
            let edge = Border {
                color: color::alpha(c.outline, 1.0 - t),
                width: self.look.hairline(),
                radius: shape.into(),
            };
            quad(at, edge, Color::TRANSPARENT);
        } else {
            quad(
                at,
                Border::default().rounded(shape),
                color::alpha(c.on_surface, Opacity::DisabledContainer.value()),
            );
        }
        let ink = moment.ink;
        match self.mark {
            Mark::Tick(Tick::Partial) => {
                let thick = scale.thin();
                let inset = f32::from(Space::S4.px());
                let dash = Rectangle {
                    x: at.x + inset,
                    y: at.y + scale.snap((side - thick) / 2.0),
                    width: side - 2.0 * inset,
                    height: thick,
                };
                quad(dash, Border::default(), ink);
            }
            Mark::Dot(_) => {
                let dot = f32::from(Size::RadioDot.px());
                let offset = scale.snap((side - dot) / 2.0);
                let disc = Rectangle {
                    x: at.x + offset,
                    y: at.y + offset,
                    width: dot,
                    height: dot,
                };
                quad(disc, Border::default().rounded(dot / 2.0), ink);
            }
            Mark::Tick(_) => {}
        }
    }
}

#[cfg(test)]
mod tests;
