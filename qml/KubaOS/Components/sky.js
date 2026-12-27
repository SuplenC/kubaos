.pragma library

// The WeatherSky's picture data: the sky's colours through the day, what each weather does to the
// sky with the readings it usually comes with, and how much of what falls a forecast's amount is.
// These colours are a painting's, not the interface's: they are never a colour role and never reach
// text or a control, so no token holds them. They are the mockups' numbers
// (`design/mockups/src/lib/weather-sky-data.ts` and `weather-sky.ts`).

// The nine weathers a forecast's code is sorted into.
const WEATHERS = ["clear", "fair", "partly", "overcast", "fog", "rain", "thunderstorm", "snow", "hail"];

// Each weather's sky, 0 to 1 each: its cloud cover, how grey and dark it turns, its fog, and whether
// it is a wet sky of rain or snow and a storm's. With it, the readings it usually comes with: wind in
// m/s, visibility in km, the UV index, humidity in %, the air quality index, feels like in °C, rain
// in mm/h, snow in cm/h, and hail, "none", "slight" or "heavy".
const TYPICAL = {
    clear: typical([0, 0, 0, 0, 0, 0], [2, 40, 6, 40, 20, 18, 0, 0, "none"]),
    fair: typical([0.3, 0, 0, 0, 0, 0], [3, 35, 5, 45, 20, 16, 0, 0, "none"]),
    partly: typical([0.52, 0.1, 0, 0, 0, 0], [4, 25, 4, 55, 25, 12, 0, 0, "none"]),
    overcast: typical([1, 0.65, 0.1, 0, 0, 0], [5, 15, 2, 70, 30, 10, 0, 0, "none"]),
    fog: typical([0.5, 0.5, 0.9, 0, 0, 0], [1, 0.6, 1, 97, 40, 6, 0, 0, "none"]),
    rain: typical([1, 0.8, 0.15, 0.7, 0, 0], [7, 8, 1, 90, 20, 9, 2.5, 0, "none"]),
    thunderstorm: typical([1, 1, 0.2, 1, 0, 1], [12, 5, 1, 95, 20, 14, 15, 0, "none"]),
    snow: typical([0.95, 0.5, 0.3, 0, 1, 0], [3, 4, 1, 85, 20, -6, 0, 1, "none"]),
    hail: typical([1, 0.85, 0.15, 0.8, 0, 0], [11, 3, 1, 88, 20, 2, 4, 0, "slight"])
};

// The sky's colours through the day, sRGB: the hour, the top, the horizon, the clouds' lit side,
// their shaded side, the sun, and the stars' strength.
const DAY = [
    [0, [5, 7, 15], [13, 20, 36], [42, 49, 71], [11, 14, 24], [0, 0, 0], 1],
    [4.5, [7, 10, 22], [20, 28, 51], [47, 54, 80], [13, 16, 28], [0, 0, 0], 1],
    [6, [39, 50, 92], [224, 138, 92], [242, 176, 140], [74, 69, 99], [255, 154, 85], 0.15],
    [7.5, [63, 120, 196], [185, 210, 234], [255, 255, 255], [138, 152, 176], [255, 226, 184], 0],
    [12, [47, 116, 208], [168, 205, 240], [255, 255, 255], [147, 163, 187], [255, 241, 207], 0],
    [16.5, [58, 118, 200], [182, 207, 232], [255, 248, 238], [140, 151, 173], [255, 230, 184], 0],
    [18.5, [58, 63, 120], [240, 138, 78], [255, 178, 122], [77, 66, 99], [255, 122, 60], 0.1],
    [19.6, [21, 27, 61], [106, 74, 110], [111, 90, 124], [28, 26, 48], [192, 80, 58], 0.6],
    [21, [7, 10, 22], [19, 27, 49], [47, 54, 80], [13, 16, 28], [0, 0, 0], 1],
    [24, [5, 7, 15], [13, 20, 36], [42, 49, 71], [11, 14, 24], [0, 0, 0], 1]
].map(([hour, top, horizon, lit, shade, sun, stars]) => ({
            hour,
            top: linear(top),
            horizon: linear(horizon),
            lit: linear(lit),
            shade: linear(shade),
            sun: linear(sun),
            stars
        }));

// The area, in logical pixels, of home's card, the smallest live one: the curves below are its.
const HOME_AREA = 370 * 112;

// HAZARD: the lists are taken apart here and not in the parameters. Qt's engine fills the first of
// two array patterns in one parameter list with the second's values.
function typical(draws, usual) {
    const [cover, gloom, fog, rain, snow, thunder] = draws;
    const [wind, visibility, uv, humidity, air, feels, rainfall, snowfall, hail] = usual;
    return {
        sky: {
            cover,
            gloom,
            fog,
            rain,
            snow,
            thunder
        },
        readings: {
            wind,
            visibility,
            uv,
            humidity,
            air,
            feels,
            rain: rainfall,
            snow: snowfall,
            hail
        }
    };
}

// A painted sRGB colour in linear light, in which the hours and the weathers mix.
function linear(color) {
    return color.map(channel => Math.pow(channel / 255, 2.2));
}

function mix(a, b, t) {
    return a + (b - a) * t;
}

function mixed(a, b, t) {
    return a.map((v, i) => mix(v, b[i], t));
}

function unit(v) {
    return Math.max(0, Math.min(1, v));
}

// `weather`'s readings, `given` in place of its typical ones.
function readingsOf(weather, given) {
    return Object.assign({}, TYPICAL[weather].readings, given);
}

// What the sky draws at `hour`, 0 to 24, under `weather` with `readings`: every value it eases
// toward, the colours in linear light.
function target(hour, weather, readings) {
    const now = ((hour % 24) + 24) % 24;
    const sky = TYPICAL[weather].sky;
    const next = DAY.findIndex(key => key.hour > now);
    const a = DAY[next - 1];
    const b = DAY[next];
    const t = (now - a.hour) / (b.hour - a.hour);
    const gloom = sky.gloom;
    const grey = color => {
        const l = (color[0] + color[1] + color[2]) / 3;
        const dim = mix(1, 0.55, gloom);
        return mixed(color, [l * 0.92, l * 0.97, l * 1.05], gloom * 0.85).map(v => v * dim);
    };
    const scaled = (color, by) => color.map(v => v * by);
    // How the air feels tints everything: cold is crisper and bluer, heat is warmer and softer.
    const heat = Math.max(-1, Math.min(1, (readings.feels - 10) / 22));
    const felt = color => [color[0] * (1 + 0.1 * heat), color[1], color[2] * (1 - 0.12 * heat)];
    const stars = mix(a.stars, b.stars, t);
    const day = (now - 6) / 13;
    const up = Math.sin(Math.PI * day);
    const night = ((now + 5) % 24) / 11;
    const humid = unit((readings.humidity - 30) / 70);
    const murk = unit(1 - Math.log(Math.max(readings.visibility, 0.5)) / Math.log(40));
    return {
        top: felt(grey(mixed(a.top, b.top, t))),
        bottom: felt(grey(mixed(a.horizon, b.horizon, t))),
        lit: scaled(grey(mixed(a.lit, b.lit, t)), mix(1, 0.8, gloom)),
        shade: scaled(grey(mixed(a.shade, b.shade, t)), mix(1, 0.7, gloom)),
        sun: mixed(a.sun, b.sun, t),
        sunAt: [mix(-1.4, 1.4, day), mix(-0.75, 0.32, Math.max(0, up))],
        sunUp: unit(up * 4 + 0.6) * (1 - gloom * 0.9) * (day > -0.05 && day < 1.05 ? 1 : 0),
        moonAt: [mix(-0.4, 1.9, night), mix(-0.6, 0.3, Math.max(0, Math.sin(Math.PI * night)))],
        moonUp: stars * (1 - sky.cover * 0.55) * (1 - gloom),
        stars: stars * (1 - gloom) * (1 - murk * 0.8),
        cover: sky.cover,
        fog: sky.fog,
        haze: murk * 0.75 + humid * 0.1 + Math.max(0, heat) * 0.08,
        glare: unit(readings.uv / 11),
        halo: humid,
        smog: unit((readings.air - 40) / 110),
        thunder: sky.thunder,
        // How fast the clouds drift, in the shader's units a second.
        drift: 0.3 + readings.wind / 3.5
    };
}

// `now` a share `k` of the way to `goal`, every value; `goal` itself once no value is far enough
// from it to show, so a sky that has settled stops easing.
function eased(now, goal, k) {
    const out = {};
    let far = 0;
    for (const key in goal) {
        const from = now[key];
        const to = goal[key];
        if (Array.isArray(to)) {
            out[key] = mixed(from, to, k);
            for (let i = 0; i < to.length; i++)
                far = Math.max(far, Math.abs(to[i] - out[key][i]));
        } else {
            out[key] = mix(from, to, k);
            far = Math.max(far, Math.abs(to - out[key]));
        }
    }
    return far < 1e-5 ? goal : out;
}

// A colour in linear light as the screen shows it.
function shown(color) {
    return color.map(v => Math.pow(Math.max(v, 0), 1 / 2.2));
}

// What falls: hail first, as the forecast's code puts it; then snow or rain, whichever brings more
// water (a centimetre of snow is about 0.7 mm of it); nothing's kind in a wet sky is its own; ""
// in a dry one.
function falling(weather, readings) {
    const sky = TYPICAL[weather].sky;
    if (readings.hail !== "none")
        return "hail";
    if (readings.snow > 0 && readings.snow * 0.7 >= readings.rain)
        return "snow";
    if (readings.rain > 0)
        return "rain";
    if (sky.snow > 0)
        return "snow";
    return sky.rain > 0 || sky.thunder > 0 ? "rain" : "";
}

// How `kind` falls on a card of `area` logical pixels: how densely and how fast, on curves from the
// forecast's amount Kuba approved by eye, and the wind's sideways push. A card bigger than home's
// shows more of the same weather by its area alone, so it takes less density.
function fallOf(kind, readings, area) {
    const rain = Math.min(1, readings.rain / 30);
    const snow = Math.min(1, readings.snow / 5);
    const curves = {
        rain: [Math.pow(rain, 0.6), 0.8 + 0.5 * Math.sqrt(rain)],
        snow: [Math.pow(snow, 0.374), 0.36 + 0.14 * Math.sqrt(snow)],
        hail: readings.hail === "heavy" ? [1, 1.1] : [0.55, 0.92]
    };
    const [density, speed] = curves[kind];
    const stepped = v => Math.round(v * 50) / 50;
    return {
        kind,
        density: stepped(Math.min(1, density * Math.min(1, Math.pow(HOME_AREA / Math.max(1, area), 0.22)))),
        speed: stepped(speed),
        wind: -Math.round(Math.min(25, readings.wind) * 2) / 20
    };
}
