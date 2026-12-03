//! `kubaos-swap`: the service that grows the swap before it runs out and gives it back after.
//!
//!   kubaos-swap serve
//!   kubaos-swap --help
//!
//! `serve` runs as root under `kubaos-swap.service` until it is stopped. It logs each file it
//! adds or gives back, and why it couldn't, to the journal. It exits 1 when `/proc/meminfo` or
//! `/proc/swaps` can't be read, and the unit starts it again; 2 is a usage error.
//!
//! # Owns
//!
//! - The service's loop: when it reads what, how long it waits after a failure, and its log.
//!
//! # Not here
//!
//! - Every decision and every read and write: `kubaos_core::swap`.

use std::io;
use std::io::Write;
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use kubaos_core::swap;
use kubaos_core::swap::GIB;
use kubaos_core::swap::Glance;
use kubaos_core::swap::Machine;
use kubaos_core::swap::ReadError;
use kubaos_core::update::event::chain;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["serve"] => {}
        ["--help" | "-h"] => {
            say_usage(&mut io::stdout());
            return ExitCode::SUCCESS;
        }
        _ => {
            say_usage(&mut io::stderr());
            return ExitCode::from(2);
        }
    }
    if log::set_logger(&Journal).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
    match Service::start(Machine::system()).and_then(Service::serve) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            log::error!("kubaos-swap stopped: {}", chain(&e));
            ExitCode::from(1)
        }
    }
}

fn say_usage(out: &mut dyn io::Write) {
    let _ = writeln!(out, "kubaos-swap serve\nkubaos-swap --help");
}

/// The service's state between two reads.
struct Service {
    machine: Machine,
    /// When the service last added or gave back a file, or started.
    changed: Instant,
    /// When a file the service couldn't add may be tried again.
    retry: Option<Instant>,
    /// Whether any active file is the service's, so a quiet swap with none never reads
    /// `/proc/swaps`.
    grown: bool,
    /// Whether the log already says the disk has no room, so it says it once a run of tries.
    said_full: bool,
}

impl Service {
    /// Removes the files a past boot left and takes the active ones as its own.
    fn start(machine: Machine) -> Result<Self, ReadError> {
        for path in machine.clear_stale()? {
            log::info!("removed {}, which a past boot left", path.display());
        }
        let grown = machine.grown()?;
        for area in &grown {
            log::info!("{} is on, {} GiB", area.path.display(), area.size / GIB);
        }
        Ok(Self {
            machine,
            changed: Instant::now(),
            retry: None,
            grown: !grown.is_empty(),
            said_full: false,
        })
    }

    fn serve(mut self) -> Result<(), ReadError> {
        let mut wait = swap::SHORTEST_WAIT;
        loop {
            thread::sleep(wait);
            let glance = swap::glance();
            let now = Instant::now();
            if swap::wants_more(glance) {
                if self.retry.is_none_or(|at| now >= at) {
                    self.grow(glance, now)?;
                }
            } else if self.grown && now - self.changed >= swap::QUIET {
                self.give_back(glance, now)?;
            }
            wait = swap::wait(glance);
        }
    }

    fn grow(&mut self, glance: Glance, now: Instant) -> Result<(), ReadError> {
        let grown = self.machine.grown()?;
        if grown.len() >= swap::MAX_FILES {
            self.wait_full(now, "kubaos-swap has added as many files as it may");
            return Ok(());
        }
        let size = match self.machine.disk() {
            Ok(disk) => swap::next_size(glance, grown.iter().map(|area| area.size).sum(), disk),
            Err(e) => {
                log::error!("the swap can't grow: {}", chain(&e));
                self.retry = Some(now + swap::RETRY);
                return Ok(());
            }
        };
        let Some(size) = size else {
            self.wait_full(now, "the disk has no room beyond its reserve");
            return Ok(());
        };
        match self.machine.add(size) {
            Ok(path) => {
                log::info!(
                    "added {}, {} GiB: {} GiB of swap free",
                    path.display(),
                    size / GIB,
                    glance.swap_free / GIB
                );
                self.changed = now;
                self.retry = None;
                self.grown = true;
                self.said_full = false;
            }
            Err(e) => {
                log::error!("the swap can't grow: {}", chain(&e));
                self.retry = Some(now + swap::RETRY);
            }
        }
        Ok(())
    }

    fn wait_full(&mut self, now: Instant, why: &str) {
        if !self.said_full {
            log::warn!("the swap stays at its size: {why}");
            self.said_full = true;
        }
        self.retry = Some(now + swap::RETRY);
    }

    fn give_back(&mut self, glance: Glance, now: Instant) -> Result<(), ReadError> {
        // The swap left without a file keeps twice the headroom free only if it has that now.
        if glance.swap_free < 2 * swap::headroom(glance.ram) {
            return Ok(());
        }
        let memory = self.machine.memory()?;
        let grown = self.machine.grown()?;
        self.grown = !grown.is_empty();
        let Some(area) = swap::to_give_back(memory, &grown) else {
            return Ok(());
        };
        match self.machine.give_back(&area.path) {
            Ok(()) => {
                log::info!("gave back {}, {} GiB", area.path.display(), area.size / GIB);
                self.grown = grown.len() > 1;
            }
            Err(e) => log::error!("{} stays: {}", area.path.display(), chain(&e)),
        }
        // A file that wouldn't go off waits as long as a new one would.
        self.changed = now;
        Ok(())
    }
}

/// The service's log: a line on stderr each, with the priority prefix the journal reads
/// (`sd-daemon(3)`), as `kubaos-power`'s service writes it.
struct Journal;

impl log::Log for Journal {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let priority = match record.level() {
            log::Level::Error => 3,
            log::Level::Warn => 4,
            log::Level::Info => 6,
            log::Level::Debug | log::Level::Trace => 7,
        };
        let _ = writeln!(io::stderr(), "<{priority}>{}", record.args());
    }

    fn flush(&self) {}
}
