//! The US National Weather Service's answer: the alerts in effect at a point, as GeoJSON, from
//! `api.weather.gov`. The service matches them to the point itself, so no area is looked up here.
//!
//! # Owns
//!
//! - [`Alert`] and reading the answer ([`alerts`]), with the words of each that the card shows
//!   ([`words`]).
//!
//! # Not here
//!
//! - The URL: [`super::sources::nws_url`]. Which alert the card shows: [`super::matching`].

use serde::Deserialize;

use super::meteoalarm::time;

/// One alert in effect at the point.
#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    pub event: String,
    /// What to expect, as [`words`] takes it from its description.
    pub words: String,
    /// The office that issued it, as the service names it (`NWS Seattle WA`).
    pub office: String,
    /// Its severity, 1 (Minor) to 4 (Extreme), to rank alerts by.
    pub rank: u8,
    /// When it was issued, its onset and its end, in ms since the epoch.
    pub sent: i64,
    pub onset: i64,
    pub ends: i64,
}

impl Alert {
    /// Whether it is in force at `now`, in ms since the epoch.
    pub fn in_force(&self, now: i64) -> bool {
        self.onset <= now && now < self.ends
    }
}

#[derive(Deserialize)]
struct Answer {
    features: Vec<Feature>,
}

#[derive(Deserialize)]
struct Feature {
    properties: Properties,
}

#[derive(Deserialize)]
struct Properties {
    #[serde(default)]
    event: String,
    #[serde(default)]
    description: String,
    #[serde(default, rename = "senderName")]
    sender_name: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    status: String,
    #[serde(default, rename = "messageType")]
    message_type: String,
    sent: Option<String>,
    onset: Option<String>,
    effective: Option<String>,
    ends: Option<String>,
    expires: Option<String>,
}

/// Why the answer couldn't be read.
#[derive(Debug, thiserror::Error)]
#[error("reading the National Weather Service's alerts")]
pub struct ReadError(#[source] serde_json::Error);

/// The alerts in the answer `body`; an alert that isn't real (a test or an exercise), a
/// cancellation, or one missing its times is left out.
///
/// # Errors
///
/// [`ReadError`] when the body isn't the service's list of alerts, its refusal included.
pub fn alerts(body: &[u8]) -> Result<Vec<Alert>, ReadError> {
    let answer: Answer = serde_json::from_slice(body).map_err(ReadError)?;
    Ok(answer
        .features
        .into_iter()
        .map(|feature| feature.properties)
        .filter(|alert| alert.status == "Actual" && alert.message_type != "Cancel")
        .filter_map(|alert| {
            let sent = time(alert.sent.as_deref()?)?;
            let onset = alert.onset.or(alert.effective).as_deref().map_or(Some(sent), time)?;
            let ends = time(alert.ends.or(alert.expires).as_deref()?)?;
            Some(Alert {
                rank: rank(&alert.severity),
                words: words(&alert.description),
                event: alert.event,
                office: alert.sender_name,
                sent,
                onset,
                ends,
            })
        })
        .collect())
}

/// What an alert's `description` says to expect. In the service's usual layout of bullets
/// (`* WHAT...`, `* WHERE...`, `* WHEN...`) it is the WHAT paragraph without its label, since the
/// card already shows the place and the time. A description bulleted some other way, as storm and
/// fire warnings are (`* Tornado Warning for...`, `* WINDS...`), is its words as they are, less any
/// WHERE and WHEN paragraph, each of which runs to the next bullet or blank line; so is one with
/// no bullets.
pub fn words(description: &str) -> String {
    let bullet = |line: &str| line.trim_start().starts_with("* ");
    let labelled = |line: &str, label: &str| line.trim_start().starts_with(label);
    if description.lines().any(|line| labelled(line, "* WHAT")) {
        let mut lines = description.lines().skip_while(|line| !labelled(line, "* WHAT"));
        let first = lines.next().unwrap_or_default();
        let first = first.trim_start().trim_start_matches("* WHAT").trim_start_matches('.');
        return std::iter::once(first)
            .chain(lines.take_while(|line| !bullet(line)))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_owned();
    }
    let mut dropping = false;
    let mut kept: Vec<&str> = Vec::new();
    for line in description.lines() {
        if bullet(line) {
            dropping = labelled(line, "* WHERE") || labelled(line, "* WHEN");
        } else if line.trim().is_empty() {
            dropping = false;
        }
        let blank_again = line.trim().is_empty() && kept.last().is_some_and(|last| last.trim().is_empty());
        if !dropping && !blank_again {
            kept.push(line);
        }
    }
    kept.join("\n").trim().to_owned()
}

/// How severe a CAP severity is, Unknown least.
fn rank(severity: &str) -> u8 {
    match severity {
        "Minor" => 1,
        "Moderate" => 2,
        "Severe" => 3,
        "Extreme" => 4,
        _ => 0,
    }
}

#[cfg(test)]
mod tests;
