//! `kubaos swap`: how much swap there is, which files hold it and how far it can still grow.
//!
//! # Not here
//!
//! - Growing it and giving it back: `kubaos-swap` and `kubaos_core::swap`.

use std::process::Command;
use std::process::ExitCode;

use kubaos_core::swap;
use kubaos_core::swap::Machine;
use kubaos_core::update::event::chain;

use crate::out::err;
use crate::out::out;
use crate::suite::human_bytes;

/// Says what the swap is now.
pub fn main() -> ExitCode {
    let machine = Machine::system();
    let (memory, areas) = match machine.memory().and_then(|memory| Ok((memory, machine.areas()?))) {
        Ok(read) => read,
        Err(e) => {
            err!("kubaos: couldn't read the swap: {}", chain(&e));
            return ExitCode::FAILURE;
        }
    };
    out!(
        "Swap: {} used of {}.",
        human_bytes(memory.swap_used()),
        human_bytes(memory.swap_total)
    );
    for area in &areas {
        out!(
            "  {}  {}, {} used",
            area.path.display(),
            human_bytes(area.size),
            human_bytes(area.used)
        );
    }
    if !running() {
        out!("It doesn't grow: kubaos-swap.service isn't running.");
        return ExitCode::SUCCESS;
    }
    match machine.disk() {
        Ok(disk) => {
            let reserve = swap::reserve(disk.size);
            out!(
                "It grows as it fills, by up to {} more, keeping {} of the disk free.",
                human_bytes(disk.free.saturating_sub(reserve)),
                human_bytes(reserve)
            );
        }
        Err(e) => out!(
            "It grows as it fills; the disk's free space can't be read: {}",
            chain(&e)
        ),
    }
    ExitCode::SUCCESS
}

fn running() -> bool {
    Command::new("systemctl")
        .args(["is-active", "--quiet", "kubaos-swap.service"])
        .status()
        .is_ok_and(|status| status.success())
}
