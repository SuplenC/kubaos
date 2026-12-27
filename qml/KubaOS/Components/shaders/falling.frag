#version 440

// One thing a WeatherSky lets fall: a rain streak, a splash's drop, a snowflake or a hailstone,
// each a capsule down the item's middle, round at both ends, soft as the mockups' layer blur leaves
// it. A streak widens and fades in from its tail to its head; a stone is a disc with a light rim
// and a highlight. The shapes are `atmos-fx`'s shaders' (Carson Ye and contributors, MIT:
// `falling.js` has the notice), their blur worked out here rather than over a whole layer. Every
// length is in logical pixels: a drop is as big beside the words on every display.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // Its length from the tail's middle to the head's, its radius at the tail and at the head, and
    // its opacity.
    vec4 shape;
    // The item's size, where the head's middle is down it, and the blur's deviation.
    vec4 room;
    vec4 color;
    // Whether it is a streak, fading toward its tail, and whether it is a stone.
    vec2 kind;
};

const int STEPS = 4;

// erf to within 5e-4.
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

// The capsule blurred by s, at p: across it, and along it from the tail's middle. Each row across
// is in closed form; the rows are summed over two deviations along it.
float blurred(vec2 p, float len, float tail, float head, float s) {
    float sum = 0.0;
    float weight = 0.0;
    for (int i = -STEPS; i <= STEPS; i++) {
        float d = float(i) / float(STEPS) * 2.0;
        float g = exp(-0.5 * d * d);
        weight += g;
        float at = p.y + d * s;
        float past = at < 0.0 ? at : max(at - len, 0.0);
        float end = at < 0.0 ? tail : head;
        float wide = past != 0.0 ? sqrt(max(end * end - past * past, 0.0)) : mix(tail, head, len > 0.0 ? at / len : 0.0);
        float shown = kind.x > 0.5 && len > 0.0 ? clamp(at / len, 0.0, 1.0) : 1.0;
        sum += g * shown * within(p.x, wide, s);
    }
    return sum / weight;
}

void main() {
    vec2 at = qt_TexCoord0 * room.xy;
    vec2 p = vec2(at.x - room.x * 0.5, at.y - room.z + shape.x);
    float alpha = color.a * shape.w;
    float body = blurred(p, shape.x, shape.y, shape.z, room.w);
    vec4 drawn = vec4(color.rgb, 1.0) * alpha * body;
    if (kind.y > 0.5) {
        // The rim: white at 0.52 over the stone's outermost half pixel.
        float inside = max(shape.z - 0.5, 0.0);
        float inner = blurred(p, 0.0, inside, inside, room.w);
        drawn = vec4(color.rgb, 1.0) * alpha * inner + vec4(0.52 * shape.w * max(body - inner, 0.0));
        // The highlight, up and to the left of its middle: a third of the stone wide, white at 0.55.
        float whole = shape.z + 0.5;
        float spot = max(0.32 * whole - 0.5, 0.0);
        float shine = 0.55 * shape.w * blurred(p + whole * vec2(0.28, 0.32), 0.0, spot, spot, room.w);
        drawn = drawn * (1.0 - shine) + vec4(shine);
    }
    fragColor = drawn * qt_Opacity;
}
