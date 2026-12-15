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

function number(value) {
    return Qt.locale().toString(value, "f", 0).replace("-", "−");
}

// A temperature as a card says it: "12°", "−2°".
function degrees(value) {
    return `${number(Math.round(value))}°`;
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
        temperature: degrees(home.temperature),
        condition: condition(home.weather),
        high: degrees(home.days[0].high),
        low: degrees(home.days[0].low),
        age: weather.reading === "aged" ? age(weather.readAt, how) : "",
        hour: hourOf(there(how.now.getTime(), home.offset, how.here)),
        weather: home.weather,
        readings: home.readings,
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
            temperature: city ? degrees(city.temperature) : "",
            offset: clock.relative,
            hour: hourOf(local),
            weather: city ? city.weather : "clear",
            readings: city ? city.readings : ({}),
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
            line: `${degrees(day.high)} / ${degrees(day.low)} · ${condition(day.weather)}`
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
            temperature: degrees(hour.temperature),
            rain: `${number(hour.rain)}%`
        };
    });
}

// The six tiles: wind, humidity, UV index, air quality, sunrise, sunset.
function tilesOf(city, day, how) {
    const of = city.days[day];
    const r = of.readings;
    const uv = r.uv <= 2 ? "low" : r.uv <= 5 ? "moderate" : r.uv <= 7 ? "high" : "very high";
    const air = r.air <= 50 ? "good" : r.air <= 100 ? "fair" : "poor";
    const from = COMPASS[Math.round(r.windFrom / 45) % 8];
    return [
        {
            symbol: "air",
            value: `${number(Math.round(r.wind * 3.6))} km/h`,
            name: `Wind, ${from}`
        },
        {
            symbol: "humidity",
            value: `${number(Math.round(r.humidity))}%`,
            name: "Humidity"
        },
        {
            symbol: "light_mode",
            value: number(r.uv),
            name: `UV, ${uv}`
        },
        {
            symbol: "eco",
            value: number(r.air),
            name: `Air, ${air}`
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

// The weather view of `city` on the day `day` days from today.
function weatherView(city, day, weather, how) {
    const of = city.days[day];
    const local = there(how.now.getTime(), city.offset, how.here);
    return {
        name: city.name,
        banner: {
            hour: day === 0 ? hourOf(local) : 13,
            weather: of.weather,
            readings: of.readings,
            seed: 7,
            temperature: degrees(day === 0 ? city.temperature : of.high),
            condition: condition(of.weather),
            feels: degrees(of.readings.feels),
            high: degrees(of.high),
            low: degrees(of.low)
        },
        warning: city.warning,
        noSource: city.warnings ? "" : `${city.country} has no official weather warnings we can read.`,
        hours: hoursOf(city, day, how),
        tiles: tilesOf(city, day, how),
        days: city.days.map((each, index) => {
            const [y, m, d] = each.date.split("-").map(Number);
            return {
                name: index === 0 ? "Today" : Qt.locale().dayName(new Date(y, m - 1, d).getDay(), SHORT),
                symbol: symbol(each.weather, 12),
                high: degrees(each.high),
                low: degrees(each.low)
            };
        }),
        day: day,
        source: `Weather from ${weather.source}`,
        updated: `Updated ${Qt.formatDateTime(new Date(weather.readAt), how.timeFormat)}`
    };
}
