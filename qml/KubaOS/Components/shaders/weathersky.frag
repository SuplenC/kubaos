#version 440

// A WeatherSky's picture: the sky's colours from its bottom to its top, the sun, the moon in its
// phase, the stars, two cloud decks, haze, smog, fog and lightning, every value `WeatherSky.qml`
// gives it. The mockups' shader (`design/mockups/src/lib/weather-sky-gl.ts`), line for line. What
// falls is not drawn here.
//
// Behind the words its owner names, bright cloud and fog dim a little (`behindWords`): the cloud
// reads a little greyer there, so the white words keep their contrast on a bright day's cloud.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

// The colours are as the screen shows them, each with a strength of the sky's in its fourth place.
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // The sky at its top, and how much cloud covers it.
    vec4 topCover;
    // The sky at the horizon, and its fog.
    vec4 bottomFog;
    // The clouds' lit side, and the haze.
    vec4 litHaze;
    // The clouds' shaded side, and how far strong UV widens the sun's glare.
    vec4 shadeGlare;
    // The sun's colour, and how far humid air widens its veil and the moon's.
    vec4 sunHalo;
    // Where the sun is, then the moon, from the middle in the box's heights, up counted up.
    vec4 places;
    // How far up the sun is, the moon, the stars' strength, and the smog.
    vec4 strengths;
    // The sky's clock in seconds, how far the clouds have drifted, the lightning's flash, and the
    // box's width in its heights.
    vec4 clock;
    // The named words' lines, each the corners of its ink's box in the box's pixels from its top
    // left, an empty one none; and the box's size in pixels.
    vec4 wordsA;
    vec4 wordsB;
    vec4 wordsC;
    vec4 wordsD;
    vec4 box;
};

// How much cloud or fog the scene drew where it was last asked, 0 to 1.
float cloudy;

float hash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}

float fbm(vec2 p) {
    float a = 0.5;
    float s = 0.0;
    for (int i = 0; i < 5; i++) {
        s += a * noise(p);
        p = p * 2.03 + vec2(17.1, 9.2);
        a *= 0.5;
    }
    return s;
}

float fbm3(vec2 p) {
    float a = 0.5;
    float s = 0.0;
    for (int i = 0; i < 3; i++) {
        s += a * noise(p);
        p = p * 2.03 + vec2(17.1, 9.2);
        a *= 0.5;
    }
    return s;
}

// A cloud deck at p: how much cloud is there, and how lit it is from `light`.
vec2 deck(vec2 p, float scale, float speed, float seed, vec2 light) {
    vec2 q = p * scale + vec2(clock.y * speed + seed, seed * 0.37);
    q += (fbm3(q * 0.6 + clock.x * 0.012) - 0.5) * 0.9;
    float n = fbm(q);
    float from = mix(0.78, 0.26, topCover.a);
    return vec2(smoothstep(from, from + 0.22, n), clamp((n - fbm3(q + light * 0.35)) * 2.6 + 0.55, 0.0, 1.0));
}

vec3 scene(vec2 p) {
    float time = clock.x;
    float sunUp = strengths.x;
    float moonUp = strengths.y;
    float glare = shadeGlare.a;
    float halo = sunHalo.a;
    float y = clamp(p.y + 0.5, 0.0, 1.0);
    vec3 col = mix(bottomFog.rgb, topCover.rgb, pow(y, 0.75));

    vec2 sp = p * 26.0;
    vec2 si = floor(sp);
    vec2 sf = fract(sp) - 0.5;
    float sh = hash(si);
    vec2 so = vec2(hash(si + 3.0), hash(si + 9.0)) - 0.5;
    // `1 - smoothstep` and not its edges the wrong way round, which GLSL leaves undefined.
    col += step(0.9, sh) * (1.0 - smoothstep(0.0, 0.07, length(sf - so * 0.7))) * (0.55 + 0.45 * sin(time * (1.0 + sh * 2.0) + sh * 40.0)) * strengths.z * (0.5 + 0.5 * y);

    // The sun: a blown white core, a tight bloom and a wide veil, all warm, laid over the sky rather
    // than added to it so the blue never shows through as a cold ring. Strong UV widens the glare
    // and draws thin streaks through it; humid air widens the veil.
    vec2 dv = p - places.xy;
    float ds = length(dv);
    vec3 warm = mix(sunHalo.rgb, vec3(1.0, 0.96, 0.86), 0.45);
    float bloom = 1.0 / (1.0 + pow(ds * (11.0 - 5.0 * glare), 2.0));
    float veil = 1.0 / (1.0 + pow(ds * (3.0 - 1.5 * halo), 2.0));
    float streak = (exp(-abs(dv.y) * 90.0) * exp(-abs(dv.x) * 3.5) + exp(-abs(dv.x) * 120.0) * exp(-abs(dv.y) * 6.0)) * glare;
    col = mix(col, warm, clamp((bloom * (0.8 + 0.5 * glare) + veil * (0.28 + 0.3 * halo) + streak * 0.5) * sunUp, 0.0, 1.0));
    col = mix(col, vec3(1.0, 0.995, 0.97), (1.0 - smoothstep(0.048, 0.062, ds)) * sunUp);

    // The moon: a lit ball with its seas, darker at the limb, the dark side barely there.
    vec2 m = (p - places.zw) / 0.062;
    float r2 = dot(m, m);
    float dm = length(p - places.zw);
    col += vec3(0.62, 0.72, 0.95) * moonUp * (0.16 + 0.25 * halo) / (1.0 + pow(dm * (13.0 - 8.0 * halo), 2.0));
    if (r2 < 1.0) {
        vec3 n = vec3(m, sqrt(1.0 - r2));
        float lit = smoothstep(-0.03, 0.14, dot(n, normalize(vec3(0.72, 0.22, 0.55))));
        float seas = smoothstep(0.38, 0.62, fbm(m * 1.9 + vec2(3.3, 8.1)));
        float albedo = mix(0.7, 1.0, seas) * (0.95 + 0.1 * noise(m * 9.0)) * mix(0.7, 1.0, n.z);
        col = mix(col, vec3(0.96, 0.95, 0.9) * albedo * (lit + 0.03), (1.0 - smoothstep(0.9, 1.0, r2)) * moonUp);
    }

    vec2 light = normalize(mix(places.zw, places.xy, sunUp) - p + vec2(0.0, 0.4));
    vec2 far = deck(p + vec2(0.0, 0.2), 1.5, 0.010, 3.1, light);
    vec2 near = deck(p, 0.85, 0.022, 11.7, light);
    vec3 lit = litHaze.rgb + warm * sunUp * 0.3 / (1.0 + pow(ds * 3.0, 2.0));
    col = mix(col, mix(shadeGlare.rgb, lit, far.y) * 0.94, far.x * 0.8);
    col = mix(col, mix(shadeGlare.rgb, lit, near.y), near.x * 0.95);

    // Poor visibility whitens the distance, most at the horizon; bad air lays a dull warm band there.
    vec3 hazed = mix(mix(bottomFog.rgb, litHaze.rgb, 0.55), warm, 0.2 * sunUp / (1.0 + ds * 2.0));
    col = mix(col, hazed, clamp(litHaze.a * mix(1.0, 0.4, y), 0.0, 1.0));
    float l = dot(hazed, vec3(0.33));
    col = mix(col, vec3(0.86, 0.7, 0.48) * (l * 0.9 + 0.08), strengths.w * (1.0 - smoothstep(0.0, 0.75, y)) * 0.7);
    float fog = bottomFog.a * (0.55 + 0.45 * fbm3(p * 1.2 + vec2(time * 0.02, 0.0))) * mix(1.0, 0.55, y);
    col = mix(col, mix(shadeGlare.rgb, litHaze.rgb, 0.7), clamp(fog, 0.0, 1.0));
    cloudy = clamp(max(max(far.x * 0.8, near.x * 0.95), fog), 0.0, 1.0);
    col += clock.z * (0.25 + 0.75 * near.x) * vec3(0.75, 0.82, 1.0) * (0.4 + 0.6 * fbm3(p * 2.0 + 5.0));
    return col;
}

// How clear of line `r`'s box `q` is: 0 on it, rising outside it over a reach that grows with the
// line, so no edge shows; 1 for an empty one.
float clearOf(vec4 r, vec2 q) {
    if (r.z <= r.x)
        return 1.0;
    vec2 hs = 0.5 * (r.zw - r.xy);
    float d = length(max(abs(q - 0.5 * (r.xy + r.zw)) - hs, 0.0)) / (hs.y * 2.4);
    return 1.0 - exp(-d * d);
}

// How near `q` is to the words, 1 on a line's box and falling away outside it.
float nearWords(vec2 q) {
    return 1.0 - clearOf(wordsA, q) * clearOf(wordsB, q) * clearOf(wordsC, q) * clearOf(wordsD, q);
}

// The sky behind the words: bright cloud or fog there dims by up to a fifth, the more the brighter.
vec3 behindWords(vec3 col, vec2 q) {
    float bright = smoothstep(0.55, 0.9, dot(col, vec3(0.2126, 0.7152, 0.0722)));
    return col * (1.0 - 0.2 * nearWords(q) * cloudy * bright);
}

void main() {
    vec2 p = vec2((qt_TexCoord0.x - 0.5) * clock.w, 0.5 - qt_TexCoord0.y);
    vec3 col = behindWords(scene(p), qt_TexCoord0 * box.xy);
    // A dither under one step of 8 bits, so the dark gradients never band.
    col += (hash(gl_FragCoord.xy + fract(clock.x)) - 0.5) / 255.0;
    fragColor = vec4(clamp(col, 0.0, 1.0), 1.0) * qt_Opacity;
}
