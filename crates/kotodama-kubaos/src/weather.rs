//! "Home city…" in the menu: the city whose weather the clock card and the bar show. Its list
//! starts on the time zone's own city, the default, and the city picked now; what is typed is
//! searched for as it is typed, through the weather's city search (`kubaos_weather::search`), and
//! each place found is a choice, told apart from its namesakes by its region and country. The list
//! filters itself (`ToExtension::FilterView`).
//!
//! The search runs on a thread of its own: the menu's keystrokes come quicker than the network
//! answers, so it waits for the typing to settle, searches for the last words only, and hands the
//! places back to the loop, which shows them if they are still for what the list reads. Only the
//! words typed leave the machine.
//!
//! A choice writes `[home_city]` into the clock settings (`kubaos_clock::settings`), which the
//! weather service reads at once; the time zone's choice takes it out.
//!
//! # Owns
//!
//! - The Item, the list and its choices, the search thread, and what a choice writes.
//!
//! # Not here
//!
//! - Asking the service and reading its answer: `kubaos_weather::search`. The settings file:
//!   `kubaos_clock::settings`. The Weather on and off, the bar's and the units: registry actions in
//!   `config/kotodama/kubaos.toml`.

use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use jiff::tz::TimeZone;
use kotodama_extension::Chain;
use kotodama_protocol::Action;
use kotodama_protocol::Item;
use kotodama_protocol::ItemKind;
use kotodama_protocol::NamespacedKind;
use kotodama_protocol::View;
use kotodama_protocol::ViewContent;
use kubaos_clock::settings;
use kubaos_clock::settings::HomeCity;
use kubaos_clock::settings::Settings;
use kubaos_clock::zones;
use kubaos_weather::fetch::Fetch;
use kubaos_weather::search;
use kubaos_weather::search::Found;

use crate::toggles::Ran;

/// The Item kind of "Home city…".
pub const KIND: &str = "kubaos.home-city";
/// The Item kind of a choice in its list.
pub const CHOICE_KIND: &str = "kubaos.home-city-choice";
/// "Home city…"'s id, which `hide` names it by.
pub const ID: &str = "clock-home-city";
/// "Home city…"'s Action, which opens the list.
pub const PICK: &str = "pick";
/// A choice's one Action.
pub const CHOOSE: &str = "choose";

/// The list's View id; each choice's id is this, `:`, and the choice.
const VIEW: &str = "clock-home-city";
/// The time zone's own city's choice.
const AUTO: &str = "auto";
/// The fewest letters worth a search: the service finds nothing for one.
const SHORTEST: usize = 2;
/// How long the typing stays still before its words are searched for.
const SETTLE: Duration = Duration::from_millis(300);

const ICON: &str = "weather-few-clouds";
const KEYWORDS: [&str; 6] = ["date & time", "weather", "city", "location", "home", "forecast"];

/// "Home city…"'s id, kept from the registry's.
pub fn ids() -> [&'static str; 1] {
    [ID]
}

fn kind(name: &str) -> ItemKind {
    ItemKind::Namespaced(NamespacedKind::new(name).expect("the Extension's kinds are valid"))
}

/// What the search came to for some words: the places, or why there are none.
pub type Answer = Result<Vec<Found>, String>;

/// Searches off the loop: the last words handed to it once the typing settles, each answer handed
/// to `done` with its words.
#[derive(Debug)]
pub struct Searcher {
    words: Sender<String>,
}

impl Searcher {
    /// A searcher asking through `fetch`.
    pub fn start(fetch: Arc<dyn Fetch>, done: impl Fn(String, Answer) + Send + 'static) -> Self {
        let (words, typed) = mpsc::channel::<String>();
        thread::spawn(move || {
            while let Ok(mut last) = typed.recv() {
                loop {
                    match typed.recv_timeout(SETTLE) {
                        Ok(newer) => last = newer,
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
                let answer =
                    search::search(fetch.as_ref(), &last, search::MENU_COUNT).map_err(|err| Chain(&err).to_string());
                done(last, answer);
            }
        });
        Searcher { words }
    }

    fn search(&self, words: &str) {
        let _ = self.words.send(words.to_owned());
    }
}

/// What the list shows for the words typed.
#[derive(Clone, Debug, PartialEq)]
enum Search {
    /// Too few letters to search for.
    Idle,
    /// Asked; the places are on their way.
    Waiting,
    Found(Vec<Found>),
    Failed(String),
}

/// "Home city…", its list as typed, and the settings a choice is written to.
#[derive(Debug, Default)]
pub struct HomeCities {
    /// The clock settings' file, if there is a home for it.
    settings: Option<PathBuf>,
    /// The system's time zone, whose city is home's by default.
    system: Option<String>,
    searcher: Option<Searcher>,
    /// What the list reads, trimmed.
    typed: String,
    search: Option<Search>,
}

impl HomeCities {
    /// Home cities written to the settings at `settings`, the system's time zone `system`
    /// standing for home by default, searched for through `searcher`.
    #[must_use]
    pub fn new(settings: Option<PathBuf>, system: Option<String>, searcher: Option<Searcher>) -> Self {
        HomeCities {
            settings,
            system,
            searcher,
            typed: String::new(),
            search: None,
        }
    }

    /// The system's time zone by its IANA name, as `/etc/localtime` has it now.
    pub fn system_zone() -> Option<String> {
        TimeZone::try_system()
            .ok()
            .and_then(|zone| zone.iana_name().map(str::to_owned))
    }

    fn picked(&self) -> Option<HomeCity> {
        let path = self.settings.as_deref()?;
        Settings::load(path).ok()?.home_city
    }

    /// The time zone's own city's name, or none for a zone with no city (UTC).
    fn zone_city(&self) -> Option<String> {
        self.system
            .as_deref()
            .filter(|zone| zone.contains('/') && !zone.starts_with("Etc/"))
            .map(zones::city)
    }

    /// "Time zone's (Warsaw)".
    fn auto_title(&self) -> String {
        match self.zone_city() {
            Some(city) => format!("Time zone's ({city})"),
            None => "Time zone's".to_owned(),
        }
    }

    /// "Home city…", its subtitle the city now.
    pub fn item(&self) -> Item {
        let now = self.picked().map_or_else(
            || self.auto_title(),
            |city| place(&city.name, &city.region, &city.country),
        );
        Item {
            id: ID.to_owned(),
            kind: kind(KIND),
            identity: None,
            title: "Home city…".to_owned(),
            subtitle: Some(format!("{now} · Whose weather the clock and the bar show")),
            icon: Some(ICON.to_owned()),
            names: vec!["home-city".to_owned()],
            keywords: KEYWORDS.map(str::to_owned).to_vec(),
            hidden: false,
            app_only: false,
            weak_keywords: Vec::new(),
            yields: false,
            actions: vec![Action::new(PICK, "Pick a city")],
        }
    }

    /// Opens the list, on nothing typed.
    pub fn open(&mut self) -> Ran {
        self.typed.clear();
        self.search = Some(Search::Idle);
        Ran::Push(self.view())
    }

    /// The list `view` as `text` reads, when it is this one; words worth a search are handed to
    /// the searcher, and the list says it waits for them.
    pub fn filter(&mut self, view: &str, text: &str) -> Option<View> {
        if view != VIEW {
            return None;
        }
        let typed = text.trim();
        if typed != self.typed || self.search.is_none() {
            typed.clone_into(&mut self.typed);
            self.search = Some(if typed.chars().count() < SHORTEST {
                Search::Idle
            } else if let Some(searcher) = &self.searcher {
                searcher.search(typed);
                Search::Waiting
            } else {
                Search::Failed("there's no way to search here".to_owned())
            });
        }
        Some(self.view())
    }

    /// Takes the searcher's `answer` for `words`: the list again, when it still reads them.
    pub fn found(&mut self, words: &str, answer: Answer) -> Option<View> {
        if self.search.is_none() || words != self.typed {
            return None;
        }
        self.search = Some(match answer {
            Ok(places) => Search::Found(places),
            Err(err) => Search::Failed(err),
        });
        Some(self.view())
    }

    fn view(&self) -> View {
        let mut items = Vec::new();
        let picked = self.picked();
        let title = match self.search.as_ref().unwrap_or(&Search::Idle) {
            Search::Idle => {
                let auto_now = if picked.is_none() { "Now · " } else { "" };
                items.push(choice(
                    AUTO,
                    self.auto_title(),
                    format!("{auto_now}Follows the time zone"),
                ));
                if let Some(city) = &picked {
                    items.push(choice(
                        &point(city.latitude, city.longitude),
                        city.name.clone(),
                        format!("Now · {}", place("", &city.region, &city.country)),
                    ));
                }
                "Home city: type a city's name".to_owned()
            }
            Search::Waiting => format!("Home city: searching for “{}”…", self.typed),
            Search::Found(places) if places.is_empty() => format!("Home city: no place called “{}”", self.typed),
            Search::Found(places) => {
                items.extend(places.iter().map(|found| {
                    choice(
                        &point(found.latitude, found.longitude),
                        found.name.clone(),
                        place("", &found.region, &found.country),
                    )
                }));
                "Home city".to_owned()
            }
            Search::Failed(err) => format!("Home city: can't search now ({err})"),
        };
        View {
            id: VIEW.to_owned(),
            title,
            content: ViewContent::List {
                items,
                filters_itself: true,
            },
        }
    }

    /// Runs the choice `id`: the time zone's city, or a place the list shows.
    ///
    /// # Errors
    ///
    /// When the choice isn't one the list shows, or the settings can't be written.
    pub fn choose(&mut self, id: &str, action: &str) -> Result<Ran, String> {
        if action != CHOOSE {
            return Err(format!("`{id}` has no Action `{action}`"));
        }
        let choice = id
            .strip_prefix(VIEW)
            .and_then(|rest| rest.strip_prefix(':'))
            .ok_or_else(|| format!("`{id}` isn't a home city"))?;
        let path = self
            .settings
            .clone()
            .ok_or("There's no home folder to keep the setting in")?;
        if choice == AUTO {
            settings::set(&path, "home-city", AUTO, &settings::countries(path.parent()).0)
                .map_err(|err| Chain(&err).to_string())?;
        } else {
            let city = self.city(choice).ok_or("That place is no longer in the list")?;
            write(&path, &city)?;
        }
        Ok(Ran::Pop(VIEW.to_owned()))
    }

    /// The city whose choice is `choice`: a place found, or the one picked now.
    fn city(&self, choice: &str) -> Option<HomeCity> {
        if let Some(Search::Found(places)) = &self.search
            && let Some(found) = places
                .iter()
                .find(|found| point(found.latitude, found.longitude) == choice)
        {
            return Some(HomeCity {
                name: found.name.clone(),
                region: found.region.clone(),
                country: found.country.clone(),
                latitude: found.latitude,
                longitude: found.longitude,
                zone: found.zone.clone(),
            });
        }
        self.picked()
            .filter(|city| point(city.latitude, city.longitude) == choice)
    }
}

fn write(path: &Path, city: &HomeCity) -> Result<(), String> {
    settings::set_home_city(path, city).map_err(|err| Chain(&err).to_string())
}

/// A place's choice in the list.
fn choice(choice: &str, title: String, subtitle: String) -> Item {
    Item {
        id: format!("{VIEW}:{choice}"),
        kind: kind(CHOICE_KIND),
        identity: None,
        title,
        subtitle: Some(subtitle).filter(|subtitle| !subtitle.is_empty()),
        icon: Some(ICON.to_owned()),
        names: Vec::new(),
        keywords: Vec::new(),
        hidden: false,
        app_only: false,
        weak_keywords: Vec::new(),
        yields: false,
        actions: vec![Action::new(CHOOSE, "Make it home")],
    }
}

/// A place's point as its choice names it.
fn point(latitude: f64, longitude: f64) -> String {
    format!("{latitude:.5},{longitude:.5}")
}

/// "Berlin, Land Berlin, Germany", leaving out what is empty or says the name again.
fn place(name: &str, region: &str, country: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in [name, region, country] {
        if !part.is_empty() && !parts.contains(&part) {
            parts.push(part);
        }
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests;
