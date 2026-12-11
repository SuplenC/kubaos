//! `kubaos-specimen`: every token and component of `kubaos-ui`, in a window or as screenshots.
//!
//! ```text
//! kubaos-specimen                  the live specimen, in a window
//! kubaos-specimen shots DIR [PAGE...]
//!                                  every page, or the PAGEs, light and dark, at 1, 1.25, 1.5 and 2,
//!                                  as PNG in DIR
//! kubaos-specimen pages            the pages' names, one a line
//! kubaos-specimen check [DIR]      the same pages held to the geometry rules; DIR gets their frames
//! kubaos-specimen parity DIR       the QML specimen's frames in DIR held to the components page's
//! kubaos-specimen mockup DIR [SHELL]
//!                                  the mockup site's frames in DIR held to the specimen's components
//!                                  and to the shell's own, the QML specimen's frames in SHELL
//! ```
//!
//! # Owns
//!
//! - The command line and its exit codes: 2 for a usage error, 1 when the window or a screenshot
//!   fails, a page breaks a geometry rule, or a mockup's component differs from the specimen's.
//!
//! # Not here
//!
//! - The window: [`app`]. The screenshots: [`shot`]. The geometry check and parity with QML:
//!   [`geometry`]. The pages: [`pages`].

mod app;
mod geometry;
mod pages;
mod shot;
mod specimen;

use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use kubaos_ui::Mode;
use kubaos_ui::Scale;

use crate::specimen::Page;
use crate::specimen::Specimen;

const USAGE: &str = "\
usage: kubaos-specimen
       kubaos-specimen shots DIR [PAGE...]
       kubaos-specimen pages
       kubaos-specimen check [DIR]
       kubaos-specimen parity DIR
       kubaos-specimen mockup DIR [SHELL]

With no arguments, the live specimen opens in a window: Tab or the arrows move between pages,
M switches light and dark, Esc closes it.

shots  every page, or the PAGEs named, in light and dark at 1, 1.25, 1.5 and 2, as PNG
       files in DIR, named PAGE-MODE-SCALE.png (type-dark-1.25x.png), each listing the boxes
       whose edges fall between device pixels
pages  the pages' names, as shots takes and writes them, one a line
check  the same pages, light and dark at every scale, held to the geometry rules (docs/DESIGN.md,
       \"Checks\"); exit 1 on any finding. With DIR, each page's frame is written there as
       PAGE-MODE-SCALE.json, the input `kubaos-design geometry` reads
parity the components page as `KubaOS.Components` draws it (qml/specimen/), read from DIR as
       components-MODE-SCALEx.json for both modes at every scale: each frame held to the geometry
       rules and to the iced page's boxes, node for node; exit 1 on any difference
mockup the mockup site's frames in DIR (PAGE-MODE-SCALEx.json, from design/mockups'
       scripts/render.ts), each held to the geometry rules, and each of its components to its twin
       on the specimen's pages, of the same name, variant and words at the same mode and scale,
       wherever each page puts it; with SHELL, the parts only `KubaOS.Components` has to theirs,
       from the frames `qml-specimen shell-frames SHELL` wrote; a component its probe says is ahead of its twin is listed, not
       counted. Exit 1 on any difference or finding, when DIR holds no frame, or when the pages
       hold components and not one has a twin";

/// How many of a screenshot's off-grid boxes are listed; the count says how many there are.
const AUDIT_SHOWN: usize = 5;

/// The width the screenshots are laid out at, in logical pixels: Kōbō's panel on a 1366 px laptop.
pub const SHOT_WIDTH: f32 = 1280.0;

#[expect(
    clippy::print_stderr,
    reason = "The failure and the usage are the command's answer to the developer who ran it."
)]
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => match app::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("kubaos-specimen: {err}");
                ExitCode::FAILURE
            }
        },
        ["shots", dir, names @ ..] => match pages_named(names) {
            Ok(pages) => shots(Path::new(dir), &pages),
            Err(name) => {
                eprintln!("kubaos-specimen: no page {name}\n{USAGE}");
                ExitCode::from(2)
            }
        },
        ["pages"] => {
            print_pages();
            ExitCode::SUCCESS
        }
        ["check"] => check(None),
        ["check", dir] => check(Some(Path::new(dir))),
        ["parity", dir] => parity(Path::new(dir)),
        ["mockup", dir] => mockup(Path::new(dir), None),
        ["mockup", dir, shell_only] => mockup(Path::new(dir), Some(Path::new(shell_only))),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// The pages `names` picks: every page when it is empty, or the first name that is no page's.
fn pages_named<'a>(names: &[&'a str]) -> Result<Vec<Page>, &'a str> {
    if names.is_empty() {
        return Ok(Page::ALL.to_vec());
    }
    names.iter().map(|&name| Page::from_slug(name).ok_or(name)).collect()
}

#[expect(clippy::print_stdout, reason = "The pages' names are the command's output.")]
fn print_pages() {
    for page in Page::ALL {
        println!("{}", page.slug());
    }
}

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "The shots written and their off-grid boxes are the command's report, for the developer who ran it."
)]
fn shots(dir: &Path, pages: &[Page]) -> ExitCode {
    if let Err(err) = fs::create_dir_all(dir) {
        eprintln!("kubaos-specimen: creating {}: {err}", dir.display());
        return ExitCode::FAILURE;
    }
    shot::load_fonts();
    for &page in pages {
        for mode in [Mode::Dark, Mode::Light] {
            for scale in Scale::SUPPORTED {
                let specimen = Specimen {
                    page,
                    mode,
                    scale,
                    seconds: 0.0,
                    live: false,
                };
                let mode_name = shot::mode_name(mode);
                let path = dir.join(format!("{}-{mode_name}-{}x.png", page.slug(), scale.factor()));
                let result = shot::render(&specimen, SHOT_WIDTH)
                    .and_then(|image| shot::write_png(&path, &image).map(|()| image.off_grid));
                match result {
                    Ok(off_grid) if off_grid.is_empty() => println!("{}", path.display()),
                    Ok(off_grid) => {
                        println!("{}: {} boxes off the device grid", path.display(), off_grid.len());
                        for bounds in off_grid.iter().take(AUDIT_SHOWN) {
                            println!("  {bounds:?}");
                        }
                    }
                    Err(err) => {
                        eprintln!("kubaos-specimen: {err}");
                        return ExitCode::FAILURE;
                    }
                }
            }
        }
    }
    ExitCode::SUCCESS
}

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "The findings and the verdict are the check's output, for the developer or the CI log."
)]
fn check(dir: Option<&Path>) -> ExitCode {
    shot::load_fonts();
    let frames = match geometry::frames() {
        Ok(frames) => frames,
        Err(err) => {
            eprintln!("kubaos-specimen: {err}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(dir) = dir
        && let Err(err) = write_frames(dir, &frames)
    {
        eprintln!("kubaos-specimen: writing the frames to {}: {err}", dir.display());
        return ExitCode::FAILURE;
    }
    let findings = kubaos_geometry::check(&frames, &geometry::rules());
    for finding in &findings {
        println!("{finding}");
    }
    eprintln!(
        "kubaos-specimen check: {} frame(s), {} finding(s)",
        frames.len(),
        findings.len()
    );
    if findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "The differences and the verdict are the check's output, for the developer or the CI log."
)]
fn parity(dir: &Path) -> ExitCode {
    shot::load_fonts();
    match geometry::parity(dir) {
        Ok(report) => {
            for line in &report.lines {
                println!("{line}");
            }
            eprintln!(
                "kubaos-specimen parity: {} frame(s), {} difference(s), {} finding(s)",
                report.frames, report.differences, report.findings
            );
            if report.differences == 0 && report.findings == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(err) => {
            eprintln!("kubaos-specimen: {err}");
            ExitCode::FAILURE
        }
    }
}

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "The differences and the verdict are the check's output, for the developer or the CI log."
)]
fn mockup(dir: &Path, shell_only: Option<&Path>) -> ExitCode {
    shot::load_fonts();
    match geometry::mockup(dir, shell_only) {
        Ok(report) => {
            for line in &report.lines {
                println!("{line}");
            }
            if !report.ahead.is_empty() {
                println!("ahead of their twins, listed and not counted:");
                for component in &report.ahead {
                    println!("  {component}");
                }
            }
            // Held to the geometry rules alone: listed so a page that passes says what it never
            // compared, and not failed, since a page is drawn before its part is built.
            for (kind, count) in &report.unmatched {
                println!("no twin: {kind} ×{count}");
            }
            eprintln!(
                "kubaos-specimen mockup: {} frame(s), {} component(s) compared, {} ahead, {} with no twin, {} difference(s), {} finding(s)",
                report.frames,
                report.compared,
                report.ahead.len(),
                report.unmatched.values().sum::<usize>(),
                report.differences,
                report.findings
            );
            // Components on these pages and not one with a twin: the specimen's names or its
            // layout no longer reach the mockups, and nothing is held to the libraries.
            let twinless = report.compared == 0 && report.ahead.is_empty() && !report.unmatched.is_empty();
            if twinless {
                eprintln!("kubaos-specimen mockup: not one component on these pages has a twin in the specimen");
            }
            if report.frames > 0 && !twinless && report.differences == 0 && report.findings == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(err) => {
            eprintln!("kubaos-specimen: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Each frame as `PAGE-MODE-SCALE.json` in `dir`.
fn write_frames(dir: &Path, frames: &[kubaos_geometry::Frame]) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    for frame in frames {
        let json = serde_json::to_string(frame).map_err(std::io::Error::other)?;
        fs::write(dir.join(format!("{}.json", frame.name())), json)?;
    }
    Ok(())
}
