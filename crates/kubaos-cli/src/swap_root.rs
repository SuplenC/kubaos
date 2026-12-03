//! `kubaos-swap`: the service that grows the swap before it runs out and gives it back after.
//!
//!   kubaos-swap serve
//!   kubaos-swap --help
//!
//! `serve` runs as root under `kubaos-swap.service` until it is stopped. It logs each file it
//! prepares, adds, drops or gives back, and why it couldn't, to the journal. It exits 1 when
//! `/proc/meminfo` or `/proc/swaps` can't be read, and the unit starts it again; 2 is a usage
//! error. A stale file it can't remove at the start is logged and left.
//!
//! # Owns
//!
//! - The service's loop: when it reads what, the spare it keeps, how long it waits after a failure,
//!   and its log.
//!
//! # Not here
//!
//! - Every decision and every read and write: `kubaos_core::swap`.

use std::io;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use kubaos_core::swap;
use kubaos_core::swap::FileError;
use kubaos_core::swap::GIB;
use kubaos_core::swap::Machine;
use kubaos_core::swap::Moment;
use kubaos_core::swap::Move;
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
    /// When the service last swapped a file on or gave one back, or started.
    changed: Instant,
    /// The file made ahead of time and not swapped on yet.
    spare: Option<PathBuf>,
    /// When the free swap was last below `swap::PREPARE_BELOW`, or the spare was made.
    spare_wanted: Instant,
    /// When a file the service couldn't make or swap on may be tried again.
    retry: Option<Instant>,
    /// Whether any active file is the service's, so a quiet swap with none never reads
    /// `/proc/swaps`.
    grown: bool,
    /// Whether the log already says the swap can't grow further, so it says it once a run of tries.
    said_full: bool,
}

impl Service {
    /// Removes the files a past run left and takes the active ones as its own.
    fn start(machine: Machine) -> Result<Self, FileError> {
        for cleared in machine.clear_stale() {
            match cleared {
                Ok(path) => log::info!("removed {}, which a past run left", path.display()),
                Err(e) => log::warn!("a stale swap file stays: {}", chain(&e)),
            }
        }
        let grown = machine.grown()?;
        for area in &grown {
            log::info!(
                "{} is on, {} GiB at priority {}",
                area.path.display(),
                area.size / GIB,
                area.priority
            );
        }
        let now = Instant::now();
        Ok(Self {
            machine,
            changed: now,
            spare: None,
            spare_wanted: now,
            retry: None,
            grown: !grown.is_empty(),
            said_full: false,
        })
    }

    fn serve(mut self) -> Result<(), FileError> {
        let mut wait = swap::SHORTEST_WAIT;
        loop {
            thread::sleep(wait);
            let swap_free = swap::swap_free();
            let now = Instant::now();
            if swap_free < swap::PREPARE_BELOW {
                self.spare_wanted = now;
            }
            let moment = Moment {
                swap_free,
                spare: self.spare.is_some(),
                grown: self.grown,
                since_change: now - self.changed,
                since_spare_wanted: now - self.spare_wanted,
            };
            let may_try = self.retry.is_none_or(|at| now >= at);
            match swap::next_move(moment) {
                // A spare on the disk is swapped on whatever failed before it.
                Move::Grow if may_try || self.spare.is_some() => self.grow(swap_free, now)?,
                Move::Prepare if may_try => self.prepare(now)?,
                Move::DropSpare => self.drop_spare(now),
                Move::TryGiveBack => self.give_back(now)?,
                Move::Grow | Move::Prepare | Move::Rest => {}
            }
            wait = swap::wait(swap_free);
        }
    }

    /// Swaps the spare on, or makes a file and swaps it on when there is no spare.
    fn grow(&mut self, swap_free: u64, now: Instant) -> Result<(), FileError> {
        let grown = self.machine.grown()?;
        let spare = self.spare.take();
        let Some(path) = spare.or_else(|| self.make(grown.iter().map(|area| area.size).sum(), grown.len(), now)) else {
            return Ok(());
        };
        let priority = swap::next_priority(&grown);
        match self.machine.swap_on(&path, priority) {
            Ok(()) => {
                log::info!(
                    "swapped on {} at priority {priority}: {} GiB of swap was free",
                    path.display(),
                    swap_free / GIB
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

    /// Makes the spare, which the next grow swaps on.
    fn prepare(&mut self, now: Instant) -> Result<(), FileError> {
        let grown = self.machine.grown()?;
        if let Some(path) = self.make(grown.iter().map(|area| area.size).sum(), grown.len(), now) {
            log::info!("made {} ahead of time", path.display());
            self.spare = Some(path);
            self.spare_wanted = now;
        }
        Ok(())
    }

    /// Makes a file as large as `swap::next_size` allows after `grown_size` in `grown_count`
    /// files, when the count, the disk and btrfs allow it.
    fn make(&mut self, grown_size: u64, grown_count: usize, now: Instant) -> Option<PathBuf> {
        if grown_count + usize::from(self.spare.is_some()) >= swap::MAX_FILES {
            self.wait_full(now, "kubaos-swap has made as many files as it may");
            return None;
        }
        let disk = match self.machine.disk() {
            Ok(disk) => disk,
            Err(e) => {
                log::error!("the swap can't grow: reading the disk's free space: {}", chain(&e));
                self.retry = Some(now + swap::RETRY);
                return None;
            }
        };
        let Some(size) = swap::next_size(grown_size, disk) else {
            self.wait_full(now, "the disk has no room beyond its reserve");
            return None;
        };
        match self.machine.make(size) {
            Ok(path) => {
                log::info!("made {}, {} GiB", path.display(), size / GIB);
                Some(path)
            }
            Err(e) => {
                log::error!("the swap can't grow: {}", chain(&e));
                self.retry = Some(now + swap::RETRY);
                None
            }
        }
    }

    fn wait_full(&mut self, now: Instant, why: &str) {
        if !self.said_full {
            log::warn!("the swap stays at its size: {why}");
            self.said_full = true;
        }
        self.retry = Some(now + swap::RETRY);
    }

    fn drop_spare(&mut self, now: Instant) {
        let Some(path) = self.spare.take() else {
            return;
        };
        match self.machine.remove(&path) {
            Ok(()) => log::info!("removed {}, which the swap no longer needs", path.display()),
            Err(e) => {
                log::error!("{} stays: {}", path.display(), chain(&e));
                // Kept as the spare it still is, and tried again after another quiet spell.
                self.spare = Some(path);
                self.spare_wanted = now;
            }
        }
    }

    fn give_back(&mut self, now: Instant) -> Result<(), FileError> {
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
