//! The button bar: the row of buttons that ends a surface, holding the rules of their roles, order,
//! kinds and spacing in one place, so every surface ends the same way
//! (`docs/design/components/button-bar.md`).
//!
//! Its buttons have one of two roles, each a group with one lead. The protagonists go forward and
//! sit at the end, the lead last: the one Enter presses, `Filled` (`Danger` on a Danger surface),
//! and every other one `Tonal`. The antagonists back out or throw away and sit at the start, the
//! lead first: the one Esc presses, every one a `Text` button. The groups are `space.s8` apart at
//! least twice over, the room the line has spare between them. Where the buttons don't fit on one
//! line they stack, each the bar's full width, the lead protagonist on top and the lead antagonist
//! at the foot, and go back to one line as soon as they fit.
//!
//! # Owns
//!
//! - [`button_bar`] and its [`ButtonBar`]: the roles, the kinds, the order, the hang, the inset and
//!   the stacking.
//!
//! # Not here
//!
//! - Each button and its states: [`crate::component::button`].
//! - Enter and Esc on the surface, and where the keyboard lands: the app's, which owns where the
//!   keyboard is. It sends the lead protagonist's message on Enter and the lead antagonist's on
//!   Esc.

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
use iced::advanced::Shell;
use iced::advanced::Widget;
use iced::advanced::layout;
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;

use crate::component::button::Button;
use crate::component::button::ButtonSize;
use crate::component::button::Kind;
use crate::component::button::box_padding;
use crate::component::button::text_padding;
use crate::component::dialog::Tone;
use crate::layout::fill;
use crate::look::Look;
use crate::probe::Align;
use crate::probe::Axis;
use crate::probe::Fixed;
use crate::probe::Role;
use crate::scale::Scale;
use crate::snap::snapped;
use crate::tokens::Space;

/// A button bar ending with `lead`, the lead protagonist: the one Enter presses, drawn last. A bar
/// always holds one; it may hold no antagonist (a lone OK), never antagonists alone.
#[must_use]
pub fn button_bar<M>(lead: Button<'_, M>) -> ButtonBar<'_, M> {
    ButtonBar {
        protagonists: vec![(lead, None)],
        antagonists: Vec::new(),
        tone: Tone::Normal,
        size: ButtonSize::Md,
        inset: false,
        hangs: true,
        hugs: false,
    }
}

/// See [`button_bar`].
#[derive(Debug)]
pub struct ButtonBar<'a, M> {
    /// Lead first, each with the kind its surface names in place of its role's.
    protagonists: Vec<(Button<'a, M>, Option<Kind>)>,
    /// Lead first.
    antagonists: Vec<Button<'a, M>>,
    tone: Tone,
    size: ButtonSize,
    inset: bool,
    hangs: bool,
    hugs: bool,
}

impl<'a, M: Clone + 'a> ButtonBar<'a, M> {
    /// Another way forward after those given (Save as after Save): `Tonal`, drawn before them.
    #[must_use]
    pub fn protagonist(mut self, button: Button<'a, M>) -> Self {
        self.protagonists.push((button, None));
        self
    }

    /// [`ButtonBar::protagonist`] in `kind`, where its surface's own rule names another than its
    /// role's (a card's lone action is `Tonal`).
    #[must_use]
    pub fn protagonist_as(mut self, kind: Kind, button: Button<'a, M>) -> Self {
        self.protagonists.push((button, Some(kind)));
        self
    }

    /// The lead protagonist in `kind` in place of its role's.
    #[must_use]
    pub fn lead_as(mut self, kind: Kind) -> Self {
        if let Some((_, lead)) = self.protagonists.first_mut() {
            *lead = Some(kind);
        }
        self
    }

    /// A way back after those given, the first the lead (Cancel), the one Esc presses: a `Text`
    /// button. One that destroys something (Delete) wears [`ButtonColour::Error`]; it is never the
    /// lead, since Esc never destroys anything.
    ///
    /// [`ButtonColour::Error`]: crate::component::button::ButtonColour::Error
    #[must_use]
    pub fn antagonist(mut self, button: Button<'a, M>) -> Self {
        self.antagonists.push(button);
        self
    }

    /// `Danger` where its surface is about destroying something: the lead protagonist burns on the
    /// error's red, naming what it destroys.
    #[must_use]
    pub fn tone(self, tone: Tone) -> Self {
        ButtonBar { tone, ..self }
    }

    /// Its buttons' size: [`ButtonSize::Sm`] where its surface's controls are small.
    #[must_use]
    pub fn size(self, size: ButtonSize) -> Self {
        ButtonBar { size, ..self }
    }

    /// Set in as one box, as a dialog ends: every button takes the bar's button padding, a `Text`
    /// one too, and the box reaches that far past the content's edges, so both end labels' outer
    /// ends are on them. The surface keeps its content padding less that under the box. Nothing
    /// hangs.
    #[must_use]
    pub fn inset(self) -> Self {
        ButtonBar { inset: true, ..self }
    }

    /// Its lead antagonist's box on the content's edge, where a hung one would meet something in
    /// the surface's padding: a banner's rail.
    #[must_use]
    pub fn no_hang(self) -> Self {
        ButtonBar { hangs: false, ..self }
    }

    /// As wide as its buttons need on one line, the groups two gaps apart, where it ends a row as
    /// wide as what it holds (the wallpaper picker's bar); it never stacks.
    #[must_use]
    pub fn hug(self) -> Self {
        ButtonBar { hugs: true, ..self }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let size = self.size;
        let padding = self.inset.then(|| box_padding(size));
        let lead_kind = match self.tone {
            Tone::Normal => Kind::Filled,
            Tone::Danger => Kind::Danger,
        };
        let antagonists = self.antagonists.len();
        let hang = if antagonists > 0 && self.hangs && !self.inset {
            f32::from(text_padding(size).px())
        } else {
            0.0
        };
        let mut children: Vec<Element<'a, M>> = self
            .antagonists
            .into_iter()
            .map(|button| button.in_bar(Kind::Text, size, padding).view(look))
            .collect();
        children.push(fill());
        children.extend(
            self.protagonists
                .into_iter()
                .enumerate()
                .rev()
                .map(|(index, (button, kind))| {
                    let role = if index == 0 { lead_kind } else { Kind::Tonal };
                    button.in_bar(kind.unwrap_or(role), size, padding).view(look)
                }),
        );
        Element::new(Bar {
            children,
            fill: antagonists,
            hang,
            reach: padding.map_or(0.0, |space| f32::from(space.px())),
            gap: f32::from(Space::S8.px()),
            hugs: self.hugs,
            scale: look.scale,
        })
    }
}

/// The bar's buttons laid out: on one line while they fit, stacked once they don't.
struct Bar<'a, M> {
    /// The antagonists lead first, the fill, then the protagonists lead last: start to end on one
    /// line, and the order Tab goes through them.
    children: Vec<Element<'a, M>>,
    /// Which child is the fill between the groups.
    fill: usize,
    /// How far the lead antagonist hangs past the start.
    hang: f32,
    /// How far an inset bar's box reaches past the content's edges.
    reach: f32,
    gap: f32,
    /// Whether it is as wide as the buttons need, never stacked.
    hugs: bool,
    scale: Scale,
}

/// Whether the bar stacked at its last layout, for the geometry check's words.
#[derive(Debug, Clone, Copy, Default)]
struct Stacked(bool);

impl<M> Bar<'_, M> {
    /// The children's indices from top to bottom (or start to end on one line): stacked, the lead
    /// protagonist on top and the lead antagonist at the foot, the fill gone.
    fn drawn(&self, stacked: bool) -> Vec<usize> {
        if stacked {
            (0..self.children.len()).rev().filter(|&i| i != self.fill).collect()
        } else {
            (0..self.children.len()).collect()
        }
    }

    /// The buttons on one line, `width` wide, each at the width it needs: the lead antagonist from
    /// its hang past the start, the fill taking what is spare.
    fn line(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        widths: &[f32],
        width: f32,
        height: f32,
    ) -> Vec<layout::Node> {
        let needed = self.needed(widths);
        let mut nodes = Vec::with_capacity(self.children.len());
        let mut x = -self.hang;
        for (index, (child, state)) in self.children.iter_mut().zip(&mut tree.children).enumerate() {
            let node = if index == self.fill {
                let room = (width - needed).max(0.0);
                let exact = layout::Limits::new(Size::new(room, 0.0), Size::new(room, 0.0));
                child
                    .as_widget_mut()
                    .layout(state, renderer, &exact)
                    .move_to(Point::new(x, self.scale.centre(height)))
            } else {
                let node = snapped(
                    self.scale,
                    &child.as_widget_mut().layout(state, renderer, &loose(height)),
                );
                let down = self.scale.centre(height - node.size().height);
                node.move_to(Point::new(x, down))
            };
            x += node.size().width + self.gap;
            nodes.push(node);
        }
        nodes
    }

    /// The buttons one above the other, each `width` wide, in [`Bar::drawn`]'s order.
    fn stack(&mut self, tree: &mut Tree, renderer: &Renderer, width: f32) -> (Vec<layout::Node>, f32) {
        let mut nodes = vec![layout::Node::new(Size::ZERO); self.children.len()];
        let mut y = 0.0;
        for index in self.drawn(true) {
            let full = layout::Limits::new(Size::new(width, 0.0), Size::new(width, f32::INFINITY));
            let node = self.children[index]
                .as_widget_mut()
                .layout(&mut tree.children[index], renderer, &full);
            let node = snapped(self.scale, &node).move_to(Point::new(0.0, y));
            y += node.size().height + self.gap;
            nodes[index] = node;
        }
        (nodes, (y - self.gap).max(0.0))
    }

    /// The width the buttons need on one line, `widths` wide each: the gaps round the fill too, and
    /// less the hang.
    fn needed(&self, widths: &[f32]) -> f32 {
        let gaps = self.gap * self.children.len().saturating_sub(1) as f32;
        widths.iter().sum::<f32>() + gaps - self.hang
    }
}

/// Room for a button to be as wide as it needs, `height` at most down when that is known.
fn loose(height: f32) -> layout::Limits {
    layout::Limits::new(Size::ZERO, Size::new(f32::INFINITY, height))
}

impl<M> Widget<M, Theme, Renderer> for Bar<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Stacked>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Stacked::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        let width = if self.hugs { Length::Shrink } else { Length::Fill };
        Size::new(width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let height = limits.max().height;
        let mut widths = Vec::with_capacity(self.children.len());
        let mut tallest: f32 = 0.0;
        for (index, (child, state)) in self.children.iter_mut().zip(&mut tree.children).enumerate() {
            if index == self.fill {
                widths.push(0.0);
                continue;
            }
            let node = snapped(
                self.scale,
                &child.as_widget_mut().layout(state, renderer, &loose(height)),
            );
            widths.push(node.size().width);
            tallest = tallest.max(node.size().height);
        }
        let room = if self.hugs {
            self.scale.snap_up(self.needed(&widths))
        } else {
            limits.width(Length::Fill).max().width
        };
        let width = room + 2.0 * self.reach;
        let stacked = !self.hugs && self.needed(&widths) > width;
        *tree.state.downcast_mut::<Stacked>() = Stacked(stacked);
        let (nodes, tall) = if stacked {
            self.stack(tree, renderer, width)
        } else {
            (self.line(tree, renderer, &widths, width, tallest), tallest)
        };
        let line = layout::Node::with_children(Size::new(width, tall), nodes).move_to(Point::new(-self.reach, 0.0));
        layout::Node::with_children(Size::new(room, tall), vec![line])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let Stacked(stacked) = *tree.state.downcast_ref::<Stacked>();
        let mut bar = Role::Component {
            name: "ButtonBar".to_owned(),
            variant: if stacked { "stacked" } else { "" }.to_owned(),
            fixed: Fixed::NONE,
        };
        operation.custom(None, layout.bounds(), &mut bar);
        let Some(line) = layout.children().next() else {
            return;
        };
        let order = self.drawn(stacked);
        let laid: Vec<Layout<'_>> = line.children().collect();
        operation.traverse(&mut |operation| {
            let mut role = Role::Layout {
                axis: if stacked { Axis::Y } else { Axis::X },
                gap: self.gap,
                align: Align::Centre,
            };
            operation.custom(None, line.bounds(), &mut role);
            operation.traverse(&mut |operation| {
                for &index in &order {
                    self.children[index].as_widget_mut().operate(
                        &mut tree.children[index],
                        laid[index],
                        renderer,
                        operation,
                    );
                }
            });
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
        let Some(line) = layout.children().next() else {
            return;
        };
        for ((child, state), layout) in self.children.iter_mut().zip(&mut tree.children).zip(line.children()) {
            child
                .as_widget_mut()
                .update(state, event, layout, cursor, renderer, clipboard, shell, viewport);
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
        let Some(line) = layout.children().next() else {
            return mouse::Interaction::default();
        };
        self.children
            .iter()
            .zip(&tree.children)
            .zip(line.children())
            .map(|((child, state), layout)| {
                child
                    .as_widget()
                    .mouse_interaction(state, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        let Some(line) = layout.children().next() else {
            return;
        };
        for ((child, state), layout) in self.children.iter().zip(&tree.children).zip(line.children()) {
            child
                .as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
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
        let line = layout.children().next()?;
        overlay::from_children(&mut self.children, tree, line, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
