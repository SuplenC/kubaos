#version 440

// A picture cut at a rounded box's edge, the box at its top left.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // The picture's size, in logical pixels.
    vec2 room;
    // The box's size, its corner, and device pixels to a logical one.
    vec4 box;
};

layout(binding = 1) uniform sampler2D source;

void main() {
    vec2 h = box.xy * 0.5;
    float r = min(box.z, min(h.x, h.y));
    vec2 q = abs(qt_TexCoord0 * room - h) - h + r;
    float outside = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    fragColor = texture(source, qt_TexCoord0) * clamp(0.5 - outside * box.w, 0.0, 1.0) * qt_Opacity;
}
