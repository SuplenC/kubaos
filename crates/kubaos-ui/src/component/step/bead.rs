//! A rail step's symbol, its bead: lit and glowing once its step is reached, humming while its
//! step's work runs, whichever step it is.
//!
//! # Owns
//!
//! - [`bead`].
//!
//! # Not here
//!
//! - Which symbol, in which ink: [`super`]. The glow: [`crate::focus::lit_content`].

use std::time::Instant;

use iced::Color;
use iced::Element;
use iced::Event;
use iced::Length;
use iced::Rectangle;
use iced::Renderer;
use iced::Size;
use iced::Theme;
use iced::advanced::Clipboard;
use iced::advanced::Layout;
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::window;

use crate::fade;
use crate::focus::ContentGlow;
use crate::focus::Drawn;
use crate::focus::Tone;
use crate::focus::lit_content;
use crate::icon::Icon;
use crate::icon::inked;
use crate::look::Look;
use crate::motion::Motion;
use crate::motion::ease;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::IconSize;
use crate::tokens::Opacity;

/// How a bead is inked and lit: `rest` unlit, `lit` lit, its glow a control's, the two moving
/// together.
#[derive(Debug, Clone, Copy)]
pub(super) struct Inks {
    pub rest: Color,
    pub lit: Color,
}

/// `glyph` at `size`, lit once `reached` (over `short`, or at `level` where its owner keeps one),
/// its ink and its glow moving together, and humming while `humming`.
pub(super) fn bead<'a, M: 'a>(
    look: &Look,
    glyph: Icon,
    size: IconSize,
    inks: Inks,
    reached: bool,
    level: Option<f32>,
    humming: bool,
) -> Element<'a, M> {
    let glowing = lit_content(
        look,
        inked(look, glyph, size),
        Drawn::Symbol(glyph, size),
        reached,
        Tone::Accent,
        ContentGlow::Control,
    )
    .inked(inks.rest, inks.lit);
    let glowing: Element<'a, M> = match level {
        Some(level) => glowing.at(level).into(),
        None => glowing.into(),
    };
    // Humming or not, the bead is the same widgets, so its light keeps fading as it starts or
    // stops.
    Element::new(Hum {
        content: glowing,
        motion: look.motion,
        on: humming && !look.motion.is_reduced(),
    })
}

/// How bright a humming bead stands `passed` into its hum: from whole down to `opacity.hum` and
/// back, over `hum` each way on `standard`.
pub(super) fn hummed(motion: Motion, passed: std::time::Duration) -> f32 {
    let half = motion.duration(Duration::Hum).as_secs_f64();
    if half <= 0.0 {
        return 1.0;
    }
    #[expect(clippy::cast_possible_truncation, reason = "A share of a hum, 0 to 2.")]
    let at = ((passed.as_secs_f64() / half) % 2.0) as f32;
    let down = ease(Easing::Standard, if at <= 1.0 { at } else { 2.0 - at });
    1.0 - (1.0 - Opacity::Hum.value()) * down
}

/// When the hum started: from the bead's second frame, so a frame drawn alone shows it whole.
#[derive(Debug, Clone, Copy)]
enum Since {
    New,
    At(Instant),
}

/// `content` humming while `on`; drawn whole, and its hum started afresh, while off.
struct Hum<'a, M> {
    content: Element<'a, M>,
    motion: Motion,
    on: bool,
}

impl<M> Widget<M, Theme, Renderer> for Hum<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Since>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Since::New)
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let since = tree.state.downcast_mut::<Since>();
            if self.on {
                if matches!(since, Since::New) {
                    *since = Since::At(*now);
                }
                shell.request_redraw();
            } else {
                *since = Since::New;
            }
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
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
        let opacity = match tree.state.downcast_ref::<Since>() {
            Since::At(at) if self.on => hummed(self.motion, Instant::now().saturating_duration_since(*at)),
            _ => 1.0,
        };
        if opacity >= 1.0 {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
            return;
        }
        // The glow reaches past the symbol: the group holds all of it.
        let reach = f32::from(crate::tokens::FOCUS_FAR);
        fade::group(renderer, layout.bounds().expand(reach), opacity, |renderer| {
            self.content
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
        });
    }
}
