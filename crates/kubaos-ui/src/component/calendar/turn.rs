//! What turns in a calendar: the month and the year trading places, and a new month coming in.

use std::time::Instant;

use iced::Element;
use iced::Event;
use iced::Length;
use iced::Point;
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
use iced::keyboard;
use iced::window;

use crate::elevation;
use crate::fade;
use crate::look::Look;
use crate::motion::Motion;
use crate::scale::Scale;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::Space;

/// How far a touchpad glides sideways for one notch of the wheel, in logical pixels, as the
/// browsers count a line.
const NOTCH: f32 = 100.0;

/// How long either turn takes, and its curve.
const DURATION: Duration = Duration::Short;
const EASING: Easing = Easing::EmphasizedDecel;

/// What turning the wheel a number of notches sends.
type OnTurn<'a, M> = Box<dyn Fn(i32) -> M + 'a>;

/// The month's days, or the year's months in their place, cross-fading as one takes over from the
/// other. Only the one shown takes input, and only a sideways turn of the wheel leafs it.
pub(super) struct Swap<'a, M> {
    /// The days, then the months.
    pages: [Element<'a, M>; 2],
    year: bool,
    height: f32,
    on_turn: Option<OnTurn<'a, M>>,
    motion: Motion,
}

struct Swapping {
    year: bool,
    /// How far the year had come when it last started to come or go, and when that was.
    from: f32,
    at: Instant,
    /// Sideways turns of the wheel short of a whole notch.
    turned: f32,
    shift: bool,
}

impl Swapping {
    /// How far the year has come at `now`, 0 to 1.
    fn value(&self, motion: Motion, now: Instant) -> f32 {
        let to = f32::from(u8::from(self.year));
        let along = motion.progress(DURATION, EASING, now.saturating_duration_since(self.at));
        self.from + (to - self.from) * along
    }

    fn moving(&self, motion: Motion, now: Instant) -> bool {
        (self.value(motion, now) - f32::from(u8::from(self.year))).abs() > f32::EPSILON
    }
}

impl<'a, M> Swap<'a, M> {
    pub(super) fn new(
        look: &Look,
        days: impl Into<Element<'a, M>>,
        months: impl Into<Element<'a, M>>,
        year: bool,
    ) -> Swap<'a, M> {
        Swap {
            pages: [days.into(), months.into()],
            year,
            height: 0.0,
            on_turn: None,
            motion: look.motion,
        }
    }

    pub(super) fn height(self, height: f32) -> Self {
        Swap { height, ..self }
    }

    /// What turning the wheel sideways sends, by its notches, right positive.
    pub(super) fn on_turn(self, on_turn: Option<impl Fn(i32) -> M + 'a>) -> Self {
        Swap {
            on_turn: on_turn.map(|on_turn| Box::new(on_turn) as OnTurn<'a, M>),
            ..self
        }
    }

    fn shown(&self) -> usize {
        usize::from(self.year)
    }

    fn wheel(&self, state: &mut Swapping, delta: mouse::ScrollDelta, shell: &mut Shell<'_, M>) {
        let Some(on_turn) = &self.on_turn else {
            return;
        };
        let (across, down) = match delta {
            mouse::ScrollDelta::Lines { x, y } => (x, y),
            mouse::ScrollDelta::Pixels { x, y } => (x / NOTCH, y / NOTCH),
        };
        let (across, down) = if state.shift && across == 0.0 {
            (down, across)
        } else {
            (across, down)
        };
        // A turn mostly up or down is the page's, scrolling past the calendar.
        if across.abs() <= down.abs() {
            return;
        }
        state.turned -= across;
        let notches = state.turned.trunc();
        if notches != 0.0 {
            state.turned -= notches;
            shell.publish(on_turn(notches as i32));
        }
        shell.capture_event();
    }
}

impl<M> Widget<M, Theme, Renderer> for Swap<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Swapping>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Swapping {
            year: self.year,
            from: f32::from(u8::from(self.year)),
            at: Instant::now(),
            turned: 0.0,
            shift: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.pages.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<Swapping>();
        if state.year != self.year {
            let now = Instant::now();
            state.from = state.value(self.motion, now);
            state.year = self.year;
            state.at = now;
        }
        tree.diff_children(&self.pages);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let size = Size::new(limits.max().width, self.height);
        let room = layout::Limits::new(Size::ZERO, size);
        let pages = self
            .pages
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(page, tree)| page.as_widget_mut().layout(tree, renderer, &room))
            .collect();
        layout::Node::with_children(size, pages)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let shown = self.shown();
        self.pages[shown]
            .as_widget_mut()
            .operate(&mut tree.children[shown], layout.child(shown), renderer, operation);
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
        let shown = self.shown();
        let pages = self.pages.iter_mut().zip(&mut tree.children).zip(layout.children());
        for (index, ((page, tree), layout)) in pages.enumerate() {
            let cursor = if index == shown {
                cursor
            } else {
                mouse::Cursor::Unavailable
            };
            page.as_widget_mut()
                .update(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
        }
        let state = tree.state.downcast_mut::<Swapping>();
        match event {
            Event::Window(window::Event::RedrawRequested(now)) if state.moving(self.motion, *now) => {
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => state.shift = modifiers.shift(),
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(layout.bounds()) => {
                self.wheel(state, *delta, shell);
            }
            _ => {}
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
        let shown = self.shown();
        self.pages[shown].as_widget().mouse_interaction(
            &tree.children[shown],
            layout.child(shown),
            cursor,
            viewport,
            renderer,
        )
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
        let year = tree.state.downcast_ref::<Swapping>().value(self.motion, Instant::now());
        // A lit day's glow fades with it.
        let Some(bounds) = layout.bounds().expand(elevation::SHADOW_REACH).intersection(viewport) else {
            return;
        };
        let pages = self.pages.iter().zip(&tree.children).zip(layout.children());
        for (((page, tree), layout), opacity) in pages.zip([1.0 - year, year]) {
            fade::group(renderer, bounds, opacity, |renderer| {
                page.as_widget()
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            });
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
        let shown = self.shown();
        self.pages[shown].as_widget_mut().overlay(
            &mut tree.children[shown],
            layout.child(shown),
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, M: 'a> From<Swap<'a, M>> for Element<'a, M> {
    fn from(swap: Swap<'a, M>) -> Self {
        Element::new(swap)
    }
}

/// A month's weeks, sliding in under the weekdays' names from the side a new month lies on as they
/// fade in, or under reduced motion only fading in.
pub(super) struct Slide<'a, M> {
    weeks: Element<'a, M>,
    /// The month shown, counted from year 0's first.
    month: i32,
    /// How far above the weeks the names reach, which a lit day's glow may light as it slides.
    names: f32,
    motion: Motion,
    scale: Scale,
}

struct Sliding {
    month: i32,
    /// The side the month came from, 1 the right, and when it did.
    came: Option<(f32, Instant)>,
}

impl<'a, M> Slide<'a, M> {
    pub(super) fn new(look: &Look, weeks: impl Into<Element<'a, M>>, month: i32) -> Slide<'a, M> {
        Slide {
            weeks: weeks.into(),
            month,
            names: 0.0,
            motion: look.motion,
            scale: look.scale,
        }
    }

    pub(super) fn names(self, height: f32) -> Self {
        Slide { names: height, ..self }
    }

    /// How far along the weeks' arrival is at `now`, 0 to 1, and the side they come from; `None`
    /// at rest.
    fn arriving(&self, state: &Sliding, now: Instant) -> Option<(f32, f32)> {
        let (side, at) = state.came?;
        let along = self
            .motion
            .progress(DURATION, EASING, now.saturating_duration_since(at));
        (along < 1.0).then_some((along, side))
    }
}

impl<M> Widget<M, Theme, Renderer> for Slide<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Sliding>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Sliding {
            month: self.month,
            came: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.weeks)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<Sliding>();
        if state.month != self.month {
            let side = if self.month > state.month { 1.0 } else { -1.0 };
            state.came = Some((side, Instant::now()));
            state.month = self.month;
        }
        tree.diff_children(std::slice::from_ref(&self.weeks));
    }

    fn size(&self) -> Size<Length> {
        self.weeks.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.weeks
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.weeks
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
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && self.arriving(tree.state.downcast_ref::<Sliding>(), *now).is_some()
        {
            shell.request_redraw();
        }
        self.weeks.as_widget_mut().update(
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

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.weeks
            .as_widget()
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
        let weeks = self.weeks.as_widget();
        let state = tree.state.downcast_ref::<Sliding>();
        let Some((along, side)) = self.arriving(state, Instant::now()) else {
            weeks.draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
            return;
        };
        let bounds = layout.bounds();
        let room = Rectangle::new(
            Point::new(bounds.x, bounds.y - self.names),
            Size::new(bounds.width, bounds.height + self.names),
        );
        let Some(room) = room.intersection(viewport) else {
            return;
        };
        let away = if self.motion.is_reduced() {
            0.0
        } else {
            f32::from(Space::S64.px()) * side * (1.0 - along)
        };
        let by = Vector::new(self.scale.snap(away), 0.0);
        let shifted = room - by;
        fade::group(renderer, room, along, |renderer| {
            renderer.with_layer(room, |renderer| {
                renderer.with_translation(by, |renderer| {
                    weeks.draw(&tree.children[0], renderer, theme, style, layout, cursor, &shifted);
                });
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
        self.weeks
            .as_widget_mut()
            .overlay(&mut tree.children[0], layout, renderer, viewport, translation)
    }
}

impl<'a, M: 'a> From<Slide<'a, M>> for Element<'a, M> {
    fn from(slide: Slide<'a, M>) -> Self {
        Element::new(slide)
    }
}
