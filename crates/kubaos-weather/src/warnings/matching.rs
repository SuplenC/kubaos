//! Which warning the card shows for a place: of those in force now that cover it, the highest
//! level, then the soonest to end.
//!
//! # Owns
//!
//! - Matching a feed's entries to a place ([`entries_for`]), and picking the one shown from
//!   MeteoAlarm's ([`pick_meteoalarm`]) and the National Weather Service's ([`pick_nws`]).
//!
//! # Not here
//!
//! - Reading the answers: [`super::meteoalarm`], [`super::nws`]. A place's areas: [`super::areas`].

use std::collections::BTreeMap;

use super::Warning;
use super::areas;
use super::meteoalarm::Alert;
use super::meteoalarm::Entry;
use super::nws;
use super::sources;
use super::sources::Country;
use crate::fetch::Point;

/// The CAP documents of the `entries` in force at `now` that cover `point`, by its areas
/// `areas` or by the polygon an entry carries, each once, with the soonest end among its entries.
pub fn entries_for<'a>(entries: &'a [Entry], areas: &[String], point: Point, now: i64) -> Vec<&'a Entry> {
    let mut by_document: BTreeMap<&str, &Entry> = BTreeMap::new();
    for entry in entries.iter().filter(|entry| entry.in_force(now)) {
        let by_area = entry.areas.iter().any(|area| areas.contains(area));
        let by_polygon = entry.polygons.iter().any(|ring| areas::ring_holds(ring, point));
        if !(by_area || by_polygon) {
            continue;
        }
        by_document
            .entry(&entry.document)
            .and_modify(|kept| {
                if entry.expires < kept.expires {
                    *kept = entry;
                }
            })
            .or_insert(entry);
    }
    by_document.into_values().collect()
}

/// The warning shown from MeteoAlarm's `found`, each entry with its CAP document, in `language`:
/// the highest level, then the soonest to end; none when there are none.
pub fn pick_meteoalarm(found: &[(&Entry, &Alert)], country: &Country, language: &str) -> Option<Warning> {
    let (entry, alert) = found
        .iter()
        .max_by_key(|(entry, alert)| (alert.level().unwrap_or(0), -entry.expires))?;
    let info = alert.info_in(language);
    Some(Warning {
        event: info.map_or_else(|| entry.event.clone(), |info| info.event.clone()),
        description: info.map(|info| info.description.clone()).unwrap_or_default(),
        service: sources::service_of_sender(country, &alert.sender).to_owned(),
        level: alert.level(),
        sent: alert.sent,
        ends: entry.expires,
    })
}

/// The warning shown from the National Weather Service's `alerts` at `now`: the most severe in
/// force, then the soonest to end; none when there are none.
pub fn pick_nws(alerts: &[nws::Alert], now: i64) -> Option<Warning> {
    let alert = alerts
        .iter()
        .filter(|alert| alert.in_force(now))
        .max_by_key(|alert| (alert.rank, -alert.ends))?;
    Some(Warning {
        event: alert.event.clone(),
        description: String::new(),
        service: alert.office.clone(),
        level: None,
        sent: alert.sent,
        ends: alert.ends,
    })
}

#[cfg(test)]
mod tests;
