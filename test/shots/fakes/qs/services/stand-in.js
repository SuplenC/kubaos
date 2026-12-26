.pragma library

// The shots' and the QML specimen's stand-in clocks and weather: the mockups' own
// (`design/mockups/src/pages/shell/clock-parts.ts`, `weather-data.ts`) as of a frozen evening,
// Tuesday 27 October 2026 21:47:32 in Warsaw. Every number is worked out from fixed ones as the
// mockups work it, so the shots and the specimen draw what the mockup draws.

var now = new Date(2026, 9, 27, 21, 47, 32);

// Home's offset from UTC, in seconds: Warsaw's in late October.
var here = 3600;

// The mockups' eight cities as extra clocks, each `offset` its seconds from UTC and `relative`
// from home's.
var zones = [["Tokyo", "Asia/Tokyo", 8], ["New York", "America/New_York", -5], ["London", "Europe/London", -1], ["Reykjavik", "Atlantic/Reykjavik", -1], ["Rio de Janeiro", "America/Sao_Paulo", -4], ["San Francisco Bay Area", "America/Los_Angeles", -9], ["Sydney", "Australia/Sydney", 10], ["Cairo", "Africa/Cairo", 1]].map(([label, name, hours]) => ({
    label: label,
    name: name,
    offset: here + hours * 3600,
    relative: `${hours < 0 ? "\u2212" : "+"}${Math.abs(hours)} h`
}));

// The holidays the stand-in's country keeps round the frozen day.
var holidays = {
    "2026-11-01": "All Saints' Day",
    "2026-11-11": "Independence Day",
    "2026-12-25": "Christmas Day",
    "2026-12-26": "Second Day of Christmas"
};

function pad(n) {
    return String(n).padStart(2, "0");
}

// A day's details as the engine works them out: its ISO week, its place in its year, the working
// days left in its month and its holiday.
function day(date) {
    const [y, m, d] = date.split("-").map(Number);
    const at = Date.UTC(y, m - 1, d);
    const thursday = at + (3 - (new Date(at).getUTCDay() + 6) % 7) * 86400000;
    const weekYear = new Date(thursday).getUTCFullYear();
    let left = 0;
    const last = new Date(Date.UTC(y, m, 0)).getUTCDate();
    for (let each = d + 1; each <= last; each++) {
        const weekday = new Date(Date.UTC(y, m - 1, each)).getUTCDay();
        if (weekday !== 0 && weekday !== 6 && !holidays[`${y}-${pad(m)}-${pad(each)}`])
            left++;
    }
    return {
        date: date,
        holiday: holidays[date] ?? "",
        week: 1 + Math.floor((thursday - Date.UTC(weekYear, 0, 1)) / (7 * 86400000)),
        dayOfYear: 1 + Math.round((at - Date.UTC(y, 0, 1)) / 86400000),
        daysInYear: Math.round((Date.UTC(y + 1, 0, 1) - Date.UTC(y, 0, 1)) / 86400000),
        workingDaysLeft: left,
        zones: []
    };
}

// A month as the engine lays it out: six weeks from a Monday, today and the holidays marked.
function month(year, month) {
    const names = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    const first = new Date(year, month - 1, 1);
    const start = new Date(year, month - 1, 1 - (first.getDay() + 6) % 7);
    const weeks = [];
    for (let w = 0; w < 6; w++) {
        const days = [];
        let number = 0;
        for (let i = 0; i < 7; i++) {
            const d = new Date(start.getFullYear(), start.getMonth(), start.getDate() + w * 7 + i);
            const date = `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
            if (i === 3)
                number = Math.ceil(((d - new Date(d.getFullYear(), 0, 1)) / 86400000 + 1) / 7);
            days.push({
                date: date,
                day: d.getDate(),
                today: date === "2026-10-27",
                holiday: holidays[date] ?? "",
                weekend: i >= 5,
                inMonth: d.getMonth() === month - 1
            });
        }
        weeks.push({
            number: number,
            days: days
        });
    }
    return {
        year: year,
        month: month,
        title: `${names[month - 1]} ${year}`,
        weekdays: ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"],
        weeks: weeks
    };
}

// The milliseconds at `hour`:`minute` on the day `day` days from today, home's clock.
function at(day, hour, minute) {
    return new Date(now.getFullYear(), now.getMonth(), now.getDate() + day, hour, minute).getTime();
}

const typical = {
    clear: [2, 40, 6, 40, 20, 18, 0, 0, "none"],
    fair: [3, 35, 5, 45, 20, 16, 0, 0, "none"],
    partly: [4, 25, 4, 55, 25, 12, 0, 0, "none"],
    overcast: [5, 15, 2, 70, 30, 10, 0, 0, "none"],
    fog: [1, 0.6, 1, 97, 40, 6, 0, 0, "none"],
    rain: [7, 8, 1, 90, 20, 9, 2.5, 0, "none"],
    thunderstorm: [12, 5, 1, 95, 20, 14, 15, 0, "none"],
    snow: [3, 4, 1, 85, 20, -6, 0, 1, "none"],
    hail: [11, 3, 1, 88, 20, 2, 4, 0, "slight"]
};
const rainy = {
    rain: 0.7,
    thunderstorm: 0.8,
    hail: 0.6,
    snow: 0.6,
    overcast: 0.25,
    fog: 0.15,
    partly: 0.1
};
const after = ["fair", "partly", "rain", "overcast", "clear", "snow", "thunderstorm", "fog"];

// A small number from a city, a day and a step, the same every time.
function wobble(name, day, step) {
    let h = day * 131 + step * 17;
    for (const c of name)
        h = (h * 31 + c.charCodeAt(0)) % 9973;
    return (h % 100) / 100;
}

function readingsOf(weather, own, feels) {
    const t = typical[weather];
    return Object.assign({
        wind: t[0],
        visibility: t[1],
        uv: t[2],
        humidity: t[3],
        air: t[4],
        rain: t[6],
        snow: t[7],
        hail: t[8]
    }, own, {
        feels: feels
    });
}

function minutes(clock) {
    return Number(clock.slice(0, 2)) * 60 + Number(clock.slice(3));
}

// A city as the forecast gives it on the frozen evening: `offset` its hours from home's clock.
function city(name, zone, offset, weather, temperature, extra) {
    const start = Math.max(0, after.indexOf(weather));
    const week = extra.week ?? Array.from({
        length: 7
    }, (_, i) => i === 0 ? weather : after[(start + i * 3) % after.length]);
    const high = extra.high ?? temperature + 3;
    const low = extra.low ?? temperature - 5;
    const feels = extra.feels ?? temperature - 2;
    const sunrise = minutes(extra.sunrise ?? "06:40");
    const sunset = minutes(extra.sunset ?? "17:10");
    const shift = here + offset * 3600;
    // Its clock now, in hours, and its midnight today, in home's milliseconds.
    const nowHour = ((21 + 47 / 60 + offset) % 24 + 24) % 24;
    const midnight = now.getTime() - Math.round(nowHour * 3600000);
    const days = week.map((dayWeather, day) => {
        const swing = day === 0 ? 0 : Math.round((wobble(name, day, 0) - 0.5) * 6);
        const dayHigh = high + swing;
        const dayLow = low + swing;
        const first = day === 0 ? Math.floor(nowHour) : 8;
        const hours = Array.from({
            length: 12
        }, (_, i) => {
            const hour = (first + i) % 24;
            const warmth = (Math.sin(((hour - 9) / 24) * Math.PI * 2) + 1) / 2;
            const chance = Math.round(Math.min(0.95, (rainy[dayWeather] ?? 0) * (0.6 + wobble(name, day, i) * 0.6)) * 20) * 5;
            return {
                at: midnight + (day * 24 + first + i) * 3600000,
                weather: dayWeather,
                temperature: day === 0 && i === 0 ? temperature : dayLow + (dayHigh - dayLow) * warmth,
                rain: chance
            };
        });
        const compass = Math.floor(wobble(name, day, 99) * 8) * 45;
        const local = new Date(midnight + (offset * 3600 + day * 86400) * 1000 + 43200000);
        return {
            date: `${local.getFullYear()}-${String(local.getMonth() + 1).padStart(2, "0")}-${String(local.getDate()).padStart(2, "0")}`,
            weather: dayWeather,
            high: dayHigh,
            low: dayLow,
            readings: Object.assign(readingsOf(dayWeather, day === 0 ? extra.readings ?? {} : {}, day === 0 ? feels : dayHigh - 2), {
                windFrom: compass
            }),
            sunrise: sunrise,
            sunset: sunset,
            hours: hours
        };
    });
    return {
        name: name,
        zone: zone,
        offset: shift,
        weather: weather,
        temperature: temperature,
        feels: feels,
        readings: days[0].readings,
        warning: extra.warning ?? null,
        warnings: extra.warnings ?? "read",
        warningsFrom: extra.warningsFrom ?? "",
        country: extra.country ?? "",
        days: days
    };
}

// A long warning, as the National Weather Service wrote it on 25 December 2026, its lines broken
// as its feed breaks them: the mockups' Bay Area's.
const coastalFlood = {
    event: "Coastal Flood Advisory",
    description: "* WHAT...For the Coastal Flood Advisory, minor coastal flooding.\nInundation of around 2.5 feet above ground level is possible\nalong shorelines and low-lying coastal areas. For the Coastal\nFlood Warning, significant coastal flooding expected. Inundation\nof 3 to 3.25 feet above ground level is possible along\nshorelines and low- lying coastal areas.\n\n* WHERE...Lowlands of Western Skagit and Northwestern Snohomish\nCounties, Downtown Everett / Marysville Area, Shoreline /\nLynnwood / South Everett Area, City of Seattle, Lowlands of\nPierce and Southern King Counties, Olympia and Southern Puget\nSound, Southern Hood Canal, Northern Hood Canal, Eastern\nKitsap County and Island County zones.\n\n* WHEN...For the Coastal Flood Advisory, until 3 PM PST this\nafternoon. For the Coastal Flood Warning, from 4 AM to 10 AM\nPST Saturday.\n\n* IMPACTS...Significant coastal flooding due to high tides and\nstorm surge is expected. This is expected to lead to numerous\nroad closures. Low lying property including homes, businesses,\nand some critical infrastructure may be inundated. Shoreline\nerosion or damage may occur.",
    service: "NWS Seattle WA",
    level: null,
    sent: at(0, 19, 12),
    ends: at(1, 0, 0)
};

// Home and the cities, as the forecast gives them.
const made = {
    home: city("Warsaw", "Europe/Warsaw", 0, "partly", 12, {
        high: 14,
        low: 7,
        feels: 10,
        readings: {
            wind: 5,
            humidity: 71,
            uv: 0,
            air: 32
        },
        warning: {
            event: "Strong wind",
            description: "Gusts to 90 km/h.",
            service: "IMGW",
            level: 2,
            sent: at(0, 14, 5),
            ends: at(1, 6, 0)
        },
        warningsFrom: "meteoalarm",
        week: ["partly", "rain", "hail", "overcast", "clear", "fair", "partly"],
        sunrise: "06:24",
        sunset: "16:18"
    }),
    cities: [city("Tokyo", "Asia/Tokyo", 8, "fair", 18, {
            sunrise: "05:58",
            sunset: "16:52"
        }), city("New York", "America/New_York", -5, "rain", 9, {
            readings: {
                rain: 2.5
            }
        }), city("London", "Europe/London", -1, "overcast", 11, {}), city("Reykjavik", "Atlantic/Reykjavik", -1, "snow", -2, {
            sunrise: "09:21",
            sunset: "17:02",
            warnings: "unreachable"
        }), city("Rio de Janeiro", "America/Sao_Paulo", -4, "partly", 27, {}), city("San Francisco Bay Area", "America/Los_Angeles", -9, "fog", 13, {
            warning: coastalFlood,
            warningsFrom: "nws"
        }), city("Sydney", "Australia/Sydney", 10, "clear", 22, {}), city("Cairo", "Africa/Cairo", 1, "clear", 31, {
            country: "Egypt",
            warnings: "none"
        })]
};

// `Weather` as it holds the forecast when `shown`: "reading", "aged" (offline two hours), "no
// connection" (past a day) or "no city".
function weather(shown) {
    return {
        home: shown === "no city" ? null : made.home,
        reading: shown === "aged" ? "aged" : shown === "no connection" ? "lost" : "current",
        readAt: shown === "aged" ? now.getTime() - 2 * 3600000 : at(0, 21, 40),
        source: {
            weather: "Open-Meteo",
            air: "CAMS",
            site: "https://open-meteo.com",
            warnings: {
                name: "MeteoAlarm",
                site: "https://meteoalarm.org",
                disclaimer: "Time delays between this website and the www.meteoalarm.org website are possible. For the most up-to-date awareness information as published by the participating National Meteorological and Hydrological Services, please refer to www.meteoalarm.org."
            }
        },
        cities: made.cities
    };
}
