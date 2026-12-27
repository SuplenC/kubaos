#version 440

// What is drawn over a wallpaper's city with the city taken out of it, so it stays behind the
// roofs: the lock's clock, flying over everything and still cut by the city in front of it. Laid
// over the picture, the city and the clock behind it, this is the same picture.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
};

layout(binding = 1) uniform sampler2D source;
// The city where it stands over the same box, its alpha what covers.
layout(binding = 2) uniform sampler2D city;

void main() {
    fragColor = texture(source, qt_TexCoord0) * ((1.0 - texture(city, qt_TexCoord0).a) * qt_Opacity);
}
