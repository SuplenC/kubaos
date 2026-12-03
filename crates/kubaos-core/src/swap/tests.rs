use std::fs;
use std::path::Path;
use std::path::PathBuf;

use super::*;

/// A 64 GiB machine with 32 GiB available.
fn memory(swap_total: u64, swap_free: u64) -> Memory {
    Memory {
        ram: 64 * GIB,
        available: 32 * GIB,
        swap_total,
        swap_free,
    }
}

/// A 2 TiB disk with `free` GiB free: a reserve of 102.4 GiB.
fn disk(free: u64) -> Disk {
    Disk {
        size: 2048 * GIB,
        free: free * GIB,
    }
}

fn area(name: &str, size: u64, used: u64, priority: i32) -> Area {
    Area {
        path: PathBuf::from(DIR).join(name),
        size,
        used,
        priority,
    }
}

/// A read of `swap_free` free, with no spare, no file added and no time gone by.
fn moment(swap_free: u64) -> Moment {
    Moment {
        swap_free,
        spare: false,
        grown: false,
        since_change: Duration::ZERO,
        since_spare_wanted: Duration::ZERO,
    }
}

/// A machine with 62 GiB of RAM, 40 GiB of it available, the installer's 8 GiB floor at its
/// priority and a 2 TiB disk with 500 GiB free, on which each move acts as `kubaos-swap` acts on
/// it.
struct Sim {
    floor: Area,
    grown: Vec<Area>,
    /// The spare's size.
    spare: Option<u64>,
    since_change: Duration,
    since_spare_wanted: Duration,
}

impl Sim {
    fn boot() -> Self {
        Self {
            floor: Area {
                path: PathBuf::from("/swap/swapfile"),
                size: 8 * GIB,
                used: 0,
                priority: FLOOR_PRIORITY,
            },
            grown: Vec::new(),
            spare: None,
            since_change: Duration::ZERO,
            since_spare_wanted: Duration::ZERO,
        }
    }

    fn areas(&self) -> impl Iterator<Item = &Area> {
        std::iter::once(&self.floor).chain(&self.grown)
    }

    fn swap_free(&self) -> u64 {
        self.areas().map(|area| area.size - area.used).sum()
    }

    /// Swaps out `bytes`, into the areas by priority as the kernel does.
    fn fill(&mut self, mut bytes: u64) {
        let mut areas: Vec<&mut Area> = std::iter::once(&mut self.floor).chain(&mut self.grown).collect();
        areas.sort_by_key(|area| std::cmp::Reverse(area.priority));
        for area in areas {
            let taken = bytes.min(area.size - area.used);
            area.used += taken;
            bytes -= taken;
        }
    }

    /// Frees every swapped page, as a build that ends does.
    fn empty(&mut self) {
        self.floor.used = 0;
        for area in &mut self.grown {
            area.used = 0;
        }
    }

    /// Lets `elapsed` go by, reads the free swap and makes the move.
    fn step(&mut self, elapsed: Duration) -> Move {
        self.since_change += elapsed;
        self.since_spare_wanted += elapsed;
        let swap_free = self.swap_free();
        if swap_free < PREPARE_BELOW {
            self.since_spare_wanted = Duration::ZERO;
        }
        let moved = next_move(Moment {
            swap_free,
            spare: self.spare.is_some(),
            grown: !self.grown.is_empty(),
            since_change: self.since_change,
            since_spare_wanted: self.since_spare_wanted,
        });
        match moved {
            Move::Grow => {
                let size = self.spare.take().or_else(|| next_size(self.grown_size(), disk(500)));
                let area = area(
                    &format!("swap-{}", self.grown.len() + 1),
                    size.expect("room to grow"),
                    0,
                    next_priority(&self.grown),
                );
                self.grown.push(area);
                self.since_change = Duration::ZERO;
            }
            Move::Prepare => {
                self.spare = next_size(self.grown_size(), disk(500));
                self.since_spare_wanted = Duration::ZERO;
            }
            Move::DropSpare => self.spare = None,
            Move::TryGiveBack => self.try_give_back(),
            Move::Rest => {}
        }
        moved
    }

    fn grown_size(&self) -> u64 {
        self.grown.iter().map(|area| area.size).sum()
    }

    fn try_give_back(&mut self) {
        let memory = Memory {
            ram: 62 * GIB,
            available: 40 * GIB,
            swap_total: self.areas().map(|area| area.size).sum(),
            swap_free: self.swap_free(),
        };
        let Some(given) = to_give_back(memory, &self.grown).map(|area| area.path.clone()) else {
            return;
        };
        self.grown.retain(|area| area.path != given);
        self.since_change = Duration::ZERO;
    }
}

#[test]
fn the_reserve_is_a_twentieth_of_the_disk_and_never_under_16_gib() {
    assert_eq!(reserve(2000 * GIB), 100 * GIB);
    assert_eq!(reserve(100 * GIB), 16 * GIB);
}

#[test]
fn both_thresholds_sit_below_the_installers_8_gib_floor() {
    const {
        assert!(GROW_BELOW < PREPARE_BELOW);
        assert!(PREPARE_BELOW < 8 * GIB);
        assert!(GIVE_BACK_ABOVE < 8 * GIB);
    }
}

#[test]
fn the_swap_grows_below_3_gib_free_and_prepares_below_6() {
    let at = |swap_free| next_move(moment(swap_free));

    assert_eq!(at(0), Move::Grow);
    assert_eq!(at(3 * GIB - 1), Move::Grow);
    assert_eq!(at(3 * GIB), Move::Prepare);
    assert_eq!(at(6 * GIB - 1), Move::Prepare);
    assert_eq!(at(6 * GIB), Move::Rest);
}

#[test]
fn a_spare_ready_below_6_gib_free_means_nothing_to_do_until_3() {
    let ready = Moment {
        spare: true,
        ..moment(5 * GIB)
    };

    assert_eq!(next_move(ready), Move::Rest);
    assert_eq!(
        next_move(Moment {
            swap_free: GIB,
            ..ready
        }),
        Move::Grow
    );
}

#[test]
fn a_swap_near_the_spare_threshold_is_read_again_in_a_quarter_second() {
    assert_eq!(wait(6 * GIB), SHORTEST_WAIT);
    assert_eq!(wait(0), SHORTEST_WAIT);
}

#[test]
fn the_wait_is_the_time_the_fastest_fill_takes_to_use_half_the_swap_beyond_the_spare_threshold() {
    assert_eq!(wait(10 * GIB), Duration::from_secs(1));
    assert_eq!(wait(14 * GIB), Duration::from_secs(2));
}

#[test]
fn a_swap_with_plenty_free_is_still_read_every_10_seconds() {
    assert_eq!(wait(200 * GIB), LONGEST_WAIT);
}

#[test]
fn the_first_file_is_16_gib() {
    assert_eq!(next_size(0, disk(500)), Some(16 * GIB));
}

#[test]
fn each_file_is_as_large_as_all_added_before_it_up_to_64_gib() {
    assert_eq!(next_size(16 * GIB, disk(500)), Some(16 * GIB));
    assert_eq!(next_size(48 * GIB, disk(500)), Some(48 * GIB));
    assert_eq!(next_size(192 * GIB, disk(500)), Some(64 * GIB));
}

#[test]
fn a_file_never_takes_the_disks_reserve() {
    assert_eq!(next_size(0, disk(110)), Some(7 * GIB));
}

#[test]
fn a_disk_with_less_than_a_gib_beyond_its_reserve_gives_no_file() {
    assert_eq!(next_size(0, disk(103)), None);
    assert_eq!(next_size(0, disk(10)), None);
}

#[test]
fn the_first_file_sits_just_below_the_floor_and_each_next_one_below_the_last() {
    assert_eq!(next_priority(&[]), 32766);
    assert_eq!(next_priority(&[area("swap-1", GIB, 0, 32766)]), 32765);
    assert_eq!(
        next_priority(&[area("swap-1", GIB, 0, 32766), area("swap-2", GIB, 0, 32700)]),
        32699
    );
}

#[test]
fn a_priority_that_would_go_below_0_stays_at_0() {
    assert_eq!(next_priority(&[area("swap-1", GIB, 0, 0)]), 0);
    assert_eq!(next_priority(&[area("swap-1", GIB, 0, -2)]), 0);
}

#[test]
fn the_emptiest_file_goes_back_once_the_swap_keeps_6_gib_free_without_it() {
    let grown = [
        area("swap-1", 16 * GIB, GIB / 2, 32766),
        area("swap-2", 16 * GIB, 0, 32765),
    ];

    let given = to_give_back(memory(32 * GIB, 30 * GIB), &grown);

    assert_eq!(
        given.map(|area| area.path.as_path()),
        Some(Path::new("/swap/grown/swap-2"))
    );
}

#[test]
fn a_file_stays_while_the_swap_would_be_left_with_less_than_6_gib_free() {
    let grown = [area("swap-1", 16 * GIB, 0, 32766)];

    assert_eq!(to_give_back(memory(24 * GIB, 22 * GIB - 1), &grown), None);
    assert!(to_give_back(memory(24 * GIB, 22 * GIB), &grown).is_some());
}

#[test]
fn a_file_holding_more_than_a_gib_stays() {
    let grown = [area("swap-1", 64 * GIB, GIB + 1, 32766)];

    assert_eq!(to_give_back(memory(72 * GIB, 70 * GIB), &grown), None);
}

#[test]
fn a_file_stays_while_the_ram_has_no_room_for_what_it_holds_and_3_gib_besides() {
    let grown = [area("swap-1", 16 * GIB, GIB, 32766)];
    let mut tight = memory(40 * GIB, 39 * GIB);
    tight.available = 4 * GIB - 1;

    assert_eq!(to_give_back(tight, &grown), None);
}

#[test]
fn nothing_goes_back_when_nothing_was_added() {
    assert_eq!(to_give_back(memory(8 * GIB, 8 * GIB), &[]), None);
}

#[test]
fn a_62_gib_machine_booting_with_its_floor_free_neither_prepares_nor_grows() {
    let mut machine = Sim::boot();

    let moves = [machine.step(Duration::ZERO), machine.step(QUIET), machine.step(QUIET)];

    assert_eq!(moves, [Move::Rest; 3]);
    assert!(machine.grown.is_empty());
    assert_eq!(machine.spare, None);
}

#[test]
fn the_floor_filling_prepares_a_spare_then_swaps_it_on_below_the_floor() {
    let mut machine = Sim::boot();

    machine.fill(3 * GIB);
    let first = machine.step(SHORTEST_WAIT);
    machine.fill(3 * GIB);
    let second = machine.step(SHORTEST_WAIT);

    assert_eq!([first, second], [Move::Prepare, Move::Grow]);
    assert_eq!(machine.spare, None);
    assert_eq!(machine.grown.len(), 1);
    assert_eq!(machine.grown[0].size, 16 * GIB);
    assert_eq!(machine.grown[0].priority, FIRST_PRIORITY);
    assert_eq!(machine.swap_free(), 2 * GIB + 16 * GIB);
}

#[test]
fn the_swap_still_grows_when_it_fills_past_the_spare_threshold_between_two_reads() {
    let mut machine = Sim::boot();

    machine.fill(7 * GIB);
    let moved = machine.step(SHORTEST_WAIT);

    assert_eq!(moved, Move::Grow);
    assert_eq!(machine.grown.len(), 1);
}

#[test]
fn the_load_ending_gives_the_last_file_back_and_leaves_the_floor() {
    let mut machine = Sim::boot();
    machine.fill(6 * GIB);
    machine.step(SHORTEST_WAIT);
    machine.fill(4 * GIB);
    machine.step(SHORTEST_WAIT);
    assert_eq!(machine.grown.len(), 1);

    machine.empty();
    let early = machine.step(Duration::from_secs(1));
    let after_quiet = machine.step(QUIET);
    let then = machine.step(QUIET);

    assert_eq!([early, after_quiet, then], [Move::Rest, Move::TryGiveBack, Move::Rest]);
    assert!(machine.grown.is_empty());
    assert_eq!(machine.swap_free(), 8 * GIB);
}

#[test]
fn a_spare_the_swap_no_longer_needs_is_removed_after_quiet() {
    let mut machine = Sim::boot();
    machine.fill(4 * GIB);
    machine.step(SHORTEST_WAIT);
    assert!(machine.spare.is_some());

    machine.empty();
    let early = machine.step(QUIET.saturating_sub(Duration::from_secs(1)));
    let late = machine.step(Duration::from_secs(1));

    assert_eq!([early, late], [Move::Rest, Move::DropSpare]);
    assert_eq!(machine.spare, None);
}

#[test]
fn a_file_just_added_never_goes_back_and_a_give_back_never_grows_again() {
    for free_before in (0..12).map(|quarters| quarters * GIB / 4) {
        for size in [GIB, 16 * GIB, 64 * GIB] {
            let grown = [area("swap-1", size, 0, FIRST_PRIORITY)];
            let just_grown = memory(8 * GIB + size, free_before + size);

            assert_eq!(
                to_give_back(just_grown, &grown),
                None,
                "{free_before} free, {size} added"
            );
        }
    }
    for free_after in (0..16).map(|quarters| GIVE_BACK_ABOVE + quarters * GIB / 4) {
        let after = Moment {
            grown: true,
            ..moment(free_after)
        };

        assert_eq!(next_move(after), Move::Rest, "{free_after} free after a give-back");
    }
}

#[test]
fn meminfo_reads_in_bytes() {
    let text = "MemTotal:       65011712 kB\nMemFree:  1 kB\nMemAvailable:   20971520 kB\n\
                SwapCached: 5 kB\nSwapTotal:       8388604 kB\nSwapFree:            224 kB\n";

    let memory = Memory::parse(text);

    assert_eq!(memory.ram, 65_011_712 * 1024);
    assert_eq!(memory.available, 20_971_520 * 1024);
    assert_eq!(memory.swap_total, 8_388_604 * 1024);
    assert_eq!(memory.swap_free, 224 * 1024);
    assert_eq!(memory.swap_used(), (8_388_604 - 224) * 1024);
}

#[test]
fn the_kernels_free_swap_is_never_more_than_meminfos_total() {
    let text = fs::read_to_string("/proc/meminfo").expect("read /proc/meminfo");

    let free = swap_free();
    let memory = Memory::parse(&text);

    assert!(free <= memory.swap_total);
}

#[test]
fn proc_swaps_reads_each_area_with_its_escaped_path() {
    let text = "Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n\
                /swap/swapfile                          file\t\t8388604\t\t8388380\t\t-2\n\
                /swap/grown/swap-1                      file\t\t16777212\t0\t\t-3\n\
                /mnt/my\\040swap                         file\t\t1024\t\t0\t\t-4\n";

    let areas = Area::parse_all(text);

    assert_eq!(areas.len(), 3);
    assert_eq!(areas[0].path, Path::new("/swap/swapfile"));
    assert_eq!(areas[0].used, 8_388_380 * 1024);
    assert_eq!(areas[1].size, 16_777_212 * 1024);
    assert_eq!(areas[1].priority, -3);
    assert_eq!(areas[2].path, Path::new("/mnt/my swap"));
}

#[test]
fn the_disks_free_space_is_read_from_the_folders_parent_before_the_folder_exists() {
    let tmp = crate::sandbox::tempdir().expect("a temp folder");
    let machine = fake(tmp.path(), "");

    let disk = machine.disk().expect("read the disk");

    assert!(disk.size > 0);
    assert!(disk.free <= disk.size);
}

/// A machine whose `/proc` and folder are in `dir`, with `swaps` as its `/proc/swaps`.
fn fake(dir: &Path, swaps: &str) -> Machine {
    let proc = dir.join("proc");
    fs::create_dir_all(&proc).expect("make the fake /proc");
    fs::write(proc.join("swaps"), format!("Filename Type Size Used Priority\n{swaps}")).expect("write /proc/swaps");
    Machine::at(&proc, &dir.join("grown"))
}

#[test]
fn the_files_a_past_boot_left_are_removed_and_the_active_ones_kept() {
    let tmp = crate::sandbox::tempdir().expect("a temp folder");
    let grown = tmp.path().join("grown");
    let machine = fake(
        tmp.path(),
        &format!("{} file 1024 0 32766\n", grown.join("swap-2").display()),
    );
    fs::create_dir_all(&grown).expect("make the folder");
    for name in ["swap-1", "swap-2"] {
        fs::write(grown.join(name), "").expect("write a file");
    }

    let cleared = machine.clear_stale();

    let removed: Vec<PathBuf> = cleared.into_iter().map(|file| file.expect("remove a file")).collect();
    assert_eq!(removed, [grown.join("swap-1")]);
    assert!(grown.join("swap-2").exists());
}

#[test]
fn only_the_services_own_files_count_as_grown_the_first_to_fill_first() {
    let tmp = crate::sandbox::tempdir().expect("a temp folder");
    let grown = tmp.path().join("grown");
    let swaps = format!(
        "/swap/swapfile file 1024 0 32767\n{} file 1024 0 32765\n{} file 1024 0 32766\n",
        grown.join("swap-2").display(),
        grown.join("swap-1").display()
    );
    let machine = fake(tmp.path(), &swaps);

    let paths: Vec<PathBuf> = machine
        .grown()
        .expect("read the areas")
        .into_iter()
        .map(|area| area.path)
        .collect();

    assert_eq!(paths, [grown.join("swap-1"), grown.join("swap-2")]);
}

#[test]
fn a_new_file_is_named_one_past_the_highest_in_the_folder() {
    let tmp = crate::sandbox::tempdir().expect("a temp folder");
    let machine = fake(tmp.path(), "");
    fs::create_dir_all(machine.dir()).expect("make the folder");
    assert_eq!(machine.next_path().expect("name a file"), machine.dir().join("swap-1"));

    fs::write(machine.dir().join("swap-7"), "").expect("write a file");

    assert_eq!(machine.next_path().expect("name a file"), machine.dir().join("swap-8"));
}

#[test]
fn a_file_outside_the_folder_is_never_given_back() {
    let tmp = crate::sandbox::tempdir().expect("a temp folder");
    let machine = fake(tmp.path(), "");

    let refused = machine.give_back(Path::new("/swap/swapfile"));

    assert!(matches!(refused, Err(ShrinkError::NotOurs(_))));
}

#[test]
fn of_files_holding_the_same_the_newest_goes_back() {
    let grown = [area("swap-1", 16 * GIB, 0, 32766), area("swap-2", 16 * GIB, 0, 32765)];

    let given = to_give_back(memory(40 * GIB, 40 * GIB), &grown);

    assert_eq!(
        given.map(|area| area.path.as_path()),
        Some(Path::new("/swap/grown/swap-2"))
    );
}

#[test]
fn a_folder_in_the_swap_folder_is_left_alone() {
    let tmp = crate::sandbox::tempdir().expect("a temp folder");
    let machine = fake(tmp.path(), "");
    fs::create_dir_all(machine.dir().join("not-a-file")).expect("make a folder in it");

    let cleared = machine.clear_stale();

    assert!(cleared.is_empty());
    assert!(machine.dir().join("not-a-file").is_dir());
}
