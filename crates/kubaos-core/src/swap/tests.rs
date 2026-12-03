use std::fs;
use std::path::Path;
use std::path::PathBuf;

use super::*;

/// A 64 GiB machine: a headroom of 8 GiB.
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

#[test]
fn the_headroom_is_an_eighth_of_the_ram_and_never_under_4_gib() {
    assert_eq!(headroom(64 * GIB), 8 * GIB);
    assert_eq!(headroom(8 * GIB), 4 * GIB);
}

#[test]
fn the_reserve_is_a_twentieth_of_the_disk_and_never_under_16_gib() {
    assert_eq!(reserve(2000 * GIB), 100 * GIB);
    assert_eq!(reserve(100 * GIB), 16 * GIB);
}

#[test]
fn the_swap_grows_once_less_than_the_headroom_is_free() {
    assert!(!wants_more(memory(8 * GIB, 8 * GIB).glance()));
    assert!(wants_more(memory(8 * GIB, 8 * GIB - 1).glance()));
    assert!(wants_more(memory(0, 0).glance()));
}

#[test]
fn a_swap_at_its_headroom_is_read_again_in_a_second() {
    assert_eq!(wait(memory(8 * GIB, 8 * GIB).glance()), SHORTEST_WAIT);
    assert_eq!(wait(memory(8 * GIB, 0).glance()), SHORTEST_WAIT);
}

#[test]
fn the_wait_is_the_time_the_fastest_fill_takes_to_use_half_the_swap_beyond_the_headroom() {
    assert_eq!(wait(memory(24 * GIB, 16 * GIB).glance()), Duration::from_secs(2));
    assert_eq!(wait(memory(32 * GIB, 24 * GIB).glance()), Duration::from_secs(4));
}

#[test]
fn a_swap_far_beyond_its_headroom_is_still_read_every_10_seconds() {
    assert_eq!(wait(memory(200 * GIB, 200 * GIB).glance()), LONGEST_WAIT);
}

#[test]
fn the_first_file_is_twice_the_headroom() {
    assert_eq!(next_size(memory(8 * GIB, 0).glance(), 0, disk(500)), Some(16 * GIB));
}

#[test]
fn each_file_is_as_large_as_all_added_before_it_up_to_64_gib() {
    assert_eq!(
        next_size(memory(56 * GIB, 0).glance(), 48 * GIB, disk(500)),
        Some(48 * GIB)
    );
    assert_eq!(
        next_size(memory(200 * GIB, 0).glance(), 192 * GIB, disk(500)),
        Some(64 * GIB)
    );
}

#[test]
fn a_file_never_takes_the_disks_reserve() {
    assert_eq!(next_size(memory(8 * GIB, 0).glance(), 0, disk(110)), Some(7 * GIB));
}

#[test]
fn a_disk_with_less_than_a_gib_beyond_its_reserve_gives_no_file() {
    assert_eq!(next_size(memory(8 * GIB, 0).glance(), 0, disk(103)), None);
    assert_eq!(next_size(memory(8 * GIB, 0).glance(), 0, disk(10)), None);
}

#[test]
fn the_emptiest_file_goes_back_once_the_swap_keeps_twice_the_headroom_without_it() {
    let grown = [area("swap-1", 16 * GIB, 2 * GIB, -3), area("swap-2", 16 * GIB, 0, -4)];

    let given = to_give_back(memory(48 * GIB, 38 * GIB), &grown);

    assert_eq!(
        given.map(|area| area.path.as_path()),
        Some(Path::new("/swap/grown/swap-2"))
    );
}

#[test]
fn a_file_stays_while_the_swap_would_be_left_with_less_than_twice_the_headroom() {
    let grown = [area("swap-1", 16 * GIB, 0, -3)];

    assert_eq!(to_give_back(memory(24 * GIB, 31 * GIB), &grown), None);
    assert!(to_give_back(memory(24 * GIB, 32 * GIB), &grown).is_some());
}

#[test]
fn a_file_holding_more_than_a_gib_stays() {
    let grown = [area("swap-1", 64 * GIB, GIB + 1, -3)];

    assert_eq!(to_give_back(memory(72 * GIB, 70 * GIB), &grown), None);
}

#[test]
fn a_file_stays_while_the_ram_has_no_room_for_what_it_holds() {
    let grown = [area("swap-1", 16 * GIB, GIB, -3)];
    let mut tight = memory(40 * GIB, 39 * GIB);
    tight.available = 8 * GIB;

    assert_eq!(to_give_back(tight, &grown), None);
}

#[test]
fn nothing_goes_back_when_nothing_was_added() {
    assert_eq!(to_give_back(memory(8 * GIB, 8 * GIB), &[]), None);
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
fn the_kernels_counters_read_as_meminfo_does() {
    let text = fs::read_to_string("/proc/meminfo").expect("read /proc/meminfo");

    let glance = glance();
    let memory = Memory::parse(&text);

    assert_eq!(glance.ram, memory.ram);
    assert!(glance.swap_free <= memory.swap_total);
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
fn stat_reads_the_disks_size_and_free_space() {
    assert_eq!(
        Disk::parse("4096 1000 250\n"),
        Some(Disk {
            size: 4_096_000,
            free: 1_024_000
        })
    );
    assert_eq!(Disk::parse("4096 x"), None);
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
        &format!("{} file 1024 0 -3\n", grown.join("swap-2").display()),
    );
    fs::create_dir_all(&grown).expect("make the folder");
    for name in ["swap-1", "swap-2"] {
        fs::write(grown.join(name), "").expect("write a file");
    }

    let removed = machine.clear_stale().expect("clear the folder");

    assert_eq!(removed, [grown.join("swap-1")]);
    assert!(grown.join("swap-2").exists());
}

#[test]
fn only_the_services_own_files_count_as_grown_the_first_to_fill_first() {
    let tmp = crate::sandbox::tempdir().expect("a temp folder");
    let grown = tmp.path().join("grown");
    let swaps = format!(
        "/swap/swapfile file 1024 0 -2\n{} file 1024 0 -4\n{} file 1024 0 -3\n",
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
    let grown = [area("swap-1", 16 * GIB, 0, -3), area("swap-2", 16 * GIB, 0, -4)];

    let given = to_give_back(memory(48 * GIB, 40 * GIB), &grown);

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

    let removed = machine.clear_stale().expect("clear the folder");

    assert!(removed.is_empty());
    assert!(machine.dir().join("not-a-file").is_dir());
}
