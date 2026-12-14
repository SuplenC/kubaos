//! The Backdrop template: a full-screen moment, a picture, a scrim over it and one thing in its
//! middle on whole device pixels (`docs/design/components/backdrop.md`).
//!
//! The picture can come toward you ([`Backdrop::pushed`]) and go dark ([`Backdrop::darkened`]).
//! Behind words and behind glass the backdrop arrives and lifts over `scene`, the picture, its
//! scrim and the thing fading as the thing rises; behind a dialog it keeps the dialog's own times,
//! and the dialog fades itself, given the same [`Shown`].
//!
//! # Owns
//!
//! - [`backdrop`] and its [`Backdrop`], the three [`Scrim`]s, and [`card`], where the questions'
//!   glass stands on a screen.
//!
//! # Not here
//!
//! - The parts that go where the room is short: [`super::gives_way`]. A dialog over an app's own
//!   window: [`crate::component::dialog::scrim`].

use std::f32::consts::PI;
use std::fmt;
use std::time;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Gradient;
use iced::Length;
use iced::Point;
use iced::Radians;
use iced::Rectangle;
use iced::Renderer;
use iced::Shadow;
use iced::Size;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::image;
use iced::advanced::image::Renderer as _;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::gradient;

use super::gives_way;
use crate::color;
use crate::component::dialog::Shown;
use crate::elevation;
use crate::elevation::Turning;
use crate::elevation::glass;
use crate::fade;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::scale::Scale;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::ScaleFactor;
use crate::tokens::Size as SizeToken;
use crate::tokens::Space;

/// What lies over the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scrim {
    /// Behind words: a band of `surface` at `opacity.backdrop` across the screen, solid behind the
    /// thing and fading to nothing over the `space.s64` above and below it.
    Band,
    /// Behind a dialog or a panel: `scrim` at `opacity.scrim` over all of it.
    Dim,
    /// Behind a flow of questions: nothing. The thing fills a card of the shell's glass ([`card`]).
    Glass,
}

impl Scrim {
    /// The scrim's name in the spec.
    pub fn name(self) -> &'static str {
        match self {
            Scrim::Band => "band",
            Scrim::Dim => "dim",
            Scrim::Glass => "glass",
        }
    }

    /// How opaque a backdrop with this scrim is, 0 to 1.
    fn opacity(self, look: &Look, shown: Shown) -> f32 {
        let motion = look.motion;
        match (self, shown) {
            (Scrim::Dim, _) => shown.opacity(look),
            (_, Shown::Open) => 1.0,
            (_, Shown::Opening(elapsed)) => motion.progress(Duration::Scene, Easing::EmphasizedDecel, elapsed),
            (_, Shown::Closing(elapsed)) => 1.0 - motion.progress(Duration::Scene, Easing::EmphasizedAccel, elapsed),
        }
    }

    /// How far under its place the thing is, over it as it lifts, in logical pixels on whole device
    /// pixels.
    fn rise(self, look: &Look, shown: Shown) -> f32 {
        if self == Scrim::Dim {
            return shown.rise(look);
        }
        let left = 1.0 - self.opacity(look, shown);
        let rise = match shown {
            Shown::Opening(_) => left,
            Shown::Closing(_) => -left,
            Shown::Open => 0.0,
        };
        if look.motion.is_reduced() {
            return 0.0;
        }
        look.scale.snap(rise * f32::from(Space::S24.px()))
    }

    /// Whether a backdrop with this scrim is still moving, so the app keeps drawing frames. One
    /// over a picture still fading in moves until `slow` has passed, too.
    pub fn moving(self, look: &Look, shown: Shown) -> bool {
        match (self, shown) {
            (Scrim::Dim, _) => shown.moving(look),
            (_, Shown::Open) => false,
            (_, Shown::Opening(elapsed) | Shown::Closing(elapsed)) => elapsed < look.motion.duration(Duration::Scene),
        }
    }

    /// Whether a backdrop with this scrim has lifted, so the app drops it.
    pub fn gone(self, look: &Look, shown: Shown) -> bool {
        match (self, shown) {
            (Scrim::Dim, _) => shown.gone(look),
            (_, Shown::Closing(elapsed)) => elapsed >= look.motion.duration(Duration::Scene),
            _ => false,
        }
    }
}

/// Where the questions' glass stands on a screen `size` large: `space.s32` in from its top and
/// sides, `space.s16` where the screen is under two columns wide, and `space.s12` off its foot, no
/// wider than a rail and two columns with `space.s40` beside each, centred on a whole device pixel.
/// Where [`elevation::Backdrop::cover`] is told the glass is.
#[must_use]
pub fn card(size: Size, scale: Scale) -> Rectangle {
    let column = f32::from(SizeToken::Column.px());
    let margin = f32::from(
        if size.width >= 2.0 * column {
            Space::S32
        } else {
            Space::S16
        }
        .px(),
    );
    let widest = f32::from(SizeToken::Rail.px()) + 2.0 * f32::from(Space::S40.px()) + 2.0 * column;
    let width = (size.width - 2.0 * margin).min(widest).max(0.0);
    Rectangle {
        x: scale.centre(size.width - width),
        y: margin,
        width,
        height: (size.height - margin - f32::from(Space::S12.px())).max(0.0),
    }
}

/// `thing` in the middle of a screen under `scrim`, filling the room there is. With no picture
/// ([`Backdrop::picture`]) the screen is `surface_container_lowest`, but behind a dialog, where
/// whatever it lies over shows through the dim.
pub fn backdrop<'a, M: 'a>(look: &Look, scrim: Scrim, thing: impl Into<Element<'a, M>>) -> Backdrop<'a, M> {
    Backdrop {
        look: *look,
        scrim,
        thing: thing.into(),
        picture: None,
        blurred: None,
        base: scrim != Scrim::Dim,
        push: 0.0,
        dark: 0.0,
        shown: Shown::Open,
    }
}

/// See [`backdrop`].
#[must_use]
pub struct Backdrop<'a, M> {
    look: Look,
    scrim: Scrim,
    thing: Element<'a, M>,
    /// The picture and how opaque it is.
    picture: Option<(image::Handle, f32)>,
    blurred: Option<elevation::Backdrop>,
    base: bool,
    push: f32,
    dark: f32,
    shown: Shown,
}

impl<M> fmt::Debug for Backdrop<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Backdrop")
            .field("scrim", &self.scrim)
            .field("picture", &self.picture.is_some())
            .field("base", &self.base)
            .field("push", &self.push)
            .field("dark", &self.dark)
            .field("shown", &self.shown)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> Backdrop<'a, M> {
    /// Its picture, as large as it takes to cover the screen, fading in over `slow` from `since`
    /// it arrived; `None` until it has.
    pub fn picture(self, picture: Option<image::Handle>, since: time::Duration) -> Self {
        let shown = self.look.motion.progress(Duration::Slow, Easing::Standard, since);
        Backdrop {
            picture: picture.map(|handle| (handle, shown)),
            ..self
        }
    }

    /// What lies behind the glass, blurred. Behind the questions, the picture, made once for the
    /// screen's size with [`card`]; until it is there, `None`, their glass is opaque. Behind a
    /// dialog, what the dim lies over, made for the whole screen and seen through the dim; `None`
    /// where the compositor blurs it, the backdrop being a layer of its own over the desktop.
    pub fn blurred(self, blurred: Option<&elevation::Backdrop>) -> Self {
        Backdrop {
            blurred: blurred.cloned(),
            ..self
        }
    }

    /// `surface_container_lowest` under the picture: the default, but behind a dialog.
    pub fn base(self) -> Self {
        Backdrop { base: true, ..self }
    }

    /// No colour of its own under the picture, so as the picture fades the backdrop this one hands
    /// over to shows.
    pub fn no_base(self) -> Self {
        Backdrop { base: false, ..self }
    }

    /// How far the picture has come toward you: 0 at 1:1, 1 grown to `scale.push` round the middle
    /// of its bottom edge.
    pub fn pushed(self, push: f32) -> Self {
        Backdrop { push, ..self }
    }

    /// How dark the picture has gone: 0 as it is, 1 all `surface_container_lowest`.
    pub fn darkened(self, dark: f32) -> Self {
        Backdrop {
            dark: dark.clamp(0.0, 1.0),
            ..self
        }
    }

    /// How far it has arrived or lifted, over [`Scrim`]'s time. Lifting, it takes no press, so what
    /// is under it answers at once.
    pub fn shown(self, shown: Shown) -> Self {
        Backdrop { shown, ..self }
    }
}

impl<'a, M: 'a> From<Backdrop<'a, M>> for Element<'a, M> {
    fn from(backdrop: Backdrop<'a, M>) -> Self {
        let Backdrop {
            look,
            scrim,
            thing,
            picture,
            blurred,
            base,
            push,
            dark,
            shown,
        } = backdrop;
        let c = look.colors;
        let pane = (scrim == Scrim::Glass).then(|| {
            let surface = glass::<M>(&look, Radius::Surface, iced::widget::Space::new());
            Turning::to(&match &blurred {
                Some(picture) => surface.over(picture),
                None => surface.opaque(),
            })
        });
        let view = Element::new(Screen {
            thing,
            scrim,
            picture,
            pane,
            under: blurred.filter(|_| scrim == Scrim::Dim),
            scale: look.scale,
            lowest: c.surface_container_lowest,
            base,
            over: match scrim {
                Scrim::Band => color::alpha(c.surface, Opacity::Backdrop.value()),
                Scrim::Dim => color::alpha(c.scrim, Opacity::Scrim.value()),
                Scrim::Glass => Color::TRANSPARENT,
            },
            grown: 1.0 + (ScaleFactor::Push.value() - 1.0) * push,
            dark,
            opacity: scrim.opacity(&look, shown),
            rise: scrim.rise(&look, shown),
            takes: !matches!(shown, Shown::Closing(_)),
        });
        probe::component("Backdrop", [scrim.name(), "", ""], Fixed::HOLDS, view)
    }
}

struct Screen<'a, M> {
    thing: Element<'a, M>,
    scrim: Scrim,
    picture: Option<(image::Handle, f32)>,
    /// The questions' glass, under the thing.
    pane: Option<Turning>,
    /// What a dialog's glass blurs.
    under: Option<elevation::Backdrop>,
    scale: Scale,
    /// `surface_container_lowest`, under the picture and what it goes dark toward.
    lowest: Color,
    /// Whether `lowest` is drawn under the picture.
    base: bool,
    /// The scrim's colour at its strength.
    over: Color,
    /// The picture's size, 1 at 1:1.
    grown: f32,
    dark: f32,
    /// How far it has arrived.
    opacity: f32,
    /// How far under its place the thing is.
    rise: f32,
    /// Whether it takes every press, hover and scroll over it.
    takes: bool,
}

/// `picture`'s size on a screen at `bounds`: covering it, centred, grown round the middle of the
/// bottom edge.
fn covering(picture: Size<u32>, bounds: Rectangle, grown: f32) -> Rectangle {
    let (wide, tall) = (picture.width.max(1) as f32, picture.height.max(1) as f32);
    let ratio = (bounds.width / wide).max(bounds.height / tall);
    let size = Size::new(wide * ratio, tall * ratio);
    let at = Point::new(
        bounds.x + (bounds.width - size.width) / 2.0,
        bounds.y + (bounds.height - size.height) / 2.0,
    );
    let origin = Point::new(bounds.center_x(), bounds.y + bounds.height);
    Rectangle {
        x: origin.x + (at.x - origin.x) * grown,
        y: origin.y + (at.y - origin.y) * grown,
        width: size.width * grown,
        height: size.height * grown,
    }
}

fn filled(renderer: &mut Renderer, bounds: Rectangle, fill: impl Into<Background>) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border::default(),
            shadow: Shadow::default(),
            snap: true,
        },
        fill,
    );
}

impl<M> Screen<'_, M> {
    /// The picture, gone as dark as it has, and the scrim over it. `thing` is where the thing
    /// rests, risen into place or not.
    fn layers(&self, renderer: &mut Renderer, bounds: Rectangle, thing: Rectangle, clip: Rectangle) {
        if let Some((handle, opacity)) = &self.picture
            && let Some(size) = renderer.measure_image(handle)
        {
            renderer.with_layer(clip, |renderer| {
                renderer.draw_image(
                    image::Image {
                        handle: handle.clone(),
                        filter_method: image::FilterMethod::Linear,
                        rotation: Radians(0.0),
                        border_radius: 0.0.into(),
                        opacity: *opacity,
                        snap: false,
                    },
                    covering(size, bounds, self.grown),
                    clip,
                );
            });
        }
        // A layer of their own: a layer draws its pictures over its quads, whatever their order.
        renderer.with_layer(clip, |renderer| {
            if self.dark > 0.0 && self.picture.is_some() {
                filled(renderer, bounds, color::alpha(self.lowest, self.dark));
            }
            match self.scrim {
                Scrim::Dim => filled(renderer, bounds, self.over),
                Scrim::Glass => {}
                Scrim::Band => {
                    let past = f32::from(Space::S64.px());
                    let band = Rectangle {
                        y: thing.y - past,
                        height: thing.height + 2.0 * past,
                        ..bounds
                    };
                    let fade = past / band.height;
                    let none = Color { a: 0.0, ..self.over };
                    let down = gradient::Linear::new(Radians(PI))
                        .add_stop(0.0, none)
                        .add_stop(fade, self.over)
                        .add_stop(1.0 - fade, self.over)
                        .add_stop(1.0, none);
                    filled(renderer, band, Gradient::Linear(down));
                }
            }
        });
    }
}

impl<M> Widget<M, Theme, Renderer> for Screen<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.thing)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.thing));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let room = limits.width(Length::Fill).height(Length::Fill).max();
        let tree = &mut tree.children[0];
        let rise = Vector::new(0.0, self.rise);
        if self.scrim == Scrim::Glass {
            let card = card(room, self.scale);
            let exact = layout::Limits::new(card.size(), card.size());
            let thing = self.thing.as_widget_mut().layout(tree, renderer, &exact);
            return layout::Node::with_children(room, vec![thing.move_to(card.position() + rise)]);
        }
        // Words say how tall they want to be, past the room too, so what gives way knows to; a
        // dialog holds itself to the room.
        let tallest = if self.scrim == Scrim::Band {
            f32::INFINITY
        } else {
            room.height
        };
        let offered = layout::Limits::new(Size::ZERO, Size::new(room.width, tallest));
        let most = room.height - 2.0 * f32::from(Space::S32.px());
        let thing = gives_way::fit(&mut self.thing, tree, renderer, &offered, most);
        let size = thing.size();
        let at = Point::new(
            self.scale.centre(room.width - size.width),
            self.scale.centre(room.height - size.height),
        );
        layout::Node::with_children(room, vec![thing.move_to(at + rise)])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(thing) = layout.children().next() {
            self.thing
                .as_widget_mut()
                .operate(&mut tree.children[0], thing, renderer, operation);
        }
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
        if !self.takes {
            return;
        }
        if let Some(thing) = layout.children().next() {
            self.thing.as_widget_mut().update(
                &mut tree.children[0],
                event,
                thing,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if cursor.is_over(layout.bounds()) && matches!(event, Event::Mouse(_) | Event::Touch(_)) {
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if !self.takes {
            return mouse::Interaction::None;
        }
        let over = layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |thing| {
                self.thing
                    .as_widget()
                    .mouse_interaction(&tree.children[0], thing, cursor, viewport, renderer)
            });
        if over == mouse::Interaction::None && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Idle
        } else {
            over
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
        let bounds = layout.bounds();
        // A layer's clip replaces its parent's rather than narrowing it.
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let Some(thing) = layout.children().next() else {
            return;
        };
        if self.base {
            filled(renderer, bounds, self.lowest);
        }
        let rests = thing.bounds() - Vector::new(0.0, self.rise);
        fade::group(renderer, clip, self.opacity, |renderer| {
            self.layers(renderer, bounds, rests, clip);
            if let Some(under) = &self.under {
                let dialog = (thing.bounds(), Radius::Content);
                under.under(renderer, dialog, clip, bounds.position() - Point::ORIGIN, self.over);
            }
        });
        // A dialog fades itself, given the same `Shown`, its tube striking on its own time.
        let opacity = if self.scrim == Scrim::Dim { 1.0 } else { self.opacity };
        fade::group(renderer, clip, opacity, |renderer| {
            if let Some(pane) = &self.pane {
                pane.rest(renderer, thing.bounds(), &clip, bounds.position() - Point::ORIGIN);
            }
            renderer.with_layer(clip, |renderer| {
                self.thing
                    .as_widget()
                    .draw(&tree.children[0], renderer, theme, style, thing, cursor, &clip);
            });
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let thing = layout.children().next()?;
        self.thing
            .as_widget_mut()
            .overlay(&mut tree.children[0], thing, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
