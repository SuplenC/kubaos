#version 440

// A light falling off from the middle of its box to its edge, round in the box's own shape: whole
// strength in the middle, a quarter at `falloff` of the way out, nothing at the edge, straight
// between the stops. Under one 8-bit step of noise is added to how strong it is, so a faint light
// over a dark wall falls off smoothly instead of in rings of one level each.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec4 color;
    // How strong it is in the middle, 0 to 1.
    float strength;
    // Where it has fallen to a quarter, a share of the way to the edge.
    float falloff;
};

// Interleaved gradient noise over the screen's pixels, -0.5 to 0.5: no pattern the eye picks up,
// and no texture to sample.
float noise(vec2 pixel) {
    return fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715)))) - 0.5;
}

void main() {
    float out_ = length(qt_TexCoord0 * 2.0 - 1.0);
    if (out_ >= 1.0) {
        fragColor = vec4(0.0);
        return;
    }
    float quarter = strength / 4.0;
    float alpha = out_ < falloff
        ? mix(strength, quarter, out_ / max(falloff, 1e-5))
        : mix(quarter, 0.0, (out_ - falloff) / max(1.0 - falloff, 1e-5));
    // One step of the brightest channel's 255, so the noise moves what is drawn by under a level.
    float step_ = 1.0 / (255.0 * max(max(color.r, max(color.g, color.b)), 1.0 / 16.0));
    alpha = clamp(alpha + noise(gl_FragCoord.xy) * step_, 0.0, 1.0);
    fragColor = vec4(color.rgb * alpha, alpha) * qt_Opacity;
}
