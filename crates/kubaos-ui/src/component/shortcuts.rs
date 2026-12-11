//! Shortcuts: every key a surface takes, grouped by what they do, in a popover over the `info`
//! button that opens it, so the surface itself shows no key hints.
//!
//! # Owns
//!
//! - [`shortcuts`], the popover (built up with [`Shortcuts`]), its [`ShortcutGroup`]s, and
//!   [`shortcuts_button`], the button that floats it 8 above itself from its start.
//!
//! # Not here
//!
//! - Whether it is open, and the keys that open and close it (`?` anywhere on the surface, Esc
//!   before the surface takes it): the app's, which hands [`ShortcutsButton::open`] each frame.
//! - The keycaps: [`crate::component::keycap`]. The glass: [`crate::elevation`].

use std::time::Instant;

use iced::Element;
use iced::Event;
use iced::Length;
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
use iced::advanced::widget::Operation;
use iced::advanced::widget::Tree;
use iced::advanced::widget::tree;
use iced::widget;
use iced::window;

use crate::component::anchored::Card;
use crate::component::anchored::Stand;
use crate::component::button::ButtonSize;
use crate::component::button::Kind;
use crate::component::button::icon_button;
use crate::component::keycap::keycap;
use crate::component::keycap::keys;
use crate::component::menu::Under;
use crate::component::menu::glass_popover;
use crate::component::tooltip::key_tooltip;
use crate::elevation::Snapshot;
use crate::fade::Fade;
use crate::fade::Timing;
use crate::focus::Light;
use crate::icon::Icon;
use crate::layout::Extent;
use crate::layout::Inset;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::motion::Motion;
use crate::probe;
use crate::probe::Fixed;
use crate::probe::Tag;
use crate::scale::Scale;
use crate::text::font;
use crate::text::line_height;
use crate::text::text;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// A group of keys: what they are for, then each combination (`Ctrl+K`) and what it does.
#[derive(Debug, Clone, Copy)]
pub struct ShortcutGroup<'a> {
    pub name: &'a str,
    pub keys: &'a [(&'a str, &'a str)],
}

/// The popover of `groups`: `size.panel` wide on the glass at the control radius, 12 inside, its
/// groups 16 apart. A group's name is `label` in `on_surface_variant`, 4 over its rows; a row is
/// at least a compact row tall, what its keys do in `body` filling its start and wrapping there,
/// and its keycaps 4 apart in one column at its end, 16 clear of the words.
pub fn shortcuts<'a>(groups: &'a [ShortcutGroup<'a>]) -> Shortcuts<'a> {
    Shortcuts {
        groups,
        under: Under::Compositor,
    }
}

/// The popover, built by [`shortcuts`] and drawn by [`Shortcuts::view`].
#[derive(Debug, Clone, Copy)]
pub struct Shortcuts<'a> {
    groups: &'a [ShortcutGroup<'a>],
    under: Under<'a>,
}

impl<'a> Shortcuts<'a> {
    /// Over the app's own content, as `snapshot` caught it as the popover opened
    /// ([`crate::elevation::snapshot`]); until it is there, `None`, the popover is not drawn.
    /// Without it the glass is left for the compositor to blur: a surface of its own.
    #[must_use]
    pub fn over_window(self, snapshot: Option<&'a Snapshot>) -> Self {
        Shortcuts {
            under: Under::Window(snapshot),
            ..self
        }
    }

    #[must_use]
    pub fn view<M: 'a>(self, look: &Look) -> Element<'a, M> {
        let c = look.colors;
        let groups = stack(look, Space::S16)
            .width(Extent::Fill)
            .extend(self.groups.iter().map(|group| {
                stack(look, Space::S4)
                    .width(Extent::Fill)
                    .push(text(group.name, Type::Label, c.on_surface_variant))
                    .extend(
                        group
                            .keys
                            .iter()
                            .map(|&(combination, does)| shortcut(look, combination, does)),
                    )
                    .into()
            }));
        let card = glass_popover(Some(Extent::Fixed(Size::Panel)), Inset::all(Space::S12), groups);
        let card = match self.under {
            Under::Window(snapshot) => card.over_window(snapshot),
            Under::Compositor => card,
        };
        let fixed = Fixed {
            width: true,
            height: false,
            holds: false,
        };
        probe::component("Shortcuts", ["", "", ""], fixed, card.view(look))
    }
}

/// One row: what the keys do, filling the room the keycaps leave and wrapping in it, and the keys
/// at the end; at least a compact row tall.
fn shortcut<'a, M: 'a>(look: &Look, combination: &'a str, does: &'a str) -> Element<'a, M> {
    let words = widget::text(does)
        .font(font(Type::Body))
        .size(f32::from(Type::Body.size()))
        .line_height(line_height(Type::Body))
        .color(look.colors.on_surface)
        .width(Length::Fill);
    let caps = row(look, Space::S4)
        .center()
        .extend(keys(combination).into_iter().map(|key| keycap(look, key)));
    let line = row(look, Space::S16)
        .center()
        .width(Extent::Fill)
        .push(probe::probe(Tag::Text, words))
        .push(caps);
    Element::new(AtLeast {
        content: line.into(),
        height: f32::from(Size::RowCompact.px()),
        scale: look.scale,
    })
}

/// `content`, a row centred down its height, laid out at least `height` tall with what it holds
/// centred in that height on whole device pixels: iced's row grows to the least height it is given
/// but centres its children in the tallest of them.
struct AtLeast<'a, M> {
    content: Element<'a, M>,
    height: f32,
    scale: Scale,
}

impl<M> Widget<M, Theme, Renderer> for AtLeast<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> IcedSize<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let node =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &limits.min_height(self.height));
        let height = node.size().height;
        let children = node
            .children()
            .iter()
            .map(|child| {
                let at = child.bounds().position();
                let down = self.scale.centre(height - child.size().height);
                child.clone().move_to(Point::new(at.x, down))
            })
            .collect();
        layout::Node::with_children(node.size(), children).move_to(node.bounds().position())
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
        self.content
            .as_widget()
            .draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
    }
}

/// The `info` button that opens `groups`' shortcuts: a Text icon button, md, named by a tooltip
/// with its key (Shortcuts, `?`), which stays away while the popover is open. Open, the popover
/// floats 8 above the button from its start (below where there is no room above), held inside the
/// window; a press on the button again or anywhere outside the popover asks to close it. Both fade,
/// the popover as [`crate::component::anchored::anchored`]'s does.
pub fn shortcuts_button<'a, M>(groups: &'a [ShortcutGroup<'a>], on_toggle: M) -> ShortcutsButton<'a, M> {
    ShortcutsButton {
        shortcuts: shortcuts(groups),
        on_toggle,
        open: false,
        focused: false,
    }
}

/// The button, built by [`shortcuts_button`] and drawn by [`ShortcutsButton::view`].
#[derive(Debug, Clone)]
pub struct ShortcutsButton<'a, M> {
    shortcuts: Shortcuts<'a>,
    on_toggle: M,
    open: bool,
    focused: bool,
}

impl<'a, M: Clone + 'a> ShortcutsButton<'a, M> {
    /// Whether the popover is open: the app's, toggled by the button's message, `?` and Esc.
    #[must_use]
    pub fn open(self, open: bool) -> Self {
        ShortcutsButton { open, ..self }
    }

    /// Whether the keyboard is on the button; its tooltip shows while it is and the popover is
    /// shut.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        ShortcutsButton { focused, ..self }
    }

    /// The popover over the app's own content, as [`Shortcuts::over_window`].
    #[must_use]
    pub fn over_window(self, snapshot: Option<&'a Snapshot>) -> Self {
        ShortcutsButton {
            shortcuts: self.shortcuts.over_window(snapshot),
            ..self
        }
    }

    #[must_use]
    pub fn view(self, look: &Look) -> Element<'a, M> {
        let button = icon_button(Icon::Info, "Shortcuts")
            .kind(Kind::Text)
            .size(ButtonSize::Md)
            .explained()
            .focused(self.focused)
            .on_press(self.on_toggle.clone())
            .view(look);
        Element::new(Anchor {
            button,
            tip: key_tooltip("Shortcuts", "?").view(look),
            popover: self.shortcuts.view(look),
            open: self.open,
            focused: self.focused,
            on_close: self.on_toggle,
            scale: look.scale,
            motion: look.motion,
        })
    }
}

/// The button with its tooltip and its popover floating over the window.
struct Anchor<'a, M> {
    button: Element<'a, M>,
    tip: Element<'a, M>,
    popover: Element<'a, M>,
    open: bool,
    focused: bool,
    on_close: M,
    scale: Scale,
    motion: Motion,
}

/// Whether the pointer is over the button, and how far its tooltip and its popover show.
struct Floats {
    hovered: bool,
    tip: Light,
    popover: Fade,
}

impl<M> Anchor<'_, M> {
    fn tipped(&self, hovered: bool) -> bool {
        !self.open && (self.focused || hovered)
    }

    /// Both on their way to what now shows.
    fn fade(&self, floats: &mut Floats) {
        let now = Instant::now();
        let tipped = self.tipped(floats.hovered);
        floats.tip.to(tipped, self.motion, now);
        floats.popover.to(self.open, self.motion, now);
    }
}

impl<M: Clone> Widget<M, Theme, Renderer> for Anchor<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Floats>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Floats {
            hovered: false,
            tip: Light::new(self.tipped(false), Instant::now()),
            popover: Fade::new(Timing::POPOVER, self.open),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.button), Tree::new(&self.tip), Tree::new(&self.popover)]
    }

    fn diff(&self, tree: &mut Tree) {
        self.fade(tree.state.downcast_mut::<Floats>());
        tree.diff_children(&[&self.button, &self.tip, &self.popover].map(Element::as_widget));
    }

    fn size(&self) -> IcedSize<Length> {
        self.button.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.button
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.button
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
        let over = cursor.is_over(layout.bounds());
        let floats = tree.state.downcast_mut::<Floats>();
        if floats.hovered != over {
            floats.hovered = over;
            self.fade(floats);
            shell.invalidate_layout();
            shell.request_redraw();
        }
        if let Event::Window(window::Event::RedrawRequested(at)) = event
            && (floats.tip.moving(self.motion, *at) || floats.popover.moving(self.motion, *at))
        {
            shell.request_redraw();
        }
        self.button.as_widget_mut().update(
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
        self.button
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
        self.button
            .as_widget()
            .draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        let now = Instant::now();
        let floats = tree.state.downcast_ref::<Floats>();
        let tip = floats.tip.value(self.motion, now);
        let popover = floats.popover.value(self.motion, now);
        let open = self.open;
        let anchor = layout.bounds() + translation;
        let [button_tree, tip_tree, popover_tree] = &mut tree.children[..] else {
            return None;
        };
        let inner = self
            .button
            .as_widget_mut()
            .overlay(button_tree, layout, renderer, viewport, translation);
        let floating = [
            (&mut self.tip, tip_tree, tip, false, None),
            (
                &mut self.popover,
                popover_tree,
                popover,
                open,
                open.then(|| self.on_close.clone()),
            ),
        ]
        .into_iter()
        .filter(|(_, _, opacity, open, _)| *open || *opacity > 0.0)
        .map(|(content, tree, opacity, takes_input, on_outside)| {
            overlay::Element::new(Box::new(Card {
                content,
                tree,
                anchor,
                stand: Stand::START,
                scale: self.scale,
                opacity,
                inert: !takes_input,
                on_outside,
            }))
        });
        let all: Vec<_> = inner.into_iter().chain(floating).collect();
        (!all.is_empty()).then(|| overlay::Group::with_children(all).overlay())
    }
}

#[cfg(test)]
mod tests;
