#version 440

// A picture laid at a place in a square tile and cut by the tile's round corners, clear where the
// picture isn't. It may reach past the tile, whose edges then cut it.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // The tile's side, its corner, and where the picture is in it (x, y, width, height), all in
    // device pixels.
    float side;
    float corner;
    vec4 place;
};

layout(binding = 1) uniform sampler2D source;

// The picture at a point of the tile, in device pixels.
vec4 drawn(vec2 at) {
    return texture(source, clamp((at - place.xy) / place.zw, 0.0, 1.0));
}

void main() {
    vec2 at = qt_TexCoord0 * side;
    // How much of this pixel the picture covers, on each axis.
    vec2 covered = clamp(min(at + 0.5, place.xy + place.zw) - max(at - 0.5, place.xy), 0.0, 1.0);
    vec2 q = abs(at - side * 0.5) - side * 0.5 + corner;
    float outside = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - corner;
    float inside = clamp(0.5 - outside, 0.0, 1.0);
    // Four of the picture's points to a pixel, since it holds from two to four of its pixels each
    // way there: Qt draws an SVG at the size asked for times the screen's scale. One point would
    // step over some of them, and leave a slanted edge jagged.
    vec4 picture = (drawn(at + vec2(-0.25, -0.25)) + drawn(at + vec2(0.25, -0.25)) + drawn(at + vec2(-0.25, 0.25)) + drawn(at + vec2(0.25, 0.25))) * 0.25;
    fragColor = picture * (covered.x * covered.y * inside * qt_Opacity);
}
