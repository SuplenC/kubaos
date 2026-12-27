//! An lg choice card's light: lit as the neon is while it is picked, striking on as it is picked.
//!
//! # Owns
//!
//! - [`lit_card`]: the card's fill, touched with the accent as it is lit, the tube in `primary`
//!   inside its edge, the glow outside it and round its tile at night, and the strike, its light
//!   lent to what it holds ([`focus::lending`]).
//!
//! # Not here
//!
//! - What the card holds: [`super`].

use std::time::Instant;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::Vector;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Renderer as _;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::window;

use crate::color;
use crate::component::icon_tile::TileSize;
use crate::control::Fade;
use crate::focus;
use crate::look::Look;
use crate::look::outset;
use crate::look::radius;
use crate::motion::Motion;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Space;

/// `surface`, an lg choice card drawn without its fill, lit while `picked`. `fill` is its resting
/// fill; `stretch`, whether it fills the height its set gives it.
pub(super) fn lit_card<'a, M: 'a>(
    look: &Look,
    surface: impl Into<Element<'a, M>>,
    fill: Color,
    picked: bool,
    stretch: bool,
) -> Element<'a, M> {
    Element::new(Light {
        look: *look,
        content: surface.into(),
        fill,
        picked,
        stretch,
    })
}

struct Light<'a, M> {
    look: Look,
    content: Element<'a, M>,
    fill: Color,
    picked: bool,
    stretch: bool,
}

/// How far the card is picked, and when it last struck on.
#[derive(Debug)]
struct Burning {
    picked: bool,
    fade: Fade,
    struck: Option<Instant>,
}

impl Burning {
    /// How brightly the light burns at `now`, 0 dark to 1 lit.
    fn burn(&self, motion: Motion, now: Instant) -> f32 {
        let Some(at) = self.struck else {
            return 1.0;
        };
        let passed = now.saturating_duration_since(at);
        if motion.strikes() {
            strike(motion, passed)
        } else if motion.is_reduced() {
            1.0
        } else {
            let total = motion.duration(Duration::Short).as_secs_f32();
            if total <= 0.0 {
                1.0
            } else {
                (passed.as_secs_f32() / total).min(1.0)
            }
        }
    }

    /// How lit the card is at `now`: as far as it is picked, as brightly as its light burns.
    fn lit(&self, motion: Motion, now: Instant) -> f32 {
        self.fade.value(motion, now) * self.burn(motion, now)
    }

    fn moving(&self, motion: Motion, now: Instant) -> bool {
        let striking = self
            .struck
            .is_some_and(|at| now.saturating_duration_since(at) < motion.duration(Duration::Strike));
        striking || self.fade.moving(motion, now)
    }
}

/// The light `passed` into its strike: through `neon.strike`'s even steps over `strike`, then lit.
pub(super) fn strike(motion: Motion, passed: std::time::Duration) -> f32 {
    let total = motion.duration(Duration::Strike).as_secs_f32();
    let steps = tokens::NEON_STRIKE.len();
    if total <= 0.0 || steps == 0 || passed.as_secs_f32() >= total {
        return 1.0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "A step of a strike: a few, positive and rounded down first."
    )]
    let step = (passed.as_secs_f32() / total * steps as f32).floor() as usize;
    tokens::NEON_STRIKE[step.min(steps - 1)]
}

impl<M> Widget<M, Theme, Renderer> for Light<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Burning>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Burning {
            picked: self.picked,
            fade: Fade::new(f32::from(u8::from(self.picked)), Duration::Short, Instant::now()),
            struck: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
        let state = tree.state.downcast_mut::<Burning>();
        if state.picked == self.picked {
            return;
        }
        let now = Instant::now();
        state.picked = self.picked;
        state.fade.to(f32::from(u8::from(self.picked)), self.look.motion, now);
        state.struck = self.picked.then_some(now);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, if self.stretch { Length::Fill } else { Length::Shrink })
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(content) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], content, renderer, operation);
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
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && tree.state.downcast_ref::<Burning>().moving(self.look.motion, *now)
        {
            shell.request_redraw();
        }
        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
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
        layout
            .children()
            .next()
            .map_or_else(mouse::Interaction::default, |content| {
                self.content
                    .as_widget()
                    .mouse_interaction(&tree.children[0], content, cursor, viewport, renderer)
            })
    }

    /// The glow outside its edge and round its tile at night, its fill touched with the accent,
    /// what it holds, then the tube inside its edge, all as far as it is lit.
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
        let look = &self.look;
        let c = look.colors;
        let lit = tree.state.downcast_ref::<Burning>().lit(look.motion, Instant::now());
        let bounds = layout.bounds();
        let glow = lit * look.signs();
        // Near and far, each at the near glow's opacity, so the light reads round the whole card.
        let shine = |d: f32| {
            let near = focus::fade(d, tokens::FOCUS_NEAR, tokens::FOCUS_NEAR_OPACITY);
            let far = focus::fade(d, tokens::FOCUS_FAR, tokens::FOCUS_NEAR_OPACITY);
            1.0 - (1.0 - near) * (1.0 - far)
        };
        let far = |d: f32| focus::fade(d, tokens::FOCUS_FAR, tokens::FOCUS_NEAR_OPACITY);
        let inset = f32::from(Space::S16.px());
        let side = f32::from(TileSize::Lg.side().px());
        let tile = Rectangle::new(bounds.position() + Vector::new(inset, inset), Size::new(side, side));
        if glow > 0.0 {
            rings(renderer, look, bounds, Radius::Content, c.primary, glow, &shine);
        }
        quad(
            renderer,
            bounds,
            Border::default().rounded(radius(Radius::Content)),
            color::mix(self.fill, c.primary, Opacity::Hover.value() * lit),
        );
        if glow > 0.0 {
            rings(renderer, look, tile, Radius::Control, c.primary, glow, &far);
        }
        if let Some(content) = layout.children().next() {
            // Its tile, its foot and the glow round its symbol, title and mark light with it.
            focus::lending(lit, || {
                self.content
                    .as_widget()
                    .draw(&tree.children[0], renderer, theme, style, content, cursor, viewport);
            });
        }
        if lit > 0.0 {
            let tube = Border {
                color: color::alpha(c.primary, lit),
                width: look.scale.stroke(tokens::FOCUS_TUBE),
                radius: radius(Radius::Content).into(),
            };
            quad(renderer, bounds, tube, Color::TRANSPARENT);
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
        let content = layout.children().next()?;
        self.content
            .as_widget_mut()
            .overlay(&mut tree.children[0], content, renderer, viewport, translation)
    }
}

/// A glow round `bounds`, cornered `corner`, in `colour` at `strength`, as `opacity` fades it out.
fn rings(
    renderer: &mut Renderer,
    look: &Look,
    bounds: Rectangle,
    corner: Radius,
    colour: Color,
    strength: f32,
    opacity: &dyn Fn(f32) -> f32,
) {
    for (out, band) in focus::bands(look.scale, tokens::FOCUS_FAR, opacity) {
        quad(
            renderer,
            bounds.expand(out),
            Border {
                color: color::alpha(colour, band * strength),
                width: out,
                radius: outset(corner, out).into(),
            },
            Color::TRANSPARENT,
        );
    }
}

fn quad(renderer: &mut Renderer, bounds: Rectangle, border: Border, fill: Color) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border,
            snap: true,
            ..renderer::Quad::default()
        },
        Background::Color(fill),
    );
}
