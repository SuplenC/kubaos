//! Swap that grows: swap files added under `/swap/grown/` before the swap runs out, and given
//! back once they sit empty, so a machine with disk to spare never runs out of swap, while the
//! disk always keeps its reserve.
//!
//! The installer's swap file (`/swap/swapfile`, 8 GiB) is the floor and is never touched. Its fstab
//! line gives it priority [`FLOOR_PRIORITY`], the highest there is, so it fills first. The service
//! (`kubaos-swap serve`, `kubaos-swap.service`) reads the free swap ([`swap_free`], one
//! `sysinfo(2)` call) every 250 ms to 10 s, the sooner the less is free ([`wait`]), and picks its
//! [`Move`] ([`next_move`]) by fixed amounts of free swap that don't scale with the RAM:
//!
//! - below [`PREPARE_BELOW`] it makes a spare file ahead of time, a btrfs `mkswapfile` that isn't
//!   swapped on yet, so the step that can't wait is only a `swapon`;
//! - below [`GROW_BELOW`] it swaps the spare on, or makes one and swaps it on when there is none;
//! - a spare the swap hasn't needed for [`QUIET`] is removed;
//! - after [`QUIET`] with no file added or given back, a file goes back ([`to_give_back`]) when the
//!   swap left without it keeps [`GIVE_BACK_ABOVE`] free, it holds at most [`MAX_GIVE_BACK`] and
//!   the RAM has room for what it holds.
//!
//! Both thresholds sit below the 8 GiB floor, so a machine that boots with nothing swapped does
//! nothing, and the gap between [`GROW_BELOW`] and [`GIVE_BACK_ABOVE`] keeps a file just added from
//! going straight back. The first file is [`FIRST_FILE`], each next as large as all added so far,
//! up to [`MAX_FILE`], and never so large that less than the disk's reserve ([`reserve`]) stays
//! free ([`next_size`]).
//!
//! The kernel fills the area with the highest priority first and uses areas of equal priority in
//! turn, and gives an area swapped on without one a negative priority. Each file is swapped on
//! with one below the lowest of the service's files ([`next_priority`]), so the newest file fills
//! last and empties first.
//!
//! The files outlive the service: one started again takes the active files in `/swap/grown/` as
//! its own, and removes the rest, a spare among them ([`Machine::clear_stale`]).
//!
//! # Owns
//!
//! - When to prepare, add, drop and give back a file, how large, at which priority.
//! - How long the service waits between two reads.
//! - Reading the kernel's swap counters, `/proc/meminfo`, `/proc/swaps` and the disk's free space;
//!   making, swapping on, off and removing the files.
//!
//! # Not here
//!
//! - The service's loop and log: `kubaos-swap` (`crates/kubaos-cli/src/swap_root.rs`).
//! - `kubaos swap`, what a person reads: `crates/kubaos-cli/src/swap.rs`.
//! - The floor's fstab line: `kubaos_core::engine::files::fstab` on a new install, `install_swap`
//!   (`system/lib.sh`) on an installed machine.
//! - The unit, and the link to the helper root runs: `system/files/systemd/kubaos-swap.service` and
//!   `install_swap`.

use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use thiserror::Error;

use crate::started;

/// A gibibyte, in bytes.
pub const GIB: u64 = 1 << 30;

/// Where the service adds its files: in the `@swap` subvolume beside the installer's file, which
/// snapper never snapshots (a btrfs subvolume holding an active swap file can't be snapshotted).
pub const DIR: &str = "/swap/grown";

/// The installer's file's priority, in its fstab line: the highest `swapon` takes, so the floor
/// fills before any file the service adds.
pub const FLOOR_PRIORITY: i32 = 32767;

/// The priority of the service's first file, just below the floor's.
pub const FIRST_PRIORITY: i32 = FLOOR_PRIORITY - 1;

/// The free swap under which the service swaps another file on. At the fastest fill
/// ([`FASTEST_FILL`]) 3 GiB lasts 1.5 s, six reads at the [`SHORTEST_WAIT`], and a `swapon` of the
/// spare takes milliseconds; with no spare, a `mkswapfile` still fits in it.
pub const GROW_BELOW: u64 = 3 * GIB;

/// The free swap under which the service makes a spare file, so the swap reaches [`GROW_BELOW`]
/// with the file already on the disk. The 3 GiB between the two last 1.5 s at the fastest fill;
/// `mkswapfile` allocates a file's extents without writing them, so a 16 GiB file is ready in well
/// under a second.
pub const PREPARE_BELOW: u64 = 6 * GIB;

/// The free swap a file's give-back must leave. The 3 GiB band above [`GROW_BELOW`] means the swap
/// that had to grow can't give the file straight back, and the swap left after a give-back neither
/// grows nor prepares.
pub const GIVE_BACK_ABOVE: u64 = 6 * GIB;

/// The shortest wait between two reads of the free swap, the one [`GROW_BELOW`] is sized for.
pub const SHORTEST_WAIT: Duration = Duration::from_millis(250);

/// The longest wait between two reads of the free swap, however much is free.
pub const LONGEST_WAIT: Duration = Duration::from_secs(10);

/// The fastest the swap fills, in bytes a second: a machine pushing pages out through zswap to an
/// NVMe disk fills about 2 GB of swap a second.
const FASTEST_FILL: u64 = 2 * GIB;

/// How long the swap has had no change, no file added or given back, before a file goes back, and
/// how long a spare waits unneeded before it is removed: long enough that a build's next step,
/// which fills the swap again, finds it still there.
pub const QUIET: Duration = Duration::from_mins(5);

/// How long the service waits after a file it couldn't make or swap on before trying again.
pub const RETRY: Duration = Duration::from_mins(1);

/// The most files the service keeps, its spare included. The kernel takes 32 swap areas at most, a
/// few of which it keeps for itself; sizes that double make 16 files more swap than any disk holds.
pub const MAX_FILES: usize = 16;

/// The size of the first file: twice what the floor holds, so one file carries a build that filled
/// the floor through its next step.
pub const FIRST_FILE: u64 = 16 * GIB;

/// The smallest file worth adding.
const MIN_FILE: u64 = GIB;

/// The largest file the service adds, so one file is never a long wait or a large share of the
/// disk while there is room.
const MAX_FILE: u64 = 64 * GIB;

/// The most a file may hold and still go back: the pages it holds are read back into RAM (or the
/// other swap) when it is swapped off, at about a gigabyte a second from the encrypted disk.
const MAX_GIVE_BACK: u64 = GIB;

/// What the service does after a read of the free swap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Swap a file on: the spare, or a new one when there is none.
    Grow,
    /// Make a spare file, not swapped on.
    Prepare,
    /// Remove the spare, which the swap hasn't needed for [`QUIET`].
    DropSpare,
    /// See whether a file goes back ([`to_give_back`]), which reads `/proc/meminfo` and
    /// `/proc/swaps`.
    TryGiveBack,
    /// Nothing until the next read.
    Rest,
}

/// What [`next_move`] decides on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    /// The swap no page holds.
    pub swap_free: u64,
    /// Whether the service has a spare file.
    pub spare: bool,
    /// Whether any active file is the service's.
    pub grown: bool,
    /// Since the service last swapped a file on or gave one back, or started.
    pub since_change: Duration,
    /// Since the free swap was last below [`PREPARE_BELOW`], or the spare was made.
    pub since_spare_wanted: Duration,
}

/// The service's move at `moment`: grow below [`GROW_BELOW`], prepare a spare below
/// [`PREPARE_BELOW`], drop a spare unneeded for [`QUIET`], and look for a file to give back once
/// the swap has been quiet for [`QUIET`] with [`GIVE_BACK_ABOVE`] free.
#[must_use]
pub fn next_move(moment: Moment) -> Move {
    if moment.swap_free < GROW_BELOW {
        return Move::Grow;
    }
    if moment.swap_free < PREPARE_BELOW {
        return if moment.spare { Move::Rest } else { Move::Prepare };
    }
    if moment.spare && moment.since_spare_wanted >= QUIET {
        return Move::DropSpare;
    }
    let quiet = moment.since_change >= QUIET;
    if moment.grown && quiet && moment.swap_free >= GIVE_BACK_ABOVE {
        return Move::TryGiveBack;
    }
    Move::Rest
}

/// How long the service may wait before it reads the free swap again: the time the fastest fill
/// ([`FASTEST_FILL`]) takes to use half the swap free beyond [`PREPARE_BELOW`], from
/// [`SHORTEST_WAIT`] to [`LONGEST_WAIT`].
///
/// A long wait ends with [`PREPARE_BELOW`] still free even when the swap fills twice as fast as
/// the fastest fill, and with less than 1 GiB free beyond it the service reads every 250 ms. A
/// quiet machine with only its 8 GiB floor free so reads twice a second, one `sysinfo(2)` call
/// each, and one with 46 GiB or more free every 10 seconds.
#[must_use]
pub fn wait(swap_free: u64) -> Duration {
    let beyond = swap_free.saturating_sub(PREPARE_BELOW);
    Duration::from_millis(beyond / 2 / (FASTEST_FILL / 1000)).clamp(SHORTEST_WAIT, LONGEST_WAIT)
}

/// The free space the service always leaves on the disk: a twentieth of it, at least 16 GiB, so
/// btrfs, snapper, apt and the user's files keep room after the swap has taken what it can.
#[must_use]
pub fn reserve(disk_size: u64) -> u64 {
    (disk_size / 20).max(16 * GIB)
}

/// The size of the next file, a whole number of GiB: [`FIRST_FILE`], or all the service has added
/// so far (`grown`) when that is more, up to [`MAX_FILE`] and what the disk has beyond its reserve.
/// None when that is less than [`MIN_FILE`]: the disk has no room to give.
#[must_use]
pub fn next_size(grown: u64, disk: Disk) -> Option<u64> {
    let wanted = grown.clamp(FIRST_FILE, MAX_FILE);
    let room = disk.free.saturating_sub(reserve(disk.size));
    let size = wanted.min(room) / GIB * GIB;
    (size >= MIN_FILE).then_some(size)
}

/// The priority the next file is swapped on with: one below the lowest of the service's active
/// files (`grown`), [`FIRST_PRIORITY`] for the first, and never below 0, the lowest `swapon -p`
/// takes. Files that reach 0 share it, and the kernel fills them in turn.
#[must_use]
pub fn next_priority(grown: &[Area]) -> i32 {
    grown
        .iter()
        .map(|area| area.priority)
        .min()
        .map_or(FIRST_PRIORITY, |lowest| lowest.saturating_sub(1))
        .max(0)
}

/// The file to give back, of the ones the service added (`grown`): the one holding least, when the
/// swap keeps [`GIVE_BACK_ABOVE`] free without it, even with what it holds moved to the other
/// swap, it holds no more than [`MAX_GIVE_BACK`] and the RAM has room for what it holds and
/// [`GROW_BELOW`] besides.
#[must_use]
pub fn to_give_back(memory: Memory, grown: &[Area]) -> Option<&Area> {
    // `grown` is by priority, the first to fill first; of files holding the same, the newest goes.
    let area = grown.iter().rev().min_by_key(|area| area.used)?;
    let free_after = memory.swap_free.saturating_sub(area.size);
    let fits = area.used <= MAX_GIVE_BACK && memory.available >= area.used + GROW_BELOW;
    (free_after >= GIVE_BACK_ABOVE && fits).then_some(area)
}

/// What `/proc/meminfo` says of the RAM and the swap, in bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Memory {
    /// The RAM, `MemTotal`.
    pub ram: u64,
    /// What the kernel can give a program without swapping, `MemAvailable`.
    pub available: u64,
    /// All the swap, `SwapTotal`.
    pub swap_total: u64,
    /// The swap no page holds, `SwapFree`. The pages zswap keeps compressed in RAM hold swap too.
    pub swap_free: u64,
}

impl Memory {
    /// Reads `meminfo`, the text of `/proc/meminfo`. A field it lacks reads as 0.
    #[must_use]
    pub fn parse(meminfo: &str) -> Self {
        let mut memory = Self::default();
        for line in meminfo.lines() {
            let Some((key, rest)) = line.split_once(':') else {
                continue;
            };
            let field = match key {
                "MemTotal" => &mut memory.ram,
                "MemAvailable" => &mut memory.available,
                "SwapTotal" => &mut memory.swap_total,
                "SwapFree" => &mut memory.swap_free,
                _ => continue,
            };
            *field = kib(rest.trim().trim_end_matches("kB").trim());
        }
        memory
    }

    /// The swap pages hold.
    #[must_use]
    pub fn swap_used(self) -> u64 {
        self.swap_total.saturating_sub(self.swap_free)
    }
}

/// The swap no page holds now, this machine's `SwapFree`, in bytes.
///
/// `sysinfo(2)` gives the counter in one system call of about 0.1 µs, with no file to open and no
/// text to write and read back, where reading `/proc/meminfo` takes about 7 µs and 11 system
/// calls. The service makes it up to four times a second for as long as it runs.
#[must_use]
pub fn swap_free() -> u64 {
    let info = rustix::system::sysinfo();
    in_bytes(info.freeswap, info.mem_unit)
}

/// An active swap area, a line of `/proc/swaps`, in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Area {
    /// The file or partition.
    pub path: PathBuf,
    /// Its size.
    pub size: u64,
    /// What pages hold of it.
    pub used: u64,
    /// The kernel's priority: the higher fills first.
    pub priority: i32,
}

impl Area {
    /// Reads `swaps`, the text of `/proc/swaps`, skipping its header and any line it can't read.
    #[must_use]
    pub fn parse_all(swaps: &str) -> Vec<Self> {
        swaps.lines().skip(1).filter_map(Self::parse).collect()
    }

    fn parse(line: &str) -> Option<Self> {
        let mut fields = line.split_whitespace();
        let path = PathBuf::from(unescape(fields.next()?));
        let _kind = fields.next()?;
        let size = kib(fields.next()?);
        let used = kib(fields.next()?);
        let priority = fields.next()?.parse().ok()?;
        Some(Self {
            path,
            size,
            used,
            priority,
        })
    }
}

/// The disk the files go on, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Disk {
    /// The filesystem's size.
    pub size: u64,
    /// What a file may still take of it.
    pub free: u64,
}

/// Where the service reads and writes: the machine's, or a test's.
#[derive(Clone, Debug)]
pub struct Machine {
    proc: PathBuf,
    dir: PathBuf,
}

impl Machine {
    /// The machine this runs on: `/proc` and [`DIR`].
    #[must_use]
    pub fn system() -> Self {
        Self::at(Path::new("/proc"), Path::new(DIR))
    }

    /// `proc` in place of `/proc` and `dir` in place of [`DIR`].
    #[must_use]
    pub fn at(proc: &Path, dir: &Path) -> Self {
        Self {
            proc: proc.to_owned(),
            dir: dir.to_owned(),
        }
    }

    /// The folder the files go in.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The RAM and the swap now.
    ///
    /// # Errors
    ///
    /// When `/proc/meminfo` can't be read.
    pub fn memory(&self) -> Result<Memory, FileError> {
        let path = self.proc.join("meminfo");
        fs::read_to_string(&path)
            .map(|text| Memory::parse(&text))
            .map_err(|e| FileError::at(path, e))
    }

    /// Every active swap area, the installer's file and any partition included.
    ///
    /// # Errors
    ///
    /// When `/proc/swaps` can't be read.
    pub fn areas(&self) -> Result<Vec<Area>, FileError> {
        let path = self.proc.join("swaps");
        fs::read_to_string(&path)
            .map(|text| Area::parse_all(&text))
            .map_err(|e| FileError::at(path, e))
    }

    /// The active areas that are the service's files, by priority, the first to fill first.
    ///
    /// # Errors
    ///
    /// When `/proc/swaps` can't be read.
    pub fn grown(&self) -> Result<Vec<Area>, FileError> {
        let mut grown: Vec<Area> = self
            .areas()?
            .into_iter()
            .filter(|area| self.is_ours(&area.path))
            .collect();
        grown.sort_by_key(|area| std::cmp::Reverse(area.priority));
        Ok(grown)
    }

    /// The size and free space of the disk the files go on, from one `statvfs(2)`.
    ///
    /// # Errors
    ///
    /// When `statvfs` fails on the folder, or on its parent before the folder exists.
    pub fn disk(&self) -> Result<Disk, FileError> {
        let target = if self.dir.is_dir() {
            &self.dir
        } else {
            self.dir.parent().unwrap_or(&self.dir)
        };
        let stat = rustix::fs::statvfs(target).map_err(|e| FileError::at(target.to_owned(), e.into()))?;
        Ok(Disk {
            size: stat.f_blocks.saturating_mul(stat.f_frsize),
            free: stat.f_bavail.saturating_mul(stat.f_frsize),
        })
    }

    /// Makes a swap file of `size` bytes in the folder, not swapped on, and gives its path.
    ///
    /// # Errors
    ///
    /// When the folder can't be made or read, or btrfs can't make the file.
    pub fn make(&self, size: u64) -> Result<PathBuf, GrowError> {
        // Only root reads the folder: a swap file holds whatever a program had in RAM.
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.dir)
            .map_err(|e| GrowError::Folder(FileError::at(self.dir.clone(), e)))?;
        let path = self.next_path().map_err(GrowError::Folder)?;
        let mut make = started::command("btrfs");
        make.args(["filesystem", "mkswapfile", "--size"])
            .arg(format!("{}g", size / GIB))
            .arg(&path);
        run(&mut make).map_err(GrowError::Make)?;
        Ok(path)
    }

    /// Swaps on the file at `path` with `priority` ([`next_priority`]). A file the kernel refuses
    /// is removed.
    ///
    /// # Errors
    ///
    /// When `swapon` fails.
    pub fn swap_on(&self, path: &Path, priority: i32) -> Result<(), GrowError> {
        let mut on = started::command("swapon");
        on.arg("--priority").arg(priority.to_string()).arg(path);
        if let Err(e) = run(&mut on) {
            let _ = fs::remove_file(path);
            return Err(GrowError::SwapOn(e));
        }
        Ok(())
    }

    /// Removes the file at `path`, which isn't swapped on: the spare.
    ///
    /// # Errors
    ///
    /// When `path` isn't one of the service's files, or the removal fails.
    pub fn remove(&self, path: &Path) -> Result<(), ShrinkError> {
        if !self.is_ours(path) {
            return Err(ShrinkError::NotOurs(path.to_owned()));
        }
        fs::remove_file(path).map_err(|e| ShrinkError::Remove(FileError::at(path.to_owned(), e)))
    }

    /// Swaps off the file at `path`, which the kernel does by reading what it holds back, and
    /// removes it.
    ///
    /// # Errors
    ///
    /// When `path` isn't one of the service's files, or `swapoff` or the removal fails. A file
    /// `swapoff` refused stays on, holding what it held.
    pub fn give_back(&self, path: &Path) -> Result<(), ShrinkError> {
        if !self.is_ours(path) {
            return Err(ShrinkError::NotOurs(path.to_owned()));
        }
        let mut off = started::command("swapoff");
        off.arg(path);
        run(&mut off).map_err(ShrinkError::SwapOff)?;
        fs::remove_file(path).map_err(|e| ShrinkError::Remove(FileError::at(path.to_owned(), e)))
    }

    /// Removes the files in the folder that aren't swapped on, which a past run or boot left, a
    /// spare among them. Each item is a file it removed, or what it couldn't read or remove; it
    /// goes on past a file it can't remove. Anything else in the folder stays, and nothing is
    /// removed when `/proc/swaps` or the folder can't be read. The folder missing is no error.
    #[must_use]
    pub fn clear_stale(&self) -> Vec<Result<PathBuf, FileError>> {
        let active: Vec<PathBuf> = match self.areas() {
            Ok(areas) => areas.into_iter().map(|area| area.path).collect(),
            Err(e) => return vec![Err(e)],
        };
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Vec::new(),
            Err(e) => return vec![Err(FileError::at(self.dir.clone(), e))],
        };
        let mut cleared = Vec::new();
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(e) => {
                    cleared.push(Err(FileError::at(self.dir.clone(), e)));
                    continue;
                }
            };
            let path = entry.path();
            if active.contains(&path) || !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            cleared.push(match fs::remove_file(&path) {
                Ok(()) => Ok(path),
                Err(e) => Err(FileError::at(path, e)),
            });
        }
        cleared
    }

    fn is_ours(&self, path: &Path) -> bool {
        path.parent() == Some(self.dir.as_path())
    }

    /// `swap-N`, one past the highest N in the folder, so a new file never takes a name the
    /// kernel still has swapped on.
    fn next_path(&self) -> Result<PathBuf, FileError> {
        let entries = fs::read_dir(&self.dir).map_err(|e| FileError::at(self.dir.clone(), e))?;
        let highest = entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().to_str()?.strip_prefix("swap-")?.parse::<u32>().ok())
            .max();
        Ok(self.dir.join(format!("swap-{}", highest.map_or(1, |n| n + 1))))
    }
}

/// A file or folder that couldn't be read, written or removed: its path, and the cause as the
/// source.
#[derive(Debug, Error)]
#[error("{}", .0.display())]
pub struct FileError(PathBuf, #[source] io::Error);

impl FileError {
    fn at(path: PathBuf, source: io::Error) -> Self {
        Self(path, source)
    }
}

/// A program that failed.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum RunError {
    /// It couldn't be started.
    #[error("running {program}")]
    Start {
        program: String,
        #[source]
        source: io::Error,
    },
    /// It exited with an error, saying `stderr`.
    #[error("{program} failed: {stderr}")]
    Failed { program: String, stderr: String },
}

/// A swap file that couldn't be made or swapped on.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GrowError {
    /// The folder couldn't be made or read.
    #[error("the swap folder")]
    Folder(#[source] FileError),
    /// btrfs couldn't make the file: the disk filled, or the folder isn't on btrfs.
    #[error("making the swap file")]
    Make(#[source] RunError),
    /// The kernel refused the file.
    #[error("swapping on the new file")]
    SwapOn(#[source] RunError),
}

/// A swap file that couldn't be given back or removed.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ShrinkError {
    /// The file isn't one the service added.
    #[error("{} isn't a file kubaos-swap added", .0.display())]
    NotOurs(PathBuf),
    /// The kernel couldn't read what the file holds back.
    #[error("swapping off the file")]
    SwapOff(#[source] RunError),
    /// The file couldn't be removed.
    #[error("removing the file")]
    Remove(#[source] FileError),
}

/// Runs `command` and gives its stdout.
fn run(command: &mut Command) -> Result<String, RunError> {
    let program = command.get_program().to_string_lossy().into_owned();
    let out = command.output().map_err(|source| RunError::Start {
        program: program.clone(),
        source,
    })?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        return Err(RunError::Failed { program, stderr });
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// A count of `sysinfo(2)`'s units of `unit` bytes, in bytes. The count is an unsigned long, which
/// is narrower than `u64` on a 32-bit machine.
fn in_bytes(count: impl Into<u64>, unit: u32) -> u64 {
    count.into().saturating_mul(u64::from(unit))
}

/// A count of KiB, as `/proc` writes them, in bytes; 0 when it isn't one.
fn kib(text: &str) -> u64 {
    text.parse::<u64>().map_or(0, |n| n.saturating_mul(1024))
}

/// A path as `/proc/swaps` writes it, with a space, tab, newline or backslash as an octal escape.
fn unescape(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    let mut rest = field;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        let code = rest
            .get(at + 1..at + 4)
            .and_then(|digits| u8::from_str_radix(digits, 8).ok());
        if let Some(code) = code {
            out.push(char::from(code));
            rest = &rest[at + 4..];
        } else {
            out.push('\\');
            rest = &rest[at + 1..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests;
