#version 440

// Two shadows of one colour cast by a rounded box, as CSS draws `box-shadow`: each the box moved
// by its offset and blurred by a Gaussian of the given deviation, the two laid one over the other,
// and the box itself left out so no shadow lies under the part.
//
// Each layer is worked out per pixel, not blurred from a picture. Across the box (x) a row of it
// blurs to a difference of two error functions, in closed form. Down it (y) the box is a band as
// tall as the box less its corners, whose rows are all as wide as the box, also in closed form; and
// the corners' arcs above and below it, whose rows narrow, summed row by row over the stretch of
// the arc within reach of the Gaussian. The rows are taken at even steps of the angle round the
// arc, not of the height, so they crowd where its width turns fastest, at its top.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // The item's size, and the box in it: x, y, width, height, all in logical pixels.
    vec2 size;
    vec4 box;
    float corner;
    // Device pixels to a logical one, for the edge of the box left out.
    float dpr;
    // 1 where the part's fill is opaque: the shadow runs on under its edge, which the fill's own
    // antialiased edge covers, rather than being cut there too and showing a light seam.
    float uncut;
    // The shadow's colour, opaque; each layer's share of it is its own.
    vec4 color;
    // Each layer: its offset x and y, its Gaussian's standard deviation, its opacity.
    vec4 near;
    vec4 far;
};

// The rows summed down a corner's arc. Within four deviations of the pixel the Gaussian holds all
// but a 30-thousandth of itself; eight rows over that stretch keep a layer at full opacity within a
// level of a fine sum outside the box, down to a deviation of a pixel and a half under a corner of
// 24, the glass's contact layer.
const int ROWS = 8;

// erf to within 5e-4, a fifth of a level at full opacity.
float erf(float x) {
    float a = abs(x);
    float t = 1.0 + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
    t *= t;
    return sign(x) * (1.0 - 1.0 / (t * t));
}

// How much of a Gaussian of deviation s centred at x lies within -w..w.
float within(float x, float w, float s) {
    float k = 0.70710678 / s;
    return 0.5 * (erf((x + w) * k) - erf((x - w) * k));
}

// The box of half-size h, corner r, centred on 0, blurred by a Gaussian of deviation s, at p.
float blurred(vec2 p, vec2 h, float r, float s) {
    float inner = h.y - r;
    float sum = within(p.x, h.x, s) * within(p.y, inner, s);
    if (r <= 0.0)
        return sum;
    float norm = 0.39894228 / s;
    // The corners' arcs at the bottom (p.y) and the top (-p.y), each from `inner` to `h.y`.
    for (int side = 0; side < 2; side++) {
        float c = side == 0 ? p.y : -p.y;
        float a = max(inner, c - 4.0 * s);
        float b = min(h.y, c + 4.0 * s);
        if (b <= a)
            continue;
        float from = asin(clamp((a - inner) / r, 0.0, 1.0));
        float step = (asin(clamp((b - inner) / r, 0.0, 1.0)) - from) / float(ROWS);
        for (int i = 0; i < ROWS; i++) {
            float angle = from + (float(i) + 0.5) * step;
            float down = r * sin(angle);
            float across = r * cos(angle);
            float d = (c - inner - down) / s;
            sum += norm * exp(-0.5 * d * d) * within(p.x, h.x - r + across, s) * across * step;
        }
    }
    return sum;
}

float layer(vec2 p, vec2 h, float r, vec4 l) {
    if (l.w <= 0.0)
        return 0.0;
    // A deviation of nothing is the box itself, sharp; a hair of one draws it the same.
    return l.w * blurred(p - l.xy, h, r, max(l.z, 0.01));
}

void main() {
    vec2 h = box.zw * 0.5;
    vec2 p = qt_TexCoord0 * size - (box.xy + h);
    float r = min(corner, min(h.x, h.y));
    // The box's own coverage of the pixel, by its signed distance: under the box nothing is cast,
    // and a large part's box is most of what this draws, so it is left before any shadow is summed.
    vec2 q = abs(p) - h + r;
    float inside = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    float covered = clamp(0.5 - inside * dpr, 0.0, 1.0);
    if (covered >= 1.0) {
        fragColor = vec4(0.0);
        return;
    }
    float a = layer(p, h, r, near);
    float b = layer(p, h, r, far);
    float alpha = (a + b - a * b) * (uncut > 0.5 ? 1.0 : 1.0 - covered) * qt_Opacity;
    fragColor = vec4(color.rgb * alpha, alpha);
}
