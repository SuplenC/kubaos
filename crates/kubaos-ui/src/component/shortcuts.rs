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

use crate::component::button::ButtonSize;
use crate::component::button::Kind;
use crate::component::button::icon_button;
use crate::component::keycap::keycap;
use crate::component::keycap::keys;
use crate::component::menu::Under;
use crate::component::menu::glass_popover;
use crate::component::tooltip::key_tooltip;
use crate::elevation::Snapshot;
use crate::icon::Icon;
use crate::layout::Extent;
use crate::layout::Inset;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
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
/// window; a press on the button again or anywhere outside the popover asks to close it.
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
            tip: key_tooltip(look, "Shortcuts", "?"),
            popover: self.shortcuts.view(look),
            open: self.open,
            focused: self.focused,
            on_close: self.on_toggle,
            scale: look.scale,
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
}

/// Whether the pointer is over the button.
#[derive(Default)]
struct Hovered(bool);

impl<M: Clone> Widget<M, Theme, Renderer> for Anchor<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Hovered>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Hovered::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.button), Tree::new(&self.tip), Tree::new(&self.popover)]
    }

    fn diff(&self, tree: &mut Tree) {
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
        let hovered = tree.state.downcast_mut::<Hovered>();
        if hovered.0 != over {
            hovered.0 = over;
            shell.invalidate_layout();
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
        let tipped = !self.open && (self.focused || tree.state.downcast_ref::<Hovered>().0);
        let anchor = layout.bounds() + translation;
        let [button_tree, tip_tree, popover_tree] = &mut tree.children[..] else {
            return None;
        };
        let inner = self
            .button
            .as_widget_mut()
            .overlay(button_tree, layout, renderer, viewport, translation);
        let floating = if self.open {
            Some((&mut self.popover, popover_tree, Some(self.on_close.clone())))
        } else if tipped {
            Some((&mut self.tip, tip_tree, None))
        } else {
            None
        };
        let floating = floating.map(|(content, tree, on_outside)| {
            overlay::Element::new(Box::new(Above {
                content,
                tree,
                anchor,
                scale: self.scale,
                on_outside,
            }))
        });
        let all: Vec<_> = inner.into_iter().chain(floating).collect();
        (!all.is_empty()).then(|| overlay::Group::with_children(all).overlay())
    }
}

/// A card floating 8 above its anchor from its start, or below where there is no room above, on
/// whole device pixels and held inside the window.
struct Above<'a, 'b, M> {
    content: &'b mut Element<'a, M>,
    tree: &'b mut Tree,
    /// The anchor's bounds on the window.
    anchor: Rectangle,
    scale: Scale,
    /// Asked for on a press outside the card and its anchor: a popover's close.
    on_outside: Option<M>,
}

impl<M: Clone> overlay::Overlay<M, Theme, Renderer> for Above<'_, '_, M> {
    fn layout(&mut self, renderer: &Renderer, bounds: IcedSize) -> layout::Node {
        let node =
            self.content
                .as_widget_mut()
                .layout(self.tree, renderer, &layout::Limits::new(IcedSize::ZERO, bounds));
        let size = node.size();
        let size = IcedSize::new(self.scale.snap_up(size.width), self.scale.snap_up(size.height));
        let apart = f32::from(Space::S8.px());
        let above = self.anchor.y - apart - size.height;
        let below = self.anchor.y + self.anchor.height + apart;
        let x = self
            .scale
            .snap(self.anchor.x)
            .clamp(0.0, (bounds.width - size.width).max(0.0));
        let y = self.scale.snap(if above < 0.0 { below } else { above }).max(0.0);
        layout::Node::with_children(size, vec![node]).move_to(Point::new(x, y))
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
    ) {
        if let Some(on_outside) = &self.on_outside
            && let Event::Mouse(mouse::Event::ButtonPressed(_)) = event
            && !cursor.is_over(layout.bounds())
            && !cursor.is_over(self.anchor)
        {
            shell.publish(on_outside.clone());
        }
        if let Some(card) = layout.children().next() {
            self.content.as_widget_mut().update(
                self.tree,
                event,
                card,
                cursor,
                renderer,
                clipboard,
                shell,
                &Rectangle::with_size(IcedSize::INFINITE),
            );
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        if let Some(card) = layout.children().next() {
            self.content.as_widget().draw(
                self.tree,
                renderer,
                theme,
                style,
                card,
                cursor,
                &Rectangle::with_size(IcedSize::INFINITE),
            );
        }
    }
}

#[cfg(test)]
mod tests;
