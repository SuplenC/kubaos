.pragma library

// What the clock card says: the weather's plain data (`services/Weather.qml`, `docs/CONTRACTS.md`,
// "The weather"), the clocks and the picked day put into the words and the symbols `ClockCard`
// draws, in the user's locale. `ClockPopup` feeds it the services; the QML specimen's samples feed
// it the shots' stand-ins, so both draw the card from the same words.
//
// `how` carries what the words are written with: `{ now, here, twelve, timeFormat, dateFormat,
// dayFormat }`, now a Date, here home's offset from UTC in seconds, and the formats `Time`'s.

// Each weather's name, as a card says it.
const CONDITIONS = {
    clear: "Clear",
    fair: "Fair",
    partly: "Partly cloudy",
    overcast: "Overcast",
    fog: "Fog",
    rain: "Rain",
    thunderstorm: "Thunderstorm",
    snow: "Snow",
    hail: "Hail"
};

// A weather's symbol by day and by night: the sky differs for clear, fair and partly cloudy.
const SYMBOLS = {
    clear: ["light_mode", "dark_mode"],
    fair: ["fair_day", "fair_night"],
    partly: ["partly_cloudy_day", "partly_cloudy_night"],
    overcast: ["cloud", "cloud"],
    fog: ["foggy", "foggy"],
    rain: ["rainy", "rainy"],
    thunderstorm: ["thunderstorm", "thunderstorm"],
    snow: ["weather_snowy", "weather_snowy"],
    hail: ["weather_hail", "weather_hail"]
};

// Where the wind blows from, by the eighth of the compass it is nearest.
const COMPASS = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

// The working days left in a month, a message by the count's plural form.
const WORKING = {
    one: "{count} working day",
    other: "{count} working days"
};

// The hours of a day the card shows in its row.
const HOURS = 12;

// `Locale.ShortFormat`, which a JavaScript library can't name: "Wed".
const SHORT = 1;

function condition(weather) {
    return CONDITIONS[weather] ?? "";
}

// `weather`'s symbol at `hour` there: the night's from 19:00 to 06:00.
function symbol(weather, hour) {
    const night = hour < 6 || hour >= 19;
    return (SYMBOLS[weather] ?? SYMBOLS.clear)[night ? 1 : 0];
}

// A reading the service has no value for: a station that didn't report it, the air quality past
// the days it is forecast for.
const NONE = "–";

function number(value) {
    return value === null || value === undefined ? NONE : Qt.locale().toString(value, "f", 0).replace("-", "−");
}

// `readings` as the sky takes them: one the service has none of is left out, so the sky draws the
// weather's usual in its place instead of reading the null as nothing (no visibility, thick fog).
function sky(readings) {
    const out = {};
    for (const key in readings)
        if (readings[key] !== null && readings[key] !== undefined)
            out[key] = readings[key];
    return out;
}

// A temperature, given in °C, as a card says it in `how.units`: "12°", "−2°".
function degrees(value, how) {
    if (value === null || value === undefined)
        return `${NONE}°`;
    const fahrenheit = how?.units?.temperature === "f";
    return `${number(Math.round(fahrenheit ? value * 9 / 5 + 32 : value))}°`;
}

// A wind speed, given in m/s, in `how.units`: "14 km/h".
function speed(value, how) {
    const unit = how?.units?.wind ?? "km/h";
    if (value === null || value === undefined)
        return `${NONE} ${unit}`;
    const factor = unit === "m/s" ? 1 : unit === "mph" ? 3600 / 1609.344 : 3.6;
    return `${number(Math.round(value * factor))} ${unit}`;
}

// The time `ms` reads there, as a Date whose own fields are that place's: `offset` its seconds from
// UTC, `here` home's.
function there(ms, offset, here) {
    return new Date(ms + (offset - here) * 1000);
}

function hourOf(date) {
    return date.getHours() + date.getMinutes() / 60;
}

// `minutes` after midnight as a clock reads them.
function clockOf(minutes, how) {
    if (minutes === null || minutes === undefined)
        return NONE;
    return Qt.formatDateTime(new Date(2000, 0, 1, Math.floor(minutes / 60), minutes % 60), how.timeFormat);
}

// How long ago `ms` was: "2 h ago", "35 min ago".
function age(ms, how) {
    const minutes = Math.max(0, Math.floor((how.now.getTime() - ms) / 60000));
    return minutes < 60 ? `${number(minutes)} min ago` : `${number(Math.floor(minutes / 60))} h ago`;
}

// Home's card: a reading, an old one, none past a day, or no home city.
function homeCard(weather, how) {
    const home = weather.home;
    if (!home)
        return {
            lacks: "city"
        };
    if (weather.reading === "lost")
        return {
            lacks: "connection",
            place: home.name
        };
    return {
        lacks: "",
        place: home.name,
        temperature: degrees(home.temperature, how),
        condition: condition(home.weather),
        high: degrees(home.days[0].high, how),
        low: degrees(home.days[0].low, how),
        age: weather.reading === "aged" ? age(weather.readAt, how) : "",
        hour: hourOf(there(how.now.getTime(), home.offset, how.here)),
        weather: home.weather,
        readings: sky(home.readings),
        seed: 3
    };
}

// The other cities' cards: each extra clock, with its city's weather where there is one. One with
// none still shows its time, on a clear sky for its hour.
function cityCards(clocks, weather, how) {
    return clocks.map((clock, index) => {
        const city = weather.cities.find(each => each.zone === clock.name) ?? null;
        const local = there(how.now.getTime(), clock.offset, how.here);
        return {
            city: clock.label,
            time: Qt.formatDateTime(local, how.timeFormat),
            temperature: city ? degrees(city.temperature, how) : "",
            offset: clock.relative,
            hour: hourOf(local),
            weather: city ? city.weather : "clear",
            readings: city ? sky(city.readings) : ({}),
            seed: index * 5
        };
    });
}

// The picked day beside the month, from the engine's details of it (`kubaos-clock`'s `day`):
// its title, its facts, and home's forecast for it in the week ahead.
function pickedDay(details, today, weather, how) {
    if (!details)
        return null;
    const [y, m, d] = details.date.split("-").map(Number);
    const title = Qt.formatDate(new Date(y, m - 1, d), how.dayFormat);
    const left = details.workingDaysLeft;
    const facts = [
        {
            label: "Week",
            value: number(details.week)
        },
        {
            label: "Day",
            value: `${number(details.dayOfYear)} of ${number(details.daysInYear)}`
        },
        {
            label: "Left",
            value: WORKING[left === 1 ? "one" : "other"].replace("{count}", number(left))
        }
    ];
    if (details.holiday)
        facts.push({
            label: "Holiday",
            value: details.holiday
        });
    const day = weather.home?.days.find(each => each.date === details.date) ?? null;
    return {
        date: details.date,
        title: details.date === today ? `Today, ${title}` : title,
        facts: facts,
        forecast: day ? {
            symbol: symbol(day.weather, 12),
            line: `${degrees(day.high, how)} / ${degrees(day.low, how)} · ${condition(day.weather)}`
        } : null
    };
}

// The clock view: the time, the date, home's card, the cities, the month and the picked day.
function clockView(clocks, weather, month, details, today, how) {
    return {
        time: Qt.formatDateTime(how.now, how.timeFormat),
        date: Qt.formatDateTime(how.now, how.dateFormat),
        home: homeCard(weather, how),
        cities: cityCards(clocks, weather, how),
        month: month,
        picked: pickedDay(details, today, weather, how)
    };
}

// A day's twelve hours: its hour, symbol, temperature and chance of rain.
function hoursOf(city, day, how) {
    return city.days[day].hours.slice(0, HOURS).map((hour, index) => {
        const local = there(hour.at, city.offset, how.here);
        return {
            label: day === 0 && index === 0 ? "Now" : Qt.formatDateTime(local, how.twelve ? "h AP" : "HH"),
            symbol: symbol(hour.weather, local.getHours()),
            temperature: degrees(hour.temperature, how),
            rain: hour.rain === null ? NONE : `${number(hour.rain)}%`
        };
    });
}

// The six tiles: wind, humidity, UV index, air quality, sunrise, sunset.
function tilesOf(city, day, how) {
    const of = city.days[day];
    const r = of.readings;
    const uv = r.uv === null ? "" : r.uv <= 2 ? ", low" : r.uv <= 5 ? ", moderate" : r.uv <= 7 ? ", high" : ", very high";
    const air = r.air === null ? "" : r.air <= 50 ? ", good" : r.air <= 100 ? ", fair" : ", poor";
    const from = r.windFrom === null ? "" : `, ${COMPASS[Math.round(r.windFrom / 45) % 8]}`;
    return [
        {
            symbol: "air",
            value: speed(r.wind, how),
            name: `Wind${from}`
        },
        {
            symbol: "humidity",
            value: `${number(r.humidity === null ? null : Math.round(r.humidity))}%`,
            name: "Humidity"
        },
        {
            symbol: "light_mode",
            value: number(r.uv),
            name: `UV${uv}`
        },
        {
            symbol: "eco",
            value: number(r.air),
            name: `Air${air}`
        },
        {
            symbol: "sunrise",
            value: clockOf(of.sunrise, how),
            name: "Sunrise"
        },
        {
            symbol: "sunset",
            value: clockOf(of.sunset, how),
            name: "Sunset"
        }
    ];
}

// A day, in ms: a time this near now needs no day beside it.
const DAY = 86400000;

// The time `ms` reads on `city`'s clock: "06:00" within a day of now, "Sat 06:00" further off.
function clockThere(ms, city, how) {
    const local = there(ms, city.offset, how.here);
    const time = Qt.formatDateTime(local, how.timeFormat);
    return Math.abs(ms - how.now.getTime()) < DAY ? time : `${Qt.locale().dayName(local.getDay(), SHORT)} ${time}`;
}

// How many lines of the banner's width a warning's words are kept to.
const WARNING_LINES = 3;

// `city`'s official warning as its banner says it: what and until when, then its words and, for
// MeteoAlarm's, the national service, the level and the time of issue its terms ask to be shown
// with it (`credit`); the National Weather Service's names its office. Its banner's `body` is both,
// the words cut to the room there is (`warningBody`). Null with none.
function warningOf(city, how) {
    const warning = city.warning;
    if (!warning)
        return null;
    const until = clockThere(warning.ends, city, how);
    const issued = clockThere(warning.sent, city, how);
    const said = warning.description.replace(/\s+/g, " ").trim();
    const words = said === "" || /[.!?…]( ?[»›]|["'”“’‘»›«‹)\]])*$/.test(said) ? said : `${said}.`;
    let credit;
    if (city.warningsFrom === "nws")
        credit = `${warning.service}.`;
    else if (warning.level === null || warning.level === undefined)
        credit = `${warning.service}, issued ${issued}.`;
    else
        credit = `${warning.service}, level ${warning.level}, issued ${issued}.`;
    return {
        title: `${warning.event} until ${until}`,
        words: words,
        credit: credit
    };
}

// `warning`'s banner body across `width`, `advance` giving the width of some words: its words cut
// to `WARNING_LINES` lines (`cutToLines`), then its credit whole.
function warningBody(warning, width, advance) {
    const words = cutToLines(warning.words, said => linesOf(said, width, advance) <= WARNING_LINES);
    return words === "" ? warning.credit : `${words} ${warning.credit}`;
}

// `words` cut to what `fits` takes: all of them, or up to the end of the last whole sentence that
// fits, or, where the first sentence alone doesn't, up to the last whole word that fits with an
// ellipsis after it, a comma, a colon, a full stop or an ellipsis left at the cut going with it; a
// first word that doesn't fit alone is cut at its last character that does.
function cutToLines(words, fits) {
    if (words === "" || fits(words))
        return words;
    const ends = sentenceEnds(words);
    const sentences = longestFitting(ends.length, count => fits(words.slice(0, ends[count - 1])));
    if (sentences > 0)
        return words.slice(0, ends[sentences - 1]);
    const all = words.split(" ");
    const cut = count => `${all.slice(0, count).join(" ").replace(/[.,;:…]+$/, "")}…`;
    const whole = longestFitting(all.length - 1, count => fits(cut(count)));
    if (whole > 0)
        return cut(whole);
    const letters = Array.from(all[0]);
    const part = count => `${letters.slice(0, count).join("")}…`;
    return part(Math.max(1, longestFitting(letters.length - 1, count => fits(part(count)))));
}

// Where each sentence in `words` ends: after its stop and any quote or bracket closing on it
// (French's guillemet after a space), with a space after them and neither a small letter nor a
// figure after that, so "Max. gusts" and "mind. 10 cm" go on while a capital or a letter of a
// script with no capitals starts a sentence. A full stop ends one only after a word of more than
// three letters and no figure that isn't a shortening, so "ca. 10 cm", "26. Dezember", "St. Gallen"
// and "evtl. Gewitter" go on too: one passed over only makes the cut fall sooner, or at a word.
function sentenceEnds(words) {
    const ends = [];
    for (let at = 0; at < words.length - 1; at++) {
        if (!/[.!?…]/.test(words[at]))
            continue;
        let end = at + 1;
        // French sets its closing guillemet off by a space; one with a word after it opens a quote.
        if (words[end] === " " && /[»›]/.test(words[end + 1] ?? "") && (words[end + 2] ?? " ") === " ")
            end += 2;
        while (CLOSING.test(words[end] ?? ""))
            end++;
        if (words[end] !== " ")
            continue;
        const next = words[end + 1] ?? "";
        if (/[0-9]/.test(next) || next !== next.toUpperCase())
            continue;
        if (words[at] === "." && !endsSentence(words.slice(words.lastIndexOf(" ", at) + 1, at)))
            continue;
        ends.push(end);
    }
    return ends;
}

// A quote or a bracket that closes on a sentence's stop: German and Danish close theirs with « and ‹.
const CLOSING = /["'”“’‘»›«‹)\]]/;

// Whether `word`, standing before a full stop, can end a sentence: more than three letters, no
// figure, and none of the longer shortenings a warning uses. A letter is any character but a
// figure, a space, a mark or a symbol, so every script's count.
function endsSentence(word) {
    const letters = word.replace(NOT_LETTERS, "");
    return !/[0-9]/.test(word) && letters.length > 3 && !SHORTENINGS.includes(letters.toLowerCase());
}

// Shortenings of more than three letters that a full stop follows mid-sentence.
const SHORTENINGS = ["approx", "bzgl", "evtl", "excl", "exkl", "incl", "inkl", "mind", "teilw", "vorr", "zzgl"];

// What isn't a letter, for `endsSentence`.
const NOT_LETTERS = /[\s0-9.,;:!?…()[\]{}"'«»„“”‘’‹›\/\\\-‐–—%°*+=<>&#@_|~^`$€£]/g;

// The most of `count` things that `fits` takes, the fewest first: it takes every number up to some
// and none past it.
function longestFitting(count, fits) {
    let low = 0;
    let high = count;
    while (low < high) {
        const middle = Math.ceil((low + high) / 2);
        if (fits(middle))
            low = middle;
        else
            high = middle - 1;
    }
    return low;
}

// How many lines `words` take across `width`, broken between words as a wrapped text breaks them,
// and a word wider than a line run on over as many as it takes; `advance` gives the width of some
// words.
function linesOf(words, width, advance) {
    let lines = 0;
    let line = "";
    for (const word of words.split(" ")) {
        const longer = line === "" ? word : `${line} ${word}`;
        if (advance(longer) <= width) {
            line = longer;
            continue;
        }
        if (line !== "")
            lines += 1;
        let rest = Array.from(word);
        while (rest.length > 1 && advance(rest.join("")) > width) {
            const taken = Math.max(1, longestFitting(rest.length - 1, count => advance(rest.slice(0, count).join("")) <= width));
            lines += 1;
            rest = rest.slice(taken);
        }
        line = rest.join("");
    }
    return line === "" ? lines : lines + 1;
}

// The quiet line in a warning's place: its country has no warnings the card reads, or they can't
// be reached; empty with nothing to say.
function warningLine(city) {
    switch (city.warnings) {
    case "none":
        return `${city.country} has no official weather warnings we can read.`;
    case "unreachable":
        return "Can't reach the official warnings.";
    default:
        return "";
    }
}

// The credit to MeteoAlarm beside the forecast's, with its terms' disclaimer for its card, its
// first sentence the card's name and the rest its body; null for a city whose warnings come from
// elsewhere.
function warningsCredit(city, weather) {
    const source = weather.source.warnings;
    if (city.warningsFrom !== "meteoalarm" || !source)
        return null;
    const split = source.disclaimer.indexOf(". ");
    return {
        words: `Warnings from ${source.name}`,
        name: `Warnings from ${source.name}: opens ${source.name}'s site`,
        site: source.site,
        tip: split < 0 ? source.disclaimer : source.disclaimer.slice(0, split + 1),
        tipBody: split < 0 ? "" : source.disclaimer.slice(split + 2)
    };
}

// The weather view of `city` on the day `day` days from today.
function weatherView(city, day, weather, how) {
    const of = city.days[day];
    const local = there(how.now.getTime(), city.offset, how.here);
    return {
        name: city.name,
        banner: {
            hour: day === 0 ? hourOf(local) : 13,
            weather: of.weather,
            readings: sky(of.readings),
            seed: 7,
            temperature: degrees(day === 0 ? city.temperature : of.high, how),
            condition: condition(of.weather),
            feels: degrees(of.readings.feels, how),
            high: degrees(of.high, how),
            low: degrees(of.low, how)
        },
        warning: warningOf(city, how),
        warningLine: warningLine(city),
        warningsCredit: warningsCredit(city, weather),
        hours: hoursOf(city, day, how),
        tiles: tilesOf(city, day, how),
        days: city.days.map((each, index) => {
            const [y, m, d] = each.date.split("-").map(Number);
            return {
                name: index === 0 ? "Today" : Qt.locale().dayName(new Date(y, m - 1, d).getDay(), SHORT),
                symbol: symbol(each.weather, 12),
                high: degrees(each.high, how),
                low: degrees(each.low, how)
            };
        }),
        day: day,
        source: `Weather from ${weather.source.weather}, air from ${weather.source.air}`,
        sourceName: `Weather from ${weather.source.weather}, air from ${weather.source.air}: opens ${weather.source.weather}'s site`,
        site: weather.source.site,
        updated: `Updated ${Qt.formatDateTime(new Date(weather.readAt), how.timeFormat)}`
    };
}
