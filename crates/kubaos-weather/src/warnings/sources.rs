//! Where a place's official warnings come from, by its time zone: MeteoAlarm's feed of its country
//! for the countries MeteoAlarm's members serve, the US National Weather Service for the United
//! States and its territories, and none anywhere else. A place's zone is the city search's, a
//! country's own (`Europe/Copenhagen`, never the zone it links to), so it names the country.
//!
//! The national services' short names are the ones MeteoAlarm's list of its members gives
//! (<https://meteoalarm.org/en/live/page/warning-providers>); its terms ask that the member's name
//! is shown with each warning of a single country.
//!
//! # Owns
//!
//! - [`Source`], [`Country`] and [`Matched`], the zones' countries ([`of_zone`]), and the URLs
//!   asked ([`feed_url`], [`nws_url`], [`HUB`]).
//!
//! # Not here
//!
//! - Reading the answers: [`super::meteoalarm`], [`super::nws`], [`super::areas`].

use crate::fetch::Point;

/// MeteoAlarm's feeds: one Atom feed a country, named by its slug.
pub const FEEDS: &str = "https://feeds.meteoalarm.org/feeds/meteoalarm-legacy-atom-";
/// MeteoAlarm's Redistribution Hub, as the content API behind its site serves the page: it links
/// the newest file of the areas' shapes, whose name carries its date.
pub const HUB: &str = "https://cms-visualization.meteoalarm.org/api/v1/content-pages/redistribution-hub?locale=en";
/// The only host a file the hub links may be read from: MeteoAlarm's documents' repository.
pub const FILES: &str = "https://gitlab.com/meteoalarm-pm-group/documents/";
/// MeteoAlarm's site, which its terms ask every redistributing application to link.
pub const METEOALARM_SITE: &str = "https://meteoalarm.org";
/// The National Weather Service's alerts in effect at a point.
pub const NWS: &str = "https://api.weather.gov/alerts/active";

/// How a country's warnings are matched to a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matched {
    /// By the areas they name (`EMMA_ID`), whose shapes MeteoAlarm's file holds: a place in none of
    /// its country's areas can't be matched.
    Areas,
    /// By the polygon each warning carries, as the United Kingdom's do.
    Polygons,
}

/// A country MeteoAlarm serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Country {
    /// Its two letters, as MeteoAlarm's areas name it.
    pub code: &'static str,
    /// Its feed's slug.
    pub feed: &'static str,
    /// Its national service's short name, shown with each warning.
    pub service: &'static str,
    pub matched: Matched,
}

/// Where a place's warnings come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    MeteoAlarm(Country),
    Nws,
}

impl Source {
    /// The name the shell's contract gives it.
    pub fn name(self) -> &'static str {
        match self {
            Source::MeteoAlarm(_) => "meteoalarm",
            Source::Nws => "nws",
        }
    }
}

const fn areas(code: &'static str, feed: &'static str, service: &'static str) -> Country {
    Country {
        code,
        feed,
        service,
        matched: Matched::Areas,
    }
}

/// MeteoAlarm's countries. Where two services share a country (Bosnia and Herzegovina, Norway, the
/// United Kingdom), the service is the first the list names, unless the warning's sender is
/// another's ([`service_of_sender`]).
pub const COUNTRIES: &[Country] = &[
    areas("AD", "andorra", "SMN"),
    areas("AT", "austria", "GeoSphere Austria"),
    areas("BA", "bosnia-herzegovina", "FHMZ"),
    areas("BE", "belgium", "IRM/KMI"),
    areas("BG", "bulgaria", "NIMH"),
    areas("CH", "switzerland", "MeteoSwiss"),
    areas("CY", "cyprus", "CYMET"),
    areas("CZ", "czechia", "CHMI"),
    areas("DE", "germany", "DWD"),
    areas("DK", "denmark", "DMI"),
    areas("EE", "estonia", "ESTEA"),
    areas("ES", "spain", "AEMET"),
    areas("FI", "finland", "FMI"),
    areas("FR", "france", "Météo-France"),
    areas("GR", "greece", "HNMS"),
    areas("HR", "croatia", "DHMZ"),
    areas("HU", "hungary", "HungaroMet"),
    areas("IE", "ireland", "Met Éireann"),
    areas("IL", "israel", "IMS"),
    areas("IS", "iceland", "IMO"),
    areas("IT", "italy", "MeteoAM"),
    areas("LT", "lithuania", "LHMT"),
    areas("LU", "luxembourg", "MeteoLux"),
    areas("LV", "latvia", "LVĢMC"),
    areas("MD", "moldova", "AMM"),
    areas("ME", "montenegro", "ZHMS"),
    areas("MK", "republic-of-north-macedonia", "HMS"),
    areas("MT", "malta", "MAMO"),
    areas("NL", "netherlands", "KNMI"),
    areas("NO", "norway", "MET Norway"),
    areas("PL", "poland", "IMGW"),
    areas("PT", "portugal", "IPMA"),
    areas("RO", "romania", "ANM"),
    areas("RS", "serbia", "RHMZ"),
    areas("SE", "sweden", "SMHI"),
    areas("SI", "slovenia", "ARSO"),
    areas("SK", "slovakia", "SHMÚ"),
    areas("UA", "ukraine", "UHMC"),
    Country {
        code: "UK",
        feed: "united-kingdom",
        service: "Met Office",
        matched: Matched::Polygons,
    },
];

/// The second services of a shared country, by the host their warnings name as sender.
const SENDERS: &[(&str, &str)] = &[
    ("rhmzrs.com", "RHMZ RS"),
    ("nve.no", "NVE"),
    ("environment-agency.gov.uk", "Environment Agency"),
    ("naturalresources.wales", "NRW"),
    ("sepa.org.uk", "SEPA"),
];

/// The zones of MeteoAlarm's countries, as the system's `zone.tab` lists them with the old names
/// still in use, and the US National Weather Service's.
const ZONES: &[(&str, &str)] = &[
    ("Europe/Andorra", "AD"),
    ("Europe/Vienna", "AT"),
    ("Europe/Sarajevo", "BA"),
    ("Europe/Brussels", "BE"),
    ("Europe/Sofia", "BG"),
    ("Europe/Zurich", "CH"),
    ("Asia/Famagusta", "CY"),
    ("Asia/Nicosia", "CY"),
    ("Europe/Nicosia", "CY"),
    ("Europe/Prague", "CZ"),
    ("Europe/Berlin", "DE"),
    ("Europe/Busingen", "DE"),
    ("Europe/Copenhagen", "DK"),
    ("Europe/Tallinn", "EE"),
    ("Africa/Ceuta", "ES"),
    ("Atlantic/Canary", "ES"),
    ("Europe/Madrid", "ES"),
    ("Europe/Helsinki", "FI"),
    ("Europe/Paris", "FR"),
    ("Europe/Athens", "GR"),
    ("Europe/Zagreb", "HR"),
    ("Europe/Budapest", "HU"),
    ("Europe/Dublin", "IE"),
    ("Asia/Jerusalem", "IL"),
    ("Asia/Tel_Aviv", "IL"),
    ("Atlantic/Reykjavik", "IS"),
    ("Europe/Rome", "IT"),
    ("Europe/Vilnius", "LT"),
    ("Europe/Luxembourg", "LU"),
    ("Europe/Riga", "LV"),
    ("Europe/Chisinau", "MD"),
    ("Europe/Podgorica", "ME"),
    ("Europe/Skopje", "MK"),
    ("Europe/Malta", "MT"),
    ("Europe/Amsterdam", "NL"),
    ("Europe/Oslo", "NO"),
    ("Europe/Warsaw", "PL"),
    ("Atlantic/Azores", "PT"),
    ("Atlantic/Madeira", "PT"),
    ("Europe/Lisbon", "PT"),
    ("Europe/Bucharest", "RO"),
    ("Europe/Belgrade", "RS"),
    ("Europe/Stockholm", "SE"),
    ("Europe/Ljubljana", "SI"),
    ("Europe/Bratislava", "SK"),
    ("Europe/Kyiv", "UA"),
    ("Europe/Kiev", "UA"),
    ("Europe/Simferopol", "UA"),
    ("Europe/Uzhgorod", "UA"),
    ("Europe/Zaporozhye", "UA"),
    ("Europe/London", "UK"),
    ("Europe/Belfast", "UK"),
];

/// The zones the National Weather Service warns for: the United States' and its territories'.
const NWS_ZONES: &[&str] = &[
    "America/Adak",
    "America/Anchorage",
    "America/Boise",
    "America/Chicago",
    "America/Denver",
    "America/Detroit",
    "America/Indiana/Indianapolis",
    "America/Indiana/Knox",
    "America/Indiana/Marengo",
    "America/Indiana/Petersburg",
    "America/Indiana/Tell_City",
    "America/Indiana/Vevay",
    "America/Indiana/Vincennes",
    "America/Indiana/Winamac",
    "America/Indianapolis",
    "America/Juneau",
    "America/Kentucky/Louisville",
    "America/Kentucky/Monticello",
    "America/Los_Angeles",
    "America/Louisville",
    "America/Menominee",
    "America/Metlakatla",
    "America/New_York",
    "America/Nome",
    "America/North_Dakota/Beulah",
    "America/North_Dakota/Center",
    "America/North_Dakota/New_Salem",
    "America/Phoenix",
    "America/Puerto_Rico",
    "America/Sitka",
    "America/St_Thomas",
    "America/Yakutat",
    "Pacific/Guam",
    "Pacific/Honolulu",
    "Pacific/Pago_Pago",
    "Pacific/Saipan",
];

/// Where the warnings of a place in the zone `zone`, by its IANA name, come from; none where no
/// source is read.
pub fn of_zone(zone: &str) -> Option<Source> {
    if NWS_ZONES.contains(&zone) {
        return Some(Source::Nws);
    }
    let code = ZONES.iter().find(|(name, _)| *name == zone)?.1;
    COUNTRIES
        .iter()
        .find(|country| country.code == code)
        .map(|country| Source::MeteoAlarm(*country))
}

/// The service a warning of `country` comes from, by its `sender`: a second service of a shared
/// country by its host, else the country's own.
pub fn service_of_sender(country: &Country, sender: &str) -> &'static str {
    SENDERS
        .iter()
        .find(|(host, _)| sender.contains(host))
        .map_or(country.service, |(_, service)| service)
}

/// `country`'s feed.
pub fn feed_url(country: &Country) -> String {
    format!("{FEEDS}{}", country.feed)
}

/// The National Weather Service's alerts in effect at `point`, which it reads to four places.
pub fn nws_url(point: Point) -> String {
    format!("{NWS}?point={:.4},{:.4}", point.latitude, point.longitude)
}

#[cfg(test)]
mod tests;
