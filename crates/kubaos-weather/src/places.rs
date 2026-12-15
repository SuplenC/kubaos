//! Which places the weather is read for, from the clock's settings: home's city, picked or the time
//! zone's own, and each extra clock's. A zone stands for its city, whose coordinates the city
//! search finds once; until it has, the place waits for that lookup, and a zone the search finds
//! nothing for shows its time with no weather.
//!
//! With the weather off nothing is wanted, so nothing leaves the machine.
//!
//! # Owns
//!
//! - [`Place`], [`Wanted`] and working them out ([`wanted`]).
//!
//! # Not here
//!
//! - The settings: `kubaos_clock::settings`. Asking the search: [`crate::search`]. Keeping what it
//!   found: [`crate::cache`].

use std::collections::BTreeMap;

use kubaos_clock::settings::Settings;
use kubaos_clock::zones::Zones;

use crate::fetch::Point;
use crate::search::Found;

/// What a zone's lookup found: its city, or none when the search had nothing; a zone not in it is
/// still to be looked up.
pub type Lookups = BTreeMap<String, Option<Found>>;

/// Whose a place is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    Home,
    /// An extra clock's, by its zone's IANA name, which the shell finds it by.
    Clock(String),
}

/// A place the weather is read for.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub role: Role,
    pub name: String,
    pub country: String,
    /// Its clock's IANA name.
    pub zone: String,
    pub point: Point,
}

/// A zone whose city is still to be found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lookup {
    /// The zone's IANA name.
    pub zone: String,
    /// Its city's name, as the clock labels it, which the search is asked for.
    pub label: String,
    /// Whether home's city is the one waiting on it.
    pub home: bool,
}

/// The places to read, and the lookups still owed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wanted {
    /// Home's first when it has a place.
    pub places: Vec<Place>,
    pub lookups: Vec<Lookup>,
    /// Home's city by name, whether or not its coordinates are known: the card names it while it
    /// has no reading. Empty with no home city.
    pub home_name: String,
}

impl Wanted {
    /// The points to ask the forecast for, in the order of the places.
    pub fn points(&self) -> Vec<Point> {
        self.places.iter().map(|place| place.point).collect()
    }

    /// Home's place, when it has one.
    pub fn home(&self) -> Option<&Place> {
        self.places.first().filter(|place| place.role == Role::Home)
    }
}

/// The places `settings` want read, the extra clocks' named through `zones`, with the system's
/// zone `system` standing for home when the settings name no home city, and what the search
/// `found` for each zone so far.
pub fn wanted(settings: &Settings, zones: &Zones, system: Option<&str>, found: &Lookups) -> Wanted {
    let mut wanted = Wanted::default();
    if !settings.weather {
        return wanted;
    }
    if let Some(city) = &settings.home_city {
        wanted.home_name.clone_from(&city.name);
        wanted.places.push(Place {
            role: Role::Home,
            name: city.name.clone(),
            country: city.country.clone(),
            zone: city.zone.clone(),
            point: Point {
                latitude: city.latitude,
                longitude: city.longitude,
            },
        });
    } else if let Some(zone) = system
        .and_then(|name| zones.get(name))
        .filter(|zone| has_city(&zone.name))
    {
        wanted.home_name.clone_from(&zone.label);
        match found.get(&zone.name) {
            Some(Some(city)) => {
                wanted.home_name.clone_from(&city.name);
                wanted.places.push(Place {
                    role: Role::Home,
                    name: city.name.clone(),
                    country: city.country.clone(),
                    zone: zone.name.clone(),
                    point: city.point(),
                });
            }
            Some(None) => wanted.home_name.clear(),
            None => wanted.lookups.push(Lookup {
                zone: zone.name,
                label: zone.label,
                home: true,
            }),
        }
    }
    for zone in settings.zones.iter().filter_map(|name| zones.get(name)) {
        match found.get(&zone.name) {
            Some(Some(city)) => wanted.places.push(Place {
                role: Role::Clock(zone.name.clone()),
                name: zone.label,
                country: city.country.clone(),
                zone: zone.name,
                point: city.point(),
            }),
            Some(None) => {}
            None if wanted.lookups.iter().any(|lookup| lookup.zone == zone.name) => {}
            None => wanted.lookups.push(Lookup {
                zone: zone.name,
                label: zone.label,
                home: false,
            }),
        }
    }
    wanted
}

/// Whether the zone `iana` is a place's, which has a city: `UTC` and `Etc/GMT+5` are none.
fn has_city(iana: &str) -> bool {
    iana.contains('/') && !iana.starts_with("Etc/")
}

#[cfg(test)]
mod tests;
