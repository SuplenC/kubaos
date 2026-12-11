#version 440

// A picture faded out towards its left and right edges, as a CSS mask's linear gradient fades it.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // How wide the picture is, and how far in from its left and its right edge it fades, all in
    // logical pixels.
    float across;
    float start;
    float end;
};

layout(binding = 1) uniform sampler2D source;

// How much shows `d` in from an edge that fades over `over`.
float shown(float d, float over) {
    return over > 0.0 ? clamp(d / over, 0.0, 1.0) : 1.0;
}

void main() {
    float x = qt_TexCoord0.x * across;
    fragColor = texture(source, qt_TexCoord0) * (shown(x, start) * shown(across - x, end) * qt_Opacity);
}
