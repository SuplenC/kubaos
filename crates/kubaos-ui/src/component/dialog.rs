//! Dialogs: a question over a dimmed screen, headed by who asks, on the glass at the ladder's step
//! 3 (`docs/design/components/dialog.md`).
//!
//! A dialog is `size.dialog` wide, `space.s32` inside at the top and sides, at the content radius.
//! Everything in it starts on that one content edge: its head (who asks: an md [`IconTile`] beside
//! the caller's name in `heading` over what the title says besides, in `body`), the body
//! `space.s16` under it, what it lists or asks for `space.s16` under the body, and its
//! [`ButtonBar`] `space.s24` under the last, set in as one box. Its padding under the bar is
//! `space.s32` less the bar's button padding, so the bar's box is as far from the foot as from the
//! sides. It is never shorter than `aspect.dialog` of its width, the room it gains going above its
//! buttons, nor taller than `aspect.dialog_tallest` of it or its room less `space.s48` above and
//! below; past either only the middle (the body and what follows it) scrolls. A Warning or an Error
//! lights a neon tube inside its start edge. A Danger dialog has an edge of `error` over the
//! glass's ring and a Danger lead protagonist.
//!
//! # Owns
//!
//! - [`dialog`], [`prompt`] and their [`Dialog`]: the head, the words, the middle and its heights,
//!   the tube, the Danger edge.
//! - [`scrim`] and its [`Scrim`]: the dimmed room a dialog is centred in, which takes every press.
//! - [`Shown`]: how far a dialog and its scrim have come in or gone out.
//!
//! # Not here
//!
//! - The buttons' roles, kinds, order and inset: [`crate::component::button_bar`].
//! - The glass, and the snapshot of the window it blurs: [`crate::elevation`].
//! - The keys: the app's, which owns where the keyboard is. It lands on what the dialog asks for,
//!   else the lead antagonist on a Danger dialog, else the lead protagonist; Tab goes round and
//!   never leaves; Enter in the field and on the dialog sends the lead protagonist's message, Esc
//!   the lead antagonist's; the arrows, the page keys, Home and End scroll the middle by its id.

use std::f32::consts::FRAC_PI_2;
use std::time;

use iced::Background;
use iced::Border;
use iced::Color;
use iced::Element;
use iced::Event;
use iced::Gradient;
use iced::Length;
use iced::Pixels;
use iced::Point;
use iced::Radians;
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
use iced::gradient;
use iced::widget;
use iced::widget::image;
use iced::widget::scrollable;
use iced::widget::svg;

use crate::color;
use crate::component::button_bar::ButtonBar;
use crate::component::icon_tile::TileSize;
use crate::component::icon_tile::icon_tile;
use crate::component::icon_tile::initial_tile;
use crate::component::progress::captioned;
use crate::component::progress::spinner;
use crate::component::progress::timed_bar;
use crate::elevation::Snapshot;
use crate::elevation::glass;
use crate::focus;
use crate::icon::Icon;
use crate::layout::Gap;
use crate::layout::Inset;
use crate::layout::gap;
use crate::layout::row;
use crate::layout::stack;
use crate::look::Look;
use crate::look::radius;
use crate::probe;
use crate::probe::Align;
use crate::probe::Axis;
use crate::probe::Fixed;
use crate::probe::Role;
use crate::probe::Tag;
use crate::scale::Scale;
use crate::text::font;
use crate::text::line_height;
use crate::tokens;
use crate::tokens::Aspect;
use crate::tokens::Duration;
use crate::tokens::Easing;
use crate::tokens::IconSize;
use crate::tokens::Opacity;
use crate::tokens::Radius;
use crate::tokens::Size as SizeToken;
use crate::tokens::Space;
use crate::tokens::Type;

/// Whether answering the dialog destroys something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// A question with no harm in either answer.
    Normal,
    /// An edge of `error` and a `Danger` lead protagonist: the next press destroys something.
    Danger,
}

impl Tone {
    /// The tone's name in the spec.
    pub fn name(self) -> &'static str {
        match self {
            Tone::Normal => "Normal",
            Tone::Danger => "Danger",
        }
    }
}

/// What a dialog tells. The kind is not the tone: an `Error` dialog is `Normal`, since answering it
/// destroys nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// News or a question: plain.
    Info,
    /// A tube lit in the warning's colour along its start edge.
    Warning,
    /// A tube lit in the error's colour along its start edge.
    Error,
}

impl Kind {
    /// What it is called, heading a dialog nobody known asks and that has no title.
    fn word(self) -> &'static str {
        match self {
            Kind::Info => "Information",
            Kind::Warning => "Warning",
            Kind::Error => "Error",
        }
    }
}

/// Who asks: an app's name, with its icon where it has one, else a symbol of its own.
#[derive(Debug, Clone)]
pub struct Caller {
    name: String,
    picture: Option<Picture>,
    glyph: Option<Icon>,
}

/// An app's icon, as a picture or as a drawing.
#[derive(Debug, Clone)]
enum Picture {
    Raster(image::Handle),
    Drawing(svg::Handle),
}

/// The caller named `name`: its tile shows the name's initial until [`Caller::picture`] or
/// [`Caller::glyph`] gives it something of its own.
#[must_use]
pub fn caller(name: impl Into<String>) -> Caller {
    Caller {
        name: name.into(),
        picture: None,
        glyph: None,
    }
}

/// No app known to ask: the window symbol, or the program's own ([`Dialog::icon`]), heads the
/// dialog beside its title alone, or what its kind is called with no title either.
#[must_use]
pub fn nobody() -> Caller {
    caller("")
}

impl Caller {
    /// Its app's icon, inset on the tile.
    #[must_use]
    pub fn picture(self, picture: Option<image::Handle>) -> Self {
        Caller {
            picture: picture.map(Picture::Raster).or(self.picture),
            ..self
        }
    }

    /// Its app's icon as a drawing, inset on the tile: KubaOS's mark.
    #[must_use]
    pub fn drawing(self, drawing: Option<svg::Handle>) -> Self {
        Caller {
            picture: drawing.map(Picture::Drawing).or(self.picture),
            ..self
        }
    }

    /// Its own symbol, where it has no icon: Settings' cog, polkit's shield.
    #[must_use]
    pub fn glyph(self, glyph: Icon) -> Self {
        Caller {
            glyph: Some(glyph),
            ..self
        }
    }
}

/// How far a dialog and its scrim have come in or gone out, from when the app opened or answered
/// it. They arrive over `long` on `emphasized_decel`, fading in as the dialog rises `space.s16`
/// into place, and leave together over `medium` on `emphasized_accel`, fading; with reduce motion
/// both fade, capped at `short` ([`crate::motion::Motion::duration`]), with no rise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shown {
    /// Arriving, this long after it opened; at rest once `long` has passed.
    Opening(time::Duration),
    /// At rest.
    Open,
    /// Leaving, this long after it was answered; gone once `medium` has passed.
    Closing(time::Duration),
}

impl Shown {
    /// How opaque the dialog and its scrim are, 0 to 1.
    pub fn opacity(self, look: &Look) -> f32 {
        let motion = look.motion;
        match self {
            Shown::Opening(elapsed) => motion.progress(Duration::Long, Easing::EmphasizedDecel, elapsed),
            Shown::Open => 1.0,
            Shown::Closing(elapsed) => 1.0 - motion.progress(Duration::Medium, Easing::EmphasizedAccel, elapsed),
        }
    }

    /// How far under its place the dialog still is, in logical pixels on whole device pixels.
    fn rise(self, look: &Look) -> f32 {
        let Shown::Opening(elapsed) = self else {
            return 0.0;
        };
        if look.motion.is_reduced() {
            return 0.0;
        }
        let left = 1.0 - look.motion.progress(Duration::Long, Easing::EmphasizedDecel, elapsed);
        look.scale.snap(left * f32::from(Space::S16.px()))
    }

    /// Whether it is still moving, so the app keeps drawing frames.
    pub fn moving(self, look: &Look) -> bool {
        match self {
            Shown::Opening(elapsed) => elapsed < look.motion.duration(Duration::Long) + tube_strike(look).1,
            Shown::Open => false,
            Shown::Closing(elapsed) => elapsed < look.motion.duration(Duration::Medium),
        }
    }

    /// Whether it has gone, so the app drops it.
    pub fn gone(self, look: &Look) -> bool {
        matches!(self, Shown::Closing(elapsed) if elapsed >= look.motion.duration(Duration::Medium))
    }

    /// `look` faded as far as the dialog is: what the app builds what it puts in the dialog with
    /// (its field), so it fades with the rest.
    pub fn look(self, look: &Look) -> Look {
        look.faded(self.opacity(look))
    }

    /// How lit a lit kind's tube is, 0 to 1: dark until the dialog has landed (`long`), then struck
    /// on over `medium` through `neon.strike` as the neon sign is, or brought up on `standard` with
    /// the flicker off; lit as it arrives with reduce motion, and while it leaves.
    fn tube(self, look: &Look) -> f32 {
        let Shown::Opening(elapsed) = self else {
            return 1.0;
        };
        let motion = look.motion;
        if motion.is_reduced() {
            return 1.0;
        }
        let (after, over) = tube_strike(look);
        let Some(since) = elapsed.checked_sub(after) else {
            return 0.0;
        };
        if motion.strikes() {
            motion.strike(since)
        } else if over.is_zero() {
            1.0
        } else {
            crate::motion::ease(Easing::Standard, since.as_secs_f32() / over.as_secs_f32())
        }
    }
}

/// When a lit kind's tube starts striking after the dialog opens, and how long it takes.
fn tube_strike(look: &Look) -> (time::Duration, time::Duration) {
    let motion = look.motion;
    (motion.duration(Duration::Long), motion.duration(Duration::Medium))
}

/// How the body's words are set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Words {
    /// Wrapped to the dialog, its line breaks kept.
    Wrapped,
    /// In Pango's markup ([`crate::text::markup`]).
    Markup,
    /// The caller's own lines and spaces in `mono` (zenity's `--no-wrap`); a line longer than the
    /// dialog still breaks.
    Lines,
}

/// How long a dialog that answers itself has left, from how long ago the app opened it: once it is
/// [`Timeout::over`] the app closes the dialog as on Esc, with neither answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeout {
    of: time::Duration,
    left: time::Duration,
}

impl Timeout {
    /// `elapsed` into the `of` it waits.
    #[must_use]
    pub fn new(of: time::Duration, elapsed: time::Duration) -> Timeout {
        Timeout {
            of,
            left: of.saturating_sub(elapsed),
        }
    }

    /// Whether its time has run out.
    pub fn over(self) -> bool {
        self.left.is_zero()
    }

    /// How much of its time is left, 0 to 1.
    fn fraction(self) -> f32 {
        if self.of.is_zero() {
            0.0
        } else {
            self.left.as_secs_f32() / self.of.as_secs_f32()
        }
    }

    /// The whole seconds left, the one it is in counted.
    fn seconds(self) -> u64 {
        self.left.as_secs() + u64::from(self.left.subsec_nanos() > 0)
    }
}

/// A dialog, built up and then drawn with [`Dialog::view`].
pub struct Dialog<'a, M> {
    caller: Caller,
    title: String,
    body: String,
    words: Words,
    tone: Tone,
    kind: Kind,
    icon: Option<Icon>,
    lists: Vec<String>,
    asks: Option<Element<'a, M>>,
    timeout: Option<Timeout>,
    bar: Option<ButtonBar<'a, M>>,
    busy: Option<(String, f32)>,
    shown: Shown,
    under: Under<'a>,
    middle: Option<widget::Id>,
}

/// What a dialog's glass is over.
#[derive(Debug, Clone, Copy)]
enum Under<'a> {
    /// The screen, which the compositor blurs.
    Screen,
    /// The app's own window, as its snapshot caught it; `None` with none to be had.
    Window(Option<&'a Snapshot>),
}

impl<M> std::fmt::Debug for Dialog<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Dialog")
            .field("caller", &self.caller.name)
            .field("title", &self.title)
            .field("tone", &self.tone)
            .field("kind", &self.kind)
            .field("shown", &self.shown)
            .finish_non_exhaustive()
    }
}

/// A dialog `caller` asks, its `title` and `body`: `Normal` and `Info` until told otherwise, with
/// no buttons until [`Dialog::buttons`] gives it its bar.
#[must_use]
pub fn dialog<'a, M: Clone + 'a>(caller: Caller, title: impl Into<String>, body: impl Into<String>) -> Dialog<'a, M> {
    Dialog {
        caller,
        title: title.into(),
        body: body.into(),
        words: Words::Wrapped,
        tone: Tone::Normal,
        kind: Kind::Info,
        icon: None,
        lists: Vec::new(),
        asks: None,
        timeout: None,
        bar: None,
        busy: None,
        shown: Shown::Open,
        under: Under::Screen,
        middle: None,
    }
}

/// A dialog that asks for something only the user can type: [`dialog`] in the `Normal` tone with
/// `field` (a labelled field) `space.s16` under the body. The keyboard lands in the field, and
/// Enter there does what the lead protagonist does; a wrong answer is the field's `Invalid` state
/// and its note, and the dialog stays.
#[must_use]
pub fn prompt<'a, M: Clone + 'a>(
    caller: Caller,
    title: impl Into<String>,
    body: impl Into<String>,
    field: impl Into<Element<'a, M>>,
) -> Dialog<'a, M> {
    dialog(caller, title, body).asks(field)
}

impl<'a, M: Clone + 'a> Dialog<'a, M> {
    /// `Danger` before a step that destroys something: an edge of `error`, and the bar's lead
    /// protagonist `Danger`, naming what it does.
    #[must_use]
    pub fn tone(self, tone: Tone) -> Self {
        Dialog { tone, ..self }
    }

    /// What it tells: a `Warning` or an `Error` lights the tube, on a `Normal` dialog only.
    #[must_use]
    pub fn kind(self, kind: Kind) -> Self {
        Dialog { kind, ..self }
    }

    /// The symbol on the tile of a caller with no icon of its own: a program's `--icon-name`.
    #[must_use]
    pub fn icon(self, icon: Icon) -> Self {
        Dialog {
            icon: Some(icon),
            ..self
        }
    }

    /// The body is Pango's markup: `<b>`, `<i>`, `<a href>` and its entities.
    #[must_use]
    pub fn markup(self) -> Self {
        Dialog {
            words: Words::Markup,
            ..self
        }
    }

    /// The body is the caller's own lines and spaces, in `mono`.
    #[must_use]
    pub fn no_wrap(self) -> Self {
        Dialog {
            words: Words::Lines,
            ..self
        }
    }

    /// What it is about, a line each `space.s16` under the body: the files it deletes.
    #[must_use]
    pub fn lists(self, lines: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Dialog {
            lists: lines.into_iter().map(Into::into).collect(),
            ..self
        }
    }

    /// What it asks for, `space.s16` under what is above it: a labelled field.
    #[must_use]
    pub fn asks(self, field: impl Into<Element<'a, M>>) -> Self {
        Dialog {
            asks: Some(field.into()),
            ..self
        }
    }

    /// It answers itself: a timed bar `space.s16` under what is above it, emptying as its time runs
    /// out, its caption counting the seconds.
    #[must_use]
    pub fn timeout(self, timeout: Timeout) -> Self {
        Dialog {
            timeout: Some(timeout),
            ..self
        }
    }

    /// Its buttons: the bar, which the dialog sets in as one box, in its tone.
    #[must_use]
    pub fn buttons(self, bar: ButtonBar<'a, M>) -> Self {
        Dialog { bar: Some(bar), ..self }
    }

    /// Answered, with something to do that takes a while: a spinner `seconds` into its turn and
    /// what it is `doing` stand where its buttons were, which keep their room, so the dialog keeps
    /// its size. It takes no press, and the app gives it no key: Enter, Esc and Tab do nothing.
    #[must_use]
    pub fn busy(self, doing: impl Into<String>, seconds: f32) -> Self {
        Dialog {
            busy: Some((doing.into(), seconds)),
            ..self
        }
    }

    /// How far it has come in or gone out.
    #[must_use]
    pub fn shown(self, shown: Shown) -> Self {
        Dialog { shown, ..self }
    }

    /// Over the window's own content, as `snapshot` caught it as the dialog opened: its glass
    /// blurs the window as it shows under the scrim. With no snapshot, `None`, the glass is opaque.
    /// Without this its glass is left for the compositor to blur.
    #[must_use]
    pub fn over_window(self, snapshot: Option<&'a Snapshot>) -> Self {
        Dialog {
            under: Under::Window(snapshot),
            ..self
        }
    }

    /// The id the app scrolls its middle by, with the arrows, the page keys, Home and End.
    #[must_use]
    pub fn middle_id(self, id: impl Into<widget::Id>) -> Self {
        Dialog {
            middle: Some(id.into()),
            ..self
        }
    }

    pub fn view(self, look: &Look) -> Element<'a, M> {
        let shown = self.shown;
        // The scrim's colour whole: the picture fades by its own opacity, and one blur serves it.
        let dim = scrim_colour(look);
        let look = shown.look(look);
        let c = look.colors;
        let said = Said::new(&self.caller, &self.title, self.kind);
        let paired = said.besides.is_some();
        let head = head(&look, &self.caller, said, self.icon);
        let answered = self.bar.is_some() || self.busy.is_some();
        let words = match self.words {
            Words::Wrapped => body(&self.body, Type::Body, c.on_surface_variant),
            Words::Markup => crate::text::markup(&look, &self.body, Type::Body, c.on_surface_variant),
            Words::Lines => body(&self.body, Type::Mono, c.on_surface_variant),
        };
        let mut middle = stack(&look, Gap::NONE).push(words);
        if !self.lists.is_empty() {
            let listed = stack(&look, Gap::NONE).width(crate::layout::Extent::Fill).extend(
                self.lists
                    .into_iter()
                    .map(|each| crate::text::text(each, Type::Body, c.on_surface)),
            );
            middle = middle.push(gap(Space::S16)).push(listed);
        }
        if let Some(asks) = self.asks {
            middle = middle.push(gap(Space::S16)).push(asks);
        }
        if let Some(timeout) = self.timeout {
            let caption = format!("Closes in {} s", timeout.seconds());
            let bar = captioned(
                &look,
                timed_bar(&look, timeout.fraction()),
                Some((Icon::Timer, caption)),
            );
            middle = middle.push(gap(Space::S16)).push(bar);
        }
        let foot = if answered { Gap::from(Space::S24) } else { Gap::NONE };
        let middle = middle.padding(Inset::x(Space::S32).bottom(foot));
        let mut scroll = widget::scrollable(middle)
            .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::hidden()))
            .width(Length::Fill)
            .height(Length::Shrink);
        if let Some(id) = self.middle {
            scroll = scroll.id(id);
        }
        let bar = self.bar.map(|bar| bar.tone(self.tone).inset().view(&look));
        let busy = self.busy.is_some();
        let foot = match self.busy {
            Some((doing, seconds)) => Some(Element::new(InPlace {
                bar,
                shown: at_work(&look, doing, seconds, self.tone),
                scale: look.scale,
            })),
            None => bar,
        };
        let lit = (self.tone == Tone::Normal && self.kind != Kind::Info).then_some(self.kind);
        let body = Element::new(Body {
            head,
            gap: gap(Space::S16),
            middle: scroll.into(),
            spare: probe::probe(Tag::Spacer { fill: true }, widget::Space::new()),
            foot,
            busy,
            lift: if paired { lift() } else { 0.0 },
            tube: lit.map(|kind| Tube::new(&look, kind, shown.tube(&look))),
            edge: (self.tone == Tone::Danger).then(|| color::alpha(c.error, Opacity::DangerEdge.value())),
            scale: look.scale,
        });
        let mut surface = glass(&look, Radius::Content, body);
        if let Under::Window(under) = self.under {
            surface = match under {
                Some(snapshot) => surface.over_window(Some(&snapshot.clone().dimmed(dim))),
                None => surface.opaque(),
            }
            .fading(shown.opacity(&look))
            .rising(f32::from(Space::S16.px()));
        }
        probe::component(
            "Dialog",
            [self.tone.name(), "", ""],
            Fixed {
                width: true,
                height: false,
                holds: false,
            },
            surface,
        )
    }
}

/// `scrim` at `opacity.scrim`, as the look has it.
fn scrim_colour(look: &Look) -> Color {
    color::alpha(look.colors.scrim, Opacity::Scrim.value())
}

/// How far the head's pair of lines reaches past the tile above it when centred on it: the
/// dialog's padding gives it back above them, so the tile's top stays on the content's edge.
fn lift() -> f32 {
    let lines = Type::Heading.line() + Type::Body.line();
    ((f32::from(lines) - f32::from(SizeToken::ControlMd.px())) / 2.0).floor()
}

/// What a program's title says besides its app's name: the title less the name at its front when
/// " - ", ": ", " – " or " — " follows it ("Steam - Fatal Error" under Steam), nothing when it is
/// the name alone, else the whole title. The name is matched in any case.
pub fn besides_name(title: &str, name: &str) -> String {
    let said = title.trim();
    let app = name.trim();
    if app.is_empty() {
        return said.to_owned();
    }
    if said.to_lowercase() == app.to_lowercase() {
        return String::new();
    }
    let Some(rest) = said
        .get(..app.len())
        .filter(|front| front.to_lowercase() == app.to_lowercase())
        .and_then(|_| said.get(app.len()..))
    else {
        return said.to_owned();
    };
    [" - ", ": ", " – ", " — "]
        .iter()
        .find_map(|parting| rest.strip_prefix(parting))
        .map_or_else(|| said.to_owned(), |besides| besides.trim().to_owned())
}

/// What a dialog's head says: who asks, over what the title says besides, if it does.
struct Said {
    who: String,
    besides: Option<String>,
}

impl Said {
    fn new(caller: &Caller, title: &str, kind: Kind) -> Said {
        let alone = |who: &str| Said {
            who: who.to_owned(),
            besides: None,
        };
        if caller.name.is_empty() {
            return alone(if title.is_empty() { kind.word() } else { title });
        }
        let besides = besides_name(title, &caller.name);
        Said {
            besides: (!besides.is_empty()).then_some(besides),
            ..alone(&caller.name)
        }
    }
}

/// The head: who asks, as its md tile, beside its name in `heading` over what the title says
/// besides in `body`. One line is centred on the tile; two are centred on it as a pair, the tile
/// held at the top of a slot [`lift`] taller, and wrap downward.
fn head<'a, M: 'a>(look: &Look, caller: &Caller, said: Said, icon: Option<Icon>) -> Element<'a, M> {
    let c = look.colors;
    let who = match (&caller.picture, icon.or(caller.glyph)) {
        (Some(Picture::Raster(picture)), _) => initial_tile(&caller.name, TileSize::Md).picture(Some(picture.clone())),
        (Some(Picture::Drawing(drawing)), _) => initial_tile(&caller.name, TileSize::Md).drawing(Some(drawing.clone())),
        (None, Some(glyph)) => icon_tile(glyph, TileSize::Md),
        (None, None) if caller.name.is_empty() => icon_tile(Icon::AppWindow, TileSize::Md),
        (None, None) => initial_tile(&caller.name, TileSize::Md),
    }
    .on_dialog()
    .view(look);
    let Some(second) = said.besides else {
        let name = filling(said.who, Type::Heading, c.on_surface);
        return row(look, Space::S12).center().push(who).push(name).into();
    };
    let slot = widget::container(who)
        .padding(iced::Padding::ZERO.top(lift()))
        .height(Length::Shrink);
    let lines = stack(look, Gap::NONE)
        .width(crate::layout::Extent::Fill)
        .push(crate::text::text(said.who, Type::Heading, c.on_surface))
        .push(Wrapping(crate::text::text(second, Type::Body, c.on_surface_variant)));
    row(look, Space::S12).push(slot).push(lines).into()
}

/// `content` in `style`, wrapping across all the room it is given.
fn filling<'a, M: 'a>(content: String, style: Type, colour: Color) -> Element<'a, M> {
    let shaped = widget::text(content)
        .font(font(style))
        .size(Pixels(f32::from(style.size())))
        .line_height(line_height(style))
        .color(colour)
        .width(Length::Fill);
    probe::probe(Tag::Text, shaped)
}

/// The body: the caller's words in `style`, their line breaks kept, across the dialog.
fn body<'a, M: 'a>(words: &str, style: Type, colour: Color) -> Element<'a, M> {
    filling(words.to_owned(), style, colour)
}

/// What a busy dialog is `doing`, after a spinner `seconds` into its turn: the error's on a Danger
/// dialog, else the accent's.
fn at_work<'a, M: 'a>(look: &Look, doing: String, seconds: f32, tone: Tone) -> Element<'a, M> {
    let c = look.colors;
    let lit = match tone {
        Tone::Normal => focus::Tone::Accent,
        Tone::Danger => focus::Tone::Error,
    };
    row(look, Space::S12)
        .center()
        .push(spinner(look, IconSize::S20, seconds, lit))
        .push(crate::text::text(doing, Type::Body, c.on_surface_variant))
        .into()
}

/// `shown` at the start of the room a bar takes and centred down it, the bar itself unseen and
/// out of reach; with no bar, the room of one on a line.
struct InPlace<'a, M> {
    bar: Option<Element<'a, M>>,
    shown: Element<'a, M>,
    scale: Scale,
}

impl<M> Widget<M, Theme, Renderer> for InPlace<'_, M> {
    fn children(&self) -> Vec<Tree> {
        std::iter::once(&self.shown).chain(&self.bar).map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children: Vec<_> = std::iter::once(&self.shown).chain(&self.bar).collect();
        tree.diff_children(&children);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let width = limits.max().width;
        let height = match (&mut self.bar, tree.children.get_mut(1)) {
            (Some(bar), Some(state)) => bar.as_widget_mut().layout(state, renderer, limits).size().height,
            _ => f32::from(SizeToken::ControlMd.px()),
        };
        let room = layout::Limits::new(Size::ZERO, Size::new(width, height));
        let shown = self
            .shown
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &room);
        let y = self.scale.centre(height - shown.size().height);
        layout::Node::with_children(Size::new(width, height), vec![shown.move_to(Point::new(0.0, y))])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.container(None, layout.bounds());
        let Some(shown) = layout.children().next() else {
            return;
        };
        let content = &mut self.shown;
        operation.traverse(&mut |operation| {
            content
                .as_widget_mut()
                .operate(&mut tree.children[0], shown, renderer, operation);
        });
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
        if let Some(shown) = layout.children().next() {
            self.shown
                .as_widget()
                .draw(&tree.children[0], renderer, theme, style, shown, cursor, viewport);
        }
    }
}

/// A lit kind's tube along the dialog's start edge, between its corners' curves, and the light it
/// casts inward: by night in the kind's core, casting its burn at `opacity.tint` over the head as
/// far as the tile and the gap beyond it, with no glow of its own; by day the kind's unlit glass,
/// casting nothing.
#[derive(Debug, Clone, Copy)]
struct Tube {
    core: Color,
    /// What it casts. The wash fades to this at no opacity, not to clear black, which would dim it
    /// on the way: iced mixes a gradient's colours unmultiplied.
    cast: Color,
    /// How brightly it burns: 0 by day, else how far it has struck on.
    burn: f32,
    scale: Scale,
}

impl Tube {
    fn new(look: &Look, kind: Kind, struck: f32) -> Tube {
        let (tone, burning) = match kind {
            Kind::Warning => (focus::Tone::Warning, focus::Tone::BurnWarning),
            Kind::Error | Kind::Info => (focus::Tone::Error, focus::Tone::BurnError),
        };
        let burn = look.signs() * struck;
        Tube {
            core: color::mix(tone.glass(look), tone.core(look), burn),
            cast: burning.tube(look),
            burn,
            scale: look.scale,
        }
    }

    /// The tube and its wash in `bounds`, the dialog's box, inside its edge.
    fn draw(&self, renderer: &mut Renderer, bounds: Rectangle, viewport: &Rectangle) {
        if bounds.intersection(viewport).is_none() {
            return;
        }
        let corner = radius(Radius::Content);
        let width = self.scale.stroke(tokens::FOCUS_TUBE);
        let line = Rectangle {
            x: bounds.x + self.scale.hairline(),
            y: bounds.y + corner,
            width,
            height: (bounds.height - 2.0 * corner).max(0.0),
        };
        // HAZARD: in no layer of its own, which would be drawn over the head's tile and words.
        if self.burn > 0.0 {
            let reach = f32::from(Space::S32.px() + SizeToken::ControlMd.px() + Space::S16.px());
            let wash = gradient::Linear::new(Radians(FRAC_PI_2))
                .add_stop(0.0, color::alpha(self.cast, Opacity::Tint.value() * self.burn))
                .add_stop((reach / bounds.width).min(1.0), color::alpha(self.cast, 0.0));
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border::default().rounded(corner),
                    ..renderer::Quad::default()
                },
                Background::Gradient(Gradient::Linear(wash)),
            );
        }
        renderer.fill_quad(
            renderer::Quad {
                bounds: line,
                border: Border::default().rounded(width / 2.0),
                snap: true,
                ..renderer::Quad::default()
            },
            Background::Color(self.core),
        );
    }
}

/// Words as wide as they read on one line, or all their room once they wrap, as the browser lays
/// the mockups' out, where iced makes them as wide as their widest line.
struct Wrapping<'a, M>(Element<'a, M>);

impl<M> Widget<M, Theme, Renderer> for Wrapping<'_, M> {
    fn tag(&self) -> tree::Tag {
        self.0.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.0.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.0.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.0.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.0.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let words = self.0.as_widget_mut();
        let node = words.layout(tree, renderer, limits);
        if node.size().height <= f32::from(Type::Body.line()) {
            return node;
        }
        let most = limits.max();
        let full = layout::Limits::new(Size::new(most.width, 0.0), most);
        words.layout(tree, renderer, &full)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.0.as_widget_mut().operate(tree, layout, renderer, operation);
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
        self.0
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }
}

impl<'a, M: 'a> From<Wrapping<'a, M>> for Element<'a, M> {
    fn from(words: Wrapping<'a, M>) -> Self {
        Element::new(words)
    }
}

/// Where the middle is among a [`Body`]'s children: after the head and the gap under it.
const MIDDLE: usize = 2;

/// A dialog's box inside its glass: its padding, its head, the middle under it and its buttons at
/// its foot, at least `aspect.dialog` of its width tall, the room that gains above the buttons, and
/// at most `aspect.dialog_tallest` of it or its room less `space.s48` above and below, the middle
/// alone shorter than it needs and scrolling.
struct Body<'a, M> {
    head: Element<'a, M>,
    gap: Element<'a, M>,
    middle: Element<'a, M>,
    spare: Element<'a, M>,
    /// Its buttons, or what stands in their place while it is busy.
    foot: Option<Element<'a, M>>,
    busy: bool,
    /// How far its head's lines reach above the tile, which its padding gives back.
    lift: f32,
    tube: Option<Tube>,
    /// A Danger dialog's edge: `error` at `opacity.danger_edge`, a device pixel inside its edge,
    /// over the glass's ring.
    edge: Option<Color>,
    scale: Scale,
}

impl<'a, M> Body<'a, M> {
    fn children(&self) -> Vec<&Element<'a, M>> {
        let mut children = vec![&self.head, &self.gap, &self.middle, &self.spare];
        if let Some(foot) = &self.foot {
            children.push(foot);
        }
        children
    }

    fn children_mut(&mut self) -> Vec<&mut Element<'a, M>> {
        let mut children = vec![&mut self.head, &mut self.gap, &mut self.middle, &mut self.spare];
        if let Some(foot) = &mut self.foot {
            children.push(foot);
        }
        children
    }

    /// The padding under its foot: `space.s32` less the bar's button padding under a set-in bar,
    /// else `space.s32`.
    fn bottom(&self) -> f32 {
        let pad = f32::from(Space::S32.px());
        match self.foot {
            Some(_) => pad - f32::from(Space::S16.px()),
            None => pad,
        }
    }
}

/// The tallest a dialog `width` wide may be in a room `room` tall: `aspect.dialog_tallest` of its
/// width, on a device pixel, or the room less `space.s48` above and below.
fn tallest(width: f32, room: f32, scale: Scale) -> f32 {
    let [across, down] = Aspect::DialogTallest.ratio();
    let most = (width * f32::from(down) / f32::from(across) * scale.factor()).floor() / scale.factor();
    most.min(room - 2.0 * f32::from(Space::S48.px()))
}

/// The least a dialog `width` wide is: `aspect.dialog` of its width, on the grid.
fn least(width: f32) -> f32 {
    let [across, down] = Aspect::Dialog.ratio();
    let grid = f32::from(tokens::GRID);
    (width * f32::from(down) / f32::from(across) / grid).round() * grid
}

impl<M> Widget<M, Theme, Renderer> for Body<'_, M> {
    fn children(&self) -> Vec<Tree> {
        Body::children(self).into_iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children: Vec<&Element<'_, M>> = Body::children(self);
        tree.diff_children_custom(
            &children,
            |tree, child| child.as_widget().diff(tree),
            |child| Tree::new(*child),
        );
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(f32::from(SizeToken::Dialog.px())), Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let width = f32::from(SizeToken::Dialog.px());
        let pad = f32::from(Space::S32.px());
        let inner = width - 2.0 * pad;
        let top = pad - self.lift;
        let bottom = self.bottom();
        let most = tallest(width, limits.max().height, self.scale);
        let across = |w: f32| layout::Limits::new(Size::new(w, 0.0), Size::new(w, f32::INFINITY));
        let scale = self.scale;
        let mut children = self.children_mut();
        let states = &mut tree.children;
        let head = children[0]
            .as_widget_mut()
            .layout(&mut states[0], renderer, &across(inner));
        let gap = children[1].as_widget_mut().layout(
            &mut states[1],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::INFINITE),
        );
        let foot = children
            .get_mut(4)
            .map(|foot| foot.as_widget_mut().layout(&mut states[4], renderer, &across(inner)));
        let foot_height = foot.as_ref().map_or(0.0, |node| node.size().height);
        let fixed = top + head.size().height + gap.size().height + foot_height + bottom;
        let room = (most - fixed).max(0.0);
        let middle = children[2].as_widget_mut().layout(
            &mut states[2],
            renderer,
            &layout::Limits::new(Size::new(width, 0.0), Size::new(width, room)),
        );
        let spare_height = (least(width) - fixed - middle.size().height).max(0.0);
        let spare = children[3].as_widget_mut().layout(
            &mut states[3],
            renderer,
            &layout::Limits::new(Size::new(inner, spare_height), Size::new(inner, spare_height)),
        );
        let mut y = 0.0;
        let mut place = |node: layout::Node, x: f32| {
            let placed = node.move_to(Point::new(x, scale.snap(y)));
            y += placed.size().height;
            placed
        };
        let mut nodes = vec![
            place(head, 0.0),
            place(gap, 0.0),
            place(middle, -pad),
            place(spare, 0.0),
        ];
        if let Some(foot) = foot {
            nodes.push(place(foot, 0.0));
        }
        let column = layout::Node::with_children(Size::new(inner, y), nodes).move_to(Point::new(pad, top));
        layout::Node::with_children(Size::new(width, top + y + bottom), vec![column])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let Some(column) = layout.children().next() else {
            return;
        };
        let mut role = Role::Layout {
            axis: Axis::Y,
            gap: 0.0,
            align: Align::Start,
        };
        operation.custom(None, column.bounds(), &mut role);
        let laid: Vec<Layout<'_>> = column.children().collect();
        let edge = column.bounds();
        operation.traverse(&mut |operation| {
            for (index, ((child, state), layout)) in self
                .children_mut()
                .into_iter()
                .zip(&mut tree.children)
                .zip(&laid)
                .enumerate()
            {
                if index != MIDDLE {
                    child.as_widget_mut().operate(state, *layout, renderer, operation);
                    continue;
                }
                // The middle's room sits on the content edge; what scrolls in it reaches out to
                // the dialog's sides, so its fades and a lit field's glow are never cut.
                let bounds = layout.bounds();
                operation.container(
                    None,
                    Rectangle {
                        x: edge.x,
                        width: edge.width,
                        ..bounds
                    },
                );
                operation.traverse(&mut |operation| {
                    child.as_widget_mut().operate(state, *layout, renderer, operation);
                });
            }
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
        let Some(column) = layout.children().next() else {
            return;
        };
        // Busy, what it asks for takes no press; a wheel still scrolls the middle.
        let deaf = self.busy
            && matches!(
                event,
                Event::Keyboard(_)
                    | Event::InputMethod(_)
                    | Event::Touch(_)
                    | Event::Mouse(mouse::Event::ButtonPressed(_))
            );
        if deaf {
            return;
        }
        for ((child, state), layout) in self
            .children_mut()
            .into_iter()
            .zip(&mut tree.children)
            .zip(column.children())
        {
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
        let Some(column) = layout.children().next() else {
            return mouse::Interaction::default();
        };
        Body::children(self)
            .into_iter()
            .zip(&tree.children)
            .zip(column.children())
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
        if let Some(tube) = &self.tube {
            tube.draw(renderer, layout.bounds(), viewport);
        }
        let Some(column) = layout.children().next() else {
            return;
        };
        for ((child, state), layout) in Body::children(self)
            .into_iter()
            .zip(&tree.children)
            .zip(column.children())
        {
            child
                .as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
        }
        if let Some(edge) = self.edge {
            renderer.with_layer(*viewport, |renderer| {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: layout.bounds(),
                        border: Border {
                            color: edge,
                            width: self.scale.hairline(),
                            radius: radius(Radius::Content).into(),
                        },
                        snap: true,
                        ..renderer::Quad::default()
                    },
                    Background::Color(Color::TRANSPARENT),
                );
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
        let column = layout.children().next()?;
        let children: Vec<overlay::Element<'b, M, Theme, Renderer>> = self
            .children_mut()
            .into_iter()
            .zip(&mut tree.children)
            .zip(column.children())
            .filter_map(|((child, state), layout)| {
                child
                    .as_widget_mut()
                    .overlay(state, layout, renderer, viewport, translation)
            })
            .collect();
        (!children.is_empty()).then(|| overlay::Group::with_children(children).overlay())
    }
}

/// The room a dialog is shown in, dimmed, with `dialog` centred in it on whole device pixels.
#[must_use]
pub fn scrim<'a, M: 'a>(look: &Look, dialog: impl Into<Element<'a, M>>) -> Scrim<'a, M> {
    Scrim {
        look: *look,
        dialog: dialog.into(),
        corner: None,
        shown: Shown::Open,
        hugs: false,
    }
}

/// See [`scrim`].
pub struct Scrim<'a, M> {
    look: Look,
    dialog: Element<'a, M>,
    corner: Option<Radius>,
    shown: Shown,
    hugs: bool,
}

impl<M> std::fmt::Debug for Scrim<'_, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scrim")
            .field("corner", &self.corner)
            .field("shown", &self.shown)
            .finish_non_exhaustive()
    }
}

impl<'a, M: 'a> Scrim<'a, M> {
    /// Over an app's window, to its rounded corners: a question an app asks of its own.
    #[must_use]
    pub fn corner(self, corner: Radius) -> Self {
        Scrim {
            corner: Some(corner),
            ..self
        }
    }

    /// As tall as its dialog with `space.s32` above and below, rather than all the room it is
    /// given: a picture of a dialog on a page, as the specimen draws one.
    #[must_use]
    pub fn hugging(self) -> Self {
        Scrim { hugs: true, ..self }
    }

    /// How far it has come in or gone out, with its dialog: the scrim fades as the dialog does,
    /// and the dialog rises into place as it arrives. Leaving, it takes no press, so the window
    /// behind answers at once.
    #[must_use]
    pub fn shown(self, shown: Shown) -> Self {
        Scrim { shown, ..self }
    }
}

impl<'a, M: 'a> From<Scrim<'a, M>> for Element<'a, M> {
    fn from(scrim: Scrim<'a, M>) -> Self {
        let look = scrim.look;
        let dim = color::alpha(scrim_colour(&look), scrim.shown.opacity(&look));
        let corner = scrim.corner.map_or(0.0, radius);
        let fill = widget::container(widget::Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| widget::container::Style {
                background: Some(Background::Color(dim)),
                border: Border::default().rounded(corner),
                ..widget::container::Style::default()
            });
        let fill = probe::component(
            "Scrim",
            ["", "", ""],
            Fixed {
                width: false,
                height: false,
                holds: false,
            },
            fill,
        );
        Element::new(Room {
            fill,
            dialog: scrim.dialog,
            rise: scrim.shown.rise(&look),
            takes: !matches!(scrim.shown, Shown::Closing(_)),
            hugs: scrim.hugs,
            scale: look.scale,
        })
    }
}

/// The scrim's fill over all of its room, and the dialog centred over it.
struct Room<'a, M> {
    fill: Element<'a, M>,
    dialog: Element<'a, M>,
    /// How far under its place the dialog still is.
    rise: f32,
    /// Whether it takes every press, hover and scroll over it.
    takes: bool,
    /// As tall as its dialog with `space.s32` round it.
    hugs: bool,
    scale: Scale,
}

impl<M> Widget<M, Theme, Renderer> for Room<'_, M> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.fill), Tree::new(&self.dialog)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.fill, &self.dialog]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, if self.hugs { Length::Shrink } else { Length::Fill })
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let most = limits.width(Length::Fill).max();
        let offered = if self.hugs {
            Size::new(most.width, f32::INFINITY)
        } else {
            most
        };
        let dialog = self.dialog.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(Size::ZERO, offered),
        );
        let size = dialog.size();
        let room = if self.hugs {
            Size::new(most.width, size.height + 2.0 * f32::from(Space::S32.px()))
        } else {
            most
        };
        let exact = layout::Limits::new(room, room);
        let fill = self
            .fill
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &exact);
        let at = Point::new(
            self.scale.centre(room.width - size.width),
            self.scale.centre(room.height - size.height) + self.rise,
        );
        layout::Node::with_children(room, vec![fill, dialog.move_to(at)])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let laid: Vec<Layout<'_>> = layout.children().collect();
        // The room is a box of its own, so what it holds is held to it and not to the sibling
        // before it.
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.fill
                .as_widget_mut()
                .operate(&mut tree.children[0], laid[0], renderer, operation);
            self.dialog
                .as_widget_mut()
                .operate(&mut tree.children[1], laid[1], renderer, operation);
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
        let Some(laid) = layout.children().nth(1) else {
            return;
        };
        if self.takes {
            self.dialog.as_widget_mut().update(
                &mut tree.children[1],
                event,
                laid,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if !self.takes || !cursor.is_over(layout.bounds()) || !matches!(event, Event::Mouse(_) | Event::Touch(_)) {
            return;
        }
        shell.capture_event();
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
        let Some(laid) = layout.children().nth(1) else {
            return mouse::Interaction::default();
        };
        let over = self
            .dialog
            .as_widget()
            .mouse_interaction(&tree.children[1], laid, cursor, viewport, renderer);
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
        let laid: Vec<Layout<'_>> = layout.children().collect();
        self.fill
            .as_widget()
            .draw(&tree.children[0], renderer, theme, style, laid[0], cursor, viewport);
        renderer.with_layer(*viewport, |renderer| {
            self.dialog
                .as_widget()
                .draw(&tree.children[1], renderer, theme, style, laid[1], cursor, viewport);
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
        let laid = layout.children().nth(1)?;
        self.dialog
            .as_widget_mut()
            .overlay(&mut tree.children[1], laid, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
