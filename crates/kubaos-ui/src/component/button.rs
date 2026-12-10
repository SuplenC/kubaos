//! Buttons: six kinds by what they are for in three sizes, with a label or with an icon alone.
//!
//! A label button's states are the state model's ([`crate::control`]): each kind names its fill,
//! its label and its line in each state and look, every one a role computed from the live tone.
//!
//! # Owns
//!
//! - [`button`] and [`icon_button`], their [`Kind`]s, [`ButtonColour`]s and [`ButtonSize`]s.
//!
//! # Not here
//!
//! - How a control rests, lights, presses and fills as it is held: [`crate::control`]. The line and
//!   the glow: [`crate::focus`].

use std::time::Duration as Elapsed;

use iced::Color;
use iced::Element;
use iced::Length;
use iced::widget;

use crate::color;
use crate::component::Pin;
use crate::component::hint::Held;
use crate::component::hint::Opens;
use crate::component::hint::placed_hint;
use crate::control::Fill;
use crate::control::HoldFill;
use crate::control::HoldRing;
use crate::control::Ink;
use crate::control::control;
use crate::focus::ContentGlow;
use crate::focus::Drawn;
use crate::focus::Tone;
use crate::focus::focus_ring;
use crate::focus::lit_content;
use crate::icon::Icon;
use crate::icon::Morph;
use crate::icon::inked;
use crate::icon::morphing;
use crate::icon::turning;
use crate::layout::Inset;
use crate::layout::row;
use crate::look::Look;
use crate::probe;
use crate::probe::Fixed;
use crate::snap::centre;
use crate::text;
use crate::tokens;
use crate::tokens::Duration;
use crate::tokens::IconSize;
use crate::tokens::Mode;
use crate::tokens::Radius;
use crate::tokens::Size;
use crate::tokens::Space;
use crate::tokens::Type;

/// How long a held button is held before it acts, under the speed setting: [`Duration::Hold`].
/// The speed divides it as it divides every duration; reduce motion keeps it whole, since a hold is
/// a timer, not a move.
pub fn hold_time(look: &Look) -> Elapsed {
    look.motion.no_reduced().duration(Duration::Hold)
}

/// What a button is for: an emphasis ladder, then three that carry a meaning and burn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The one thing to do next on a screen: an unlit fill with lit letters.
    Filled,
    /// Medium emphasis, on the secondary container: an alternative to the filled one.
    Tonal,
    /// A label alone: Back, Skip, Cancel, Show log.
    Text,
    /// The action that destroys something, after a confirmation: burning on the error's red.
    Danger,
    /// The action that completes something good, Finish: burning on the success green.
    Success,
    /// The action with a cost to weigh, Restart now: burning on the warning amber.
    Warning,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Filled,
        Kind::Tonal,
        Kind::Text,
        Kind::Danger,
        Kind::Success,
        Kind::Warning,
    ];

    /// The kind's name in the spec.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Filled => "Filled",
            Kind::Tonal => "Tonal",
            Kind::Text => "Text",
            Kind::Danger => "Danger",
            Kind::Success => "Success",
            Kind::Warning => "Warning",
        }
    }

    /// The tone its line and glow light in: a burning kind its fixed tone, the others the accent.
    pub fn tone(self) -> Tone {
        match self {
            Kind::Danger => Tone::BurnError,
            Kind::Success => Tone::BurnSuccess,
            Kind::Warning => Tone::BurnWarning,
            Kind::Filled | Kind::Tonal | Kind::Text => Tone::Accent,
        }
    }

    /// Whether it carries a meaning and burns on its fixed tone, lit even at rest.
    pub fn burns(self) -> bool {
        matches!(self, Kind::Danger | Kind::Success | Kind::Warning)
    }

    /// Whether it has a fill, so the line inside its edge is the tone's core, the thin stroke wide.
    pub fn filled(self) -> bool {
        self == Kind::Filled || self.burns()
    }

    /// How its label and symbol glow while it is lit at night: a Text button's are drawn in its
    /// tone with nothing under them, so they burn as a tube; a Filled button's letters, on its
    /// fill, take a tiny glow. Tonal's and the burning kinds' don't glow.
    pub fn glow(self) -> Option<ContentGlow> {
        match self {
            Kind::Text => Some(ContentGlow::Content),
            Kind::Filled => Some(ContentGlow::Label),
            Kind::Tonal | Kind::Danger | Kind::Success | Kind::Warning => None,
        }
    }
}

/// The colours a button wears: the accent's, or, for what shares something off the machine, the
/// sharing violet's (`Tonal` and `Text`), or, for a button bar's antagonist that destroys
/// something, the error's red (`Text`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonColour {
    Accent,
    Sharing,
    Error,
}

/// A kind's colours in a colour: its fill (none for a Text button, which takes the state layer),
/// its label, the line inside its edge where it has roles of its own, the tone it lights in, and
/// what it fills with as it is held.
struct Colours {
    fill: Option<Fill>,
    ink: Ink,
    line: Option<(Color, Color)>,
    tone: Tone,
    hold: HoldFill,
}

/// `kind`'s colours in `colour`, from `look`'s live palette (`docs/design/components/button.md`).
/// A kind with no colours in `colour` wears the accent's.
fn colours(look: &Look, kind: Kind, colour: ButtonColour) -> Colours {
    let c = &look.colors;
    let recipe = |r: &tokens::Recipe| color::recipe(c, look.mode, r);
    let accent_hold = HoldFill {
        fill: c.primary,
        ink: c.on_primary,
    };
    if let Some(worn) = worn(look, kind, colour) {
        return worn;
    }
    match kind {
        Kind::Filled => {
            let fill = recipe(&tokens::PRIMARY_FILL);
            let label = recipe(&tokens::ON_PRIMARY_FILL);
            let line = recipe(&tokens::PRIMARY_FILL_LINE);
            Colours {
                fill: Some(Fill::steady(fill, recipe(&tokens::PRIMARY_FILL_PRESSED))),
                ink: Ink {
                    rest: label,
                    lit: recipe(&tokens::ON_PRIMARY_FILL_LIT),
                    lit_off: label,
                },
                line: Some((line, recipe(&tokens::PRIMARY_FILL_GLASS))),
                tone: Tone::Accent,
                hold: HoldFill { fill: line, ink: label },
            }
        }
        Kind::Tonal => {
            let label = recipe(&tokens::ON_SECONDARY_CONTAINER_REST);
            Colours {
                fill: Some(Fill::steady(
                    c.secondary_container,
                    recipe(&tokens::SECONDARY_CONTAINER_PRESSED),
                )),
                ink: Ink {
                    rest: label,
                    lit: c.on_secondary_container,
                    lit_off: label,
                },
                line: None,
                tone: Tone::Accent,
                hold: accent_hold,
            }
        }
        Kind::Text => {
            let label = recipe(&tokens::PRIMARY_REST);
            Colours {
                fill: None,
                ink: Ink {
                    rest: label,
                    lit: recipe(&tokens::PRIMARY_LIT),
                    lit_off: label,
                },
                line: None,
                tone: Tone::Accent,
                hold: accent_hold,
            }
        }
        Kind::Danger => burning(
            look,
            c.burn_error,
            [
                &tokens::BURN_ERROR_LIT,
                &tokens::BURN_ERROR_PRESSED,
                &tokens::BURN_ERROR_LINE,
                &tokens::BURN_ERROR_GLASS,
                &tokens::ON_BURN_ERROR,
            ],
            Tone::BurnError,
        ),
        Kind::Success => burning(
            look,
            c.burn_success,
            [
                &tokens::BURN_SUCCESS_LIT,
                &tokens::BURN_SUCCESS_PRESSED,
                &tokens::BURN_SUCCESS_LINE,
                &tokens::BURN_SUCCESS_GLASS,
                &tokens::ON_BURN_SUCCESS,
            ],
            Tone::BurnSuccess,
        ),
        Kind::Warning => burning(
            look,
            c.burn_warning,
            [
                &tokens::BURN_WARNING_LIT,
                &tokens::BURN_WARNING_PRESSED,
                &tokens::BURN_WARNING_LINE,
                &tokens::BURN_WARNING_GLASS,
                &tokens::ON_BURN_WARNING,
            ],
            Tone::BurnWarning,
        ),
    }
}

/// `kind`'s colours in `colour` when it isn't the accent and the kind has colours in it: Tonal and
/// Text in the sharing violet, Text in the error's red.
fn worn(look: &Look, kind: Kind, colour: ButtonColour) -> Option<Colours> {
    let c = &look.colors;
    let colours = match (kind, colour) {
        (Kind::Tonal, ButtonColour::Sharing) => Colours {
            fill: Some(Fill::steady(c.sharing_container, c.sharing_container_pressed)),
            ink: Ink {
                rest: c.on_sharing_container_rest,
                lit: c.on_sharing_container,
                lit_off: c.on_sharing_container_rest,
            },
            line: None,
            tone: Tone::Sharing,
            hold: HoldFill {
                fill: c.sharing,
                ink: c.on_sharing,
            },
        },
        (Kind::Text, ButtonColour::Sharing) => Colours {
            fill: None,
            ink: Ink {
                rest: c.sharing_rest,
                lit: c.sharing_lit,
                lit_off: c.sharing_rest,
            },
            line: None,
            tone: Tone::Sharing,
            hold: HoldFill {
                fill: c.sharing,
                ink: c.on_sharing,
            },
        },
        (Kind::Text, ButtonColour::Error) => Colours {
            fill: None,
            ink: Ink {
                rest: c.error_rest,
                lit: c.error_lit,
                lit_off: c.error_rest,
            },
            line: None,
            tone: Tone::Error,
            hold: HoldFill {
                fill: c.error,
                ink: c.on_error,
            },
        },
        _ => return None,
    };
    Some(colours)
}

/// A burning kind's colours on its fixed `tone`, from its lit, pressed, line, glass and label
/// recipes: lit, the fill moves toward the core and stays so with the signs off, since a fill isn't
/// a light, and the line is glass on it.
fn burning(look: &Look, burn: Color, recipes: [&tokens::Recipe; 5], tone: Tone) -> Colours {
    let [lit, pressed, line, glass, label] = recipes.map(|r| color::recipe(&look.colors, look.mode, r));
    Colours {
        fill: Some(Fill {
            rest: burn,
            lit,
            lit_off: lit,
            pressed,
        }),
        ink: Ink::steady(label),
        line: Some((line, glass)),
        tone,
        hold: HoldFill { fill: line, ink: label },
    }
}

/// How big a button is. A label's button and an icon's are the same height at each size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    /// 32 tall: the chrome around a screen, beside a field's label.
    Sm,
    /// 40 tall, as tall as a field: a screen's own actions.
    Md,
    /// 48 tall: the one main action of a big page, Kōbō's Install.
    Lg,
}

impl ButtonSize {
    pub const ALL: [ButtonSize; 3] = [ButtonSize::Sm, ButtonSize::Md, ButtonSize::Lg];

    /// The size's name in the spec.
    pub fn name(self) -> &'static str {
        match self {
            ButtonSize::Sm => "Sm",
            ButtonSize::Md => "Md",
            ButtonSize::Lg => "Lg",
        }
    }
}

/// A size's measures, all from the scale.
struct Metrics {
    height: Size,
    label: Type,
    icon: IconSize,
    gap: Space,
    /// Inside the sides of every kind with a fill.
    padding: Space,
    /// Inside a text button, which has no edge to keep the label from.
    text_padding: Space,
    /// The least width of every kind with a box, its label centred in it.
    least: Size,
}

fn metrics(size: ButtonSize) -> Metrics {
    match size {
        ButtonSize::Sm => Metrics {
            height: Size::ControlSm,
            label: Type::ButtonSmall,
            icon: Type::ButtonSmall.icon(),
            gap: Space::S4,
            padding: Space::S12,
            text_padding: Space::S12,
            least: Size::ButtonLeastSm,
        },
        ButtonSize::Md => Metrics {
            height: Size::ControlMd,
            label: Type::Button,
            icon: Type::Button.icon(),
            gap: Space::S8,
            padding: Space::S16,
            text_padding: Space::S12,
            least: Size::ButtonLeastMd,
        },
        ButtonSize::Lg => Metrics {
            height: Size::ControlLg,
            label: Type::ButtonLarge,
            icon: Type::ButtonLarge.icon(),
            gap: Space::S8,
            padding: Space::S20,
            text_padding: Space::S16,
            least: Size::ButtonLeastLg,
        },
    }
}

/// A state shown as if the pointer were on the button, whatever the pointer does: the specimen's
/// and screenshot tests' view of hover and press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preview {
    Hovered,
    Pressed,
}

impl Preview {
    pub(crate) fn pin(self) -> Pin {
        match self {
            Preview::Hovered => Pin::Hovered,
            Preview::Pressed => Pin::Pressed,
        }
    }
}

/// How a button's content glows while it is lit: whether it is, in which tone and which glow.
#[derive(Debug, Clone, Copy)]
struct Glow {
    lit: bool,
    tone: Tone,
    which: Option<ContentGlow>,
}

impl Glow {
    /// `content`, `drawn` as it is, glowing as the button's content does.
    fn around<'a, M: 'a>(self, look: &Look, content: Element<'a, M>, drawn: Drawn) -> Element<'a, M> {
        match self.which {
            Some(which) => lit_content(look, content, drawn, self.lit, self.tone, which).into(),
            None => content,
        }
    }
}

/// `symbol` at `size` centred on a whole device pixel in a box `line` tall, in its button's label
/// colour, so it shares the label's line box and the row needs no centring of its own.
fn in_line<'a, M: 'a>(look: &Look, symbol: Element<'a, M>, size: IconSize, line: u16) -> Element<'a, M> {
    widget::container(centre(look.scale, symbol))
        .width(f32::from(size.px()))
        .height(f32::from(line))
        .into()
}

/// What a button holds after its label: nothing, a symbol, or a disclosure's chevron.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Glyph {
    None,
    Leading(Icon),
    Trailing(Icon),
    /// Turned a half while what it discloses is open.
    Disclosure(bool),
}

/// A button, built up then drawn with [`Button::view`].
#[derive(Debug)]
pub struct Button<'a, M> {
    label: &'a str,
    kind: Kind,
    colour: ButtonColour,
    size: ButtonSize,
    glyph: Glyph,
    alternatives: &'a [&'a str],
    on_press: Option<M>,
    /// Sent when a press goes down, and when it comes up or the pointer leaves.
    press_down: Option<(M, M)>,
    hold: Option<M>,
    held: Option<f32>,
    focused: bool,
    key_pressed: bool,
    preview: Option<Preview>,
    /// The space at its sides where a button bar sets it in: its size's otherwise.
    padding: Option<Space>,
}

/// A [`Kind::Filled`], [`ButtonSize::Md`] button reading `label`, disabled until it gets an action.
pub fn button<M>(label: &str) -> Button<'_, M> {
    Button {
        label,
        kind: Kind::Filled,
        colour: ButtonColour::Accent,
        size: ButtonSize::Md,
        glyph: Glyph::None,
        alternatives: &[],
        on_press: None,
        press_down: None,
        hold: None,
        held: None,
        focused: false,
        key_pressed: false,
        preview: None,
        padding: None,
    }
}

/// The horizontal padding of a Text button at `size`: how far a button bar hangs one at its start.
pub(crate) fn text_padding(size: ButtonSize) -> Space {
    metrics(size).text_padding
}

/// The horizontal padding of a button with a box at `size`: every button's in a bar set in as one
/// box, a Text one's too.
pub(crate) fn box_padding(size: ButtonSize) -> Space {
    metrics(size).padding
}

impl<'a, M: Clone + 'a> Button<'a, M> {
    #[must_use]
    pub fn kind(self, kind: Kind) -> Self {
        Button { kind, ..self }
    }

    /// The colours it wears: [`ButtonColour::Sharing`] on a Tonal or Text button,
    /// [`ButtonColour::Error`] on a Text one; any other kind keeps the accent's.
    #[must_use]
    pub fn colour(self, colour: ButtonColour) -> Self {
        Button { colour, ..self }
    }

    /// How far it hangs past the edge of what it sits at, for its label to be on that edge: a Text
    /// button's own padding, nothing for one with a box.
    pub(crate) fn hang(&self) -> Option<Space> {
        (self.kind == Kind::Text).then(|| text_padding(self.size))
    }

    #[must_use]
    pub fn size(self, size: ButtonSize) -> Self {
        Button { size, ..self }
    }

    /// `icon` before the label.
    #[must_use]
    pub fn icon(self, icon: Icon) -> Self {
        Button {
            glyph: Glyph::Leading(icon),
            ..self
        }
    }

    /// `icon` after the label: a button that goes forward.
    #[must_use]
    pub fn trailing_icon(self, icon: Icon) -> Self {
        Button {
            glyph: Glyph::Trailing(icon),
            ..self
        }
    }

    /// It discloses something: an `expand_more` chevron after the label, turned a half while what
    /// it discloses is `open`, turning with it over `medium`.
    #[must_use]
    pub fn disclosure(self, open: bool) -> Self {
        Button {
            glyph: Glyph::Disclosure(open),
            ..self
        }
    }

    /// The labels it changes between (Show and Hide): it holds the widest one's width whichever
    /// it says, its label centred, so it keeps its place and size as it flips.
    #[must_use]
    pub fn alternatives(self, alternatives: &'a [&'a str]) -> Self {
        Button { alternatives, ..self }
    }

    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        Button {
            on_press: Some(message),
            ..self
        }
    }

    /// `message` when there is one; disabled when `None`.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        Button {
            on_press: message,
            ..self
        }
    }

    /// Held, not pressed: `message` once it has been held for `duration.hold` ([`hold_time`]),
    /// with the pointer or with Enter or Space kept down ([`Button::pressed`]), never on a press.
    /// While it is held its body fills from its start in its kind's hold fill; let go early it runs
    /// back over `short`, and once it has acted it empties the same way.
    #[must_use]
    pub fn on_hold(self, message: M) -> Self {
        Button {
            hold: Some(message),
            ..self
        }
    }

    /// Drawn `held` of the way through its hold, 0 to 1: a sample's.
    #[must_use]
    pub fn held(self, held: f32) -> Self {
        Button {
            held: Some(held),
            ..self
        }
    }

    /// `down` when the pointer presses it, `up` when the press comes up or the pointer leaves it,
    /// for a hold the app times itself and shows beside the button: Kōbō's Install, whose banner's
    /// foot fills over [`hold_time`].
    #[must_use]
    pub fn on_press_down(self, down: M, up: M) -> Self {
        Button {
            press_down: Some((down, up)),
            ..self
        }
    }

    /// Whether the keyboard is on it.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        Button { focused, ..self }
    }

    /// Whether Enter or Space holds it down while it is focused: its fill presses, its glow swells
    /// and a Text button's tube runs to its core; a held button fills.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        Button {
            key_pressed: pressed,
            ..self
        }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        Button {
            preview: Some(preview),
            ..self
        }
    }

    /// As a button bar wears it: the kind its role gives it, the bar's size, and the bar's button
    /// padding at its sides where the bar is set in as one box.
    #[must_use]
    pub(crate) fn in_bar(self, kind: Kind, size: ButtonSize, padding: Option<Space>) -> Self {
        Button {
            kind,
            size,
            padding,
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let placement = match self.glyph {
            Glyph::None => "",
            Glyph::Leading(_) => "leading-icon",
            Glyph::Trailing(_) => "trailing-icon",
            Glyph::Disclosure(_) => "disclosure",
        };
        let variant = [self.kind.name(), self.size.name(), placement];
        let m = metrics(self.size);
        let enabled =
            self.on_press.is_some() || self.press_down.is_some() || self.hold.is_some() || self.held.is_some();
        let colours = colours(look, self.kind, self.colour);
        let boxed = self.kind != Kind::Text;
        let padding = self.padding.unwrap_or(if boxed { m.padding } else { m.text_padding });
        let line = m.label.line();
        let pad_y = (m.height.px() - line) / 2;
        let glow = Glow {
            lit: self.focused && enabled,
            tone: colours.tone,
            which: self.kind.glow(),
        };
        let words = if self.alternatives.is_empty() {
            text::inked(self.label, m.label)
        } else {
            text::widest(self.label, self.alternatives, m.label)
        };
        let label = glow.around(look, words, Drawn::Words(self.label.to_owned(), m.label));
        let symbol = |glyph: Icon| {
            in_line(
                look,
                glow.around(look, inked(look, glyph, m.icon), Drawn::Symbol(glyph, m.icon)),
                m.icon,
                line,
            )
        };
        let content = row(look, m.gap);
        let content = match self.glyph {
            Glyph::None => content.push(label),
            Glyph::Leading(glyph) => content.push(symbol(glyph)).push(label),
            Glyph::Trailing(glyph) => content.push(label).push(symbol(glyph)),
            Glyph::Disclosure(open) => content.push(label).push(in_line(
                look,
                turning(look, Icon::ExpandMore, m.icon, open),
                m.icon,
                line,
            )),
        };
        let inset = iced::Padding {
            top: f32::from(pad_y),
            bottom: f32::from(pad_y),
            ..Inset::x(padding).padding()
        };
        let padded = widget::container(content)
            .height(Length::Fixed(f32::from(m.height.px())))
            .padding(inset);
        let pressed = self.key_pressed && self.focused && enabled;
        let mut pressable = control(look, padded, Radius::Control, colours.ink)
            .focused(self.focused)
            .key_pressed(pressed)
            .on_press_maybe(self.on_press)
            .enabled(self.press_down.is_some())
            .pin(self.preview.map(Preview::pin));
        if let Some(fill) = colours.fill {
            pressable = pressable.fill(fill);
        }
        if boxed {
            pressable = pressable.least_width(f32::from(m.least.px()));
        }
        if let Some(message) = self.hold {
            pressable = pressable.on_hold(message, colours.hold);
        }
        if let Some(held) = self.held {
            pressable = pressable.held(held, colours.hold);
        }
        let pressable: Element<'a, M> = match self.press_down {
            Some((down, up)) => widget::mouse_area(Element::from(pressable))
                .on_press(down)
                .on_release(up.clone())
                .on_exit(up)
                .interaction(iced::mouse::Interaction::Pointer)
                .into(),
            None => pressable.into(),
        };
        let mut ringed = focus_ring(look, pressable, Radius::Control, self.focused && enabled, colours.tone)
            .filled(self.kind.filled())
            .pressed(pressed);
        if let Some((lit, glass)) = colours.line {
            ringed = ringed.line(lit, glass);
        }
        if self.kind == Kind::Text {
            ringed = ringed.hot();
        }
        let view: Element<'a, M> = ringed.into();
        probe::component("Button", variant, Fixed::HEIGHT, view)
    }
}

/// An icon-only button, built up then drawn with [`IconButton::view`].
#[derive(Debug)]
pub struct IconButton<'a, M> {
    symbol: Symbol,
    label: &'a str,
    kind: Kind,
    size: ButtonSize,
    on_press: Option<M>,
    hold: Option<M>,
    held: Option<f32>,
    focused: bool,
    key_pressed: bool,
    preview: Option<Preview>,
    explained: bool,
    held_hint: Held,
    opens: Opens,
}

/// What an icon button shows: a symbol, or one that morphs between two states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Symbol {
    Still(Icon),
    /// In its second state when `on`.
    Morphing(Morph, bool),
}

/// A circular [`Kind::Filled`], [`ButtonSize::Md`] button showing `glyph`. `label` is its name,
/// shown in a hint while it is hovered or focused, since the icon says nothing out loud.
pub fn icon_button<M>(glyph: Icon, label: &str) -> IconButton<'_, M> {
    IconButton {
        symbol: Symbol::Still(glyph),
        label,
        kind: Kind::Filled,
        size: ButtonSize::Md,
        on_press: None,
        hold: None,
        held: None,
        focused: false,
        key_pressed: false,
        preview: None,
        explained: false,
        held_hint: Held::Centred,
        opens: Opens::Below,
    }
}

impl<'a, M: Clone + 'a> IconButton<'a, M> {
    /// A [`tooltip`](crate::component::tooltip) explains it, so its hint stays hidden: the card
    /// says its name and more, and a bubble under it as well would say the name twice.
    #[must_use]
    pub fn explained(self) -> Self {
        IconButton {
            explained: true,
            ..self
        }
    }

    #[must_use]
    pub fn kind(self, kind: Kind) -> Self {
        IconButton { kind, ..self }
    }

    #[must_use]
    pub fn size(self, size: ButtonSize) -> Self {
        IconButton { size, ..self }
    }

    /// Its symbol morphs between `pair`'s two states in place of its glyph, in the second when
    /// `on`: play and pause. The owner names it for what a press does.
    #[must_use]
    pub fn morph(self, pair: Morph, on: bool) -> Self {
        IconButton {
            symbol: Symbol::Morphing(pair, on),
            ..self
        }
    }

    #[must_use]
    pub fn on_press(self, message: M) -> Self {
        IconButton {
            on_press: Some(message),
            ..self
        }
    }

    /// `message` when there is one; disabled when `None`.
    #[must_use]
    pub fn on_press_maybe(self, message: Option<M>) -> Self {
        IconButton {
            on_press: message,
            ..self
        }
    }

    /// Held, not pressed: `message` once it has been held for `duration.hold` ([`hold_time`]),
    /// with the pointer or with Enter or Space kept down ([`IconButton::pressed`]), never on a
    /// press. While it is held the Spinner's ring is drawn round its circle in place of its lit
    /// line, its arc running clockwise from the top as the hold fills; let go early, the ring is
    /// gone at once.
    #[must_use]
    pub fn on_hold(self, message: M) -> Self {
        IconButton {
            hold: Some(message),
            ..self
        }
    }

    /// Drawn `held` of the way through its hold, 0 to 1: a sample's.
    #[must_use]
    pub fn held(self, held: f32) -> Self {
        IconButton {
            held: Some(held),
            ..self
        }
    }

    /// Whether the keyboard is on it; its hint shows while it is.
    #[must_use]
    pub fn focused(self, focused: bool) -> Self {
        IconButton { focused, ..self }
    }

    /// Whether Enter or Space holds it down while it is focused: its fill presses, its glow swells
    /// and a Text one's tube runs to its core; a held one fills its ring.
    #[must_use]
    pub fn pressed(self, pressed: bool) -> Self {
        IconButton {
            key_pressed: pressed,
            ..self
        }
    }

    /// Shown hovered or pressed whatever the pointer does.
    #[must_use]
    pub fn preview(self, preview: Preview) -> Self {
        IconButton {
            preview: Some(preview),
            ..self
        }
    }

    /// Its hint above it whatever the room: a button in a toolbar at a container's foot.
    #[must_use]
    pub fn hint_above(self) -> Self {
        IconButton {
            opens: Opens::Above,
            ..self
        }
    }

    /// Its hint held to its start: a button at the start of something wider than itself.
    #[must_use]
    pub fn hint_at_start(self) -> Self {
        IconButton {
            held_hint: Held::Start,
            ..self
        }
    }

    /// Its hint held inside the window at its end: a button at the end of a page's title.
    #[must_use]
    pub fn hint_at_end(self) -> Self {
        IconButton {
            held_hint: Held::End,
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let variant = [self.kind.name(), self.size.name(), ""];
        let m = metrics(self.size);
        let enabled = self.on_press.is_some() || self.hold.is_some() || self.held.is_some();
        let colours = colours(look, self.kind, ButtonColour::Accent);
        let glow = Glow {
            lit: self.focused && enabled,
            tone: colours.tone,
            which: self.kind.glow(),
        };
        let symbol = match self.symbol {
            Symbol::Still(glyph) => glow.around(look, inked(look, glyph, m.icon), Drawn::Symbol(glyph, m.icon)),
            Symbol::Morphing(pair, on) => {
                glow.around(look, morphing(look, pair, m.icon, on), Drawn::Morph(pair, m.icon))
            }
        };
        let side = f32::from(m.height.px());
        let content = widget::container(centre(look.scale, symbol)).width(side).height(side);
        let pressed = self.key_pressed && self.focused && enabled;
        let mut pressable = control(look, content, Radius::Full, colours.ink)
            .focused(self.focused)
            .key_pressed(pressed)
            .on_press_maybe(self.on_press)
            .pin(self.preview.map(Preview::pin));
        if let Some(fill) = colours.fill {
            pressable = pressable.fill(fill);
        }
        if self.hold.is_some() || self.held.is_some() {
            pressable = pressable.hold_ring(hold_ring(look, self.kind, &colours));
        }
        if let Some(message) = self.hold {
            pressable = pressable.on_hold(message, colours.hold);
        }
        if let Some(held) = self.held {
            pressable = pressable.held(held, colours.hold);
        }
        let mut ringed = focus_ring(look, pressable, Radius::Full, self.focused && enabled, colours.tone)
            .filled(self.kind.filled())
            .pressed(pressed);
        if let Some((lit, glass)) = colours.line {
            ringed = ringed.line(lit, glass);
        }
        if self.kind == Kind::Text {
            ringed = ringed.hot();
        }
        let ringed: Element<'a, M> = ringed.into();
        let view: Element<'a, M> = if self.explained {
            ringed
        } else {
            placed_hint(
                look,
                ringed,
                self.label,
                self.focused && enabled,
                self.held_hint,
                self.opens,
            )
        };
        probe::component("IconButton", variant, Fixed::BOTH, view)
    }
}

/// A held icon button's ring: on a Text or Tonal one the accent, as the tube it stands in for, its
/// core at night; on a filled kind its label's colour, which keeps its contrast on the fill. It
/// glows as lit content does at night.
fn hold_ring(look: &Look, kind: Kind, colours: &Colours) -> HoldRing {
    let night = look.mode == Mode::Dark;
    let ink = if kind.filled() {
        colours.ink.rest
    } else if night {
        Tone::Accent.core(look)
    } else {
        look.colors.primary
    };
    HoldRing {
        ink,
        glow: f32::from(u8::from(night)),
    }
}

#[cfg(test)]
mod tests;
