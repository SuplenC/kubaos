//! kubaos-core: the engine and its types. The contract between the
//! engine, the CLI and Kōbō is docs/INSTALL-INTERNALS.md.

pub mod apps;
pub mod apt;
pub mod autostart;
pub mod bitwarden;
pub mod config;
pub mod demo;
pub mod engine;
pub mod event;
pub mod held;
pub mod keyboard;
pub mod mise;
pub mod packages;
pub mod pins;
pub mod preview;
pub mod probe;
#[cfg(any(test, feature = "sandbox"))]
pub mod sandbox;
pub mod setup;
mod started;
pub mod state;
pub mod step;
pub mod suites;
pub mod swap;
pub mod switch;
pub mod unfree;
pub mod update;
pub mod wallpaper_depth;
pub mod workspace_groups;

pub use kubaos_phone as phone;

pub use self::config::InstallConfig;
pub use self::config::Secrets;
pub use self::event::Event;
pub use self::event::Level;
pub use self::event::StepInfo;
pub use self::probe::Manifest;
pub use self::probe::Probe;
pub use self::step::StepId;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid config: {0}")]
    Config(String),
    #[error("{step:?} failed: {message}")]
    Step {
        step: StepId,
        message: String,
        hint: Option<String>,
    },
    #[error("not implemented: {0}")]
    NotImplemented(&'static str),
}
