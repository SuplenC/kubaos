//! Swap that grows: swap files added under `/swap/grown/` before the swap runs out, and given
//! back once they sit empty, so a machine with disk to spare never runs out of swap.
//!
//! The installer's swap file (`/swap/swapfile`, 8 GiB) is the floor and is never touched. The
//! service (`kubaos-swap serve`, `kubaos-swap.service`) reads the RAM and the free swap
//! ([`glance`], one `sysinfo(2)` call) every 1 to 10 seconds, the sooner the less swap is free
//! beyond the headroom ([`wait`]). When less than the headroom ([`headroom`]) of swap is free, it
//! adds a file ([`next_size`]): each as large as all it has added so far, so a run that keeps
//! filling swap meets few files and few waits, and never so large that less than the disk's reserve
//! ([`reserve`]) stays free. A file is a btrfs `mkswapfile`, which allocates its extents without
//! writing them, so a 16 GiB file is ready in well under a second.
//!
//! A file it added goes back ([`to_give_back`]) only after the swap has had no change for
//! [`QUIET`], when the swap left without it keeps twice the headroom free, and when what it holds
//! is small enough to read back into RAM at once. The kernel fills the area with the highest
//! priority before the next, and each file the service adds gets a lower priority than every area
//! before it, so the newest file is the last to fill and the first to empty.
//!
//! The files outlive the service: one started again takes the active files in `/swap/grown/` as
//! its own, and removes the ones a past boot left there ([`Machine::clear_stale`]).
//!
//! # Owns
//!
//! - When to add a file, how large, and which file goes back when.
//! - How long the service waits between two reads.
//! - Reading the kernel's swap counters, `/proc/meminfo`, `/proc/swaps` and the disk's free space;
//!   adding, swapping on, off and removing the files.
//!
//! # Not here
//!
//! - The service's loop and log: `kubaos-swap` (`crates/kubaos-cli/src/swap_root.rs`).
//! - `kubaos swap`, what a person reads: `crates/kubaos-cli/src/swap.rs`.
//! - The unit, and the link to the helper root runs: `system/files/systemd/kubaos-swap.service` and
//!   `install_swap` (`system/lib.sh`).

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

/// The shortest wait between two reads of the memory, the one the headroom is sized for.
pub const SHORTEST_WAIT: Duration = Duration::from_secs(1);

/// The longest wait between two reads of the memory, however much swap is free.
pub const LONGEST_WAIT: Duration = Duration::from_secs(10);

/// The fastest the swap fills, in bytes a second: a machine pushing pages out through zswap to an
/// NVMe disk fills about 2 GB of swap a second.
const FASTEST_FILL: u64 = 2 * GIB;

/// How long the swap has had no change, no file added or given back, before a file goes back:
/// long enough that a build's next step, which fills the swap again, finds it still there.
pub const QUIET: Duration = Duration::from_mins(5);

/// How long the service waits after a file it couldn't add before trying again.
pub const RETRY: Duration = Duration::from_mins(1);

/// The most files the service keeps. The kernel takes 32 swap areas at most, a few of which it
/// keeps for itself; sizes that double make 16 files more swap than any disk holds.
pub const MAX_FILES: usize = 16;

/// The smallest file worth adding.
const MIN_FILE: u64 = GIB;

/// The largest file the service adds, so one file is never a long wait or a large share of the
/// disk while there is room.
const MAX_FILE: u64 = 64 * GIB;

/// The most a file may hold and still go back: the pages it holds are read back into RAM (or the
/// other swap) when it is swapped off, at about a gigabyte a second from the encrypted disk.
const MAX_GIVE_BACK: u64 = GIB;

/// The free swap the service keeps ahead of what is used: an eighth of the RAM, at least 4 GiB.
/// Between two reads a second apart, as they are near the headroom ([`wait`]), the swap fills by
/// [`FASTEST_FILL`] at most, so the headroom outlasts the read and the file it adds.
#[must_use]
pub fn headroom(ram: u64) -> u64 {
    (ram / 8).max(4 * GIB)
}

/// How long the service may wait before it reads the memory again: the time the fastest fill
/// ([`FASTEST_FILL`]) takes to use half the swap free beyond the headroom, from [`SHORTEST_WAIT`]
/// to [`LONGEST_WAIT`].
///
/// A long wait ends with the headroom still free even when the swap fills twice as fast as the
/// fastest fill, and with less than 4 GiB free beyond the headroom the service reads every second,
/// the wait the headroom is sized for. A quiet machine with 8 GiB free beyond its headroom so wakes
/// the service 1800 times an hour, and one with 40 GiB or more 360 times, where a read every
/// second wakes it 3600 times.
#[must_use]
pub fn wait(glance: Glance) -> Duration {
    let beyond = glance.swap_free.saturating_sub(headroom(glance.ram));
    Duration::from_millis(beyond / 2 / (FASTEST_FILL / 1000)).clamp(SHORTEST_WAIT, LONGEST_WAIT)
}

/// The free space the service always leaves on the disk: a twentieth of it, at least 16 GiB, so
/// btrfs, snapper, apt and the user's files keep room after the swap has taken what it can.
#[must_use]
pub fn reserve(disk_size: u64) -> u64 {
    (disk_size / 20).max(16 * GIB)
}

/// Whether the swap needs another file: less than the headroom of it free.
#[must_use]
pub fn wants_more(glance: Glance) -> bool {
    glance.swap_free < headroom(glance.ram)
}

/// The size of the next file, a whole number of GiB: twice the headroom, or all the service has
/// added so far when that is more, up to [`MAX_FILE`] and what the disk has beyond its reserve.
/// None when that is less than [`MIN_FILE`]: the disk has no room to give.
#[must_use]
pub fn next_size(glance: Glance, grown: u64, disk: Disk) -> Option<u64> {
    let wanted = (2 * headroom(glance.ram)).max(grown).min(MAX_FILE);
    let room = disk.free.saturating_sub(reserve(disk.size));
    let size = wanted.min(room) / GIB * GIB;
    (size >= MIN_FILE).then_some(size)
}

/// The file to give back, of the ones the service added (`grown`), once the swap has been quiet
/// for [`QUIET`]: the one holding least, when the swap keeps twice the headroom free without it,
/// it holds no more than [`MAX_GIVE_BACK`] and the RAM has room for what it holds and the
/// headroom besides.
#[must_use]
pub fn to_give_back(memory: Memory, grown: &[Area]) -> Option<&Area> {
    let headroom = headroom(memory.ram);
    // `grown` is by priority, the first to fill first; of files holding the same, the newest goes.
    let area = grown.iter().rev().min_by_key(|area| area.used)?;
    let free_after = memory.swap_free.saturating_sub(area.size.saturating_sub(area.used));
    let fits = area.used <= MAX_GIVE_BACK && memory.available >= area.used + headroom;
    (free_after >= 2 * headroom && fits).then_some(area)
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

    /// The part of it the service reads between two waits.
    #[must_use]
    pub fn glance(self) -> Glance {
        Glance {
            ram: self.ram,
            swap_free: self.swap_free,
        }
    }
}

/// What the service reads between two waits: the RAM and the free swap, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glance {
    /// The RAM, `MemTotal`.
    pub ram: u64,
    /// The swap no page holds, `SwapFree`.
    pub swap_free: u64,
}

/// The RAM and the free swap now, this machine's.
///
/// `sysinfo(2)` gives the counters `/proc/meminfo` shows as `MemTotal` and `SwapFree` in one
/// system call of about 0.1 µs, with no file to open and no text to write and read back, where
/// reading `/proc/meminfo` takes about 7 µs and 11 system calls. The service makes it every few
/// seconds for as long as it runs.
#[must_use]
pub fn glance() -> Glance {
    let info = rustix::system::sysinfo();
    Glance {
        ram: in_bytes(info.totalram, info.mem_unit),
        swap_free: in_bytes(info.freeswap, info.mem_unit),
    }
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

impl Disk {
    /// Reads `stat -f --format='%S %b %a'`: the block size, the blocks, the blocks free to use.
    #[must_use]
    pub fn parse(stat: &str) -> Option<Self> {
        let mut fields = stat.split_whitespace().map(str::parse::<u64>);
        let block = fields.next()?.ok()?;
        let blocks = fields.next()?.ok()?;
        let free = fields.next()?.ok()?;
        Some(Self {
            size: blocks.saturating_mul(block),
            free: free.saturating_mul(block),
        })
    }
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
    pub fn memory(&self) -> Result<Memory, ReadError> {
        let path = self.proc.join("meminfo");
        fs::read_to_string(&path)
            .map(|text| Memory::parse(&text))
            .map_err(|e| ReadError::new(path, e))
    }

    /// Every active swap area, the installer's file and any partition included.
    ///
    /// # Errors
    ///
    /// When `/proc/swaps` can't be read.
    pub fn areas(&self) -> Result<Vec<Area>, ReadError> {
        let path = self.proc.join("swaps");
        fs::read_to_string(&path)
            .map(|text| Area::parse_all(&text))
            .map_err(|e| ReadError::new(path, e))
    }

    /// The active areas that are the service's files, by priority, the first to fill first.
    ///
    /// # Errors
    ///
    /// When `/proc/swaps` can't be read.
    pub fn grown(&self) -> Result<Vec<Area>, ReadError> {
        let mut grown: Vec<Area> = self
            .areas()?
            .into_iter()
            .filter(|area| self.is_ours(&area.path))
            .collect();
        grown.sort_by_key(|area| std::cmp::Reverse(area.priority));
        Ok(grown)
    }

    /// The free space of the disk the files go on.
    ///
    /// # Errors
    ///
    /// When `stat` can't be run or says something else.
    pub fn disk(&self) -> Result<Disk, GrowError> {
        let target = if self.dir.is_dir() {
            &self.dir
        } else {
            self.dir.parent().unwrap_or(&self.dir)
        };
        let mut stat = started::command("stat");
        stat.args(["--file-system", "--format=%S %b %a"]).arg(target);
        let out = run(&mut stat).map_err(GrowError::Disk)?;
        Disk::parse(&out).ok_or(GrowError::Disk(RunError::Unreadable { program: "stat", out }))
    }

    /// Adds a swap file of `size` bytes and swaps on it, with a lower priority than every area
    /// before it, the kernel's own for an area swapped on without one. A file it couldn't swap on
    /// is removed again.
    ///
    /// # Errors
    ///
    /// When the folder can't be made, or btrfs, `swapon` or the removal fails.
    pub fn add(&self, size: u64) -> Result<PathBuf, GrowError> {
        // Only root reads the folder: a swap file holds whatever a program had in RAM.
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.dir)
            .map_err(|e| GrowError::Folder(ReadError::new(self.dir.clone(), e)))?;
        let path = self.next_path().map_err(GrowError::Folder)?;
        let mut make = started::command("btrfs");
        make.args(["filesystem", "mkswapfile", "--size"])
            .arg(format!("{}g", size / GIB))
            .arg(&path);
        run(&mut make).map_err(GrowError::Make)?;
        let mut on = started::command("swapon");
        on.arg(&path);
        if let Err(e) = run(&mut on) {
            let _ = fs::remove_file(&path);
            return Err(GrowError::SwapOn(e));
        }
        Ok(path)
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
        fs::remove_file(path).map_err(|e| ShrinkError::Remove(ReadError::new(path.to_owned(), e)))
    }

    /// Removes the files in the folder that aren't swapped on, which a past boot left, and says
    /// which it removed. Anything else in the folder stays.
    ///
    /// # Errors
    ///
    /// When the folder or `/proc/swaps` can't be read, or a file can't be removed. The folder
    /// missing is no error.
    pub fn clear_stale(&self) -> Result<Vec<PathBuf>, ReadError> {
        let active: Vec<PathBuf> = self.areas()?.into_iter().map(|area| area.path).collect();
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(ReadError::new(self.dir.clone(), e)),
        };
        let mut removed = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| ReadError::new(self.dir.clone(), e))?;
            let path = entry.path();
            if active.contains(&path) || !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            fs::remove_file(&path).map_err(|e| ReadError::new(path.clone(), e))?;
            removed.push(path);
        }
        Ok(removed)
    }

    fn is_ours(&self, path: &Path) -> bool {
        path.parent() == Some(self.dir.as_path())
    }

    /// `swap-N`, one past the highest N in the folder, so a new file never takes a name the
    /// kernel still has swapped on.
    fn next_path(&self) -> Result<PathBuf, ReadError> {
        let entries = fs::read_dir(&self.dir).map_err(|e| ReadError::new(self.dir.clone(), e))?;
        let highest = entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().to_str()?.strip_prefix("swap-")?.parse::<u32>().ok())
            .max();
        Ok(self.dir.join(format!("swap-{}", highest.map_or(1, |n| n + 1))))
    }
}

/// A file that couldn't be read or written.
#[derive(Debug, Error)]
#[error("{}", path.display())]
pub struct ReadError {
    path: PathBuf,
    #[source]
    source: io::Error,
}

impl ReadError {
    fn new(path: PathBuf, source: io::Error) -> Self {
        Self { path, source }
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
    /// It said something that can't be read.
    #[error("{program} said {out:?}")]
    Unreadable { program: &'static str, out: String },
}

/// A swap file that couldn't be added.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GrowError {
    /// The folder couldn't be made or read.
    #[error("the swap folder")]
    Folder(#[source] ReadError),
    /// The disk's free space couldn't be read.
    #[error("reading the disk's free space")]
    Disk(#[source] RunError),
    /// btrfs couldn't make the file: the disk filled, or the folder isn't on btrfs.
    #[error("making the swap file")]
    Make(#[source] RunError),
    /// The kernel refused the file.
    #[error("swapping on the new file")]
    SwapOn(#[source] RunError),
}

/// A swap file that couldn't be given back.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ShrinkError {
    /// The file isn't one the service added.
    #[error("{} isn't a file kubaos-swap added", .0.display())]
    NotOurs(PathBuf),
    /// The kernel couldn't read what the file holds back.
    #[error("swapping off the file")]
    SwapOff(#[source] RunError),
    /// The file is off but couldn't be removed.
    #[error("removing the file")]
    Remove(#[source] ReadError),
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
