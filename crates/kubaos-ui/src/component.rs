//! The closed component set. A new variant is a change to the design language first, then here.
//!
//! Every component takes the [`Look`](crate::Look) it is drawn with and a focus flag from the app,
//! which owns where the keyboard is; none takes a length, colour or duration of its own.
//!
//! # Owns
//!
//! - Buttons with a label or an icon alone ([`button`]), the row of them that ends a surface
//!   ([`button_bar`]) and the hint naming an icon button ([`hint`]), the text field ([`field`]),
//!   the switch ([`switch`]), the slider ([`slider`]), checkboxes and radio buttons ([`check`]),
//!   list rows and their well ([`list`]), chips ([`chip`]), cards ([`card`]), dialogs ([`dialog`]),
//!   toasts ([`toast`]), progress ([`progress`]), empty states ([`empty`]), errors with a hint and
//!   a log ([`error`]), keycaps and key hints ([`keycap`]), pictures in a box of a fixed aspect
//!   ([`media`]) and pictures to pick ([`picture`]), tabs ([`tabs`]), quick toggle tiles
//!   ([`tile`]), meters and sparklines ([`meter`]), sheets ([`sheet`]), calendars ([`calendar`]),
//!   icon tiles ([`icon_tile`]), badges ([`badge`]), skeletons ([`skeleton`]), popovers and menus
//!   ([`menu`]), a value asked for in a popover ([`prompt`]), counts that roll ([`rolling`]),
//!   numbers that tick ([`figure`]), a timer's time left ([`ring`]), words that scroll in a fixed
//!   room ([`marquee`]), the bar's items ([`pill`]), selects ([`select`]), tables ([`table`]),
//!   collapsibles ([`collapsible`]), banners ([`banner`]), steps ([`step`]), a page's own steps
//!   ([`stepper`]), things to try ([`task`]) and description lists ([`description`]), and the
//!   shortcuts popover and its button ([`shortcuts`]).
//!
//! # Not here
//!
//! - The focus tube: [`crate::focus`]. Layout: [`crate::layout`].

pub mod anchored;
pub mod badge;
pub mod banner;
pub mod button;
pub mod button_bar;
pub mod calendar;
pub mod card;
pub mod check;
pub mod chip;
pub mod collapsible;
pub mod description;
pub mod dialog;
pub mod empty;
pub mod error;
pub mod field;
pub mod figure;
pub mod hint;
pub mod icon_tile;
pub mod keycap;
mod layer;
pub mod list;
pub mod marquee;
pub mod media;
pub mod menu;
pub mod meter;
pub mod order_list;
pub mod picture;
pub mod pill;
pub mod progress;
pub mod prompt;
pub mod ring;
pub mod rolling;
pub mod select;
pub mod sheet;
pub mod shortcuts;
pub mod skeleton;
pub mod slider;
mod status;
pub mod step;
pub mod stepper;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod task;
pub mod tile;
pub mod toast;
pub mod tooltip;

pub(crate) use self::layer::Pin;
pub(crate) use self::layer::Shade;
pub(crate) use self::layer::hover_layered;
pub(crate) use self::layer::layered;
