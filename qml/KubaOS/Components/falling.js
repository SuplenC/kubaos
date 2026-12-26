.pragma library

// What falls over a WeatherSky: rain that splashes, snow that settles and hail that bounces, rolls
// and settles, on the tops of the boxes it is given and on the card's bottom edge. It moves the
// particles; `WeatherSky.qml` draws them.
//
// Ported from atmos-fx 0.4.0, its rain, snow, hail and accumulation renderers at their high quality,
// so it falls as the mockups' does (https://github.com/Whynotmetoo/atmos-fx). Its numbers are kept
// as they are. Two things differ: its owner gives it its chances, so a held sky is the same picture
// each time, and a change of how much or how fast it falls keeps the particles where they are, where
// the library starts them over.
//
// MIT License
//
// Copyright (c) 2026 Carson Ye and contributors
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

// Each kind: its colour with its opacity, how many fall on an area of `PER` at full density and at
// most, the share of them that fall behind the words and land on nothing, and how far past the
// card's sides one may drift before it starts over, in the card's widths.
const KINDS = {
    rain: {
        color: [220, 235, 255, 0.72],
        many: 1500,
        most: 8000,
        behind: 0.6,
        aside: 0.2
    },
    snow: {
        color: [245, 250, 255, 0.86],
        many: 1125,
        most: 6000,
        behind: 0.42,
        aside: 0.15
    },
    hail: {
        color: [218, 235, 247, 0.84],
        many: 500,
        most: 3000,
        behind: 0.42,
        aside: 0.15
    }
};
const PER = 1280 * 720;

// The most drops of splashes at once, and how much of the snow stays where it lands.
const SPLASHES = 320;
const SETTLES = 0.55;

// The longest step, in seconds: past it a drop could cross a box between two.
const LONGEST = 0.05;

// A fall of `kind`, empty until `set` says how much. `random` gives its chances, 0 to 1.
function make(kind, random) {
    return {
        kind,
        random,
        density: 0,
        speed: 1,
        wind: 0,
        width: 0,
        height: 0,
        boxes: [],
        // The particles falling, the splashes' drops and what has settled; a splash's and a settled
        // one's place is used again once it is gone.
        drops: [],
        splashes: [],
        settled: [],
        nextSplash: 0
    };
}

// Numbers from 0 to 1 that look random and are the same for one `seed` (mulberry32).
function numbers(seed) {
    let state = Math.floor(seed * 1000) + 1;
    return () => {
        state = (state + 0x6d2b79f5) | 0;
        let n = Math.imul(state ^ (state >>> 15), 1 | state);
        n = (n + Math.imul(n ^ (n >>> 7), 61 | n)) ^ n;
        return ((n ^ (n >>> 14)) >>> 0) / 4294967296;
    };
}

function between(fall, from, to) {
    return from + fall.random() * (to - from);
}

// How many of `many` to `PER` belong on the fall's box at `density`.
function budget(fall, many, most, density) {
    return Math.max(0, Math.min(most, Math.round(many * fall.width * fall.height / PER * density)));
}

// Sets how much falls, how fast and with what wind, over a box `width` by `height`. Particles are
// added or taken away to the new number; the others keep their place and take the new speed.
function set(fall, {density, speed, wind}, width, height) {
    const faster = fall.speed !== speed || fall.wind !== wind;
    fall.density = density;
    fall.speed = speed;
    fall.wind = wind;
    fall.width = width;
    fall.height = height;
    const {many, most, behind} = KINDS[fall.kind];
    const count = budget(fall, many, most, density);
    if (count < fall.drops.length)
        fall.drops.length = count;
    if (faster) {
        for (const drop of fall.drops)
            hasten(fall, drop);
    }
    while (fall.drops.length < count) {
        const drop = {
            behind: fall.drops.length < Math.floor(count * behind)
        };
        renew(fall, drop, true);
        fall.drops.push(drop);
    }
    fall.drops.forEach((drop, i) => drop.behind = i < Math.floor(count * behind));
    const settling = fall.kind === "rain" ? 0 : budget(fall, 360, 500, fall.kind === "snow" ? density * SETTLES : density);
    if (fall.settled.length > settling)
        fall.settled.length = settling;
    while (fall.settled.length < settling)
        fall.settled.push({
            active: false
        });
}

// What it lands on from now on: `{x, y, right, bottom}` each. What has settled goes when they change.
function land(fall, boxes) {
    const said = boxes => boxes.map(box => `${box.x},${box.y},${box.right},${box.bottom}`).join("|");
    if (said(boxes) === said(fall.boxes))
        return;
    fall.boxes = boxes.slice().sort((a, b) => a.y - b.y);
    for (const each of fall.settled)
        each.active = false;
}

// A particle's speed for how deep it is.
function hasten(fall, drop) {
    const depth = drop.depth;
    if (fall.kind === "rain") {
        const near = drop.behind ? 0.4 + depth * 0.6 : depth;
        drop.vy = fall.speed * between(fall, 520, 980) * depth;
        drop.vx = fall.wind * between(fall, 120, 260) * depth;
        drop.length = between(fall, 10, 26) * near * (0.8 + fall.speed * 0.35) * 1.3;
    } else if (fall.kind === "snow") {
        drop.vy = fall.speed * between(fall, 34, 116) * (0.45 + depth);
        drop.vx = fall.wind * between(fall, 20, 72) * depth;
        drop.phaseSpeed = between(fall, 0.55, 1.65) * (0.7 + fall.speed * 0.4);
    } else {
        drop.vy = fall.speed * between(fall, 430, 780) * (0.75 + depth * 0.4);
        drop.vx = fall.wind * between(fall, 42, 126) * depth;
    }
    drop.turned = true;
}

// Starts a particle over from above the card, or, the first time, from anywhere over it.
function renew(fall, drop, first) {
    const depth = drop.behind ? between(fall, 0.2, 0.48) : between(fall, 0.55, 1);
    const above = {
        rain: 0.35,
        snow: 0.18,
        hail: 0.22
    }[fall.kind];
    const beside = fall.kind === "rain" ? 0.15 : 0.12;
    drop.depth = depth;
    drop.x = between(fall, -fall.width * beside, fall.width * (1 + beside));
    drop.y = first ? between(fall, -fall.height, fall.height) : between(fall, -fall.height * above, 0);
    hasten(fall, drop);
    if (fall.kind === "rain") {
        drop.alpha = drop.behind ? between(fall, 0.35, 0.85) * (0.55 + depth * 0.45) : between(fall, 0.22, 0.78) * depth;
    } else if (fall.kind === "snow") {
        drop.radius = between(fall, 0.8, 2.9) * (drop.behind ? 0.85 + depth * 0.5 : 0.7 + depth * 0.7);
        drop.alpha = between(fall, 0.24, 0.82) * (drop.behind ? 0.65 + depth * 0.35 : 0.55 + depth * 0.45);
        drop.phase = between(fall, 0, Math.PI * 2);
        drop.drift = between(fall, 7, 28) * depth;
    } else {
        drop.radius = between(fall, 1.6, 4.2) * (drop.behind ? 0.86 + depth * 0.35 : 0.76 + depth * 0.45);
        drop.alpha = between(fall, 0.36, 0.86) * (drop.behind ? 0.7 + depth * 0.3 : 0.6 + depth * 0.4);
        drop.bounces = 0;
        drop.rolling = false;
    }
}

// Where the way from (x, y) to (tx, ty) first meets a box: its top, or a side.
function hit(fall, x, y, tx, ty) {
    let first = null;
    let soonest = Infinity;
    for (const box of fall.boxes) {
        if (box.y > Math.max(y, ty))
            break;
        if (box.bottom < Math.min(y, ty) || box.x > Math.max(x, tx) || box.right < Math.min(x, tx))
            continue;
        if (ty > y) {
            const at = (box.y - y) / (ty - y);
            const across = x + (tx - x) * at;
            if (at >= 0 && at <= 1 && at < soonest && across >= box.x && across <= box.right) {
                soonest = at;
                first = {
                    x: across,
                    y: box.y,
                    box,
                    side: "top"
                };
            }
        }
        if (tx === x)
            continue;
        const edge = tx > x ? box.x : box.right;
        const at = (edge - x) / (tx - x);
        const down = y + (ty - y) * at;
        if (at >= 0 && at <= 1 && at < soonest && down >= box.y && down <= box.bottom) {
            soonest = at;
            first = {
                x: edge,
                y: down,
                box,
                side: tx > x ? "left" : "right"
            };
        }
    }
    return first;
}

// Whether a particle at (x, y) passes behind a box, so the words are drawn over it.
function hidden(fall, x, y) {
    return fall.boxes.some(box => box.y < y && y < box.bottom && x >= box.x && x <= box.right);
}

// Moves everything `seconds` on.
function step(fall, seconds) {
    const dt = Math.min(LONGEST, seconds);
    const move = {
        rain: rain,
        snow: snow,
        hail: hail
    }[fall.kind];
    for (const drop of fall.drops) {
        move(fall, drop, dt);
        drop.under = drop.behind || hidden(fall, drop.shownX ?? drop.x, drop.y);
    }
    if (fall.kind === "rain")
        splash(fall, dt);
    else
        settle(fall, dt);
}

function rain(fall, drop, dt) {
    const x = drop.x + drop.vx * dt;
    const y = drop.y + drop.vy * dt;
    if (!drop.behind) {
        const met = hit(fall, drop.x, drop.y, x, y);
        if (met) {
            const vx = met.side === "left" ? -Math.abs(drop.vx) * 0.4 : met.side === "right" ? Math.abs(drop.vx) * 0.4 : drop.vx;
            spatter(fall, met.x, met.y, vx, drop.depth);
            renew(fall, drop, false);
            return;
        }
        if (y >= fall.height) {
            const at = (fall.height - drop.y) / (y - drop.y || 1);
            spatter(fall, drop.x + (x - drop.x) * at, fall.height, drop.vx, drop.depth);
            renew(fall, drop, false);
            return;
        }
    }
    drop.x = x;
    drop.y = y;
    if (gone(fall, drop.x, drop.y - drop.length))
        renew(fall, drop, false);
}

// Whether a particle whose top is at `top` has left the card.
function gone(fall, x, top) {
    const aside = KINDS[fall.kind].aside;
    return top > fall.height || x > fall.width * (1 + aside) || x < -fall.width * aside;
}

// Throws up a splash where a drop landed.
function spatter(fall, x, y, vx, strength) {
    const count = Math.max(2, Math.round(5 * strength));
    for (let i = 0; i < count; i++) {
        const way = i % 2 === 0 ? -1 : 1;
        const drop = {
            active: true,
            x,
            y,
            vx: vx * 0.16 + between(fall, 42, 145) * way * between(fall, 0.55, 1),
            vy: -between(fall, 78, 190) * strength,
            age: 0,
            lifetime: between(fall, 0.18, 0.34),
            length: between(fall, 2.5, 5) * strength,
            width: between(fall, 1, 2) * strength,
            alpha: between(fall, 0.32, 0.72) * strength
        };
        fall.splashes[fall.nextSplash] = drop;
        fall.nextSplash = (fall.nextSplash + 1) % SPLASHES;
    }
}

function splash(fall, dt) {
    for (const drop of fall.splashes) {
        if (!drop.active)
            continue;
        drop.age += dt;
        drop.vy += 520 * dt;
        drop.x += drop.vx * dt;
        drop.y += drop.vy * dt;
        const out = drop.x < -20 || drop.x > fall.width + 20 || drop.y < -20 || drop.y > fall.height + 20;
        if (drop.age >= drop.lifetime || out || fall.boxes.some(box => drop.x >= box.x && drop.x <= box.right && drop.y >= box.y && drop.y <= box.bottom))
            drop.active = false;
    }
}

function snow(fall, drop, dt) {
    const sway = () => drop.x + Math.sin(drop.phase) * drop.drift;
    const fromX = sway();
    const fromY = drop.y;
    drop.phase += drop.phaseSpeed * dt;
    drop.x += drop.vx * dt;
    drop.y += drop.vy * dt;
    const x = sway();
    if (!drop.behind) {
        const met = drop.vy > 0 ? hit(fall, fromX, fromY, x, drop.y) : null;
        const floor = !met && fromY <= fall.height && drop.y >= fall.height && drop.vy > 0;
        if (met?.side === "top" || floor) {
            const landed = met ?? {
                x: fromX + (x - fromX) * (fall.height - fromY) / (drop.y - fromY),
                y: fall.height,
                box: null
            };
            rest(fall, landed, drop.radius * between(fall, 0.65, 1.2), Math.min(0.82, drop.alpha * (0.58 + SETTLES * 0.42)), drop.depth);
            renew(fall, drop, false);
            drop.shownX = sway();
            return;
        }
        if (met) {
            const push = between(fall, 0, 20);
            drop.vx = met.side === "left" ? -push : push;
            drop.vy *= between(fall, 0.7, 0.9);
            drop.drift = Math.max(0.05, drop.drift * 0.12);
            drop.x = (met.side === "left" ? met.box.x - drop.radius - 1 : met.box.right + drop.radius + 1) - Math.sin(drop.phase) * drop.drift;
        }
    }
    if (gone(fall, x, drop.y - drop.radius))
        renew(fall, drop, false);
    drop.shownX = sway();
}

function hail(fall, drop, dt) {
    if (drop.rolling) {
        roll(fall, drop, dt);
        return;
    }
    drop.vy = Math.min(1120, drop.vy + 520 * (0.7 + drop.depth * 0.5) * fall.speed * dt);
    const x = drop.x + drop.vx * dt;
    const y = drop.y + drop.vy * dt;
    const met = drop.behind ? null : hit(fall, drop.x, drop.y, x, y) ?? (y >= fall.height && drop.vy > 0 ? {
            x: drop.x + (x - drop.x) * (fall.height - drop.y) / (y - drop.y || 1),
            y: fall.height,
            box: null,
            side: "top"
        } : null);
    if (met) {
        strike(fall, drop, met);
        return;
    }
    drop.x = x;
    drop.y = y;
    if (gone(fall, drop.x, drop.y - drop.radius))
        renew(fall, drop, false);
}

// A stone rolling along what it landed on, until it slows or falls off its end.
function roll(fall, drop, dt) {
    drop.rolled += dt;
    drop.vx *= Math.max(0, 1 - 2.5 * dt);
    drop.x += drop.vx * dt;
    const on = drop.on;
    drop.y = (on ? on.y : fall.height) - drop.radius;
    if (on && (drop.x < on.x || drop.x > on.right)) {
        drop.rolling = false;
        drop.vy = between(fall, 10, 30);
    }
    if (drop.rolled > 0.45 || Math.abs(drop.vx) < 6 || gone(fall, drop.x, drop.y - drop.radius))
        renew(fall, drop, false);
}

// A stone striking what it fell on: a chip of it stays there, and it bounces, rolls or is gone.
function strike(fall, drop, met) {
    rest(fall, met, drop.radius * between(fall, 0.42, 0.72), Math.min(0.74, drop.alpha * 0.78), drop.depth);
    const bounce = between(fall, 0.18, 0.3) * 0.5;
    if (met.side === "top") {
        if (drop.bounces < 2 && drop.vy > 150) {
            drop.x = met.x;
            drop.y = met.y - drop.radius;
            drop.vy *= -bounce;
            drop.vx = drop.vx * 0.4 + between(fall, -40, 40) * drop.depth;
            drop.bounces += 1;
        } else if (Math.abs(drop.vx) > 12 && fall.random() > 0.28) {
            drop.rolling = true;
            drop.rolled = 0;
            drop.on = met.box;
            drop.x = met.x;
            drop.y = met.y - drop.radius;
            drop.vy = 0;
        } else {
            renew(fall, drop, false);
        }
    } else if (drop.bounces < 2) {
        drop.x = met.side === "left" ? met.x - drop.radius : met.x + drop.radius;
        drop.y = met.y;
        drop.vx *= -bounce * 2.2;
        drop.vy *= 0.75;
        drop.bounces += 1;
    } else {
        renew(fall, drop, false);
    }
}

// How high the pile on `box` is under a piece of `radius` at `x`.
function pile(fall, box, x, radius, but) {
    return fall.settled.reduce((high, other) => other.active && other.still && other.on === box && other !== but && Math.abs(other.x - x) < other.radius + radius ? Math.max(high, other.lift + other.radius * 1.3) : high, 0);
}

// Lays a piece down where it landed, in a free place or the faintest one's.
function rest(fall, met, radius, alpha, depth) {
    if (fall.settled.length === 0)
        return;
    const place = fall.settled.reduce((best, each) => !best.active ? best : !each.active || each.alpha < best.alpha ? each : best);
    Object.assign(place, {
        active: true,
        x: met.x,
        y: met.y,
        radius,
        alpha,
        depth,
        vx: 0,
        vy: 0,
        still: true,
        on: met.box,
        lift: pile(fall, met.box, met.x, radius, place),
        firstRadius: radius,
        firstAlpha: alpha
    });
}

// What has settled melts, slides off the ends of what it lies on and falls on, and packs down.
function settle(fall, dt) {
    for (const each of fall.settled) {
        if (!each.active)
            continue;
        if (each.still)
            melt(fall, each, dt);
        else
            slip(fall, each, dt);
        if (each.still)
            each.lift = Math.max(0, each.lift - 15 * dt);
    }
    for (let pass = 0; pass < 3; pass++)
        pack(fall);
    for (const each of fall.settled) {
        if (each.active && each.still)
            each.y = (each.on ? each.on.y : fall.height) - each.lift;
    }
}

function melt(fall, each, dt) {
    each.alpha -= 0.015 * Math.max(0.15, 1.2 - SETTLES) * dt;
    if (each.alpha <= 0) {
        each.active = false;
        return;
    }
    each.radius = each.firstRadius * Math.max(0.4, each.alpha / each.firstAlpha);
    if (!each.on)
        return;
    const reach = each.radius * 1.5;
    const left = each.x - each.on.x;
    const right = each.on.right - each.x;
    if (left < reach)
        each.x -= 75 * (1.6 - left / reach) * dt;
    else if (right < reach)
        each.x += 75 * (1.6 - right / reach) * dt;
    if (each.x < each.on.x || each.x > each.on.right) {
        each.y = each.on.y - each.lift;
        each.vx = left < reach ? -75 : 75;
        each.vy = between(fall, 10, 30);
        each.still = false;
        each.on = null;
    }
}

function slip(fall, each, dt) {
    each.vx *= Math.max(0, 1 - 4.5 * dt);
    each.alpha -= 0.16 * dt;
    each.vy += 50 * each.depth * dt;
    const x = each.x + each.vx * dt;
    const y = each.y + each.vy * dt;
    const met = hit(fall, each.x, each.y, x, y);
    if (each.alpha <= 0) {
        each.active = false;
    } else if (met && met.side !== "top") {
        const push = between(fall, 0, 20);
        each.vx = met.side === "left" ? -push : push;
        each.vy *= between(fall, 0.7, 0.9);
        each.x = met.side === "left" ? met.box.x - each.radius - 1 : met.box.right + each.radius + 1;
        each.y = met.y;
    } else if (met || y >= fall.height) {
        each.x = met ? met.x : each.x + (x - each.x) * (fall.height - each.y) / (y - each.y || 1);
        each.vx = 0;
        each.vy = 0;
        each.still = true;
        each.on = met ? met.box : null;
        each.firstAlpha = each.alpha;
        each.firstRadius = each.radius;
        each.lift = pile(fall, each.on, each.x, each.radius, each);
    } else {
        each.x = x;
        each.y = y;
    }
}

// Pushes pieces that lie in each other apart, along what they lie on and up from it.
function pack(fall) {
    const lying = fall.settled.filter(each => each.active && each.still);
    for (let i = 0; i < lying.length; i++) {
        for (let j = i + 1; j < lying.length; j++) {
            const a = lying[i];
            const b = lying[j];
            const across = b.x - a.x;
            const up = b.lift - a.lift;
            const apart = (a.radius + b.radius) * 0.88;
            const far = Math.sqrt(across * across + up * up) || 0.001;
            if (a.on !== b.on || far >= apart)
                continue;
            const push = (apart - far) * 0.5;
            const from = a.on ? a.on.x - 2 : 0;
            const to = a.on ? a.on.right + 2 : fall.width;
            a.x = Math.max(from, Math.min(to, a.x - across / far * push));
            b.x = Math.max(from, Math.min(to, b.x + across / far * push));
            a.lift -= up / far * push;
            b.lift += up / far * push;
        }
    }
    for (const each of lying)
        each.lift = Math.max(0, each.lift);
}
