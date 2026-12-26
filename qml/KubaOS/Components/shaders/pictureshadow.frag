#version 440

// Words over the two tight shadows that hold them on a picture, as CSS draws two `text-shadow`s:
// the words' own shape blurred, one round it and one under it, in one colour.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // The picture's size in logical pixels, and device pixels to a logical one.
    vec4 room;
    // Each shadow: how far down it lies and its blur's deviation, in device pixels, its opacity.
    vec4 edge;
    vec4 drop;
    vec4 color;
};

layout(binding = 1) uniform sampler2D source;

// Three deviations of the wider shadow, and the other's drop.
const int REACH = 3;

// The words' shape moved down and blurred, at `at`: a sum over the device pixels round it.
float shadow(vec2 at, vec4 by) {
    float s = by.y;
    float sum = 0.0;
    float weight = 0.0;
    for (int y = -REACH; y <= REACH; y++) {
        for (int x = -REACH; x <= REACH; x++) {
            vec2 d = vec2(float(x), float(y));
            float g = exp(-0.5 * dot(d, d) / (s * s));
            weight += g;
            sum += g * texture(source, at + (d - vec2(0.0, by.x)) / (room.xy * room.z)).a;
        }
    }
    return by.z * sum / weight;
}

void main() {
    vec4 words = texture(source, qt_TexCoord0);
    float a = shadow(qt_TexCoord0, edge);
    float b = shadow(qt_TexCoord0, drop);
    float under = (a + b - a * b) * (1.0 - words.a);
    fragColor = (words + vec4(color.rgb * under, under)) * qt_Opacity;
}
