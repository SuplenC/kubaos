//! Asking the services, through `curl` run as a process: Open-Meteo's forecast, air quality and
//! city search, and the official warnings' feeds and files, are plain HTTPS GETs, and curl is
//! already in the closure, so no HTTP library is linked.
//!
//! Each request has a time limit and a size limit ([`Limits`]), follows no redirect, speaks HTTPS
//! alone, and names nothing of the machine or the person: its User-Agent is [`USER_AGENT`], and the
//! only things in its URL are coordinates, a country's name or the words typed into the city
//! search.
//!
//! # Owns
//!
//! - [`Fetch`], what asks a URL for its body, and [`Curl`], the one that runs curl.
//! - The URLs of Open-Meteo's three services ([`forecast_url`], [`air_url`], [`search_url`]).
//!
//! # Not here
//!
//! - Reading the answers: [`crate::forecast`], [`crate::search`], [`crate::warnings`]. The
//!   warnings' URLs: [`crate::warnings::sources`].

use std::fmt;
use std::fmt::Write as _;
use std::io;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;

use crate::forecast::AIR_QUERY;
use crate::forecast::FORECAST_QUERY;

/// What the requests call themselves: a generic client, so nothing names KubaOS, the machine or
/// the person.
pub const USER_AGENT: &str = "weather-client/1.0";

/// The forecast's service.
pub const FORECAST: &str = "https://api.open-meteo.com/v1/forecast";
/// The air quality's service.
pub const AIR: &str = "https://air-quality-api.open-meteo.com/v1/air-quality";
/// The city search's service.
pub const SEARCH: &str = "https://geocoding-api.open-meteo.com/v1/search";

/// The most reaching the service may take, in seconds.
const CONNECT_TIMEOUT: &str = "8";
/// The biggest answer read, in bytes: a week's forecast for one place is about 15 kB, so nine fit
/// many times over.
pub const MAX_BYTES: usize = 2 << 20;

/// How long a request may take and how big its answer may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The biggest answer read, in bytes.
    pub bytes: usize,
    /// The most the request may take, in seconds.
    pub seconds: u32,
}

impl Limits {
    /// An answer about one place: the forecast for nine places answers in well under a second.
    pub const ANSWER: Limits = Limits {
        bytes: MAX_BYTES,
        seconds: 20,
    };
    /// A country's warnings: Germany's feed in a quiet week is over 1 MB, and a stormy one holds
    /// several times as many.
    pub const FEED: Limits = Limits {
        bytes: 16 << 20,
        seconds: 30,
    };
    /// The warnings' areas, read a few times a year: MeteoAlarm's file is about 31 MB.
    pub const FILE: Limits = Limits {
        bytes: 96 << 20,
        seconds: 300,
    };
}

/// The program the curated build runs: curl from the Nix closure, its store path given at build
/// time; a build without it finds `curl` on `PATH`.
const CURL: Option<&str> = option_env!("KUBAOS_WEATHER_CURL");

/// What asks a URL for its body.
pub trait Fetch: Send + Sync {
    /// The body `url` answers with, within `limits`, the service's own refusal included.
    ///
    /// # Errors
    ///
    /// [`FetchError`] when nothing came back that could be read.
    fn get_within(&self, url: &str, limits: Limits) -> Result<Vec<u8>, FetchError>;

    /// The body `url` answers with, within [`Limits::ANSWER`].
    ///
    /// # Errors
    ///
    /// As [`Fetch::get_within`].
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        self.get_within(url, Limits::ANSWER)
    }
}

/// Why a request brought nothing back.
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error("running curl")]
    Spawn(#[source] io::Error),
    /// curl gave up, by its exit code: no network, a name that doesn't resolve, a timeout.
    #[error("curl gave up ({code}): {said}")]
    Curl { code: i32, said: String },
    /// The service answered with an HTTP error and no refusal of its own.
    #[error("HTTP {0}")]
    Status(u16),
    #[error("the answer is over {0} bytes")]
    TooBig(usize),
}

/// curl, run as a process for each request.
pub struct Curl {
    command: Box<dyn Fn() -> Command + Send + Sync>,
}

impl fmt::Debug for Curl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Curl").finish_non_exhaustive()
    }
}

impl Curl {
    /// The curl of the build: the closure's when the package names it, else `PATH`'s.
    #[must_use]
    pub fn system() -> Self {
        Self::at(PathBuf::from(CURL.unwrap_or("curl")))
    }

    /// The curl at `program`.
    #[must_use]
    pub fn at(program: PathBuf) -> Self {
        Self::with(move || Command::new(&program))
    }

    /// The curl `command` makes, for each request: a test's makes its fake, in its sandbox.
    #[must_use]
    pub fn with(command: impl Fn() -> Command + Send + Sync + 'static) -> Self {
        Curl {
            command: Box::new(command),
        }
    }
}

impl Fetch for Curl {
    fn get_within(&self, url: &str, limits: Limits) -> Result<Vec<u8>, FetchError> {
        let mut command = (self.command)();
        command
            .args(["--silent", "--show-error", "--proto", "=https"])
            // A URL is asked as it is: braces and brackets in one from a feed never make it many.
            .arg("--globoff")
            .args([
                "--max-time",
                &limits.seconds.to_string(),
                "--connect-timeout",
                CONNECT_TIMEOUT,
            ])
            .args(["--max-filesize", &limits.bytes.to_string()])
            .args(["--user-agent", USER_AGENT])
            // The status goes last on stderr, so the body on stdout stays the service's own.
            .args(["--write-out", "%{stderr}%{http_code}"])
            .arg("--")
            .arg(url)
            .stdin(Stdio::null());
        let output = command.output().map_err(FetchError::Spawn)?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        let (said, status) = stderr.trim_end().rsplit_once('\n').unwrap_or(("", stderr.trim_end()));
        if !output.status.success() {
            return Err(FetchError::Curl {
                code: output.status.code().unwrap_or(-1),
                said: said.trim().to_owned(),
            });
        }
        if output.stdout.len() > limits.bytes {
            return Err(FetchError::TooBig(limits.bytes));
        }
        let status: u16 = status.trim().parse().unwrap_or(0);
        // The service refuses a bad request with HTTP 400 and `{"error": true, "reason": …}`,
        // which the caller reads.
        let refusal = status == 400 && output.stdout.starts_with(b"{");
        if (200..300).contains(&status) || refusal {
            Ok(output.stdout)
        } else {
            Err(FetchError::Status(status))
        }
    }
}

/// A point to ask the weather of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub latitude: f64,
    pub longitude: f64,
}

impl Point {
    /// Whether `other` is the same place, to a few centimetres.
    pub fn same(self, other: Point) -> bool {
        (self.latitude - other.latitude).abs() < 1e-6 && (self.longitude - other.longitude).abs() < 1e-6
    }
}

/// `latitude=a,b&longitude=c,d`: one request for every point.
fn coordinates(points: &[Point]) -> String {
    let join = |of: fn(&Point) -> f64| {
        points
            .iter()
            .map(|point| format!("{:.5}", of(point)))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "latitude={}&longitude={}",
        join(|point| point.latitude),
        join(|point| point.longitude)
    )
}

/// The forecast's URL for `points`.
pub fn forecast_url(points: &[Point]) -> String {
    format!("{FORECAST}?{}&{FORECAST_QUERY}", coordinates(points))
}

/// The air quality's URL for `points`.
pub fn air_url(points: &[Point]) -> String {
    format!("{AIR}?{}&{AIR_QUERY}", coordinates(points))
}

/// The city search's URL for the words `name`, at most `count` places, named in `language`.
pub fn search_url(name: &str, count: usize, language: &str) -> String {
    format!(
        "{SEARCH}?name={}&count={count}&language={}&format=json",
        escape(name.trim()),
        escape(language)
    )
}

/// `text` with every byte outside URL's unreserved set percent-encoded.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests;
