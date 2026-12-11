#version 440

// A picture whose top and bottom fade to nothing: what an item's layer draws, laid down at the
// strength the row it is on has, so whatever lies behind it shows through.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // Where each stop is, a share of the way down: gone above the first, whole from the second to
    // the third, gone under the last.
    vec4 stops;
    // How much of the top's fade is on, and of the bottom's, 0 to 1.
    vec2 strength;
};

layout(binding = 1) uniform sampler2D source;

// How far y is from `from` to `to`, 0 to 1.
float along(float from, float to, float y) {
    return clamp((y - from) / max(to - from, 1e-5), 0.0, 1.0);
}

void main() {
    float y = qt_TexCoord0.y;
    float top = 1.0 - strength.x * (1.0 - along(stops.x, stops.y, y));
    float bottom = 1.0 - strength.y * along(stops.z, stops.w, y);
    fragColor = texture(source, qt_TexCoord0) * top * bottom * qt_Opacity;
}
