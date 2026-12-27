//! `kubaos-weather`: the weather behind the clock card and the bar.
//!
//! ```text
//! kubaos-weather serve          the shell's weather and warnings: its lines on stdin, the state on stdout
//! kubaos-weather state          the state from the settings and the cache, read from nothing else
//! kubaos-weather fetch          reads the weather now, keeps it in the cache, and prints the state
//! kubaos-weather search WORDS   the places the city search finds, as JSON
//! ```
//!
//! # Owns
//!
//! - The command line and its exit codes: 2 for a usage error, 1 when a fetch or a search failed,
//!   with the reason on stderr.
//!
//! # Not here
//!
//! - Everything else: the library's modules.

use std::io;
use std::process::ExitCode;
use std::sync::Arc;

use kubaos_clock::settings;
use kubaos_weather::cache;
use kubaos_weather::fetch::Curl;
use kubaos_weather::search;
use kubaos_weather::serve;
use kubaos_weather::serve::Server;

const USAGE: &str = "\
usage: kubaos-weather serve
       kubaos-weather state
       kubaos-weather fetch
       kubaos-weather search WORDS...

serve   the shell's weather: a line of JSON in ({\"op\":\"pace\"|\"online\"|\"reload\"|\"watch\"|\"state\"}),
        the whole state out whenever it changes; the official warnings of the city watched
state   the state from the clock settings and the cache, with no request
fetch   read the weather from Open-Meteo now, keep it in the cache, and print the state
search  the places Open-Meteo's city search finds for WORDS, as JSON

Settings: ~/.config/kubaos/desktop/clock/clock.toml. Cache: ~/.cache/kubaos/weather/ (with
MeteoAlarm's areas, areas.bin)";

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "The state, the places and the usage are the command's output, for the person or the shell that ran it."
)]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let server = || Server::new(settings::dir(), cache::dir(), Server::system_zone());
    match args.as_slice() {
        ["serve"] => {
            let mut server = server();
            match serve::run(
                &mut server,
                &(Arc::new(Curl::system()) as Arc<dyn kubaos_weather::fetch::Fetch>),
                io::BufReader::new(io::stdin()),
                io::stdout().lock(),
            ) {
                Ok(()) => ExitCode::SUCCESS,
                // The shell went away: nobody is left to read the state.
                Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(err) => failed(&serve::chain(&err)),
            }
        }
        ["state"] => {
            println!("{}", server().state(serve::now_ms()));
            ExitCode::SUCCESS
        }
        ["fetch"] => {
            let mut server = server();
            server.force();
            let Some(job) = server.job(serve::now_ms()) else {
                println!("{}", server.state(serve::now_ms()));
                return ExitCode::SUCCESS;
            };
            let outcome = job.run(&Curl::system());
            let problem = outcome.problem();
            server.finished(outcome, serve::now_ms());
            println!("{}", server.state(serve::now_ms()));
            match problem {
                Some(problem) => failed(&problem),
                None => ExitCode::SUCCESS,
            }
        }
        ["search", words @ ..] if !words.is_empty() => {
            match search::search(&Curl::system(), &words.join(" "), search::MENU_COUNT) {
                Ok(found) => {
                    println!("{}", serde_json::to_string(&found).unwrap_or_default());
                    ExitCode::SUCCESS
                }
                Err(err) => failed(&serve::chain(&err)),
            }
        }
        ["-h" | "--help" | "help"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[expect(
    clippy::print_stderr,
    reason = "The failure is the command's answer to whoever ran it."
)]
fn failed(problem: &str) -> ExitCode {
    eprintln!("kubaos-weather: {problem}");
    ExitCode::FAILURE
}
