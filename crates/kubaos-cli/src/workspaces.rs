//! `kubaos workspaces`: the workspace groups' names.
//!
//!   kubaos workspaces name <group> [<name>]   name group <group> (1, 2 and on: the desk
//!                                            position it is); no name, or a blank one, takes
//!                                            the name away
//!
//! The names are the user's: `name` in each group's table of
//! `~/.config/kubaos/desktop/workspaces/groups.toml`, kept across restarts. The bar renames a group
//! with it; the shell sees the file change and tells Hyprland, which writes the name into its
//! screens file for the bar and the Command menu. Exit codes: 0 ok, 1 the file couldn't be read or
//! written, 2 usage.
//!
//! # Owns
//!
//! - The command line of the names.
//!
//! # Not here
//!
//! - Reading and editing the file: `kubaos_core::workspace_groups`.

use std::process::ExitCode;

use clap::Subcommand;
use kubaos_core::workspace_groups;

use crate::job::report;
use crate::usage_error;

#[derive(Subcommand)]
pub enum WorkspacesCmd {
    /// Name a workspace group, 1, 2 and on; no name takes it away.
    Name {
        group: u32,
        #[arg(default_value = "")]
        name: String,
    },
}

pub fn main(cmd: WorkspacesCmd) -> ExitCode {
    let WorkspacesCmd::Name { group, name } = cmd;
    let Some(path) = workspace_groups::path() else {
        return usage_error("HOME isn't set");
    };
    match workspace_groups::name(&path, group, &name) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => report(e),
    }
}
