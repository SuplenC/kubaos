//! Which warning the card shows for a place: of those in force now that cover it, the highest
//! level, then the soonest to end.
//!
//! How a warning's area is given is the warning's own choice, not its country's: some give a
//! polygon, some the `EMMA_ID` of an area MeteoAlarm's file has the shape of, some both, as two
//! entries of the one area. An area with a polygon is placed by it, the warning's own outline,
//! however its `EMMA_ID` would place it; one with only `EMMA_ID`s by the file's shapes; one with
//! neither, or whose areas the file has no shape for, can't be placed, and is never taken as
//! another area's.
//!
//! # Owns
//!
//! - Matching a feed's entries to a place ([`matched`], [`needs_areas`], [`Placed`]), and picking
//!   the one shown from MeteoAlarm's ([`pick_meteoalarm`]) and the National Weather Service's
//!   ([`pick_nws`]).
//!
//! # Not here
//!
//! - Reading the answers: [`super::meteoalarm`], [`super::nws`]. A place's areas: [`super::areas`].

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use super::Warning;
use super::areas;
use super::meteoalarm::Alert;
use super::meteoalarm::Entry;
use super::meteoalarm::Info;
use super::nws;
use super::sources;
use super::sources::Country;
use crate::fetch::Point;

/// Where MeteoAlarm's file of areas puts a place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Placed {
    /// The `EMMA_ID`s of the place's country's areas that hold it.
    pub inside: Vec<String>,
    /// The `EMMA_ID` of every area the file has the shape of.
    pub held: BTreeSet<String>,
}

/// The entries of a feed that hold for a place.
#[derive(Debug, Default, PartialEq)]
pub struct Matched<'a> {
    /// The entries in force that cover it, one for each info block of a CAP document, with the
    /// soonest end among them.
    pub held: Vec<&'a Entry>,
    /// Whether a warning in force can't be placed: it gives no area, or only areas the file has no
    /// shape for, so it may or may not cover the place.
    pub unplaced: bool,
}

/// Whether placing the `entries` in force at `now` needs MeteoAlarm's file of areas: an area of
/// one is given by `EMMA_ID` alone.
pub fn needs_areas(entries: &[Entry], now: i64) -> bool {
    by_area(entries, now)
        .values()
        .any(|entries| polygons(entries).next().is_none() && codes(entries).next().is_some())
}

/// The `entries` in force at `now` that cover `point`, each CAP area placed by its polygon when it
/// has one and else by its `EMMA_ID`s through `placed`, the file's word on the point (none while
/// the file isn't needed or can't be had: those areas are then unplaced).
pub fn matched<'a>(entries: &'a [Entry], point: Point, placed: Option<&Placed>, now: i64) -> Matched<'a> {
    let mut by_block: BTreeMap<(&str, usize), &Entry> = BTreeMap::new();
    let mut unplaced = false;
    for entries in by_area(entries, now).into_values() {
        let holds = if polygons(&entries).next().is_some() {
            polygons(&entries).any(|ring| areas::ring_holds(ring, point))
        } else {
            let codes: Vec<&String> = codes(&entries).collect();
            match placed {
                _ if codes.is_empty() => {
                    unplaced = true;
                    false
                }
                Some(placed) if codes.iter().any(|code| placed.inside.contains(code)) => true,
                Some(placed) if codes.iter().all(|code| placed.held.contains(*code)) => false,
                _ => {
                    unplaced = true;
                    false
                }
            }
        };
        if !holds {
            continue;
        }
        for entry in entries {
            by_block
                .entry((&entry.document, entry.info))
                .and_modify(|kept| {
                    if entry.expires < kept.expires {
                        *kept = entry;
                    }
                })
                .or_insert(entry);
        }
    }
    Matched {
        held: by_block.into_values().collect(),
        unplaced,
    }
}

/// The `entries` in force at `now`, by the CAP area each stands for.
fn by_area(entries: &[Entry], now: i64) -> BTreeMap<&str, Vec<&Entry>> {
    let mut areas: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    for entry in entries.iter().filter(|entry| entry.in_force(now)) {
        areas.entry(&entry.area).or_default().push(entry);
    }
    areas
}

fn polygons<'a>(entries: &'a [&'a Entry]) -> impl Iterator<Item = &'a Vec<(f64, f64)>> {
    entries.iter().flat_map(|entry| &entry.polygons)
}

fn codes<'a>(entries: &'a [&'a Entry]) -> impl Iterator<Item = &'a String> {
    entries.iter().flat_map(|entry| &entry.areas)
}

/// The warning shown from MeteoAlarm's `found`, each entry with its CAP document, in `language`:
/// of those that are warnings (not green, level 1), the highest level, then the soonest to end;
/// none when there are none. Each entry's level, times and words are those of the info block it
/// names.
pub fn pick_meteoalarm(found: &[(&Entry, &Alert)], country: &Country, language: &str) -> Option<Warning> {
    let (entry, alert, block) = found
        .iter()
        .map(|(entry, alert)| (*entry, *alert, alert.block(entry.info)))
        .filter(|(_, _, block)| !block.is_some_and(Info::green))
        .max_by_key(|(entry, _, block)| (block.and_then(|block| block.level).unwrap_or(0), -entry.expires))?;
    let words = alert.words(entry.info, language);
    Some(Warning {
        event: words
            .map(|words| words.event.clone())
            .filter(|event| !event.is_empty())
            .unwrap_or_else(|| entry.event.clone()),
        description: words.map(|words| words.description.clone()).unwrap_or_default(),
        service: sources::service_of_sender(country, &alert.sender).to_owned(),
        level: block.and_then(|block| block.level),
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
        description: alert.words.clone(),
        service: alert.office.clone(),
        level: None,
        sent: alert.sent,
        ends: alert.ends,
    })
}

#[cfg(test)]
mod tests;
