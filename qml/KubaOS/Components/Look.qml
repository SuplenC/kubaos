pragma Singleton

import QtQuick

// What every component draws with besides the token values: colours with an alpha or blended,
// corners nested inside one another, and lengths on whole device pixels. The QML twin of
// `kubaos-ui`'s `look`, `scale` and `color` modules; `Tokens` holds the values.
QtObject {
    id: look

    // The grid every symbol is drawn on, in units: each drawing's viewBox.
    readonly property int symbolGrid: 24

    // The signs are off at night too, while a power change has the lights out: the host sets it,
    // as it sets `Tokens.mode`.
    property bool signsOff: false
    // How brightly the signs burn, 0 or 1: at night, unless they are off; by day, never. Lit
    // controls glow only with them on (`kubaos-ui`'s `Look::signs`).
    readonly property real signs: Tokens.mode === "dark" && !look.signsOff ? 1 : 0

    // The colour roles a part draws in when its owner gives it `scheme` (roles by name, as `Lock`'s
    // is): the scheme's where it names one, the tokens' otherwise, and the accent's derived roles
    // made from the scheme's `primary` by the tokens' own recipes. With no scheme, the tokens' own.
    function schemed(scheme: var): var {
        if (!scheme || Object.keys(scheme).length === 0)
            return Tokens.color;
        const c = Tokens.color;
        const made = {};
        for (const name of ["on_surface", "on_surface_variant", "outline", "outline_variant", "surface_container_high", "surface_container_highest", "error", "error_core", "error_glass", "error_unlit", "cold", "cold_core", "cold_glass", "cold_unlit", "success", "success_core", "success_glass", "success_unlit", "warning", "warning_core", "warning_glass", "warning_unlit", "sharing", "sharing_core", "sharing_glass", "sharing_unlit", "burn_error", "burn_error_line", "burn_error_glass", "burn_success", "burn_success_line", "burn_success_glass", "burn_warning", "burn_warning_line", "burn_warning_glass", "primary"])
            made[name] = scheme[name] ?? c[name];
        if (scheme.primary !== undefined) {
            const primary = Qt.color(scheme.primary);
            made.primary_core = Tokens.towardWhite(primary, 0.5);
            made.primary_unlit = Tokens.lift(primary, -1, 0.6, 0, 1.2);
            made.primary_glass = Tokens.mode === "light" ? primary : made.primary_unlit;
        } else {
            made.primary_core = c.primary_core;
            made.primary_unlit = c.primary_unlit;
            made.primary_glass = c.primary_glass;
        }
        return made;
    }

    // `c` with its alpha multiplied by `a`.
    function alpha(c: color, a: real): color {
        return Qt.alpha(c, c.a * a);
    }

    // The linear blend from `a` to `b`, `t` of the way, alpha included.
    function mix(a: color, b: color, t: real): color {
        const blend = Qt.color(a);
        blend.r = a.r + (b.r - a.r) * t;
        blend.g = a.g + (b.g - a.g) * t;
        blend.b = a.b + (b.b - a.b) * t;
        blend.a = a.a + (b.a - a.a) * t;
        return blend;
    }

    // `line` laid over `fill`, as one colour, for a hairline along a part's edge over its own fill.
    // A Rectangle's border is drawn where its fill would be, not over it, so a translucent border
    // drawn as itself would show what is behind the part rather than the part's fill; drawn in this
    // it shows both as CSS does, whatever the fill's own alpha, at no cost of an item of its own.
    function over(line: color, fill: color): color {
        const a = line.a + fill.a * (1 - line.a);
        if (a <= 0)
            return line;
        const under = fill.a * (1 - line.a);
        const blend = Qt.color(line);
        blend.r = (line.r * line.a + fill.r * under) / a;
        blend.g = (line.g * line.a + fill.g * under) / a;
        blend.b = (line.b * line.a + fill.b * under) / a;
        blend.a = a;
        return blend;
    }

    // WCAG 2.1's relative luminance of an opaque colour: `kubaos-ui`'s `color::luminance`.
    function luminance(c: color): real {
        const channel = v => v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
        return 0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b);
    }

    // WCAG 2.1's contrast ratio of two opaque colours, 1 to 21: `color::contrast_ratio`.
    function contrast(a: color, b: color): real {
        const la = look.luminance(a);
        const lb = look.luminance(b);
        return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
    }

    // The corner of a shape filling one with corner `outer` less `inset` on every side, so both
    // share a centre. A pill in a pill is a pill. Throws when the inset reaches the outer radius:
    // nothing is left to round, and the corners can't be concentric.
    function nested(outer: int, inset: int): int {
        if (outer >= Tokens.radius.full)
            return outer;
        if (inset >= outer)
            throw new Error(`an inset of ${inset} reaches the radius ${outer}: the corners can't be concentric`);
        return outer - inset;
    }

    // The radius of a shape `by` logical pixels outside one with corner `inner` on every side,
    // concentric with it: a glow's ring around its control. A pill around a pill is a pill.
    function outset(inner: int, by: real): real {
        return inner >= Tokens.radius.full ? inner : inner + by;
    }

    // The focus glow's opacity `d` logical pixels outside the light's edge: `kubaos-ui`'s
    // `focus::glow`.
    function glow(d: real): real {
        const fade = (reach, opacity) => d >= reach ? 0 : opacity * Math.pow(1 - d / reach, 2);
        const near = fade(Tokens.focus.near, Tokens.focus.near_opacity);
        const far = fade(Tokens.focus.far, Tokens.focus.far_opacity);
        return 1 - (1 - near) * (1 - far);
    }

    // How many device pixels out the glow reaches.
    function glowBands(dpr: real): int {
        return Math.ceil(Tokens.focus.far * dpr - 1e-3);
    }

    // The opacity of the glow's band `i` device pixels past the first, `gain` times as bright, up to
    // opaque. Every wider band covers this one's pixel too, so it adds what takes the glow from the
    // next pixel out's to its own: `focus::rings`.
    function glowBand(i: int, dpr: real, gain: real): real {
        const at = i => i >= look.glowBands(dpr) ? 0 : Math.min(1, look.glow((i + 0.5) / dpr) * gain);
        return 1 - (1 - at(i)) / Math.max(1e-6, 1 - at(i + 1));
    }

    // The opacity of band `i` of a near glow alone, as `glowBand` is of the whole one: a stepper's
    // current bead, which glows near and not far. `kubaos-ui`'s `focus::bands` with the near fade.
    function nearBand(i: int, dpr: real): real {
        const count = Math.ceil(Tokens.focus.near * dpr - 1e-3);
        const fade = d => d >= Tokens.focus.near ? 0 : Tokens.focus.near_opacity * Math.pow(1 - d / Tokens.focus.near, 2);
        const at = i => i >= count ? 0 : Math.min(1, fade((i + 0.5) / dpr));
        return 1 - (1 - at(i)) / Math.max(1e-6, 1 - at(i + 1));
    }

    // A control's glow and lit content's as the blurs a thin line casts, each one's spread and its
    // opacity, the nearest first: `focus::line_glow`'s.
    readonly property var controlBlurs: [[Tokens.focus.near, Tokens.focus.near_opacity], [Tokens.focus.far, Tokens.focus.far_opacity]]
    readonly property var contentBlurs: [[Tokens.focus.content_near, Tokens.focus.content_glow]]

    // How many rings, each a device pixel thick, a line's glow is drawn in: three times its nearest
    // blur's spread, past which what is left is under one step of a colour. Rings side by side, not
    // bands over one another: at under two steps each, as many layers would round to another tint.
    function lineRings(blurs: var, dpr: real): int {
        return Math.ceil(3 * blurs[0][0] * dpr - 1e-3);
    }

    // The opacity of ring `i` of the glow round a line `width` thick: each blur is as faint as the
    // line is thin beside its spread.
    function lineRing(i: int, width: real, blurs: var, dpr: real): real {
        const d = (i + 0.5) / dpr + width / 2;
        return 1 - blurs.reduce((clear, [spread, opacity]) => clear * (1 - opacity * width / (spread * Math.sqrt(2 * Math.PI)) * Math.exp(-d * d / (2 * spread * spread))), 1);
    }

    // Whether `item`'s whole box shows inside every ancestor that clips it. What floats over the
    // window for a control (a hint, a tooltip) asks this, so a control scrolled out of its view,
    // even part way, takes what floats for it along.
    function unclipped(item: Item): bool {
        for (let clipper = item.parent; clipper; clipper = clipper.parent) {
            if (!clipper.clip)
                continue;
            const at = item.mapToItem(clipper, 0, 0);
            // A hair over is float error, not a box past the edge.
            const slack = 1e-3;
            if (at.x < -slack || at.y < -slack || at.x + item.width > clipper.width + slack || at.y + item.height > clipper.height + slack)
                return false;
        }
        return true;
    }

    // The container roles from the darkest up, which a raised part climbs at night.
    readonly property var containers: ["surface_container_lowest", "surface_container_low", "surface_container", "surface_container_high", "surface_container_highest"]

    // A raised part's fill, by its role's name in `Tokens.color`: `day` by day, and at night the
    // container role `elevation.lighter_at_night` above it, the highest at most. A role that isn't
    // a container keeps itself. `kubaos-ui`'s `Raised::fill`.
    function lifted(day: string): string {
        const at = look.containers.indexOf(day);
        if (at < 0 || Tokens.mode === "light")
            return day;
        return look.containers[Math.min(at + Tokens.elevation.lighter_at_night, look.containers.length - 1)];
    }

    // The container role a part lying flat on the role `on` takes: one above it, the highest at most;
    // `surface_container` on a surface that is no container. `kubaos-ui`'s `elevation::above`.
    function above(on: string): string {
        const at = look.containers.indexOf(on);
        return at < 0 ? "surface_container" : look.containers[Math.min(at + 1, look.containers.length - 1)];
    }

    // A raised part's rim: `ink`, the colour of its words, at `elevation.rim`.
    function rim(ink: color): color {
        return look.alpha(ink, Tokens.elevation.rim);
    }

    // The hairline inside a sunken part's edge: "soft", the soft outline of a well, a scroll panel or
    // a card; "input", `outline` at full, for what takes input; "locked", a read-only field's.
    // `kubaos-ui`'s `Sunken`.
    function sunken(kind: string): color {
        return look.sunkenIn(kind, Tokens.color);
    }

    // The same in `colours`, the roles a part draws in (`schemed`).
    function sunkenIn(kind: string, colours: var): color {
        const c = colours;
        switch (kind) {
        case "input":
            return c.outline;
        case "locked":
            return look.alpha(c.outline, Tokens.opacity.locked);
        default:
            return look.alpha(c.outline_variant, Tokens.opacity.outline_soft);
        }
    }

    // The share of `surface` the glass is drawn at: `setting`, or under 0 the mode's own
    // (`opacity.glass` by night, `glass_day` by day), held to the mode's floor and to 1.
    function glassAlpha(setting: real): real {
        const day = Tokens.mode === "light";
        const floor = day ? Tokens.opacity.glass_floor_day : Tokens.opacity.glass_floor;
        const unset = day ? Tokens.opacity.glass_day : Tokens.opacity.glass;
        return Math.min(Math.max(setting < 0 ? unset : setting, floor), 1);
    }

    // `v` logical pixels moved to the nearest device pixel at `dpr`.
    function snap(v: real, dpr: real): real {
        return Math.round(v * dpr) / dpr;
    }

    // Half of `spare` logical pixels on a whole device pixel at `dpr`: how far in a box is
    // centred. An odd number of spare device pixels leaves the extra one after the box.
    // HAZARD: half of an odd count is a tie, which float error breaks either way; ties round down,
    // a hair under, as `kubaos-ui`'s `Scale::centre` does, so both toolkits pick the same pixel.
    function centre(spare: real, dpr: real): real {
        return Math.round(spare * dpr / 2 - 1e-3) / dpr;
    }

    // `v` logical pixels moved up to the next whole device pixel at `dpr`. A hair under a whole
    // pixel is that pixel: float error must not add a row.
    function snapUp(v: real, dpr: real): real {
        return Math.ceil(v * dpr - 1e-3) / dpr;
    }

    // One device pixel at `dpr`, in logical pixels.
    function hairline(dpr: real): real {
        return Tokens.stroke.hairline_device_px / dpr;
    }

    // A stroke of `logical` pixels as whole device pixels, rounded half up and never under one.
    function stroke(logical: real, dpr: real): real {
        return Math.max(1, Math.round(logical * dpr)) / dpr;
    }

    // The thin stroke of the spinner, a field's caret and the partial checkbox's dash.
    function thin(dpr: real): real {
        return stroke(Tokens.stroke.thin, dpr);
    }

    // A symbol's stroke on its 24 unit grid when drawn `size` logical pixels across at `dpr`: its
    // two units scaled to the size, rounded half up to whole device pixels, back in grid units.
    function symbolStroke(size: int, dpr: real): real {
        return stroke(Tokens.stroke.symbol * size / symbolGrid, dpr) * symbolGrid / size;
    }

    // The content glow round a lit arc's stroke `width` wide, as strokes laid over one another, each
    // a logical pixel wider either side than the last: `kubaos-ui`'s `focus::arc::ArcGlow`. The
    // stroke blurred by its spread, so it is as faint as the stroke is thin beside it.
    function arcGlow(width: real, dpr: real): var {
        const spread = Tokens.focus.content_near;
        const peak = Tokens.focus.content_glow * width / (spread * Math.sqrt(2 * Math.PI));
        // In finer steps each would be under a step of a colour, and as many layers would round to
        // another tint.
        const step = look.snap(1, dpr);
        const count = Math.ceil(3 * spread / step);
        const at = i => i >= count ? 0 : peak * Math.exp(-Math.pow(step * (i + 0.5) + width / 2, 2) / (2 * spread * spread));
        return Array.from({
            length: count
        }, (_, i) => ({
                    reach: step * (i + 1),
                    opacity: 1 - (1 - at(i)) / (1 - at(i + 1))
                }));
    }

    // How far in from either end of an arc `sweep` degrees of a circle `radius` across its glow
    // ends, in degrees: the glow's spread, as a line's is only half as bright at its ends, but
    // never more than half the gap the arc leaves, where its ends' glows meet.
    function arcGlowInset(radius: real, sweep: real): real {
        return Math.min(Tokens.focus.content_near / radius * 180 / Math.PI, Math.max(0, 360 - sweep) / 2);
    }
}
